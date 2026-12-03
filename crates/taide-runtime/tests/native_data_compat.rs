use std::path::{Path, PathBuf};

use serde_json::{json, Value};
use taide_model::ids::{ProjectGroupId, ProjectId, ShellSlotId};
use taide_model::layout::{PaneNode, ProjectLayout, TabKind, LAYOUT_SCHEMA_VERSION};
use taide_model::paths::AppPaths;
use taide_model::project::{
    CapabilityKind, Project, ProjectDisplay, ProjectGroup, ProjectRef, SessionState, ShellSlotTree, WindowChrome, PROJECT_SCHEMA_VERSION,
    SESSION_SCHEMA_VERSION,
};
use taide_model::settings::{Settings, SETTINGS_SCHEMA_VERSION};
use taide_runtime::project_actions::restore_state;
use taide_runtime::AppState;
use uuid::Uuid;

const NATIVE_WRITTEN: &str = include_str!("fixtures/native-written-v1.json");
const ROLLBACK_RELEASE_LAYOUT_SCHEMA_VERSION: u32 = 2;
const ROLLBACK_RELEASE_SETTINGS_SCHEMA_VERSION: u32 = 1;
const ROLLBACK_RELEASE_SESSION_SCHEMA_VERSION: u32 = 1;
const ROLLBACK_RELEASE_PROJECT_SCHEMA_VERSION: u32 = 1;
const NATIVE_WINDOW_STATE_FILE: &str = "native-window-state.json";
const NATIVE_WRITTEN_PROJECT: &str = "prj-native-written";
const NATIVE_WRITTEN_SLOT: &str = "shellslot-native-written";
const NATIVE_WRITTEN_GROUP: &str = "group-native-written";
const LAST_OPENED_AT_MS: f64 = 1_000.0;
const FUTURE_PROJECT: &str = "prj-future-schema";
const FUTURE_FIELD: &str = "futureField";
const FUTURE_SHAPE: &str = "future-shape";
const OUT_OF_RANGE_TAB_SIZE: u32 = 99;
const BACKUP_SUFFIX: &str = ".bak";

struct DataDir(PathBuf);

impl Drop for DataDir {
    fn drop(&mut self) {
        std::fs::remove_dir_all(&self.0).expect("자기 UUID fixture만 정리");
    }
}

fn data_dir(name: &str) -> (DataDir, AppPaths, PathBuf) {
    let base = std::env::temp_dir().join(format!("taide-native-data-compat-{name}-{}", Uuid::new_v4()));
    let workspace = base.join("workspace");
    std::fs::create_dir_all(&workspace).expect("fixture workspace");
    let paths = AppPaths::new(base.join("data"));
    (DataDir(base), paths, workspace)
}

fn write_json(path: &Path, value: &Value) {
    std::fs::create_dir_all(path.parent().expect("parent")).expect("fixture parent");
    std::fs::write(path, serde_json::to_vec_pretty(value).expect("fixture json")).expect("fixture file");
}

fn read_all(files: &[PathBuf]) -> Vec<Vec<u8>> {
    files.iter().map(|path| std::fs::read(path).expect("fixture bytes")).collect()
}

fn read_value(path: &Path) -> Value {
    serde_json::from_slice(&std::fs::read(path).expect("json bytes")).expect("json value")
}

fn backup_of(path: &Path) -> PathBuf {
    PathBuf::from(format!("{}{BACKUP_SUFFIX}", path.display()))
}

fn leaf_kinds(layout: &ProjectLayout) -> Vec<TabKind> {
    let PaneNode::Leaf { tabs, .. } = &layout.root else {
        panic!("single leaf layout expected")
    };
    tabs.iter().map(|tab| tab.kind.clone()).collect()
}

