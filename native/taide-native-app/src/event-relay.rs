use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
};

use taide_git::store::GitStore;
use taide_model::app_event::AppEvent;
use taide_runtime::EventSink;

pub struct GitEvents {
    store: GitStore,
    enabled: AtomicBool,
}

impl GitEvents {
    pub fn new(store: GitStore) -> Self {
        Self {
            store,
            enabled: AtomicBool::new(false),
        }
    }

    pub fn activate(&self) {
        self.enabled.store(true, Ordering::Release);
    }

    fn record(&self, event: &AppEvent) {
        if !self.enabled.load(Ordering::Acquire) {
            return;
        }
        match event {
            AppEvent::FsChanged { project_id, .. }
            | AppEvent::GitStatusChanged { project_id }
            | AppEvent::GitRefsChanged { project_id } => self.store.invalidate_status(project_id),
            _ => {}
        }
    }
}

pub struct Relay {
    forward: Arc<dyn EventSink>,
    git: Arc<GitEvents>,
}

impl Relay {
    pub fn new(forward: Arc<dyn EventSink>, git: Arc<GitEvents>) -> Self {
        Self { forward, git }
    }
}

impl EventSink for Relay {
    fn publish(&self, event: AppEvent) {
        self.git.record(&event);
        self.forward.publish(event);
    }
}

#[cfg(test)]
#[path = "event-relay-tests.rs"]
mod tests;
