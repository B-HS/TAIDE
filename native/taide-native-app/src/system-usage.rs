use std::{
    collections::HashMap,
    future::Future,
    sync::Arc,
    time::{Duration, Instant},
};

use eframe::egui;
use taide_model::{
    error::{AppError, AppResult},
    system::{SystemUsage, SystemUsageProcess, SystemUsageProcessKind},
};
use taide_runtime::{AppServices, TaskSupervisor};
use taide_system::service::{self, ProcessRecord};
use taide_system::store::SystemUsageStore;
use tokio::sync::oneshot;

const POLL_INTERVAL: Duration = Duration::from_secs(3);
const FALLBACK_CPU_COUNT: usize = 1;
const APP_PROCESS_LABEL: &str = "TAIDE";

pub type UsageLabels = HashMap<u32, (SystemUsageProcessKind, String)>;
pub type LabelProvider = Arc<dyn Fn(&AppServices) -> UsageLabels + Send + Sync>;

pub trait UsageProvider: Send + Sync {
    fn collect_app_usage(&self) -> AppResult<SystemUsage>;
    fn refresh_process_records(&self) -> Vec<ProcessRecord>;
}

impl UsageProvider for SystemUsageStore {
    fn collect_app_usage(&self) -> AppResult<SystemUsage> {
        SystemUsageStore::collect_app_usage(self)
    }

    fn refresh_process_records(&self) -> Vec<ProcessRecord> {
        SystemUsageStore::refresh_process_records(self)
    }
}

pub struct Ports {
    pub usage: Arc<dyn UsageProvider>,
    pub root_pid: Arc<dyn Fn() -> AppResult<u32> + Send + Sync>,
    pub cpu_count: Arc<dyn Fn() -> usize + Send + Sync>,
    pub label_providers: Vec<LabelProvider>,
}

impl Ports {
    pub fn new(services: &AppServices, label_providers: Vec<LabelProvider>) -> Self {
        Self {
            usage: Arc::new(services.system_usage.clone()),
            root_pid: Arc::new(taide_system::store::current_pid),
            cpu_count: Arc::new(|| {
                std::thread::available_parallelism()
                    .map(|count| count.get())
                    .unwrap_or(FALLBACK_CPU_COUNT)
            }),
            label_providers,
        }
    }
}

pub fn domain_label_providers() -> Vec<LabelProvider> {
    vec![
        Arc::new(|services| {
            let projects = services.state.projects.read();
            let mut labels = UsageLabels::new();
            for (id, project) in projects.iter() {
                for (_, pid) in services.terminal.foreground_pids(id) {
                    labels.insert(
                        pid,
                        (SystemUsageProcessKind::Terminal, project.name.clone()),
                    );
                }
            }
            labels
        }),
        Arc::new(|services| {
            let projects = services.state.projects.read();
            let mut labels = UsageLabels::new();
            for (id, project) in projects.iter() {
                for agent in services.agents.agents_for(id) {
                    labels.insert(
                        agent.pid,
                        (
                            SystemUsageProcessKind::Agent,
                            format!("{} · {}", agent.name, project.name),
                        ),
                    );
                }
            }
            labels
        }),
        Arc::new(|services| {
            let server_pids = services.lsp.server_pids();
            let projects = services.state.projects.read();
            let mut labels = UsageLabels::new();
            for (project_id, server_name, pid) in server_pids {
                let label = projects
                    .get(&project_id)
                    .map(|project| format!("{server_name} · {}", project.name))
                    .unwrap_or(server_name);
                labels.insert(pid, (SystemUsageProcessKind::Lsp, label));
            }
            labels
        }),
    ]
}

async fn collect_usage(services: &AppServices, ports: Arc<Ports>) -> AppResult<SystemUsage> {
    services
        .tasks
        .run_blocking_result("system-usage-get", move || ports.usage.collect_app_usage())
        .await
}

async fn collect_breakdown(
    services: &AppServices,
    ports: Arc<Ports>,
) -> AppResult<Vec<SystemUsageProcess>> {
    let _operation = services
        .tasks
        .begin_operation("system-usage-breakdown")
        .ok_or_else(|| AppError::Forbidden("task supervisor is shutting down".into()))?;
    let root_pid = (ports.root_pid)()?;
    let mut labels = UsageLabels::new();
    for provider in &ports.label_providers {
        labels.extend(provider(services));
    }
    let cpu_count = (ports.cpu_count)();
    let records = services
        .tasks
        .run_blocking_result("system-usage-breakdown", move || {
            Ok(ports.usage.refresh_process_records())
        })
        .await?;
    Ok(service::build_usage_processes(
        &records,
        root_pid,
        APP_PROCESS_LABEL,
        &labels,
        cpu_count,
    ))
}

