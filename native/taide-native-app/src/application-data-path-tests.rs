use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use serde_json::json;
use taide_infra::secret::{SecretAccount, SecretStore, SecretStoreState};
use taide_model::layout::{LAYOUT_SCHEMA_VERSION, PaneNode, Tab};
use taide_model::paths::AppPaths;
use taide_model::plugin::{PLUGIN_MANIFEST_FILE, PLUGIN_MANIFEST_VERSION, PluginErrorCode};
use taide_model::project::{PROJECT_SCHEMA_VERSION, SESSION_SCHEMA_VERSION};
use taide_model::settings::SETTINGS_SCHEMA_VERSION;
use taide_runtime::{
    AppState, TaskSupervisor, locale_actions, plugin_actions, snippet_actions, theme_actions,
};

use super::notifications_tests::frame_until;
use super::*;
use crate::application::project_rail_tests::Fixture;
use crate::bootstrap::{DataScope, Launch, product_data_dir, restore};

const PROJECT: &str = "prj-tauri-fixture";
const FUTURE_PROJECT: &str = "prj-future-layout";
const BASE_THEME: &str = "taide-dark";
const THEME: &str = "fixture-dark";
const THEME_BACKGROUND: &str = "#101820";
const BASE_LOCALE: &str = "ko";
const LOCALE: &str = "fixture-ko";
const LOCALE_CANCEL: &str = "그만";
const SNIPPET_FILE: &str = "rust.json";
const PLUGIN: &str = "fixture-plugin";
const FUTURE_PLUGIN: &str = "future-plugin";
const LSP_SERVER: &str = "rust-analyzer";
const LSP_VERSION: &str = "2026.08.01";
const DRAFT: &str = "unsaved tauri draft";
const DRAFT_SAVED_AT_MS: f64 = 1000.0;
const RESTORED_PANE: &str = "pane-fixture";
const RESTORED_TAB: &str = "tab-fixture";
const NATIVE_WINDOW: [f32; 2] = [1200.0, 800.0];
const DATA_DIR_FLAG: &str = "--data-dir";
const FUTURE_FIELD: &str = "futureField";
const BOOT_SETTLE: Duration = Duration::from_secs(2);

struct NoKeychain;

impl SecretStore for NoKeychain {
    fn set(&self, _: SecretAccount, _: &str) -> AppResult<()> {
        Err(AppError::Forbidden("synthetic keychain".into()))
    }

    fn get(&self, _: SecretAccount) -> AppResult<Option<String>> {
        Ok(None)
    }

    fn delete(&self, _: SecretAccount) -> AppResult<()> {
        Ok(())
    }
}

fn fixture(name: &str) -> (Fixture, PathBuf) {
    let directory = std::env::temp_dir().join(format!(
        "taide-native-data-path-{name}-{}",
        ProjectId::new()
    ));
    std::fs::create_dir_all(&directory).unwrap();
    let base = directory.canonicalize().unwrap();
    (
        Fixture {
            directory,
            application: None,
        },
        base,
    )
}

fn write_json(path: &Path, value: &serde_json::Value) {
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, serde_json::to_vec_pretty(value).unwrap()).unwrap();
}

fn seed_project(paths: &AppPaths, id: &str, workspace: &Path, layout: serde_json::Value) {
    let project = ProjectId(id.into());
    write_json(
        &paths.session_file(),
        &json!({
            "version": 1,
            "projects": [{ "id": id, "root": workspace, "name": "Fixture" }],
            "activeProject": id,
        }),
    );
    write_json(
        &paths.project_file(&project),
        &json!({ "id": id, "root": workspace, "name": "Fixture" }),
    );
    write_json(&paths.layout_file(&project), &layout);
}

fn file_layout(version: u32, source: &Path) -> serde_json::Value {
    json!({
        "version": version,
        "root": {
            "node": "leaf",
            "id": RESTORED_PANE,
            "tabs": [{
                "id": RESTORED_TAB,
                "kind": { "kind": "file", "path": source },
                "title": "main.rs",
                "dirty": true,
            }],
            "active": RESTORED_TAB,
        },
        "focusedPane": RESTORED_PANE,
    })
}

