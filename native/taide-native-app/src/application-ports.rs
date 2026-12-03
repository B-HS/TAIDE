use std::sync::Arc;
use std::time::Duration;

use taide_agent::constants::{AGENT_POLL_UNIX_MS, AGENT_POLL_WINDOWS_MS};
use taide_model::app::AppInfo;
use taide_model::app_event::AppEvent;
use taide_runtime::sync_gist_http::SyncGistHttpPort;
use taide_runtime::{AppServices, EventSink, agent_actions, agent_host};

use crate::event_relay::GitEvents;
use crate::remote_preferences::Reconcile;
use crate::remote_serving::AssetResolver;
use crate::remote_ws::Dispatch;

const AGENT_POLL_TASK: &str = "agent-poll";
const AGENT_POLL_INTERVAL: Duration = Duration::from_millis(if cfg!(windows) {
    AGENT_POLL_WINDOWS_MS
} else {
    AGENT_POLL_UNIX_MS
});
const IDE_RECONCILE_TASK: &str = "ide-reconcile";
pub(crate) const IDE_RECONCILE_INTERVAL: Duration = Duration::from_millis(1_000);

struct AgentPollEvents(Arc<dyn EventSink>);

impl EventSink for AgentPollEvents {
    fn publish(&self, event: AppEvent) {
        self.0.publish(event);
    }
}

pub(crate) fn start_agent_poll(services: Arc<AppServices>) {
    let tasks = services.tasks.clone();
    tasks.spawn(AGENT_POLL_TASK, async move {
        let events = AgentPollEvents(services.events.clone());
        let mut ticker = tokio::time::interval(AGENT_POLL_INTERVAL);
        loop {
            ticker.tick().await;
            agent_actions::poll_agents(
                &services.state,
                &services.agents,
                &services.agent_hooks,
                &events,
                &services.tasks,
                |project| services.terminal.foreground_pids(project),
                |pids| {
                    agent_host::detect_agents_for_pids_blocking(
                        &services.tasks,
                        &services.agents,
                        pids,
                    )
                },
            )
            .await;
        }
    });
}

pub(crate) fn start_ide_reconcile(services: Arc<AppServices>) {
    let tasks = services.tasks.clone();
    tasks.spawn(IDE_RECONCILE_TASK, async move {
        let mut ticker = tokio::time::interval(IDE_RECONCILE_INTERVAL);
        loop {
            ticker.tick().await;
            crate::ide_server::reconcile_stale_pending(&services);
        }
    });
}

pub struct Ports {
    pub(crate) view_states: Arc<crate::editor_view_state_sync::Shared>,
    pub ide: Arc<crate::ide_server::Ports>,
    pub remote: Arc<crate::remote_http::Ports>,
    pub dispatch: Arc<Dispatch>,
    pub reconcile: Reconcile,
    pub(crate) wait_markers: Arc<crate::external_open::WaitMarkers>,
}

impl Ports {
    pub fn new(
        services: &AppServices,
        git_events: Arc<GitEvents>,
        terminal: crate::remote_terminal::Ports,
        assets: AssetResolver,
        info: AppInfo,
    ) -> Self {
        Self::build(services, git_events, terminal, assets, info, None)
    }

    pub fn with_loading_assets(
        services: &AppServices,
        git_events: Arc<GitEvents>,
        terminal: crate::remote_terminal::Ports,
        assets: Arc<crate::remote_assets::Catalog>,
        info: AppInfo,
    ) -> Self {
        Self::build(
            services,
            git_events,
            terminal,
            assets.resolver(),
            info,
            Some(assets),
        )
    }

    fn build(
        services: &AppServices,
        git_events: Arc<GitEvents>,
        terminal: crate::remote_terminal::Ports,
        assets: AssetResolver,
        info: AppInfo,
        loading_assets: Option<Arc<crate::remote_assets::Catalog>>,
    ) -> Self {
        let view_states = Arc::new(crate::editor_view_state_sync::Shared::default());
        let layout_actions = crate::ide_tools::LayoutActions::new(terminal.terminals.clone())
            .with_view_states(view_states.clone());
        let wait_markers = layout_actions.wait_markers.clone();
        let ide = Arc::new(crate::ide_server::Ports::new(
            layout_actions,
            info.version.clone(),
        ));
        let mut connections = None;
        let remote = Arc::new_cyclic(|weak_remote| {
            let reconcile = Arc::new(crate::settings_integrations::Integrations::with_assets(
                ide.clone(),
                weak_remote.clone(),
                loading_assets,
            ))
            .reconcile();
            let terminals = terminal.terminals.clone();
            let dispatch = Arc::new(crate::remote_dispatch::create_dispatch(
                crate::remote_dispatch::Ports {
                    view_states: view_states.clone(),
                    preferences: crate::remote_preferences::Ports {
                        info,
                        reconcile: reconcile.clone(),
                    },
                    agents: crate::remote_agents::Ports::new(),
                    git: crate::remote_git::Ports::new(git_events),
                    lsp: crate::remote_lsp::Ports::new(),
                    terminal,
                    utilities: crate::remote_utilities::Ports::new(
                        services,
                        crate::remote_utilities::domain_label_providers(),
                    ),
                    create_gist_client: Arc::new(SyncGistHttpPort::default),
                },
                move |services| {
                    crate::projects::NativeProjects::new(services).with_terminals(terminals.clone())
                },
            ));
            let socket = crate::remote_ws::socket_action(dispatch.clone());
            connections = Some((reconcile, dispatch));
            crate::remote_http::Ports { socket, assets }
        });
        let (reconcile, dispatch) = connections.expect("remote ports constructor initialized");
        Self {
            view_states,
            ide,
            remote,
            dispatch,
            reconcile,
            wait_markers,
        }
    }

    pub async fn start(&self, services: Arc<AppServices>) {
        let settings = services.state.settings.read().clone();
        let mut current = settings.clone();
        current.ide_integration_enabled = false;
        current.agent_hooks_enabled = false;
        current.remote_access_enabled = false;
        (self.reconcile)(services, current, settings).await;
    }

    pub fn stop(&self, services: &AppServices) {
        Self::stop_services(services);
    }

    pub(crate) fn stop_services(services: &AppServices) {
        crate::remote_http::stop(services);
        crate::agent_hooks::stop(services);
        crate::ide_server::stop(services);
    }
}

#[cfg(test)]
#[path = "application-ports-tests.rs"]
mod tests;
