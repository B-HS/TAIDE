use std::sync::Arc;

use futures_util::future::BoxFuture;
use taide_model::settings::Settings;
use taide_runtime::AppServices;

pub type Reconcile =
    Arc<dyn Fn(Arc<AppServices>, Settings, Settings) -> BoxFuture<'static, ()> + Send + Sync>;

type Toggle = Arc<dyn Fn(Arc<AppServices>, bool, bool) -> BoxFuture<'static, ()> + Send + Sync>;

pub struct Integrations {
    ide: Toggle,
    hooks: Toggle,
}

impl Integrations {
    pub fn new(ide: Arc<crate::ide_server::Ports>) -> Self {
        Self {
            ide: Arc::new(move |services, current, updated| {
                Box::pin(crate::ide_server::apply_toggle(
                    services,
                    ide.clone(),
                    current,
                    updated,
                ))
            }),
            hooks: Arc::new(|services, current, updated| {
                Box::pin(crate::agent_hooks::apply_toggle(services, current, updated))
            }),
        }
    }

    pub fn reconcile(self: Arc<Self>) -> Reconcile {
        Arc::new(move |services, current, updated| {
            let integrations = self.clone();
            Box::pin(async move {
                (integrations.ide)(
                    services.clone(),
                    current.ide_integration_enabled,
                    updated.ide_integration_enabled,
                )
                .await;
                (integrations.hooks)(
                    services,
                    current.agent_hooks_enabled,
                    updated.agent_hooks_enabled,
                )
                .await;
            })
        })
    }
}

#[cfg(test)]
#[path = "settings-integrations-tests.rs"]
mod tests;