fn seed_tauri_data(data: &Path, workspace: &Path, source: &Path) {
    let paths = AppPaths::new(data.to_path_buf());
    let project = ProjectId(PROJECT.into());
    write_json(
        &paths.settings_file(),
        &json!({
            "version": 1,
            "themeId": THEME,
            "language": LOCALE,
            "ideIntegrationEnabled": false,
            "agentHooksEnabled": false,
        }),
    );
    seed_project(
        &paths,
        PROJECT,
        workspace,
        file_layout(LAYOUT_SCHEMA_VERSION, source),
    );
    taide_file::service::mirror_dirty(&paths, &project, source, source.to_str().unwrap(), DRAFT)
        .unwrap();
    let mirror = std::fs::read_dir(paths.buffers_dir(&project))
        .unwrap()
        .next()
        .unwrap()
        .unwrap()
        .path();
    write_json(
        &mirror,
        &json!({ "path": source, "content": DRAFT, "saved_at_ms": DRAFT_SAVED_AT_MS }),
    );
    write_json(
        &paths.themes_dir().join(format!("{THEME}.json")),
        &json!({
            "version": 1,
            "id": THEME,
            "name": "Fixture Dark",
            "type": "dark",
            "extends": BASE_THEME,
            "colors": { "editor.background": THEME_BACKGROUND },
        }),
    );
    write_json(
        &paths.locales_dir().join(format!("{LOCALE}.json")),
        &json!({
            "version": 1,
            "id": LOCALE,
            "name": "Fixture Korean",
            "extends": BASE_LOCALE,
            "messages": { "common.cancel": LOCALE_CANCEL },
        }),
    );
    write_json(
        &paths.snippets_dir().join(SNIPPET_FILE),
        &json!({ "Print line": { "prefix": "pl", "body": ["println!(\"$1\");"] } }),
    );
    write_json(
        &paths.plugins_dir().join(PLUGIN).join(PLUGIN_MANIFEST_FILE),
        &json!({
            "manifestVersion": PLUGIN_MANIFEST_VERSION,
            "id": PLUGIN,
            "name": "Fixture Plugin",
            "version": "1.0.0",
        }),
    );
    std::fs::create_dir_all(paths.lsp_server_version_dir(LSP_SERVER, LSP_VERSION)).unwrap();
}

fn runtime() -> (tokio::runtime::Runtime, TaskSupervisor) {
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .unwrap();
    let tasks = TaskSupervisor::new(runtime.handle().clone());
    (runtime, tasks)
}

fn layout_file_paths(state: &AppState, project: &ProjectId) -> Vec<String> {
    state
        .layouts
        .read()
        .get(project)
        .map(|layout| {
            taide_layout::service::all_roots(layout)
                .flat_map(crate::tabs::tabs_in)
                .filter_map(|tab: &Tab| match &tab.kind {
                    TabKind::File { path } => Some(path.clone()),
                    _ => None,
                })
                .collect()
        })
        .unwrap_or_default()
}

fn root_kinds(root: &PaneNode) -> Vec<TabKind> {
    crate::tabs::tabs_in(root)
        .into_iter()
        .map(|tab| tab.kind.clone())
        .collect()
}

struct WaitMarker(PathBuf);

impl WaitMarker {
    fn new() -> Self {
        let path = std::env::temp_dir().join(format!("taide-wait-{}", uuid::Uuid::new_v4()));
        std::fs::write(&path, "").unwrap();
        Self(path)
    }
}

impl Drop for WaitMarker {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
    }
}

