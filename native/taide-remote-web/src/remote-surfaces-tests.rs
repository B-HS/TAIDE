use std::collections::HashMap;

use egui::{Context, RawInput, Rect, Vec2, pos2};
use serde_json::{Value, json};
use taide_model::error::{AppError, AppErrorKind};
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

use serde::de::DeserializeOwned;
use taide_model::git::{CommitOptions, TagCreateOptions};
use taide_model::project::OpenProjectInSlotRequest;
use taide_remote_wire::client::{Client, Delivery};
use taide_remote_wire::protocol::response_frame;

use crate::remote_surfaces::{
    Rejected, RemoteActions, RemoteRequests, RemoteState, RemoteSurfaces,
};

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
const ABNORMAL_CLOSE: u16 = 1006;

struct Recorder {
    calls: Vec<(String, Value)>,
    toasts: Vec<String>,
    errors: Vec<String>,
    ipc_errors: Vec<AppError>,
    copy_fails: bool,
    tabs: Vec<(ProjectId, PaneId, TabId)>,
    client: Client,
    requests: RemoteRequests,
}

impl Default for Recorder {
    fn default() -> Self {
        let mut client = Client::new();
        let connection = client.connection();
        client.opened(connection).unwrap();
        Self {
            calls: Vec::new(),
            toasts: Vec::new(),
            errors: Vec::new(),
            ipc_errors: Vec::new(),
            copy_fails: false,
            tabs: Vec::new(),
            client,
            requests: RemoteRequests::default(),
        }
    }
}

impl Recorder {
    fn server_response(&mut self, seq: u32, ok: bool, payload: Value) -> Delivery {
        let connection = self.client.connection();
        self.client
            .text(connection, &response_frame(seq, ok, payload))
            .unwrap()
    }

    fn settle(&mut self, delivery: &Delivery) {
        let Delivery::Response { seq, result } = delivery else {
            panic!("response frame");
        };
        if let Some(rejected) = self.requests.response(*seq, result) {
            self.report_rejection(rejected);
        }
    }

    fn seq_of(&self, command: &str) -> u32 {
        let index = self
            .calls
            .iter()
            .rposition(|(name, _)| name == command)
            .unwrap();
        u32::try_from(index + 1).unwrap()
    }
}

impl RemoteActions for Recorder {
    fn invoke(&mut self, command: &str, args: Value) -> Result<u32, crate::InvokeError> {
        let seq = self.client.invoke(command, args.clone())?.seq;
        self.calls.push((command.into(), args));
        assert_eq!(usize::try_from(seq).unwrap(), self.calls.len());
        self.requests.sent(seq, command);
        Ok(seq)
    }

