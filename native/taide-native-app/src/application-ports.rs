use std::sync::Arc;
use std::time::Duration;

use taide_agent::constants::{AGENT_POLL_UNIX_MS, AGENT_POLL_WINDOWS_MS};
use taide_model::app_event::AppEvent;
use taide_runtime::{AppServices, EventSink, agent_actions, agent_host, layout_actions};

use crate::settings_integrations::Reconcile;

const AGENT_POLL_TASK: &str = "agent-poll";
const AGENT_POLL_INTERVAL: Duration = Duration::from_millis(if cfg!(windows) {
    AGENT_POLL_WINDOWS_MS
} else {
    AGENT_POLL_UNIX_MS
});
const IDE_RECONCILE_TASK: &str = "ide-reconcile";
pub(crate) const IDE_RECONCILE_INTERVAL: Duration = Duration::from_millis(1_000);
const LAYOUT_FLUSH_TASK: &str = "layout-flush";
pub(crate) const LAYOUT_FLUSH_INTERVAL: Duration = Duration::from_millis(2_000);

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

pub(crate) fn start_layout_flush(services: &AppServices, interval: Duration) {
    services.tasks.spawn(
        LAYOUT_FLUSH_TASK,
        layout_actions::flush_layouts_periodically(
            services.state.clone(),
            services.tasks.clone(),
            interval,
        ),
    );
}

pub struct Ports {
    pub(crate) view_states: Arc<crate::editor_view_state_sync::Shared>,
    pub ide: Arc<crate::ide_server::Ports>,
    pub reconcile: Reconcile,
    pub(crate) wait_markers: Arc<crate::external_open::WaitMarkers>,
}

impl Ports {
    pub fn new(terminals: Arc<crate::terminal_host::Hub>, version: String) -> Self {
        let view_states = Arc::new(crate::editor_view_state_sync::Shared::default());
        let layout_actions =
            crate::ide_tools::LayoutActions::new(terminals).with_view_states(view_states.clone());
        let wait_markers = layout_actions.wait_markers.clone();
        let ide = Arc::new(crate::ide_server::Ports::new(layout_actions, version));
        let reconcile =
            Arc::new(crate::settings_integrations::Integrations::new(ide.clone())).reconcile();
        Self {
            view_states,
            ide,
            reconcile,
            wait_markers,
        }
    }

    pub async fn start(&self, services: Arc<AppServices>) {
        let settings = services.state.settings.read().clone();
        let mut current = settings.clone();
        current.ide_integration_enabled = false;
        current.agent_hooks_enabled = false;
        (self.reconcile)(services, current, settings).await;
    }

    pub fn stop(&self, services: &AppServices) {
        Self::stop_services(services);
    }

    pub(crate) fn stop_services(services: &AppServices) {
        crate::agent_hooks::stop(services);
        crate::ide_server::stop(services);
    }
}

#[cfg(test)]
#[path = "application-ports-tests.rs"]
mod tests;