#[test]
fn 실제_app_data_dir_없는_실행은_제품_경로의_tauri_데이터를_복원해_cli_파일을_열고_tauri_복원이_결과를_다시_읽는다()
 {
    let (mut fixture, base) = fixture("product");
    let home = base.join("home");
    let workspace = base.join("workspace");
    std::fs::create_dir_all(&workspace).unwrap();
    let source = workspace.join("main.rs");
    std::fs::write(&source, "fn main() {}\n").unwrap();
    let cli_file = workspace.join("cli.md");
    std::fs::write(&cli_file, "# cli\n").unwrap();
    let wait = WaitMarker::new();
    let marker = wait.0.clone();
    let product = product_data_dir(Some(home.clone())).unwrap();
    assert!(product.starts_with(&base));
    seed_tauri_data(&product, &workspace, &source);
    let project = ProjectId(PROJECT.into());
    let cli_path = cli_file.to_str().unwrap().to_owned();
    let source_path = source.to_str().unwrap().to_owned();

    let launch = Launch::parse(
        [cli_path.as_str(), "--wait-marker", marker.to_str().unwrap()].map(String::from),
        || product_data_dir(Some(home)),
    )
    .unwrap();
    assert_eq!(launch.scope, DataScope::Product);
    assert_eq!(launch.config.data_dir, product);
    let (runtime, tasks) = runtime();
    let (state, warnings) = runtime.block_on(restore(launch.config, &tasks)).unwrap();
    assert!(warnings.is_empty(), "{warnings:?}");
    {
        let settings = state.settings.read().clone();
        assert_eq!(settings.theme_id, THEME);
        assert_eq!(settings.language, LOCALE);
        let theme = theme_actions::theme_get_for_settings(&state, &settings, "").unwrap();
        assert_eq!(theme.id, THEME);
        assert_eq!(theme.colors["editor.background"], THEME_BACKGROUND);
    }
    assert_eq!(state.session.read().active_project.as_ref(), Some(&project));
    assert_eq!(
        state.projects.read()[&project].root,
        workspace.to_str().unwrap()
    );
    assert_eq!(
        layout_file_paths(&state, &project),
        vec![source_path.clone()]
    );
    let mirrors = taide_file::service::list_mirrors(&state.paths, &project).unwrap();
    assert_eq!(mirrors.len(), 1);
    assert_eq!(mirrors[0].content, DRAFT);
    assert!(
        locale_actions::locale_list(&state)
            .unwrap()
            .iter()
            .any(|locale| locale.id == LOCALE && !locale.builtin)
    );
    assert!(
        snippet_actions::snippet_list(&state)
            .unwrap()
            .iter()
            .any(|file| file.file_name == SNIPPET_FILE)
    );
    let plugins = runtime
        .block_on(plugin_actions::plugin_list(
            &state,
            &taide_plugin::service::PluginStore::new(),
        ))
        .unwrap();
    assert!(
        plugins
            .iter()
            .any(|plugin| plugin.manifest.id == PLUGIN && plugin.enabled)
    );
    assert_eq!(
        taide_infra::lsp_install::latest_installed_version(&state.paths.lsp_dir(), LSP_SERVER)
            .as_deref(),
        Some(LSP_VERSION)
    );

    let context = egui::Context::default();
    fixture.application = Some(
        NativeApplication::new_with_secret_store(
            &eframe::CreationContext::_new_kittest(context.clone()),
            runtime,
            state,
            tasks,
            fixture.directory.join("bin/taide"),
            warnings,
            Some(SecretStoreState::with_store(Arc::new(NoKeychain))),
        )
        .unwrap()
        .with_external_open(launch.external_open),
    );
    let application = fixture.application.as_mut().unwrap();
    frame_until(application, &context, true, "cli file tab", |application| {
        layout_file_paths(&application.services.state, &project).contains(&cli_path)
    });
    assert_eq!(application.locale.id, LOCALE);
    assert_eq!(application.locale.messages["common.cancel"], LOCALE_CANCEL);
    assert!(layout_file_paths(&application.services.state, &project).contains(&source_path));
    assert!(marker.exists());

    let services = application.services.clone();
    let mut application = fixture.application.take().unwrap();
    eframe::App::on_exit(&mut application);
    assert_eq!(services.tasks.tracked_count(), 0);
    drop(services);
    drop(application);
    assert!(!marker.exists());
    let mut window = crate::window_state::Tracker::new(&product);
    window.observe(
        &egui::ViewportInfo {
            inner_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(NATIVE_WINDOW[0], NATIVE_WINDOW[1]),
            )),
            ..Default::default()
        },
        1.0,
        None,
    );
    window.save().unwrap();
    assert!(crate::window_state::path(&product).exists());

    let tauri = AppState::new(AppPaths::new(product.clone()));
    let warnings = taide_runtime::project_actions::restore_state(&tauri);
    assert!(warnings.is_empty(), "{warnings:?}");
    assert_eq!(tauri.session.read().active_project.as_ref(), Some(&project));
    let reopened = layout_file_paths(&tauri, &project);
    assert!(reopened.contains(&source_path) && reopened.contains(&cli_path));
    let settings = tauri.settings.read().clone();
    assert_eq!(
        (settings.theme_id.as_str(), settings.language.as_str()),
        (THEME, LOCALE)
    );
    assert!(!settings.ide_integration_enabled && !settings.agent_hooks_enabled);
}

