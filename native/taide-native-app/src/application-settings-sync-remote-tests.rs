use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};

use taide_infra::secret::SecretStoreState;
use taide_model::settings::SETTINGS_SCHEMA_VERSION;
use taide_native_ui::settings_controls::{Change, Numeric};

use super::settings_sections_tests::{
    Keychain, Scene, errors, missing_cli_agents, nodes, successes, texts_of, update,
};
use super::*;
use crate::settings_ports::{Gist, GistClient, GistFuture, Ports};
use crate::settings_sync_time::format_system_time;

const OLD: &str = "2026-10-01T00:00:00Z";
const NEW: &str = "2026-10-04T00:00:00Z";
const NEWER: &str = "2026-10-06T00:00:00Z";
const GIST: &str = "fixture-gist";
const PAT: &str = "ghp_fixture";
const FONT: u32 = 19;
const PULLED_FONT: u32 = 21;
const DIALOG_SETTLE_FRAMES: usize = 20;

fn payload(font: u32) -> String {
    serde_json::json!({
        "schemaVersion": SETTINGS_SCHEMA_VERSION,
        "updatedAt": NEW,
        "settings": {"editorFontSize": font},
        "themes": [],
        "locales": [],
    })
    .to_string()
}

struct FakeGist {
    discovered: Mutex<Result<Option<(String, String)>, String>>,
    updated_at: Mutex<Result<String, String>>,
    fetched: Mutex<Result<(String, String), String>>,
    uploads: AtomicUsize,
}

impl FakeGist {
    fn new(fetched_at: &str, font: u32) -> Self {
        Self {
            discovered: Mutex::new(Ok(Some((GIST.into(), OLD.into())))),
            updated_at: Mutex::new(Ok(NEW.into())),
            fetched: Mutex::new(Ok((fetched_at.into(), payload(font)))),
            uploads: AtomicUsize::new(0),
        }
    }
}

fn answer<T: Clone + Send + 'static>(value: &Mutex<Result<T, String>>) -> GistFuture<'static, T> {
    let value = value.lock().unwrap().clone().map_err(AppError::Internal);
    Box::pin(async move { value })
}

impl GistClient for FakeGist {
    fn discover<'a>(
        &'a self,
        token: &'a str,
        _: Option<&'a str>,
    ) -> GistFuture<'a, Option<(String, String)>> {
        assert_eq!(token, PAT);
        answer(&self.discovered)
    }

    fn create<'a>(&'a self, _: &'a str, _: &'a str) -> GistFuture<'a, (String, String)> {
        Box::pin(async { Err(AppError::Internal("fixture gist is never created".into())) })
    }

    fn update<'a>(
        &'a self,
        token: &'a str,
        gist_id: &'a str,
        _: &'a str,
    ) -> GistFuture<'a, String> {
        assert_eq!((token, gist_id), (PAT, GIST));
        self.uploads.fetch_add(1, Ordering::SeqCst);
        answer(&self.updated_at)
    }

    fn fetch<'a>(&'a self, token: &'a str, gist_id: &'a str) -> GistFuture<'a, (String, String)> {
        assert_eq!((token, gist_id), (PAT, GIST));
        answer(&self.fetched)
    }
}

fn sync_scene(
    keychain: &Arc<Keychain>,
    gist: &Arc<FakeGist>,
    configure: impl FnOnce(&taide_runtime::AppState),
) -> Scene {
    let mut scene = Scene::launch(
        Some(SecretStoreState::with_store(keychain.clone())),
        configure,
    );
    scene.ports(Ports {
        gist: Gist(gist.clone()),
        ..Default::default()
    });
    scene
}

fn click_label(scene: &mut Scene, label: &str) {
    let output = scene.step(Vec::new());
    let node = *nodes(&output, label)
        .first()
        .unwrap_or_else(|| panic!("node exists: {label}"));
    scene.click(node.center());
}

fn count_of(texts: &[String], value: &str) -> usize {
    texts.iter().filter(|text| *text == value).count()
}