#[test]
fn 공용_schema_상수와_native_기록_fixture는_롤백_대상_tauri_v0_3_0의_schema와_같다() {
    let fixture: Value = serde_json::from_str(NATIVE_WRITTEN).expect("native written fixture");

    assert_eq!(
        [
            LAYOUT_SCHEMA_VERSION,
            SETTINGS_SCHEMA_VERSION,
            SESSION_SCHEMA_VERSION,
            PROJECT_SCHEMA_VERSION
        ],
        [
            ROLLBACK_RELEASE_LAYOUT_SCHEMA_VERSION,
            ROLLBACK_RELEASE_SETTINGS_SCHEMA_VERSION,
            ROLLBACK_RELEASE_SESSION_SCHEMA_VERSION,
            ROLLBACK_RELEASE_PROJECT_SCHEMA_VERSION,
        ]
    );
    assert_eq!(fixture["layout"]["version"], ROLLBACK_RELEASE_LAYOUT_SCHEMA_VERSION);
}

#[test]
fn native가_쓴_layout_session_settings와_native_전용_파일을_공용_복원이_경고없이_그대로_읽는다() {
    let fixture: Value = serde_json::from_str(NATIVE_WRITTEN).expect("native written fixture");
    let (_data, paths, workspace) = data_dir("written");
    let project_id = ProjectId(NATIVE_WRITTEN_PROJECT.into());
    let slot = ShellSlotId(NATIVE_WRITTEN_SLOT.into());
    let root = workspace.to_string_lossy().into_owned();
    let display = ProjectDisplay {
        icon: Some("Rocket".into()),
        label: Some("NW".into()),
        color: Some("graph.lane3".into()),
    };
    let session = SessionState {
        version: SESSION_SCHEMA_VERSION,
        projects: vec![ProjectRef {
            id: project_id.clone(),
            root: root.clone(),
            name: "Native".into(),
            display: display.clone(),
            root_missing: false,
        }],
        active_project: Some(project_id.clone()),
        shell_slots: Some(ShellSlotTree::Leaf {
            slot_id: slot.clone(),
            project_id: project_id.clone(),
        }),
        focused_shell_slot: Some(slot),
        window_chrome: WindowChrome {
            zen: false,
            sidebar_rail_collapsed: true,
        },
        groups: vec![ProjectGroup {
            id: ProjectGroupId(NATIVE_WRITTEN_GROUP.into()),
            name: "Native group".into(),
            color: Some("graph.lane3".into()),
            members: vec![project_id.clone()],
            collapsed: true,
        }],
    };
    let project = Project {
        id: project_id.clone(),
        root,
        name: "Native".into(),
        capabilities: vec![CapabilityKind::Git, CapabilityKind::Terminal],
        root_missing: false,
        last_opened_at: LAST_OPENED_AT_MS,
        display,
    };
    let settings = Settings {
        theme_id: "taide-light".into(),
        language: "ja".into(),
        editor_minimap: false,
        ide_integration_enabled: false,
        agent_hooks_enabled: false,
        ..Settings::default()
    };
    taide_project::service::save_session(&paths, &session).expect("native session write");
    taide_project::service::save_project(&paths, &project).expect("native project write");
    taide_settings::service::save_settings(&paths, &settings).expect("native settings write");
    write_json(&paths.layout_file(&project_id), &fixture["layout"]);
    let window_state = paths.data_dir.join(NATIVE_WINDOW_STATE_FILE);
    write_json(&window_state, &fixture["nativeWindowState"]);
    let files = [
        paths.settings_file(),
        paths.session_file(),
        paths.project_file(&project_id),
        paths.layout_file(&project_id),
        window_state,
    ];
    let before = read_all(&files);

    let state = AppState::new(AppPaths::new(paths.data_dir.clone()));
    let warnings = restore_state(&state);

    assert!(warnings.is_empty(), "{warnings:?}");
    assert_eq!(*state.session.read(), session);
    assert_eq!(state.projects.read()[&project_id], project);
    assert_eq!(*state.settings.read(), settings);
    let written: ProjectLayout = serde_json::from_value(fixture["layout"].clone()).expect("native layout");
    let restored = state.layouts.read()[&project_id].clone();
    assert_eq!(restored, written);
    assert_eq!(read_all(&files), before);

    taide_layout::service::save_layout(&paths, &project_id, &restored).expect("shared layout write");
    let reloaded = taide_layout::service::load_layout(&paths, &project_id);
    let PaneNode::Leaf { tabs, .. } = &reloaded.root else {
        panic!("native layout is a single leaf")
    };
    assert_eq!(
        tabs[0].view_state.as_deref(),
        fixture["layout"]["root"]["tabs"][0]["viewState"].as_str()
    );
}

