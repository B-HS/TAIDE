use std::path::PathBuf;
use std::sync::Mutex;
use std::time::Duration;

use taide_infra::secret::{SecretAccount, SecretStore, SecretStoreState};
use taide_model::app_event::AppEvent;
use taide_model::error::AppResult;
use taide_model::ids::ProjectId;
use taide_model::paths::AppPaths;
use taide_model::settings::{Settings, SettingsPatch};
use taide_runtime::{
    AppState, EventSink, IdeSaveFile, PlatformServicesState, RemoteDispatchLimiter, TaskSupervisor,
    save_file_within_open_projects, settings_actions,
};
use tokio::sync::Notify;

use super::*;

const DEADLINE: Duration = Duration::from_secs(5);

struct Secrets;

impl SecretStore for Secrets {
    fn set(&self, _: SecretAccount, _: &str) -> AppResult<()> {
        panic!("secret writes are outside this test")
    }

    fn get(&self, _: SecretAccount) -> AppResult<Option<String>> {
        panic!("secret reads are outside this test")
    }

    fn delete(&self, _: SecretAccount) -> AppResult<()> {
        panic!("secret deletes are outside this test")
    }
}

#[derive(Default)]
struct Control {
    trace: Mutex<Vec<&'static str>>,
    entered: Notify,
    release: Notify,
}

impl EventSink for Control {
    fn publish(&self, event: AppEvent) {
        assert!(matches!(event, AppEvent::SettingsChanged { .. }));
        self.trace.lock().unwrap().push("event");
    }
}

struct Fixture {
    directory: PathBuf,
    services: Arc<AppServices>,
    control: Arc<Control>,
}

impl Fixture {
    fn new() -> Self {
        let directory = std::env::temp_dir().join(format!(
            "taide-native-settings-integrations-{}",
            ProjectId::new()
        ));
        std::fs::create_dir_all(&directory).unwrap();
        let state = AppState::new(AppPaths::new(directory.clone()));
        {
            let mut settings = state.settings.write();
            settings.ide_integration_enabled = false;
            settings.agent_hooks_enabled = false;
        }
        let control = Arc::new(Control::default());
        let services = Arc::new(AppServices::new(
            state,
            TaskSupervisor::new(tokio::runtime::Handle::current()),
            RemoteDispatchLimiter::new(1),
            PlatformServicesState::new(Arc::new(crate::bootstrap::NativePlatform)),
            SecretStoreState(Arc::new(Secrets)),
            IdeSaveFile(save_file_within_open_projects),
            control.clone(),
        ));
        Self {
            directory,
            services,
            control,
        }
    }

    fn observer(&self, label: &'static str, paused: bool) -> Toggle {
        let expected = self.services.clone();
        let control = self.control.clone();
        Arc::new(move |services, current, updated| {
            assert!(Arc::ptr_eq(&services, &expected));
            let control = control.clone();
            Box::pin(async move {
                assert!(!current);
                assert!(updated);
                let live = services.state.settings.read().clone();
                assert!(live.ide_integration_enabled);
                assert!(live.agent_hooks_enabled);
                let saved: Settings = serde_json::from_slice(
                    &std::fs::read(services.state.paths.settings_file()).unwrap(),
                )
                .unwrap();
                assert_eq!(saved, live);
                control.trace.lock().unwrap().push(label);
                if paused {
                    control.entered.notify_one();
                    control.release.notified().await;
                }
            })
        })
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        self.services.tasks.stop_all();
        let _ = std::fs::remove_dir_all(&self.directory);
    }
}

#[tokio::test]
async fn 실제_persist_live뒤_ide_hooks가_순서대로_끝나야_settings_changed를_보낸다() {
    let fixture = Fixture::new();
    let integrations = Arc::new(Integrations {
        ide: fixture.observer("ide", false),
        hooks: fixture.observer("hooks", true),
    });
    let reconcile = integrations.reconcile();
    let worker = fixture.services.clone();
    let mut update = Box::pin(fixture.services.tasks.run_nonabortable_result(
        "synthetic-settings-update",
        async move {
            settings_actions::settings_update(
                &worker.state,
                SettingsPatch {
                    ide_integration_enabled: Some(true),
                    agent_hooks_enabled: Some(true),
                    ..Default::default()
                },
                |current, updated| reconcile(worker.clone(), current, updated),
                worker.events.as_ref(),
            )
            .await
        },
    ));
    tokio::time::timeout(DEADLINE, async {
        tokio::select! {
            result = &mut update => panic!("settings returned before hooks completed: {result:?}"),
            _ = fixture.control.entered.notified() => {}
        }
    })
    .await
    .unwrap();
    assert_eq!(*fixture.control.trace.lock().unwrap(), ["ide", "hooks"]);
    let mut mutation = Box::pin(fixture.services.state.begin_mutation());
    assert!(futures_util::poll!(mutation.as_mut()).is_pending());
    drop(mutation);
    drop(update);
    assert_eq!(fixture.services.tasks.tracked_count(), 1);
    fixture.control.release.notify_one();
    tokio::time::timeout(DEADLINE, fixture.services.tasks.shutdown())
        .await
        .unwrap();
    assert_eq!(
        *fixture.control.trace.lock().unwrap(),
        ["ide", "hooks", "event"],
    );
    assert_eq!(fixture.services.tasks.tracked_count(), 0);
}