#[test]
fn 실제_sync는_가짜_gist와_keychain으로_연결_업로드_다운로드_해제와_상태_사건을_반영한다() {
    let keychain = Arc::new(Keychain::default());
    let gist = Arc::new(FakeGist::new(NEW, FONT));
    let mut scene = sync_scene(&keychain, &gist, |_| {});
    let description = scene.text("settings.syncDescription");
    let placeholder = scene.text("settings.syncTokenPlaceholder");
    let connect = scene.text("settings.syncConnect");
    let upload = scene.text("settings.syncUploadNow");
    let badge = scene.text("settings.syncRemoteNewerBadge");
    let never = scene.text("settings.syncLastSyncedNever");
    let output = scene.until("disconnected", |_, output| {
        !texts_of(output, &description).is_empty()
    });
    scene.type_into(
        texts_of(&output, &placeholder)[0].center(),
        "  ghp_fixture  ",
    );
    click_label(&mut scene, &connect);
    let output = scene.until("connected", |_, output| {
        !texts_of(output, &upload).is_empty()
    });
    assert_eq!(
        keychain.values.lock().unwrap().get("github").cloned(),
        Some(PAT.into())
    );
    assert_eq!(
        scene
            .application()
            .services
            .state
            .settings
            .read()
            .sync_gist_id
            .as_deref(),
        Some(GIST)
    );
    assert_eq!(texts_of(&output, GIST).len(), 1);
    assert_eq!(texts_of(&output, &never).len(), 1);
    assert_eq!(texts_of(&output, &badge).len(), 1);
    assert!(texts_of(&output, &description).is_empty());

    click_label(&mut scene, &upload);
    let uploaded = scene.text("settings.syncUploadSuccess");
    let synced = format_system_time(NEW).unwrap();
    scene.until("uploaded", |application, output| {
        successes(application).contains(&uploaded) && !texts_of(output, &synced).is_empty()
    });
    assert_eq!(gist.uploads.load(Ordering::SeqCst), 1);
    *gist.updated_at.lock().unwrap() = Err("fixture update refused".into());
    click_label(&mut scene, &upload);
    let upload_failed = scene.text("settings.syncUploadFailed");
    scene.until("upload failed", |application, _| {
        errors(application).contains(&upload_failed)
    });

    let download = scene.text("settings.syncDownloadNow");
    click_label(&mut scene, &download);
    let downloaded = scene.text("settings.syncDownloadSuccess");
    scene.until("downloaded", |application, _| {
        successes(application).contains(&downloaded)
            && application.services.state.settings.read().editor_font_size == FONT
    });
    let written: serde_json::Value = serde_json::from_str(
        &std::fs::read_to_string(scene.application().services.state.paths.settings_file()).unwrap(),
    )
    .unwrap();
    assert_eq!(written["editorFontSize"], serde_json::json!(FONT));

    scene
        .application()
        .services
        .events
        .publish(AppEvent::SyncStateChanged {
            status: SyncStatus {
                connected: true,
                has_gist: true,
                last_synced_at: Some(NEWER.into()),
                remote_newer: Some(true),
            },
        });
    let newer = format_system_time(NEWER).unwrap();
    scene.until("state event", |_, output| {
        !texts_of(output, &newer).is_empty() && !texts_of(output, &badge).is_empty()
    });

    let disconnect = scene.text("settings.syncDisconnect");
    click_label(&mut scene, &disconnect);
    let disconnected = scene.text("settings.syncDisconnected");
    scene.until("disconnected again", |application, output| {
        successes(application).contains(&disconnected) && !texts_of(output, &description).is_empty()
    });
    assert!(keychain.values.lock().unwrap().get("github").is_none());
    assert_eq!(
        scene
            .application()
            .services
            .state
            .settings
            .read()
            .sync_gist_id,
        None
    );

    *gist.discovered.lock().unwrap() = Err("fixture discover refused".into());
    let output = scene.step(Vec::new());
    scene.type_into(texts_of(&output, &placeholder)[0].center(), PAT);
    click_label(&mut scene, &connect);
    scene.until("connect failed", |application, _| {
        errors(application).contains(&"fixture discover refused".to_string())
    });
    assert!(keychain.values.lock().unwrap().get("github").is_none());
}