#[test]
fn 필드만_더한_미래_schema_파일은_공용_복원이_오류없이_읽고_다시_쓰지_않으며_layout만_기본값으로_대신한다() {
    let fixture: Value = serde_json::from_str(NATIVE_WRITTEN).expect("native written fixture");
    let (_data, paths, workspace) = data_dir("future");
    let project_id = ProjectId(FUTURE_PROJECT.into());
    let future = json!({ "preserve": true });
    write_json(
        &paths.settings_file(),
        &json!({ "version": SETTINGS_SCHEMA_VERSION + 1, "editorMinimap": false, FUTURE_FIELD: future }),
    );
    write_json(
        &paths.session_file(),
        &json!({
            "version": SESSION_SCHEMA_VERSION + 1,
            "projects": [{ "id": FUTURE_PROJECT, "root": workspace, "name": "Future" }],
            "activeProject": FUTURE_PROJECT,
            FUTURE_FIELD: future,
        }),
    );
    write_json(
        &paths.project_file(&project_id),
        &json!({ "version": PROJECT_SCHEMA_VERSION + 1, "id": FUTURE_PROJECT, "root": workspace, "name": "Future", FUTURE_FIELD: future }),
    );
    let mut layout = fixture["layout"].clone();
    layout["version"] = json!(LAYOUT_SCHEMA_VERSION + 1);
    layout[FUTURE_FIELD] = future;
    write_json(&paths.layout_file(&project_id), &layout);
    let files = [
        paths.settings_file(),
        paths.session_file(),
        paths.project_file(&project_id),
        paths.layout_file(&project_id),
    ];
    let before = read_all(&files);

    let state = AppState::new(AppPaths::new(paths.data_dir.clone()));
    let warnings = restore_state(&state);

    assert!(warnings.is_empty(), "{warnings:?}");
    let session = state.session.read().clone();
    assert_eq!(session.version, SESSION_SCHEMA_VERSION + 1);
    assert_eq!(session.active_project, Some(project_id.clone()));
    let settings = state.settings.read().clone();
    assert_eq!(settings.version, SETTINGS_SCHEMA_VERSION + 1);
    assert!(!settings.editor_minimap);
    assert_eq!(state.projects.read()[&project_id].name, "Future");
    let restored = state.layouts.read()[&project_id].clone();
    assert_eq!(restored.version, LAYOUT_SCHEMA_VERSION);
    assert_eq!(leaf_kinds(&restored), leaf_kinds(&taide_layout::service::default_layout()));
    assert_eq!(read_all(&files), before);

    taide_settings::service::save_settings(&paths, &settings).expect("shared settings write");
    taide_project::service::save_session(&paths, &session).expect("shared session write");
    assert_eq!(read_value(&paths.settings_file())["version"], SETTINGS_SCHEMA_VERSION + 1);
    assert_eq!(read_value(&paths.session_file())["version"], SESSION_SCHEMA_VERSION + 1);
}

