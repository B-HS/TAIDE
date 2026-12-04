use std::path::{Component, Path, PathBuf};
use std::process::Command;
use std::sync::Arc;

use taide_infra::external_url::validate_external_url;
use taide_infra::secret::SecretStoreState;
use taide_model::error::{AppError, AppResult};
use taide_model::paths::AppPaths;
use taide_runtime::{
    AppServices, AppState, EventSink, IdeSaveFile, PlatformServices, PlatformServicesState,
    RemoteDispatchLimiter, TaskSupervisor, project_actions, save_file_within_open_projects,
};

const REMOTE_CONCURRENT: usize = 128;
/// The Tauri app's bundle identifier (`src-tauri/tauri.conf.json`), which names its data and log
/// directories, its keychain service and its single-instance socket.
pub const PRODUCT_IDENTIFIER: &str = "net.gumyo.taide";
const ISOLATED_SECRET_SERVICE: &str = "net.gumyo.taide.native-isolated";
const APPLICATION_SUPPORT: &str = "Library/Application Support";
const LIBRARY_LOGS: &str = "Library/Logs";
const ISOLATED_LOG_DIRECTORY: &str = "logs";
const DATA_DIR_FLAG: &str = "--data-dir";
const FILE_URL_SCHEME: &str = "file://";
const NOTIFICATION_SCRIPT: &str =
    "on run argv\ndisplay notification (item 2 of argv) with title (item 1 of argv)\nend run";

pub struct LaunchConfig {
    pub data_dir: PathBuf,
}

/// Which data a launch owns: the Tauri app's, or an explicit `--data-dir` kept apart from it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DataScope {
    /// No `--data-dir`: the Tauri app data directory and its keychain service, the bundle
    /// identifier (`src-tauri/src/lib.rs` `SecretStoreState::new(app.config().identifier)`).
    Product,
    /// An explicit `--data-dir` for tests and development, whose credentials never reach the
    /// product keychain service.
    Isolated,
}

impl DataScope {
    pub fn secret_service(self) -> &'static str {
        match self {
            Self::Product => PRODUCT_IDENTIFIER,
            Self::Isolated => ISOLATED_SECRET_SERVICE,
        }
    }

    pub fn secret_store(self) -> SecretStoreState {
        SecretStoreState::new(self.secret_service().into())
    }

    /// Where the file log goes: the Tauri app log directory for the product data, or `logs`
    /// inside an explicit `--data-dir` so isolated launches never reach the real log folder.
    /// `product_log_dir` is asked only for [`DataScope::Product`].
    pub fn log_dir(
        self,
        data_dir: &Path,
        product_log_dir: impl FnOnce() -> AppResult<PathBuf>,
    ) -> AppResult<PathBuf> {
        match self {
            Self::Product => product_log_dir(),
            Self::Isolated => Ok(data_dir.join(ISOLATED_LOG_DIRECTORY)),
        }
    }
}

fn product_home(home: Option<PathBuf>) -> AppResult<PathBuf> {
    if !cfg!(target_os = "macos") {
        return Err(AppError::Forbidden(
            "native product paths are only defined on macOS".into(),
        ));
    }
    home.filter(|home| home.is_absolute())
        .ok_or_else(|| AppError::Forbidden("native product paths need an absolute home".into()))
}

/// The Tauri app data directory for `home`: `app.path().app_data_dir()` on macOS, which is
/// `dirs::data_dir()` (`~/Library/Application Support`) joined with the bundle identifier.
pub fn product_data_dir(home: Option<PathBuf>) -> AppResult<PathBuf> {
    Ok(product_home(home)?
        .join(APPLICATION_SUPPORT)
        .join(PRODUCT_IDENTIFIER))
}

/// The Tauri app log directory for `home`: `app.path().app_log_dir()` on macOS, which is
/// `~/Library/Logs` joined with the bundle identifier.
pub fn product_log_dir(home: Option<PathBuf>) -> AppResult<PathBuf> {
    Ok(product_home(home)?
        .join(LIBRARY_LOGS)
        .join(PRODUCT_IDENTIFIER))
}

/// A parsed launch, `[--data-dir <absolute directory>] <agent CLI payload>`: the data directory
/// plus the payload the agent CLI passes (`<files> [--wait-marker <marker>]`), kept verbatim for
/// relaying to a running instance.
pub struct Launch {
    pub config: LaunchConfig,
    pub scope: DataScope,
    pub relay_arguments: Vec<String>,
    pub external_open: Option<taide_model::agent::ExternalOpenRequest>,
}

impl Launch {
    /// `product_data_dir` is asked only when the launch has no `--data-dir`.
    pub fn parse(
        arguments: impl IntoIterator<Item = String>,
        product_data_dir: impl FnOnce() -> AppResult<PathBuf>,
    ) -> AppResult<Self> {
        let mut arguments = arguments.into_iter().peekable();
        if arguments
            .peek()
            .is_some_and(|first| first != DATA_DIR_FLAG && first.starts_with(DATA_DIR_FLAG))
        {
            return Err(AppError::Forbidden(
                "native data directory must be given as `--data-dir <absolute directory>`".into(),
            ));
        }
        let (config, scope) = match arguments.next_if_eq(DATA_DIR_FLAG) {
            Some(_) => (
                LaunchConfig::isolated(arguments.next())?,
                DataScope::Isolated,
            ),
            None => (
                LaunchConfig {
                    data_dir: product_data_dir()?,
                },
                DataScope::Product,
            ),
        };
        let relay_arguments = arguments.collect::<Vec<_>>();
        let external_open = crate::external_open::request_from(&relay_arguments);
        Ok(Self {
            config,
            scope,
            relay_arguments,
            external_open,
        })
    }
}