#[test]
fn 실제_sync_충돌은_로컬_유지로_한번_업로드하고_원격_당김으로_한번_강제_다운로드한다() {
    let keychain = Arc::new(Keychain::default());
    keychain.values.lock().unwrap().insert("github", PAT.into());
    let gist = Arc::new(FakeGist::new(NEW, FONT));
    let mut scene = sync_scene(&keychain, &gist, |state| {
        let mut settings = state.settings.write();
        settings.sync_gist_id = Some(GIST.into());
        settings.sync_last_synced_at = Some(OLD.into());
    });
    let badge = scene.text("settings.syncRemoteNewerBadge");
    let download = scene.text("settings.syncDownloadNow");
    let title = scene.text("settings.syncConflictTitle");
    let keep = scene.text("settings.syncConflictKeepLocal");
    let pull = scene.text("settings.syncConflictPullRemote");
    scene.until("remote newer", |_, output| {
        !texts_of(output, &badge).is_empty()
    });
    click_label(&mut scene, &download);
    scene.until("conflict", |_, output| {
        !texts_of(output, &title).is_empty() && !nodes(output, &keep).is_empty()
    });
    assert_eq!(
        scene
            .application()
            .services
            .state
            .settings
            .read()
            .editor_font_size,
        taide_model::settings::Settings::default().editor_font_size
    );
    click_label(&mut scene, &keep);
    let uploaded = scene.text("settings.syncUploadSuccess");
    scene.until("kept local", |application, output| {
        successes(application).contains(&uploaded) && texts_of(output, &title).is_empty()
    });
    assert_eq!(gist.uploads.load(Ordering::SeqCst), 1);

    *gist.fetched.lock().unwrap() = Ok((NEWER.into(), payload(PULLED_FONT)));
    click_label(&mut scene, &download);
    scene.until("conflict again", |_, output| {
        !nodes(output, &pull).is_empty()
    });
    click_label(&mut scene, &pull);
    let downloaded = scene.text("settings.syncDownloadSuccess");
    scene.until("pulled", |application, output| {
        successes(application).contains(&downloaded)
            && application.services.state.settings.read().editor_font_size == PULLED_FONT
            && texts_of(output, &title).is_empty()
    });
    assert_eq!(gist.uploads.load(Ordering::SeqCst), 1);
    assert_eq!(
        scene
            .application()
            .services
            .state
            .settings
            .read()
            .sync_last_synced_at
            .as_deref(),
        Some(NEWER)
    );
    let successes_now = successes(scene.application());
    assert_eq!(count_of(&successes_now, &uploaded), 1);
    assert_eq!(count_of(&successes_now, &downloaded), 1);
}

const LANGUAGES: [&str; 3] = ["en", "ja", "ko"];

#[test]
fn 실제_sync_충돌_알림은_세_언어에서_두_단추의_글을_줄임표_없이_단추_안에_다_보인다() {
    for language in LANGUAGES {
        let keychain = Arc::new(Keychain::default());
        keychain.values.lock().unwrap().insert("github", PAT.into());
        let gist = Arc::new(FakeGist::new(NEW, FONT));
        let mut scene = sync_scene(&keychain, &gist, |state| {
            let mut settings = state.settings.write();
            settings.language = language.into();
            settings.sync_gist_id = Some(GIST.into());
            settings.sync_last_synced_at = Some(OLD.into());
        });
        let badge = scene.text("settings.syncRemoteNewerBadge");
        let download = scene.text("settings.syncDownloadNow");
        let title = scene.text("settings.syncConflictTitle");
        let labels = [
            "settings.syncConflictKeepLocal",
            "settings.syncConflictPullRemote",
        ]
        .map(|key| scene.text(key));
        scene.until("remote newer", |_, output| {
            !texts_of(output, &badge).is_empty()
        });
        click_label(&mut scene, &download);
        scene.until("conflict", |_, output| !texts_of(output, &title).is_empty());
        for _ in 0..DIALOG_SETTLE_FRAMES {
            scene.step(Vec::new());
            crate::idle_step::idle(scene.context());
        }
        let output = scene.step(Vec::new());
        for label in &labels {
            let button = *nodes(&output, label)
                .first()
                .unwrap_or_else(|| panic!("{language} {label}"));
            let is_whole = output.shapes.iter().any(|clipped| {
                matches!(&clipped.shape, egui::Shape::Text(text)
                    if text.galley.text() == label
                        && !text.galley.elided
                        && button.contains_rect(text.galley.rect.translate(text.pos.to_vec2())))
            });
            assert!(is_whole, "{language}: {label:?} is cut in {button:?}");
        }
        click_label(&mut scene, &labels[0]);
        let uploaded = scene.text("settings.syncUploadSuccess");
        scene.until("kept local", |application, output| {
            successes(application).contains(&uploaded) && texts_of(output, &title).is_empty()
        });
        assert_eq!(gist.uploads.load(Ordering::SeqCst), 1, "{language}");
    }
}

