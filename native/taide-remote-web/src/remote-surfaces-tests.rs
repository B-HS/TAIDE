use std::collections::HashMap;

use egui::{Context, RawInput, Rect, Vec2, pos2};
use serde_json::{Value, json};
use taide_model::error::AppError;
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
use taide_native_ui::presentation;
use taide_native_ui::shell::{NativeShell, WindowScope};
use taide_native_ui::snapshot::ShellSnapshot;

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