    fn notify_error(&mut self, error: AppError) {
        self.ipc_errors.push(error);
    }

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

fn server_argument<T: DeserializeOwned>(args: &Value, key: &str) -> T {
    serde_json::from_value(args.get(key).cloned().unwrap_or(Value::Null))
        .unwrap_or_else(|error| panic!("{key}: {error} in {args}"))
}

type ServerCheck = Box<dyn Fn(&Value)>;

fn project_argument_is(expected: ProjectId) -> ServerCheck {
    Box::new(move |args| assert_eq!(server_argument::<ProjectId>(args, "projectId"), expected))
}

fn path_argument_is(expected: &'static str) -> ServerCheck {
    Box::new(move |args| assert_eq!(server_argument::<String>(args, "path"), expected))
}

#[test]
fn 영역_밖_24개_변형은_서버_dto로_읽히는_명령_인자_또는_무동작으로_연결된다() {
    let pane = PaneId(PANE.into());
    let tab_id = TabId(TAB.into());
    let slot = ShellSlotId(SLOT.into());
    let group = ProjectGroupId(GROUP.into());
    let patch = ProjectDisplayPatch {
        icon: None,
        label: Some("Synthetic".into()),
        color: None,
    };
    let welcome_pane = pane.clone();
    let moved_tab = tab_id.clone();
    let slot_target = slot.clone();
    let members_group = group.clone();
    let reordered_group = group.clone();
    let opened_group = group.clone();
    let cases: Vec<(ShellIntent, Option<(&str, ServerCheck)>)> = vec![
        (
            ShellIntent::Mutate(ShellMutation::ActivateProject(project())),
            Some(("project_activate", project_argument_is(project()))),
        ),
        (ShellIntent::OpenFolder, None),
        (ShellIntent::OpenProjectByPath, None),
        (
            ShellIntent::SelectRecentProject {
                project: project(),
                root: ROOT.into(),
            },
            Some(("project_activate", project_argument_is(project()))),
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
                Box::new(move |args| {
                    assert_eq!(server_argument::<ProjectId>(args, "projectId"), project());
                    assert_eq!(server_argument::<TabKind>(args, "kind"), TabKind::Welcome);
                    assert_eq!(server_argument::<String>(args, "title"), "Welcome");
                    assert_eq!(
                        server_argument::<Option<PaneId>>(args, "target"),
                        Some(welcome_pane.clone())
                    );
                    assert!(!server_argument::<bool>(args, "preview"));
                }),
            )),
        ),
        (ShellIntent::CopyText(PATH.into()), None),
        (
            ShellIntent::RevealPath(PATH.into()),
            Some(("system_reveal_path", path_argument_is(PATH))),
        ),
        (
            ShellIntent::MoveTabToWindow {
                tab: tab_id.clone(),
                target: TabWindowTarget::NewAuxiliary,
            },
            Some((
                "layout_move_tab_to_window",
                Box::new(move |args| {
                    assert_eq!(server_argument::<TabId>(args, "tabId"), moved_tab);
                    assert_eq!(
                        server_argument::<TabWindowTarget>(args, "target"),
                        TabWindowTarget::NewAuxiliary
                    );
                }),
            )),
        ),
        (
            ShellIntent::OpenPath(PATH.into()),
            Some(("system_open_path", path_argument_is(PATH))),
        ),
        (
            ShellIntent::CloseProject(project()),
            Some(("project_close", project_argument_is(project()))),
        ),
        (
            ShellIntent::OpenProjectInSlot {
                project: project(),
                slot: slot.clone(),
                edge: ShellSlotEdge::Right,
            },
            Some((
                "project_open_in_slot",
                Box::new(move |args| {
                    assert_eq!(
                        server_argument::<OpenProjectInSlotRequest>(args, "request"),
                        OpenProjectInSlotRequest {
                            path: None,
                            project_id: Some(project()),
                            target_slot: slot_target.clone(),
                            edge: ShellSlotEdge::Right,
                        }
                    );
                }),
            )),
        ),
        (
            ShellIntent::SetProjectGroupMembers {
                group: group.clone(),
                members: vec![project()],
            },
            Some((
                "project_group_set_members",
                Box::new(move |args| {
                    assert_eq!(
                        server_argument::<ProjectGroupId>(args, "groupId"),
                        members_group
                    );
                    assert_eq!(
                        server_argument::<Vec<ProjectId>>(args, "members"),
                        vec![project()]
                    );
                }),
            )),
        ),
        (
            ShellIntent::ReorderProjects(vec![project()]),
            Some((
                "project_reorder",
                Box::new(|args| {
                    assert_eq!(
                        server_argument::<Vec<ProjectId>>(args, "ids"),
                        vec![project()]
                    );
                }),
            )),
        ),
        (
            ShellIntent::ReorderProjectGroups(vec![group.clone()]),
            Some((
                "project_group_reorder",
                Box::new(move |args| {
                    assert_eq!(
                        server_argument::<Vec<ProjectGroupId>>(args, "ids"),
                        vec![reordered_group.clone()]
                    );
                }),
            )),
        ),
        (ShellIntent::NewProjectGroup(project()), None),
        (
            ShellIntent::OpenProjectGroup(group.clone()),
            Some((
                "project_group_open",
                Box::new(move |args| {
                    assert_eq!(
                        server_argument::<ProjectGroupId>(args, "groupId"),
                        opened_group
                    );
                }),
            )),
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
                Box::new(|args| {
                    assert_eq!(server_argument::<ProjectId>(args, "projectId"), project());
                    let patch = server_argument::<ProjectDisplayPatch>(args, "patch");
                    assert_eq!(patch.icon, None);
                    assert_eq!(patch.label.as_deref(), Some("Synthetic"));
                    assert_eq!(patch.color, None);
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
            Some((command, check)) => {
                assert_eq!(calls.len(), 1, "{calls:?}");
                assert_eq!(calls[0].0, command);
                check(&calls[0].1);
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
fn revert_head는_원본처럼_head를_되돌리는_git_revert_commit을_보낸다() {
    let mut state = crate::remote_surfaces::RemoteState::default();
    let mut recorder = Recorder::default();
    git_dispatch(
        &mut state,
        &mut recorder,
        vec![GitIntent::RevertHead(project())],
    );
    assert_eq!(recorder.calls.len(), 1);
    let (command, args) = &recorder.calls[0];
    assert_eq!(command, "git_revert_commit");
    assert_eq!(server_argument::<ProjectId>(args, "projectId"), project());
    assert_eq!(server_argument::<String>(args, "rev"), "HEAD");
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
    let commands: Vec<&str> = recorder
        .calls
        .iter()
        .map(|(command, _)| command.as_str())
        .collect();
    assert_eq!(
        commands,
        vec!["git_revert_commit", "git_tag_create", "git_tag_delete"]
    );
    let revert = &recorder.calls[0].1;
    assert_eq!(server_argument::<ProjectId>(revert, "projectId"), project());
    assert_eq!(server_argument::<String>(revert, "rev"), "abc");
    let tag = &recorder.calls[1].1;
    assert_eq!(server_argument::<ProjectId>(tag, "projectId"), project());
    assert_eq!(server_argument::<String>(tag, "name"), "v1");
    assert_eq!(server_argument::<String>(tag, "target"), "abc");
    let options = server_argument::<TagCreateOptions>(tag, "opts");
    assert!(options.annotated);
    assert_eq!(options.message.as_deref(), Some("release"));
    let deleted = &recorder.calls[2].1;
    assert_eq!(
        server_argument::<ProjectId>(deleted, "projectId"),
        project()
    );
    assert_eq!(server_argument::<String>(deleted, "name"), "v1");
}

fn rejection_of(recorder: &Recorder) -> Vec<Rejected> {
    recorder
        .ipc_errors
        .iter()
        .cloned()
        .map(Rejected::Describe)
        .chain(recorder.errors.iter().map(|key| match key.as_str() {
            "git.initFailed" => Rejected::Notice("git.initFailed"),
            other => panic!("unexpected toast {other}"),
        }))
        .collect()
}

fn server_error(error: &AppError) -> Value {
    serde_json::to_value(error).unwrap()
}

fn debug(value: impl std::fmt::Debug) -> String {
    format!("{value:?}")
}

fn git_command_failed(command: &str, detail: &str) -> AppError {
    AppError::localized(
        AppErrorKind::Internal,
        "error.git.commandFailed",
        format!("git {command} failed: {detail}"),
    )
    .with_arg("command", command)
    .with_arg("detail", detail)
}

#[test]
fn git_mutation의_서버_거부는_원본처럼_오류_toast로_올라온다() {
    let mut state = crate::remote_surfaces::RemoteState::default();
    let mut recorder = Recorder::default();
    status_event(&mut state, &mut recorder);
    let status = recorder.seq_of("git_status");
    let delivery =
        recorder.server_response(status, true, serde_json::to_value(staged_status()).unwrap());
    let Delivery::Response { seq, result } = &delivery else {
        panic!("response frame");
    };
    state.git.response_with(*seq, result, &mut recorder);
    recorder.settle(&delivery);
    git_dispatch(
        &mut state,
        &mut recorder,
        vec![
            GitIntent::SetCommitMessage {
                project: project(),
                slot: ShellSlotId(SLOT.into()),
                message: "feat: synthetic".into(),
            },
            GitIntent::RequestCommit {
                project: project(),
                slot: ShellSlotId(SLOT.into()),
            },
            GitIntent::Sync(project()),
            GitIntent::CheckoutBranch {
                project: project(),
                name: "feature".into(),
            },
            GitIntent::Init(project()),
        ],
    );
    let commit = recorder.seq_of("git_commit");
    let commit_args = recorder.calls[usize::try_from(commit - 1).unwrap()]
        .1
        .clone();
    assert_eq!(
        server_argument::<String>(&commit_args, "message"),
        "feat: synthetic"
    );
    let options = server_argument::<CommitOptions>(&commit_args, "opts");
    assert!(!options.amend);
    assert!(!options.stage_all);
    let hook = git_command_failed("commit", "pre-commit hook failed");
    let pull = git_command_failed("pull", "Authentication failed");
    let checkout = git_command_failed("checkout feature", "local changes would be overwritten");
    let init = git_command_failed("init", "permission denied");
    for (command, error) in [
        ("git_commit", &hook),
        ("git_pull", &pull),
        ("git_branch_checkout", &checkout),
        ("git_init", &init),
    ] {
        let seq = recorder.seq_of(command);
        let delivery = recorder.server_response(seq, false, server_error(error));
        let Delivery::Response { seq, result } = &delivery else {
            panic!("response frame");
        };
        state.git.response_with(*seq, result, &mut recorder);
        recorder.settle(&delivery);
    }
    assert_eq!(
        debug(rejection_of(&recorder)),
        debug(vec![
            Rejected::Describe(hook),
            Rejected::Describe(pull),
            Rejected::Describe(checkout),
            Rejected::Notice("git.initFailed"),
        ])
    );
}

#[test]
fn 비저장소_git_status_거부는_status_오류로_남는다() {
    let mut state = crate::remote_surfaces::RemoteState::default();
    let mut recorder = Recorder::default();
    status_event(&mut state, &mut recorder);
    let seq = recorder.seq_of("git_status");
    let error = AppError::localized(
        AppErrorKind::NotFound,
        "error.git.repositoryNotFound",
        "could not find a .git repository: not found",
    )
    .with_arg("detail", "not found");
    let delivery = recorder.server_response(seq, false, server_error(&error));
    let Delivery::Response { seq, result } = &delivery else {
        panic!("response frame");
    };
    state.git.response_with(*seq, result, &mut recorder);
    recorder.settle(&delivery);
    assert_eq!(
        debug(state.git.status_error(&project())),
        debug(Some(&error))
    );
    assert!(state.git.status(&project()).is_none());
    assert!(recorder.ipc_errors.is_empty(), "{:?}", recorder.ipc_errors);

    status_event(&mut state, &mut recorder);
    let seq = recorder.seq_of("git_status");
    let delivery =
        recorder.server_response(seq, true, serde_json::to_value(staged_status()).unwrap());
    let Delivery::Response { seq, result } = &delivery else {
        panic!("response frame");
    };
    state.git.response_with(*seq, result, &mut recorder);
    assert!(state.git.status_error(&project()).is_none());
    assert!(state.git.status(&project()).is_some());
}

#[test]
fn 그룹_표시_슬롯_명령의_서버_거부는_오류_toast이고_원본이_무시하는_명령은_조용하다() {
    let snapshot = snapshot();
    let mut recorder = Recorder::default();
    let mut state = RemoteState::default();
    {
        let mut surfaces = RemoteSurfaces::new(&mut recorder, &snapshot, None, &mut state);
        surfaces.dispatch(
            &Context::default(),
            vec![
                ShellIntent::OpenProjectInSlot {
                    project: project(),
                    slot: ShellSlotId(SLOT.into()),
                    edge: ShellSlotEdge::Right,
                },
                ShellIntent::SetProjectGroupMembers {
                    group: ProjectGroupId(GROUP.into()),
                    members: vec![project()],
                },
                ShellIntent::SetProjectDisplay {
                    project: project(),
                    patch: ProjectDisplayPatch::default(),
                },
                ShellIntent::OpenProjectGroup(ProjectGroupId(GROUP.into())),
                ShellIntent::OpenWelcome {
                    project: project(),
                    pane: PaneId(PANE.into()),
                },
                ShellIntent::ReorderProjects(vec![project()]),
                ShellIntent::Mutate(ShellMutation::ActivateTab(TabId(TAB.into()))),
            ],
        );
    }
    let slot = AppError::localized(
        AppErrorKind::Forbidden,
        "error.remote.deniedUnclassified",
        "slot placement is not allowed",
    );
    let members = AppError::NotFound("group not found".into());
    let display = AppError::InvalidArgument("patch: invalid color".into());
    let group = AppError::NotFound("group not found".into());
    let welcome = AppError::InvalidArgument("kind: invalid".into());
    let reorder = AppError::InvalidArgument("ids: mismatch".into());
    let activate = AppError::NotFound("tab not found".into());
    for (command, error) in [
        ("project_open_in_slot", &slot),
        ("project_group_set_members", &members),
        ("project_set_display", &display),
        ("project_group_open", &group),
        ("layout_open_tab", &welcome),
        ("project_reorder", &reorder),
        ("layout_activate_tab", &activate),
    ] {
        let seq = recorder.seq_of(command);
        let delivery = recorder.server_response(seq, false, server_error(error));
        recorder.settle(&delivery);
    }
    assert_eq!(
        debug(rejection_of(&recorder)),
        debug(vec![
            Rejected::Describe(slot),
            Rejected::Describe(members),
            Rejected::Describe(display),
            Rejected::Describe(group),
            Rejected::Describe(welcome),
        ])
    );
}

#[test]
fn 연결이_끊겨_거부된_mutation은_원격_끊김_오류로_알리고_무시_명령은_조용하다() {
    let mut state = crate::remote_surfaces::RemoteState::default();
    let mut recorder = Recorder::default();
    git_dispatch(
        &mut state,
        &mut recorder,
        vec![
            GitIntent::Stage {
                project: project(),
                paths: vec!["a.txt".into()],
            },
            GitIntent::Shown {
                project: project(),
                slot: ShellSlotId(SLOT.into()),
            },
        ],
    );
    let connection = recorder.client.connection();
    let closed = recorder.client.closed(connection, ABNORMAL_CLOSE).unwrap();
    assert_eq!(closed.rejected.len(), recorder.calls.len());
    for rejected in recorder.requests.disconnected(&closed.rejected) {
        recorder.report_rejection(rejected);
    }
    assert_eq!(
        debug(rejection_of(&recorder)),
        debug(vec![Rejected::Describe(
            crate::remote_surfaces::remote_disconnected()
        )])
    );
}

const LEFT_PANE: &str = "pane-left";
const RIGHT_PANE: &str = "pane-right";
const SPLIT_PANE: &str = "pane-split";

fn split_snapshot(right_tabs: &[&str], active: &str) -> ShellSnapshot {
    let mut snapshot = snapshot();
    let layout = snapshot.layouts.get_mut(&project()).unwrap();
    layout.root = PaneNode::Split {
        id: PaneId(SPLIT_PANE.into()),
        dir: taide_model::layout::SplitDir::Horizontal,
        children: vec![
            PaneNode::Leaf {
                id: PaneId(LEFT_PANE.into()),
                tabs: vec![
                    tab("left-1", TabKind::File { path: PATH.into() }, "left-1"),
                    tab("left-2", TabKind::Settings, "left-2"),
                ],
                active: Some(TabId("left-1".into())),
            },
            PaneNode::Leaf {
                id: PaneId(RIGHT_PANE.into()),
                tabs: right_tabs
                    .iter()
                    .map(|id| tab(id, TabKind::Settings, id))
                    .collect(),
                active: Some(TabId(active.into())),
            },
        ],
        sizes: vec![0.5, 0.5],
    };
    layout.focused_pane = PaneId(RIGHT_PANE.into());
    snapshot
}

fn cycle(snapshot: &ShellSnapshot, id: &str) -> Vec<(String, Value)> {
    let mut recorder = Recorder::default();
    let mut state = RemoteState::default();
    state
        .commands
        .execute(&Context::default(), &mut recorder, snapshot, id);
    recorder.calls
}

#[test]
fn 분할_레이아웃의_탭_순환은_포커스_pane의_탭_사이를_돈다() {
    let snapshot = split_snapshot(&["right-1", "right-2", "right-3"], "right-2");
    for (id, expected) in [("tab.cycleNext", "right-3"), ("tab.cyclePrev", "right-1")] {
        let calls = cycle(&snapshot, id);
        assert_eq!(calls.len(), 1, "{id}: {calls:?}");
        assert_eq!(calls[0].0, "layout_activate_tab");
        assert_eq!(
            server_argument::<TabId>(&calls[0].1, "tabId"),
            TabId(expected.into())
        );
    }
    let last = split_snapshot(&["right-1", "right-2", "right-3"], "right-3");
    let calls = cycle(&last, "tab.cycleNext");
    assert_eq!(
        server_argument::<TabId>(&calls[0].1, "tabId"),
        TabId("right-1".into())
    );
}

#[test]
fn 포커스_pane에_탭이_하나면_탭_순환은_명령을_보내지_않는다() {
    let snapshot = split_snapshot(&["right-1"], "right-1");
    assert!(cycle(&snapshot, "tab.cycleNext").is_empty());
    assert!(cycle(&snapshot, "tab.cyclePrev").is_empty());
}

#[cfg(feature = "inspection")]
mod quick_open {
    use std::collections::BTreeMap;

    use egui::{Context, RawInput, Rect, Vec2, pos2};
    use serde_json::Value;
    use taide_model::error::{AppError, AppErrorKind};
    use taide_model::ids::{PaneId, ProjectId};
    use taide_model::layout::Tab;
    use taide_model::locale::ResolvedLocale;
    use taide_model::theme::{ResolvedTheme, ThemeType};
    use taide_native_ui::command_palette::FileIndex;
    use taide_native_ui::command_registry::PaletteEntry;
    use taide_native_ui::presentation;
    use taide_native_ui::snapshot::ShellSnapshot;
    use taide_native_ui::theme_editor_tokens::COLORS;
    use taide_remote_wire::client::Delivery;

    use super::{
        ABNORMAL_CLOSE, PROJECT, Recorder, SCREEN_HEIGHT, SCREEN_WIDTH, project, server_argument,
        server_error, snapshot,
    };
    use crate::remote_commands::ProjectFiles;
    use crate::remote_surfaces::{RemoteActions, RemoteState, RemoteSurfaces};

    const FIRST_FILE: &str = "/synthetic/src/main.rs";
    const SECOND_FILE: &str = "/synthetic/README.md";
    const LISTING_COMMAND: &str = "search_list_files";

    #[derive(Default)]
    struct FilesRecorder {
        inner: Recorder,
        files: ProjectFiles,
    }

    impl FilesRecorder {
        fn respond(&mut self, ok: bool, payload: Value) {
            let seq = self.inner.seq_of(LISTING_COMMAND);
            let delivery = self.inner.server_response(seq, ok, payload);
            self.inner.settle(&delivery);
            let Delivery::Response { seq, result } = &delivery else {
                panic!("response frame");
            };
            assert!(self.files.response(*seq, result));
        }

        fn disconnect(&mut self) {
            let connection = self.inner.client.connection();
            let closed = self
                .inner
                .client
                .closed(connection, ABNORMAL_CLOSE)
                .unwrap();
            for rejected in self.inner.requests.disconnected(&closed.rejected) {
                self.inner.report_rejection(rejected);
            }
            self.files.disconnected();
            let connection = self.inner.client.reconnect().unwrap();
            self.inner.client.opened(connection).unwrap();
        }

        fn listings_sent(&self) -> Vec<Value> {
            self.inner
                .calls
                .iter()
                .filter(|(command, _)| command == LISTING_COMMAND)
                .map(|(_, args)| args.clone())
                .collect()
        }
    }

    impl RemoteActions for FilesRecorder {
        fn invoke(&mut self, command: &str, args: Value) -> Result<u32, crate::InvokeError> {
            self.inner.invoke(command, args)
        }

        fn notify_error(&mut self, error: AppError) {
            self.inner.notify_error(error);
        }

        fn toast_info(&mut self, message: String) {
            self.inner.toast_info(message);
        }

        fn open_keybindings(&mut self, _: &Context) -> bool {
            true
        }

        fn show_tab(&mut self, _: &mut egui::Ui, _: &ProjectId, _: &PaneId, _: &Tab) -> bool {
            true
        }

        fn observe_project_files(&mut self, project: Option<&ProjectId>) {
            let Some(project) = self.files.observe(project) else {
                return;
            };
            let call = ProjectFiles::call(&project);
            match self.inner.invoke(call.command, call.args) {
                Ok(seq) => self.files.sent(seq, project),
                Err(_) => self.files.failed(project),
            }
        }

        fn project_file_index(&self, project: Option<&ProjectId>) -> FileIndex<'_> {
            self.files.index(project)
        }
    }

    fn theme() -> ResolvedTheme {
        ResolvedTheme {
            id: "taide-dark".into(),
            name: "Synthetic theme".into(),
            theme_type: ThemeType::Dark,
            colors: COLORS
                .iter()
                .flat_map(|(namespace, keys)| {
                    keys.iter()
                        .map(move |key| (format!("{namespace}.{key}"), "#123456".into()))
                })
                .collect(),
            syntax: BTreeMap::new(),
            terminal: BTreeMap::new(),
            token_colors: None,
            syntax_overrides: Vec::new(),
            warnings: Vec::new(),
            author: None,
            license: None,
            source: None,
        }
    }

    fn locale() -> ResolvedLocale {
        ResolvedLocale {
            id: "en".into(),
            name: "English".into(),
            messages: BTreeMap::new(),
            warnings: Vec::new(),
        }
    }

    struct Harness {
        context: Context,
        snapshot: ShellSnapshot,
        recorder: FilesRecorder,
        state: RemoteState,
        theme: ResolvedTheme,
    }

    impl Harness {
        fn opened() -> Self {
            let mut harness = Self {
                context: Context::default(),
                snapshot: snapshot(),
                recorder: FilesRecorder::default(),
                state: RemoteState::default(),
                theme: theme(),
            };
            harness.frame();
            harness.open();
            harness
        }

        fn open(&mut self) {
            self.state
                .commands
                .open_palette(&self.context, PaletteEntry::Files);
            self.frame();
        }

        fn close(&mut self) {
            self.frame_with(vec![egui::Event::Key {
                key: egui::Key::Escape,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: egui::Modifiers::NONE,
            }]);
            assert!(!self.state.commands.palette_open());
            self.frame();
        }

        fn frame(&mut self) {
            self.frame_with(Vec::new());
        }

        fn frame_with(&mut self, events: Vec<egui::Event>) {
            let input = RawInput {
                screen_rect: Some(Rect::from_min_size(
                    pos2(0.0, 0.0),
                    Vec2::new(SCREEN_WIDTH, SCREEN_HEIGHT),
                )),
                events,
                ..Default::default()
            };
            let mut surfaces = RemoteSurfaces::new(
                &mut self.recorder,
                &self.snapshot,
                Some(locale()),
                &mut self.state,
            );
            let theme = &self.theme;
            let mut output = self.context.run_ui(input, |ui| {
                surfaces.prepare(ui.ctx(), Some(theme));
                surfaces.show_palette(ui.ctx());
            });
            output.textures_delta.clear();
        }

        fn rows(&self) -> Vec<String> {
            self.state
                .commands
                .palette_inspection()
                .map(|inspection| inspection.rows.iter().map(|row| row.key.clone()).collect())
                .unwrap_or_default()
        }

        fn empty_message(&self) -> Option<String> {
            self.state
                .commands
                .palette_inspection()
                .and_then(|inspection| inspection.empty_message.clone())
        }
    }

    fn text(key: &str) -> String {
        presentation::message(&locale(), key, &[])
    }

    #[test]
    fn 처음_연_퀵_오픈은_목록_응답이_오면_같은_검색어에서도_파일_행을_보인다() {
        let mut harness = Harness::opened();
        let sent = harness.recorder.listings_sent();
        assert_eq!(sent.len(), 1);
        assert_eq!(
            server_argument::<ProjectId>(&sent[0], "projectId"),
            project()
        );
        assert!(harness.rows().is_empty());
        assert_eq!(harness.empty_message(), Some(text("common.loading")));

        harness.recorder.respond(
            true,
            serde_json::to_value(vec![FIRST_FILE.to_owned(), SECOND_FILE.to_owned()]).unwrap(),
        );
        harness.frame();
        let rows = harness.rows();
        assert_eq!(rows.len(), 2, "{rows:?}");
        assert!(rows.iter().any(|row| row.contains(FIRST_FILE)), "{rows:?}");
        assert!(rows.iter().any(|row| row.contains(SECOND_FILE)), "{rows:?}");
        assert_eq!(harness.recorder.listings_sent().len(), 1);
    }

    #[test]
    fn 목록_실패는_같은_퀵_오픈_동안_재요청도_toast도_없고_다시_열면_재시도한다() {
        let mut harness = Harness::opened();
        let error = AppError::localized(
            AppErrorKind::NotFound,
            "error.project.notOpen",
            format!("project not open: {PROJECT}"),
        );
        harness.recorder.respond(false, server_error(&error));
        harness.frame();
        harness.frame();
        assert_eq!(harness.recorder.listings_sent().len(), 1);
        assert!(
            harness.recorder.inner.ipc_errors.is_empty(),
            "{:?}",
            harness.recorder.inner.ipc_errors
        );
        assert_eq!(harness.empty_message(), Some(text("palette.noResults")));

        harness.close();
        harness.open();
        assert_eq!(harness.recorder.listings_sent().len(), 2);
    }

    #[test]
    fn 응답_전에_연결이_끊기면_재연결_뒤_목록을_다시_요청한다() {
        let mut harness = Harness::opened();
        assert_eq!(harness.recorder.listings_sent().len(), 1);
        harness.recorder.disconnect();
        harness.frame();
        assert_eq!(harness.recorder.listings_sent().len(), 2);
    }
}

mod system_usage {
    use egui::{Context, RawInput, Rect, Vec2, pos2};
    use serde_json::Value;
    use taide_model::error::AppError;
    use taide_model::ids::{PaneId, ProjectId};
    use taide_model::layout::Tab;
    use taide_model::system::{SystemUsage, SystemUsageProcess, SystemUsageProcessKind};
    use taide_native_ui::shell::ShellSurfaces;
    use taide_remote_wire::client::Delivery;

    use super::{ABNORMAL_CLOSE, Recorder, SCREEN_HEIGHT, SCREEN_WIDTH, server_error, snapshot};
    use crate::ResponsePayload;
    use crate::remote_shell::SystemUsageQueries;
    use crate::remote_surfaces::{RemoteActions, RemoteState, RemoteSurfaces};

    const SUMMARY_COMMAND: &str = "system_usage_get";
    const BREAKDOWN_COMMAND: &str = "system_usage_breakdown";
    const POLL_SECONDS: f64 = 3.0;
    const MEBIBYTE: f64 = 1024.0 * 1024.0;

    #[derive(Default)]
    struct UsageRecorder {
        inner: Recorder,
        usage: SystemUsageQueries,
    }

    impl UsageRecorder {
        fn respond(&mut self, command: &str, ok: bool, payload: Value) -> bool {
            let seq = self.inner.seq_of(command);
            let delivery = self.inner.server_response(seq, ok, payload);
            self.inner.settle(&delivery);
            let Delivery::Response { seq, result } = &delivery else {
                panic!("response frame");
            };
            self.usage.response(*seq, result)
        }

        fn disconnect(&mut self) -> Vec<u32> {
            let connection = self.inner.client.connection();
            let closed = self
                .inner
                .client
                .closed(connection, ABNORMAL_CLOSE)
                .unwrap();
            for rejected in self.inner.requests.disconnected(&closed.rejected) {
                self.inner.report_rejection(rejected);
            }
            self.usage.disconnected();
            let connection = self.inner.client.reconnect().unwrap();
            self.inner.client.opened(connection).unwrap();
            closed.rejected
        }

        fn sent(&self, command: &str) -> usize {
            self.inner
                .calls
                .iter()
                .filter(|(name, _)| name == command)
                .count()
        }
    }

    impl RemoteActions for UsageRecorder {
        fn invoke(&mut self, command: &str, args: Value) -> Result<u32, crate::InvokeError> {
            self.inner.invoke(command, args)
        }

        fn notify_error(&mut self, error: AppError) {
            self.inner.notify_error(error);
        }

        fn toast_info(&mut self, message: String) {
            self.inner.toast_info(message);
        }

        fn toast_error(&mut self, message: String) {
            self.inner.toast_error(message);
        }

        fn open_keybindings(&mut self, _: &Context) -> bool {
            true
        }

        fn show_tab(&mut self, _: &mut egui::Ui, _: &ProjectId, _: &PaneId, _: &Tab) -> bool {
            true
        }

        fn request_system_usage(&mut self, breakdown: bool) {
            let call = SystemUsageQueries::call(breakdown);
            if let Ok(seq) = self.inner.invoke(call.command, call.args) {
                self.usage.sent(seq, breakdown);
            }
        }

        fn system_usage(&self) -> Option<&SystemUsage> {
            self.usage.usage()
        }

        fn system_usage_processes(&self) -> &[SystemUsageProcess] {
            self.usage.processes()
        }
    }

    fn status_bar_frame(recorder: &mut UsageRecorder, state: &mut RemoteState, time: f64) {
        let snapshot = snapshot();
        let context = Context::default();
        let input = RawInput {
            screen_rect: Some(Rect::from_min_size(
                pos2(0.0, 0.0),
                Vec2::new(SCREEN_WIDTH, SCREEN_HEIGHT),
            )),
            time: Some(time),
            ..Default::default()
        };
        let mut surfaces = RemoteSurfaces::new(recorder, &snapshot, None, state);
        let mut output = context.run_ui(input, |ui| surfaces.prepare_status_bar(ui.ctx()));
        output.textures_delta.clear();
    }

    fn usage(cpu_percent: f64, memory_mebibytes: f64) -> SystemUsage {
        SystemUsage {
            cpu_percent: Some(cpu_percent),
            memory_bytes: memory_mebibytes * MEBIBYTE,
        }
    }

    #[test]
    fn 끊길_때_대기_중_사용량_조회를_버리고_재연결_뒤_다시_읽어_반영한다() {
        let mut recorder = UsageRecorder::default();
        let mut state = RemoteState::default();
        status_bar_frame(&mut recorder, &mut state, 0.0);
        assert_eq!(recorder.sent(SUMMARY_COMMAND), 1);

        let rejected = recorder.disconnect();
        assert_eq!(rejected.len(), 1);
        let late = Ok(ResponsePayload::Json(
            serde_json::to_value(usage(1.0, 64.0)).unwrap(),
        ));
        assert!(!recorder.usage.response(rejected[0], &late));
        assert!(recorder.usage.usage().is_none());
        assert!(recorder.inner.ipc_errors.is_empty());

        status_bar_frame(&mut recorder, &mut state, POLL_SECONDS);
        assert_eq!(recorder.sent(SUMMARY_COMMAND), 2);
        let expected = usage(12.5, 256.0);
        assert!(recorder.respond(
            SUMMARY_COMMAND,
            true,
            serde_json::to_value(&expected).unwrap()
        ));
        assert_eq!(recorder.system_usage(), Some(&expected));
    }

    #[test]
    fn 사용량_조회_실패는_toast_없이_이전_값을_유지한다() {
        let mut recorder = UsageRecorder::default();
        let mut state = RemoteState::default();
        let failure = AppError::Internal("system usage unavailable".into());
        status_bar_frame(&mut recorder, &mut state, 0.0);
        let expected = usage(3.0, 128.0);
        assert!(recorder.respond(
            SUMMARY_COMMAND,
            true,
            serde_json::to_value(&expected).unwrap()
        ));
        status_bar_frame(&mut recorder, &mut state, POLL_SECONDS);
        assert_eq!(recorder.sent(SUMMARY_COMMAND), 2);
        assert!(recorder.respond(SUMMARY_COMMAND, false, server_error(&failure)));
        assert_eq!(recorder.system_usage(), Some(&expected));

        state.shell.open_usage_detail(&mut recorder);
        assert_eq!(recorder.sent(BREAKDOWN_COMMAND), 1);
        let processes = vec![SystemUsageProcess {
            pid: 4242,
            kind: SystemUsageProcessKind::Terminal,
            label: "zsh".into(),
            cpu_percent: None,
            memory_bytes: 8.0 * MEBIBYTE,
        }];
        assert!(recorder.respond(
            BREAKDOWN_COMMAND,
            true,
            serde_json::to_value(&processes).unwrap()
        ));
        status_bar_frame(&mut recorder, &mut state, 2.0 * POLL_SECONDS);
        assert_eq!(recorder.sent(BREAKDOWN_COMMAND), 2);
        assert!(recorder.respond(BREAKDOWN_COMMAND, false, server_error(&failure)));
        assert_eq!(recorder.system_usage_processes(), processes.as_slice());
        assert!(
            recorder.inner.ipc_errors.is_empty(),
            "{:?}",
            recorder.inner.ipc_errors
        );
        assert!(
            recorder.inner.errors.is_empty(),
            "{:?}",
            recorder.inner.errors
        );
    }
}