#[test]
fn 타입이_바뀐_미래_settings와_session은_v0_3_0과_같이_백업하고_기본값으로_시작한다() {
    let (_data, paths, _workspace) = data_dir("future-shape");
    write_json(
        &paths.settings_file(),
        &json!({ "version": SETTINGS_SCHEMA_VERSION + 1, "editorMinimap": FUTURE_SHAPE, FUTURE_FIELD: { "preserve": true } }),
    );
    write_json(
        &paths.session_file(),
        &json!({ "version": SESSION_SCHEMA_VERSION + 1, "projects": FUTURE_SHAPE }),
    );
    let settings_before = std::fs::read(paths.settings_file()).expect("settings bytes");
    let session_before = std::fs::read(paths.session_file()).expect("session bytes");

    let state = AppState::new(AppPaths::new(paths.data_dir.clone()));
    let warnings = restore_state(&state);

    assert_eq!(warnings.len(), 1, "{warnings:?}");
    assert!(warnings[0].ends_with(&paths.session_file().display().to_string()), "{warnings:?}");
    assert_eq!(*state.session.read(), SessionState::default());
    assert!(!paths.session_file().exists());
    assert_eq!(
        std::fs::read(backup_of(&paths.session_file())).expect("session backup"),
        session_before
    );
    assert_eq!(*state.settings.read(), Settings::default());
    assert_eq!(
        std::fs::read(backup_of(&paths.settings_file())).expect("settings backup"),
        settings_before
    );
    let rewritten = read_value(&paths.settings_file());
    assert_eq!(rewritten["version"], SETTINGS_SCHEMA_VERSION);
    assert_eq!(rewritten, serde_json::to_value(Settings::default()).expect("default settings"));
}

#[test]
fn 파싱되지_않거나_정리되는_미래_project_layout_settings는_v0_3_0과_같은_경로로_대신한다() {
    let (_data, paths, workspace) = data_dir("future-fallback");
    let project_id = ProjectId(FUTURE_PROJECT.into());
    write_json(
        &paths.session_file(),
        &json!({
            "version": SESSION_SCHEMA_VERSION + 1,
            "projects": [{ "id": FUTURE_PROJECT, "root": workspace, "name": "Future" }],
            "activeProject": FUTURE_PROJECT,
        }),
    );
    write_json(
        &paths.project_file(&project_id),
        &json!({ "version": PROJECT_SCHEMA_VERSION + 1, "id": FUTURE_PROJECT, "root": workspace, "name": { "future": FUTURE_SHAPE } }),
    );
    write_json(
        &paths.layout_file(&project_id),
        &json!({ "version": LAYOUT_SCHEMA_VERSION + 1, "root": FUTURE_SHAPE }),
    );
    write_json(
        &paths.settings_file(),
        &json!({ "version": SETTINGS_SCHEMA_VERSION + 1, "editorTabSize": OUT_OF_RANGE_TAB_SIZE, FUTURE_FIELD: { "preserve": true } }),
    );
    let project_before = std::fs::read(paths.project_file(&project_id)).expect("project bytes");
    let layout_before = std::fs::read(paths.layout_file(&project_id)).expect("layout bytes");

    let state = AppState::new(AppPaths::new(paths.data_dir.clone()));
    let warnings = restore_state(&state);

    assert_eq!(warnings.len(), 1, "{warnings:?}");
    assert!(
        warnings[0].ends_with(&paths.project_file(&project_id).display().to_string()),
        "{warnings:?}"
    );
    assert_eq!(state.projects.read()[&project_id].name, "Future");
    assert!(!paths.project_file(&project_id).exists());
    assert_eq!(
        std::fs::read(backup_of(&paths.project_file(&project_id))).expect("project backup"),
        project_before
    );
    let restored = state.layouts.read()[&project_id].clone();
    assert_eq!(leaf_kinds(&restored), leaf_kinds(&taide_layout::service::default_layout()));
    assert_eq!(std::fs::read(paths.layout_file(&project_id)).expect("layout bytes"), layout_before);
    let settings = state.settings.read().clone();
    assert_eq!(settings.version, SETTINGS_SCHEMA_VERSION + 1);
    assert!(settings.editor_tab_size < OUT_OF_RANGE_TAB_SIZE);
    let sanitized = read_value(&paths.settings_file());
    assert_eq!(sanitized, serde_json::to_value(&settings).expect("sanitized settings"));
    assert!(sanitized.get(FUTURE_FIELD).is_none());

    taide_layout::service::save_layout(&paths, &project_id, &restored).expect("shared layout write");
    assert_eq!(read_value(&paths.layout_file(&project_id))["version"], LAYOUT_SCHEMA_VERSION);
}