const REMOTE_HOST: &str = "tunnel.example.com";
const REMOTE_PASSWORD_HASH: &str = "fixture-remote-password-hash";
const SAVED_TERMINAL_FONT: u32 = 17;

#[test]
fn 실제_설정_저장은_원격_필드와_keychain_원격_항목을_보존한다() {
    let keychain = Arc::new(Keychain::default());
    keychain
        .values
        .lock()
        .unwrap()
        .insert("remote", REMOTE_PASSWORD_HASH.into());
    let mut scene = Scene::launch(
        Some(SecretStoreState::with_store(keychain.clone())),
        |state| {
            let mut settings = state.settings.write();
            settings.remote_access_enabled = true;
            settings.remote_password_only_login = true;
            settings.remote_allowed_hosts = vec![REMOTE_HOST.into()];
            std::fs::write(
                state.paths.settings_file(),
                serde_json::to_vec(&*settings).unwrap(),
            )
            .unwrap();
        },
    );
    update(
        &mut scene,
        Change::Numeric(Numeric::TerminalFontSize, SAVED_TERMINAL_FONT),
    );
    scene.until("saved", |application, _| {
        application
            .services
            .state
            .settings
            .read()
            .terminal_font_size
            == SAVED_TERMINAL_FONT
    });
    let application = scene.application();
    let written: serde_json::Value = serde_json::from_str(
        &std::fs::read_to_string(application.services.state.paths.settings_file()).unwrap(),
    )
    .unwrap();
    assert_eq!(
        written["terminalFontSize"],
        serde_json::json!(SAVED_TERMINAL_FONT)
    );
    assert_eq!(written["remoteAccessEnabled"], serde_json::json!(true));
    assert_eq!(written["remotePasswordOnlyLogin"], serde_json::json!(true));
    assert_eq!(
        written["remoteAllowedHosts"],
        serde_json::json!([REMOTE_HOST])
    );
    assert_eq!(
        keychain
            .values
            .lock()
            .unwrap()
            .get("remote")
            .map(String::as_str),
        Some(REMOTE_PASSWORD_HASH)
    );
}

const SYNCED_THEME: &str = "synced-theme";
const SYNCED_THEME_NAME: &str = "Synced Theme";
const SYNCED_ACCENT: &str = "#abcdef";
const BUILTIN_DARK: &str = "taide-dark";

fn theme_payload() -> String {
    let theme = serde_json::json!({
        "version": taide_model::theme::THEME_SCHEMA_VERSION,
        "id": SYNCED_THEME,
        "name": SYNCED_THEME_NAME,
        "type": "dark",
        "extends": BUILTIN_DARK,
        "colors": { "app.accent": SYNCED_ACCENT },
    });
    serde_json::json!({
        "schemaVersion": SETTINGS_SCHEMA_VERSION,
        "updatedAt": NEW,
        "settings": { "themeId": SYNCED_THEME },
        "themes": [{ "id": SYNCED_THEME, "json": theme.to_string() }],
        "locales": [],
    })
    .to_string()
}