impl LaunchConfig {
    pub fn parse(
        arguments: impl IntoIterator<Item = String>,
        product_data_dir: impl FnOnce() -> AppResult<PathBuf>,
    ) -> AppResult<Self> {
        Launch::parse(arguments, product_data_dir).map(|launch| launch.config)
    }

    fn isolated(path: Option<String>) -> AppResult<Self> {
        let path =
            path.ok_or_else(|| AppError::Forbidden("native data directory is missing".into()))?;
        let data_dir = PathBuf::from(path);
        if !data_dir.is_absolute()
            || data_dir.parent().is_none()
            || data_dir
                .components()
                .any(|component| matches!(component, Component::ParentDir))
        {
            return Err(AppError::Forbidden(
                "native data directory must be absolute and must not be a filesystem root".into(),
            ));
        }
        Ok(Self { data_dir })
    }
}

pub async fn restore(
    config: LaunchConfig,
    tasks: &TaskSupervisor,
) -> AppResult<(AppState, Vec<String>)> {
    tasks
        .run_blocking_result("native-boot-restore", move || {
            let _span = taide_infra::perf::span(taide_infra::perf::SpanSlot::SetupStateRestore);
            std::fs::create_dir_all(&config.data_dir)?;
            let state = AppState::new(AppPaths::new(config.data_dir));
            let warnings = project_actions::restore_state(&state);
            Ok((state, warnings))
        })
        .await
}

pub fn services(
    state: AppState,
    tasks: TaskSupervisor,
    events: Arc<dyn EventSink>,
) -> Arc<AppServices> {
    let assembly = assemble(state, tasks, events);
    assembly.git_events.activate();
    assembly.services
}

pub struct Assembly {
    pub services: Arc<AppServices>,
    pub git_events: Arc<crate::event_relay::GitEvents>,
}

pub async fn connect_shell(
    state: AppState,
    tasks: TaskSupervisor,
    events: Arc<dyn EventSink>,
    repaint: Arc<dyn Fn() + Send + Sync>,
) -> AppResult<(Assembly, taide_native_ui::controller::ShellConnection)> {
    let mut assembly = assemble(state.clone(), tasks.clone(), events);
    let connection = taide_native_ui::controller::ShellController::connect(
        state,
        &tasks,
        assembly.services.events.clone(),
        repaint,
    )
    .await?;
    Arc::get_mut(&mut assembly.services)
        .ok_or_else(|| {
            AppError::Internal("native shell bootstrap services were shared early".into())
        })?
        .events = connection.events.clone();
    assembly.git_events.activate();
    Ok((assembly, connection))
}

pub fn assemble(state: AppState, tasks: TaskSupervisor, events: Arc<dyn EventSink>) -> Assembly {
    let mut services = AppServices::new(
        state,
        tasks,
        RemoteDispatchLimiter::new(REMOTE_CONCURRENT),
        PlatformServicesState::new(Arc::new(NativePlatform)),
        DataScope::Isolated.secret_store(),
        IdeSaveFile(save_file_within_open_projects),
        events.clone(),
    );
    let git_events = Arc::new(crate::event_relay::GitEvents::new(services.git.clone()));
    services.events = Arc::new(crate::event_relay::Relay::new(
        events,
        services.remote.clone(),
        git_events.clone(),
    ));
    Assembly {
        services: Arc::new(services),
        git_events,
    }
}

pub struct NativePlatform;

pub fn platform_url(url: &str) -> AppResult<String> {
    if let Some(path) = url.strip_prefix(FILE_URL_SCHEME) {
        return url::Url::from_file_path(std::path::Path::new(path))
            .map(String::from)
            .map_err(|()| AppError::InvalidArgument("native file URL must be absolute".into()));
    }
    validate_external_url(url)
}

impl PlatformServices for NativePlatform {
    fn open_path(&self, path: &std::path::Path) -> AppResult<()> {
        open(path.as_os_str(), false)
    }
    fn reveal_item_in_dir(&self, path: &std::path::Path) -> AppResult<()> {
        open(path.as_os_str(), true)
    }
    fn open_url(&self, url: &str) -> AppResult<()> {
        let validated = platform_url(url)?;
        open(std::ffi::OsStr::new(&validated), false)
    }
    fn send_notification(&self, title: &str, body: &str) -> AppResult<()> {
        if !cfg!(target_os = "macos") {
            return Err(AppError::Internal(
                "native notification platform is not connected".into(),
            ));
        }
        let status = Command::new("/usr/bin/osascript")
            .args(["-e", NOTIFICATION_SCRIPT, "--", title, body])
            .status()?;
        if !status.success() {
            return Err(AppError::Internal("native notification failed".into()));
        }
        Ok(())
    }
}

fn open(target: &std::ffi::OsStr, reveal: bool) -> AppResult<()> {
    if !cfg!(target_os = "macos") {
        return Err(AppError::Internal(
            "native opener platform is not connected".into(),
        ));
    }
    let mut command = Command::new("/usr/bin/open");
    if reveal {
        command.arg("-R");
    }
    let status = command.arg("--").arg(target).status()?;
    if !status.success() {
        return Err(AppError::Internal("native opener failed".into()));
    }
    Ok(())
}

#[cfg(test)]
#[path = "bootstrap-launch-tests.rs"]
mod launch_tests;
#[cfg(test)]
#[path = "bootstrap-shell-tests.rs"]
mod shell_tests;