#[test]
fn 제품_경로_복원은_지원하지_않는_미래_layout과_plugin_manifest를_거부하고_원본_파일을_보존한다() {
    let (_fixture, base) = fixture("future");
    let home = base.join("home");
    let workspace = base.join("workspace");
    std::fs::create_dir_all(&workspace).unwrap();
    let source = workspace.join("main.rs");
    std::fs::write(&source, "fn main() {}\n").unwrap();
    let product = product_data_dir(Some(home.clone())).unwrap();
    let paths = AppPaths::new(product.clone());
    let project = ProjectId(FUTURE_PROJECT.into());
    seed_project(
        &paths,
        FUTURE_PROJECT,
        &workspace,
        file_layout(LAYOUT_SCHEMA_VERSION + 1, &source),
    );
    write_json(
        &paths
            .plugins_dir()
            .join(FUTURE_PLUGIN)
            .join(PLUGIN_MANIFEST_FILE),
        &json!({
            "manifestVersion": PLUGIN_MANIFEST_VERSION + 1,
            "id": FUTURE_PLUGIN,
            "name": "Future Plugin",
            "version": "9.0.0",
        }),
    );
    let future_layout = std::fs::read(paths.layout_file(&project)).unwrap();

    let launch = Launch::parse(Vec::new(), || product_data_dir(Some(home))).unwrap();
    assert_eq!(launch.scope, DataScope::Product);
    let (runtime, tasks) = runtime();
    let (state, warnings) = runtime.block_on(restore(launch.config, &tasks)).unwrap();
    assert!(warnings.is_empty(), "{warnings:?}");
    assert_eq!(state.session.read().active_project.as_ref(), Some(&project));
    {
        let layouts = state.layouts.read();
        let layout = &layouts[&project];
        assert_eq!(layout.version, LAYOUT_SCHEMA_VERSION);
        assert_eq!(
            root_kinds(&layout.root),
            root_kinds(&taide_layout::service::default_layout().root)
        );
    }
    assert_eq!(
        std::fs::read(paths.layout_file(&project)).unwrap(),
        future_layout
    );
    let plugins = runtime
        .block_on(plugin_actions::plugin_list(
            &state,
            &taide_plugin::service::PluginStore::new(),
        ))
        .unwrap();
    let future = plugins
        .iter()
        .find(|plugin| plugin.manifest.id == FUTURE_PLUGIN)
        .unwrap();
    assert!(!future.enabled);
    assert_eq!(future.error, Some(PluginErrorCode::VersionMismatch));
}

#[test]
fn 실제_app_필드만_더한_미래_schema_파일_4종은_시작과_종료에서_다시_쓰지_않는다() {
    let (mut fixture, base) = fixture("future-boot-exit");
    let data = base.join("data");
    let workspace = base.join("workspace");
    std::fs::create_dir_all(&workspace).unwrap();
    let source = workspace.join("main.rs");
    std::fs::write(&source, "fn main() {}\n").unwrap();
    let paths = AppPaths::new(data.clone());
    let project = ProjectId(FUTURE_PROJECT.into());
    let future = json!({ "preserve": true });
    write_json(
        &paths.settings_file(),
        &json!({
            "version": SETTINGS_SCHEMA_VERSION + 1,
            "ideIntegrationEnabled": false,
            "agentHooksEnabled": false,
            FUTURE_FIELD: future,
        }),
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
        &paths.project_file(&project),
        &json!({
            "version": PROJECT_SCHEMA_VERSION + 1,
            "id": FUTURE_PROJECT,
            "root": workspace,
            "name": "Future",
            FUTURE_FIELD: future,
        }),
    );
    let mut layout = file_layout(LAYOUT_SCHEMA_VERSION + 1, &source);
    layout[FUTURE_FIELD] = future;
    write_json(&paths.layout_file(&project), &layout);
    let files = [
        paths.settings_file(),
        paths.session_file(),
        paths.project_file(&project),
        paths.layout_file(&project),
    ];
    let before: Vec<Vec<u8>> = files
        .iter()
        .map(|path| std::fs::read(path).unwrap())
        .collect();

    let launch = Launch::parse(
        [DATA_DIR_FLAG, data.to_str().unwrap()].map(String::from),
        || {
            Err(AppError::Forbidden(
                "synthetic launch has no product data".into(),
            ))
        },
    )
    .unwrap();
    assert_eq!(launch.scope, DataScope::Isolated);
    let (runtime, tasks) = runtime();
    let (state, warnings) = runtime.block_on(restore(launch.config, &tasks)).unwrap();
    assert!(warnings.is_empty(), "{warnings:?}");
    assert_eq!(state.settings.read().version, SETTINGS_SCHEMA_VERSION + 1);
    assert_eq!(state.session.read().version, SESSION_SCHEMA_VERSION + 1);
    assert_eq!(
        state.layouts.read()[&project].version,
        LAYOUT_SCHEMA_VERSION
    );
    let context = egui::Context::default();
    fixture.application = Some(
        NativeApplication::new_with_secret_store(
            &eframe::CreationContext::_new_kittest(context.clone()),
            runtime,
            state,
            tasks,
            fixture.directory.join("bin/taide"),
            warnings,
            Some(SecretStoreState::with_store(Arc::new(NoKeychain))),
        )
        .unwrap(),
    );
    let application = fixture.application.as_mut().unwrap();
    let settled = Instant::now() + BOOT_SETTLE;
    frame_until(application, &context, true, "future data boot", |_| {
        Instant::now() >= settled
    });
    assert_eq!(
        application.services.state.session.read().active_project,
        Some(project.clone())
    );

    let services = application.services.clone();
    let mut application = fixture.application.take().unwrap();
    eframe::App::on_exit(&mut application);
    assert_eq!(services.tasks.tracked_count(), 0);
    drop(services);
    drop(application);
    for (path, before) in files.iter().zip(&before) {
        assert_eq!(&std::fs::read(path).unwrap(), before, "{}", path.display());
    }
}