struct Pending<T> {
    generation: Arc<()>,
    receiver: oneshot::Receiver<AppResult<T>>,
}

struct Query<T> {
    enabled: bool,
    generation: Arc<()>,
    data: Option<T>,
    pending: Option<Pending<T>>,
    due: Instant,
    initial: bool,
    retain_disabled: bool,
}

impl<T: Send + 'static> Query<T> {
    fn new(retain_disabled: bool) -> Self {
        Self {
            enabled: false,
            generation: Arc::new(()),
            data: None,
            pending: None,
            due: Instant::now(),
            initial: false,
            retain_disabled,
        }
    }

    fn gate(&mut self, enabled: bool, now: Instant) {
        if self.enabled == enabled {
            return;
        }
        self.enabled = enabled;
        self.generation = Arc::new(());
        self.initial = enabled;
        self.due = now;
        if !enabled && !self.retain_disabled {
            self.data = None;
        }
    }

    fn poll(&mut self, now: Instant) {
        let Some(pending) = self.pending.as_mut() else {
            return;
        };
        let result = match pending.receiver.try_recv() {
            Ok(result) => result,
            Err(oneshot::error::TryRecvError::Empty) => return,
            Err(oneshot::error::TryRecvError::Closed) => {
                Err(AppError::Forbidden("system usage worker stopped".into()))
            }
        };
        let current = self.enabled && Arc::ptr_eq(&self.generation, &pending.generation);
        self.pending = None;
        if !current {
            return;
        }
        self.due = now + POLL_INTERVAL;
        match result {
            Ok(data) => self.data = Some(data),
            Err(error) => {
                log::warn!("native system usage refresh failed: {:?}", error.kind())
            }
        }
    }

    fn request(
        &mut self,
        tasks: &TaskSupervisor,
        context: &egui::Context,
        now: Instant,
        foreground: bool,
        work: impl Future<Output = AppResult<T>> + Send + 'static,
    ) {
        if !self.enabled || self.pending.is_some() || (!self.initial && !foreground) {
            return;
        }
        if now < self.due {
            context.request_repaint_after(self.due.saturating_duration_since(now));
            return;
        }
        self.initial = false;
        let (sender, receiver) = oneshot::channel();
        let repaint = context.clone();
        if tasks.spawn_transient("native-system-usage", async move {
            drop(sender.send(work.await));
            repaint.request_repaint();
        }) {
            self.pending = Some(Pending {
                generation: self.generation.clone(),
                receiver,
            });
        } else {
            self.due = now + POLL_INTERVAL;
        }
    }
}

pub(crate) struct Sampler {
    ports: Arc<Ports>,
    summary: Query<SystemUsage>,
    detail: Query<Vec<SystemUsageProcess>>,
    pub(crate) detail_open: bool,
}

impl Sampler {
    pub(crate) fn new(ports: Ports) -> Self {
        Self {
            ports: Arc::new(ports),
            summary: Query::new(true),
            detail: Query::new(false),
            detail_open: false,
        }
    }

    pub(crate) fn tick(
        &mut self,
        services: &Arc<AppServices>,
        context: &egui::Context,
        visible: bool,
        now: Instant,
    ) {
        let stopping = services.state.is_shutting_down();
        if stopping {
            self.detail_open = false;
        }
        self.summary.gate(visible && !stopping, now);
        self.detail.gate(self.detail_open && !stopping, now);
        self.summary.poll(now);
        self.detail.poll(now);
        if stopping {
            return;
        }
        let foreground = context.input(|input| input.raw.focused);
        let summary_services = services.clone();
        let summary_ports = self.ports.clone();
        self.summary
            .request(&services.tasks, context, now, foreground, async move {
                collect_usage(&summary_services, summary_ports).await
            });
        let detail_services = services.clone();
        let detail_ports = self.ports.clone();
        self.detail
            .request(&services.tasks, context, now, foreground, async move {
                collect_breakdown(&detail_services, detail_ports).await
            });
    }

    pub(crate) fn unmount(&mut self, now: Instant) {
        self.summary.gate(false, now);
        self.summary.data = None;
        self.detail.gate(false, now);
        self.detail_open = false;
    }

    pub(crate) fn summary(&self) -> Option<&SystemUsage> {
        self.summary
            .enabled
            .then_some(self.summary.data.as_ref())
            .flatten()
    }

    pub(crate) fn processes(&self) -> &[SystemUsageProcess] {
        self.detail.data.as_deref().unwrap_or_default()
    }
}

#[cfg(test)]
#[path = "system-usage-tests.rs"]
mod tests;
