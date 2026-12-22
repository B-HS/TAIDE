use std::cell::RefCell;
#[cfg(unix)]
use std::path::Path;
use std::rc::Rc;

#[cfg(unix)]
use taide_infra::login_path;
use taide_native_app::application::NativeApplication;
use taide_native_app::bootstrap::{Launch, product_data_dir, product_log_dir, restore};
use taide_native_app::file_log;
#[cfg(unix)]
use taide_native_app::single_instance;
use taide_native_app::window_state;
use taide_runtime::TaskSupervisor;

#[cfg(panic = "abort")]
compile_error!(
    "taide_native_ui::error_boundary recovers panicked regions with catch_unwind, so the native app must build with panic = \"unwind\""
);

#[cfg(unix)]
fn apply_login_path(home: Option<&Path>) {
    let shell = login_path::shell_or_default(std::env::var_os("SHELL"));
    match login_path::read(&shell, home, login_path::LOGIN_SHELL_LIMIT) {
        Ok(path) => {
            let entries = std::env::split_paths(&path).count();
            unsafe { std::env::set_var("PATH", path) };
            log::info!("native login shell PATH applied: {entries} entries");
        }
        Err(error) => log::warn!("native login shell PATH was not applied: {error}"),
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    taide_native_app::stderr_log::install();
    let mut arguments = std::env::args().skip(1).peekable();
    if arguments
        .peek()
        .is_some_and(|argument| argument == taide_native_app::preview_web_helper::FLAG)
    {
        arguments.next();
        if arguments.next().is_some() {
            return Err("HTML helper does not accept additional arguments".into());
        }
        taide_native_app::preview_web_helper::serve(
            std::io::stdin().lock(),
            std::io::stdout().lock(),
        )?;
        return Ok(());
    }
    taide_infra::perf::init(std::iter::empty());
    let home = std::env::home_dir();
    let Launch {
        config,
        scope,
        relay_arguments,
        external_open,
    } = Launch::parse(arguments, || product_data_dir(home.clone()))?;
    #[cfg(unix)]
    let tauri_socket = single_instance::tauri_relay_socket(scope);
    #[cfg(unix)]
    let cwd = std::env::current_dir().unwrap_or_default();
    #[cfg(unix)]
    let program = std::env::args().next().unwrap_or_default();
    #[cfg(unix)]
    let Some((relays, _relay_sockets)) = single_instance::start(
        &single_instance::socket_path(&config.data_dir),
        tauri_socket
            .as_deref()
            .map(|socket| single_instance::TauriRelay {
                socket,
                cwd: cwd.to_str().unwrap_or_default(),
                program: &program,
            }),
        &relay_arguments,
    ) else {
        return Ok(());
    };
    file_log::attach(&scope.log_dir(&config.data_dir, || product_log_dir(home.clone()))?)?;
    #[cfg(unix)]
    apply_login_path(home.as_deref());
    let monitors = window_state::Monitors::default();
    let window_builder = window_state::main_window_hook(config.data_dir.clone(), monitors.clone());
    let helper_executable = std::env::current_exe()?;
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()?;
    let tasks = TaskSupervisor::new(runtime.handle().clone());
    let (state, warnings) = runtime.block_on(restore(config, &tasks))?;
    let options = eframe::NativeOptions {
        viewport: window_state::main_viewport_defaults(),
        window_builder: Some(window_builder),
        ..Default::default()
    };
    let startup = Rc::new(RefCell::new(None::<Result<(), String>>));
    let creation = startup.clone();
    let event_loop =
        winit::event_loop::EventLoop::<eframe::UserEvent>::with_user_event().build()?;
    let application = eframe::create_native(
        window_state::WINDOW_TITLE,
        options,
        Box::new(move |context| {
            let application = NativeApplication::for_launch(
                context,
                runtime,
                state,
                tasks,
                helper_executable,
                warnings,
                scope,
            )
            .inspect_err(|error| *creation.borrow_mut() = Some(Err(error.to_string())))?;
            *creation.borrow_mut() = Some(Ok(()));
            #[cfg(target_os = "macos")]
            let application = application.with_app_menu(&context.egui_ctx);
            #[cfg(unix)]
            let application = application.with_relay(relays);
            Ok(Box::new(application.with_external_open(external_open)))
        }),
        &event_loop,
    );
    let mut probe = window_state::MonitorProbe::new(application, monitors);
    event_loop.run_app(&mut probe)?;
    let outcome = startup.borrow_mut().take();
    window_state::exit_result(outcome, probe.take_result())
}

#[cfg(all(test, unix))]
#[path = "main-tests.rs"]
mod tests;