#[test]
fn 실제_sync_다운로드는_새_테마와_테마_설정을_적용해_테마_목록과_화면_테마와_settings_json_탭을_갱신한다()
 {
    use taide_model::layout::PaneNode;
    use taide_native_editor::document::DocumentKey;
    use taide_native_ui::commands::ShellMutation;

    let keychain = Arc::new(Keychain::default());
    keychain.values.lock().unwrap().insert("github", PAT.into());
    let gist = Arc::new(FakeGist::new(NEW, FONT));
    *gist.fetched.lock().unwrap() = Ok((NEW.into(), theme_payload()));
    let mut scene = sync_scene(&keychain, &gist, |state| {
        let mut settings = state.settings.write();
        settings.sync_gist_id = Some(GIST.into());
        settings.sync_last_synced_at = Some(NEW.into());
    });
    scene.ports(Ports {
        gist: Gist(gist.clone()),
        agents: missing_cli_agents(),
        ..Default::default()
    });

    let settings_tab = {
        let application = scene.application();
        let state = &application.services.state;
        let project = state.session.read().active_project.clone().unwrap();
        let layouts = state.layouts.read();
        let PaneNode::Leaf { active, .. } = &layouts[&project].root else {
            panic!("default layout is one pane");
        };
        active.clone().expect("settings tab is active")
    };

    let open = scene.text("app.openSettingsFile");
    let output = scene.until("settings file button", |_, output| {
        !nodes(output, &open).is_empty()
    });
    let rect = *nodes(&output, &open).first().unwrap();
    scene.click(rect.center());
    let app_file = DocumentKey::AppFile(taide_model::app::AppFileTarget::Settings);
    scene.until("settings file tab", |application, _| {
        application.store.documents().find(&app_file).is_some()
    });
    let file_tab = {
        let application = scene.application();
        let state = &application.services.state;
        let project = state.session.read().active_project.clone().unwrap();
        let layouts = state.layouts.read();
        let PaneNode::Leaf { active, .. } = &layouts[&project].root else {
            panic!("default layout is one pane");
        };
        active.clone().expect("settings file tab is active")
    };

    assert!(
        scene
            .application()
            .controller
            .submit(ShellMutation::ActivateTab(settings_tab))
            .is_ok()
    );
    let download = scene.text("settings.syncDownloadNow");
    scene.until("download button", |_, output| {
        !nodes(output, &download).is_empty()
    });
    click_label(&mut scene, &download);
    let success = scene.text("settings.syncDownloadSuccess");
    scene.until("downloaded", |application, _| {
        successes(application).contains(&success)
            && application.services.state.settings.read().theme_id == SYNCED_THEME
    });
    assert!(
        scene
            .application()
            .services
            .state
            .paths
            .themes_dir()
            .join("synced-theme.json")
            .exists()
    );
    scene.until("theme applied", |application, _| {
        application.settings_state.resolved_theme.id == SYNCED_THEME
            && !application.settings_state.presentation_failures.theme
    });
    scene.until("catalog", |application, _| {
        application
            .settings_state
            .settings_views
            .inspection()
            .values()
            .any(|view| {
                view.catalog.as_ref().is_some_and(|catalog| {
                    catalog
                        .themes
                        .as_ref()
                        .is_ok_and(|themes| themes.iter().any(|theme| theme.id == SYNCED_THEME))
                })
            })
    });
    assert!(
        scene
            .application()
            .controller
            .submit(ShellMutation::ActivateTab(file_tab))
            .is_ok()
    );
    scene.until("settings json tab", |application, _| {
        let documents = application.store.documents();
        let Some(document) = documents.find(&app_file) else {
            return false;
        };
        let Ok(snapshot) = documents.snapshot(document) else {
            return false;
        };
        serde_json::from_str::<serde_json::Value>(&snapshot.rope.to_string())
            .ok()
            .and_then(|value| value["themeId"].as_str().map(|id| id == SYNCED_THEME))
            .unwrap_or(false)
    });
}
