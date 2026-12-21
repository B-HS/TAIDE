use std::{
    future::poll_fn,
    sync::{
        Condvar, Mutex,
        atomic::{AtomicBool, AtomicUsize, Ordering},
    },
    task::Poll,
    time::Duration,
};
use taide_model::{
    app_event::AppEvent, ids::ProjectId, paths::AppPaths, project::Project,
    system::SystemUsageProcessKind,
};
use taide_runtime::{AppState, EventSink};
use taide_system::service::ProcessRecord;
use tokio::sync::Notify;

use super::*;

const DEADLINE: Duration = Duration::from_secs(3);
const ROOT_PID: u32 = 4000;
const CHILD_PID: u32 = ROOT_PID + 1;
const GRANDCHILD_PID: u32 = CHILD_PID + 1;
const UNRELATED_PID: u32 = GRANDCHILD_PID + 1;
const MEMORY: u64 = 1024 * 1024;
const CPU: f64 = 42.5;
const CPU_COUNT: usize = 4;
const CPU_RAW: f32 = 200.0;
const CPU_EXPECTED: f64 = 50.0;
const DOMAIN_LABEL_PROVIDERS: usize = 3;

struct Sink;
impl EventSink for Sink {
    fn publish(&self, _: AppEvent) {}
}

struct Silent;
impl EventSink for Silent {
    fn publish(&self, event: AppEvent) {
        panic!("system usage collection unexpectedly published {event:?}");
    }
}

struct Recorded {
    gate: Mutex<bool>,
    released: Condvar,
    started: Notify,
    reads: AtomicUsize,
    trace: Mutex<Vec<&'static str>>,
}

impl Recorded {
    fn new(is_open: bool) -> Arc<Self> {
        Arc::new(Self {
            gate: Mutex::new(is_open),
            released: Condvar::new(),
            started: Notify::new(),
            reads: AtomicUsize::new(0),
            trace: Mutex::new(Vec::new()),
        })
    }

    fn record(&self, name: &'static str) {
        self.trace.lock().unwrap().push(name);
    }

    fn read(&self, name: &'static str) {
        self.record(name);
        self.reads.fetch_add(1, Ordering::AcqRel);
        self.started.notify_one();
        let mut open = self.gate.lock().unwrap();
        while !*open {
            open = self.released.wait(open).unwrap();
        }
    }

    fn release(&self) {
        *self.gate.lock().unwrap() = true;
        self.released.notify_all();
    }

    fn ports(self: &Arc<Self>) -> Ports {
        let root = self.clone();
        let cpu = self.clone();
        let label_providers = [
            (SystemUsageProcessKind::Terminal, "terminal"),
            (SystemUsageProcessKind::Agent, "agent"),
            (SystemUsageProcessKind::Lsp, "lsp"),
        ]
        .into_iter()
        .map(|(kind, name)| {
            let recorded = self.clone();
            let provider: LabelProvider = Arc::new(move |_| {
                recorded.record(name);
                UsageLabels::from([(CHILD_PID, (kind, name.into()))])
            });
            provider
        })
        .collect();
        Ports {
            usage: self.clone(),
            root_pid: Arc::new(move || {
                root.record("root");
                Ok(ROOT_PID)
            }),
            cpu_count: Arc::new(move || {
                cpu.record("cpu");
                CPU_COUNT
            }),
            label_providers,
        }
    }
}

struct ReleaseRecorded(Arc<Recorded>);
impl Drop for ReleaseRecorded {
    fn drop(&mut self) {
        self.0.release();
    }
}

impl UsageProvider for Recorded {
    fn collect_app_usage(&self) -> AppResult<SystemUsage> {
        self.read("app");
        Ok(SystemUsage {
            cpu_percent: None,
            memory_bytes: MEMORY as f64,
        })
    }

    fn refresh_process_records(&self) -> Vec<ProcessRecord> {
        self.read("records");
        vec![
            process(ROOT_PID, None, "synthetic-app", MEMORY, false),
            process(CHILD_PID, Some(ROOT_PID), "bash", MEMORY * 4, true),
            process(GRANDCHILD_PID, Some(CHILD_PID), "gopls", MEMORY * 2, true),
            process(UNRELATED_PID, None, "unrelated", MEMORY * 8, true),
        ]
    }
}

fn process(
    pid: u32,
    parent_pid: Option<u32>,
    name: &str,
    memory: u64,
    has_previous_cpu_sample: bool,
) -> ProcessRecord {
    ProcessRecord {
        pid,
        parent_pid,
        name: name.into(),
        cpu_usage: CPU_RAW,
        memory,
        has_previous_cpu_sample,
    }
}

fn recorded_services() -> Arc<AppServices> {
    let project = ProjectId::new();
    let state = AppState::new(AppPaths::new(
        std::env::temp_dir().join(format!("taide-native-usage-breakdown-{project}")),
    ));
    state.projects.write().insert(
        project.clone(),
        Project {
            id: project,
            root: "/synthetic/usage".into(),
            name: "synthetic usage".into(),
            capabilities: Vec::new(),
            root_missing: false,
            last_opened_at: 0.0,
            display: Default::default(),
        },
    );
    crate::bootstrap::services(
        state,
        TaskSupervisor::new(tokio::runtime::Handle::current()),
        Arc::new(Silent),
    )
}

async fn assert_cancelled_waiter_reclaims_worker<T: std::fmt::Debug>(
    services: &AppServices,
    recorded: &Recorded,
    request: impl Future<Output = AppResult<T>>,
) {
    let mut request = Box::pin(request);
    tokio::time::timeout(DEADLINE, async {
        tokio::select! {
            result = &mut request => panic!("blocking sample must wait: {result:?}"),
            () = recorded.started.notified() => {}
        }
    })
    .await
    .unwrap();
    drop(request);
    assert_eq!(services.tasks.tracked_count(), 1);
    let mut shutdown = Box::pin(services.tasks.shutdown());
    assert!(poll_fn(|context| Poll::Ready(shutdown.as_mut().poll(context).is_pending())).await);
    assert_eq!(services.tasks.tracked_count(), 1);
    recorded.release();
    tokio::time::timeout(DEADLINE, shutdown).await.unwrap();
    assert_eq!(services.tasks.tracked_count(), 0);
    assert_eq!(recorded.reads.load(Ordering::Acquire), 1);
}

struct Samples {
    gate: Mutex<bool>,
    released: Condvar,
    started: Notify,
    usage_calls: AtomicUsize,
    detail_calls: AtomicUsize,
    fail: AtomicBool,
}

impl Samples {
    fn release(&self) {
        *self.gate.lock().unwrap() = true;
        self.released.notify_all();
    }
}
struct Release(Arc<Samples>);
impl Drop for Release {
    fn drop(&mut self) {
        self.0.release();
    }
}

impl UsageProvider for Samples {
    fn collect_app_usage(&self) -> AppResult<SystemUsage> {
        let call = self.usage_calls.fetch_add(1, Ordering::SeqCst);
        self.started.notify_one();
        let mut open = self.gate.lock().unwrap();
        while !*open {
            open = self.released.wait(open).unwrap();
        }
        if self.fail.load(Ordering::SeqCst) {
            return Err(AppError::Internal("synthetic sampling error".into()));
        }
        Ok(SystemUsage {
            cpu_percent: (call > 0).then_some(CPU),
            memory_bytes: MEMORY as f64,
        })
    }
    fn refresh_process_records(&self) -> Vec<ProcessRecord> {
        self.detail_calls.fetch_add(1, Ordering::SeqCst);
        vec![
            ProcessRecord {
                pid: ROOT_PID,
                parent_pid: None,
                name: "synthetic app".into(),
                cpu_usage: 0.0,
                memory: MEMORY,
                has_previous_cpu_sample: false,
            },
            ProcessRecord {
                pid: CHILD_PID,
                parent_pid: Some(ROOT_PID),
                name: "synthetic child".into(),
                cpu_usage: 100.0,
                memory: MEMORY * 2,
                has_previous_cpu_sample: true,
            },
        ]
    }
}

async fn settle(
    sampler: &mut Sampler,
    services: &Arc<AppServices>,
    context: &egui::Context,
    visible: bool,
    now: Instant,
) {
    tokio::time::timeout(DEADLINE, async {
        loop {
            sampler.tick(services, context, visible, now);
            if sampler.summary.pending.is_none() && sampler.detail.pending.is_none() {
                break;
            }
            crate::idle_step::idle_async(context).await;
        }
    })
    .await
    .unwrap();
}

fn foreground(context: &egui::Context, focused: bool) {
    let mut output = context.run_ui(
        egui::RawInput {
            focused,
            ..Default::default()
        },
        |_| {},
    );
    output.textures_delta.clear();
}

#[tokio::test]
async fn system_usage는_실제감독수집기를_비차단_단일요청_주기_숨김과_종료수명으로_연결한다() {
    let state = AppState::new(AppPaths::new(
        std::env::temp_dir().join(format!("taide-native-usage-{}", ProjectId::new())),
    ));
    let services = crate::bootstrap::services(
        state,
        TaskSupervisor::new(tokio::runtime::Handle::current()),
        Arc::new(Sink),
    );
    let samples = Arc::new(Samples {
        gate: Mutex::new(false),
        released: Condvar::new(),
        started: Notify::new(),
        usage_calls: AtomicUsize::new(0),
        detail_calls: AtomicUsize::new(0),
        fail: AtomicBool::new(false),
    });
    let _release = Release(samples.clone());
    let ports = Ports {
        usage: samples.clone(),
        root_pid: Arc::new(|| Ok(ROOT_PID)),
        cpu_count: Arc::new(|| 2),
        label_providers: vec![Arc::new(|_| {
            UsageLabels::from([(
                CHILD_PID,
                (
                    SystemUsageProcessKind::Lsp,
                    "Synthetic LSP · Project".into(),
                ),
            )])
        })],
    };
    let mut sampler = Sampler::new(ports);
    let context = egui::Context::default();
    foreground(&context, false);
    let now = Instant::now();
    sampler.tick(&services, &context, true, now);
    tokio::time::timeout(DEADLINE, samples.started.notified())
        .await
        .unwrap();
    assert!(sampler.summary.pending.is_some());
    assert!(sampler.summary().is_none());
    sampler.tick(&services, &context, false, now);
    sampler.tick(&services, &context, true, now);
    sampler.detail_open = true;
    sampler.tick(&services, &context, false, now);
    tokio::time::timeout(DEADLINE, async {
        while sampler.detail.data.is_none() {
            sampler.tick(&services, &context, false, now);
            crate::idle_step::idle_async(&context).await;
        }
    })
    .await
    .unwrap();
    assert_eq!(samples.usage_calls.load(Ordering::SeqCst), 1);
    assert_eq!(samples.detail_calls.load(Ordering::SeqCst), 1);
    let rows = sampler.processes();
    assert_eq!(rows.len(), 2);
    assert_eq!(rows[0].pid, CHILD_PID);
    assert_eq!(rows[0].label, "Synthetic LSP · Project");
    assert_eq!(rows[0].kind, SystemUsageProcessKind::Lsp);
    assert_eq!(rows[0].cpu_percent, Some(50.0));
    assert_eq!(rows[1].cpu_percent, None);
    assert_eq!(rows[1].label, "TAIDE");
    sampler.detail_open = false;
    sampler.tick(&services, &context, false, now);
    assert!(sampler.processes().is_empty());
    samples.release();
    settle(&mut sampler, &services, &context, false, now).await;
    assert!(sampler.summary.data.is_none());
    sampler.tick(&services, &context, true, now);
    settle(&mut sampler, &services, &context, true, now).await;
    assert_eq!(samples.usage_calls.load(Ordering::SeqCst), 2);
    assert_eq!(sampler.summary().unwrap().cpu_percent, Some(CPU));
    sampler.tick(&services, &context, false, now);
    assert!(sampler.summary().is_none());
    assert!(sampler.summary.data.is_some());
    sampler.tick(&services, &context, true, now);
    assert!(sampler.summary().is_some());
    settle(&mut sampler, &services, &context, true, now).await;
    let due = now + POLL_INTERVAL;
    sampler.tick(&services, &context, true, due);
    assert_eq!(samples.usage_calls.load(Ordering::SeqCst), 3);
    foreground(&context, true);
    sampler.tick(&services, &context, true, due - Duration::from_millis(1));
    assert!(sampler.summary.pending.is_none());
    samples.fail.store(true, Ordering::SeqCst);
    sampler.tick(&services, &context, true, due);
    settle(&mut sampler, &services, &context, true, due).await;
    assert_eq!(samples.usage_calls.load(Ordering::SeqCst), 4);
    assert_eq!(sampler.summary().unwrap().cpu_percent, Some(CPU));
    sampler.tick(&services, &context, true, due);
    assert!(sampler.summary.pending.is_none());
    *samples.gate.lock().unwrap() = false;
    sampler.tick(&services, &context, true, due + POLL_INTERVAL);
    tokio::time::timeout(DEADLINE, async {
        while samples.usage_calls.load(Ordering::SeqCst) != 5 {
            crate::idle_step::idle_async(&context).await;
        }
    })
    .await
    .unwrap();
    services.state.begin_shutdown();
    sampler.tick(&services, &context, true, due + POLL_INTERVAL);
    assert!(sampler.summary().is_none());
    samples.release();
    drop(sampler);
    tokio::time::timeout(DEADLINE, services.tasks.shutdown())
        .await
        .unwrap();
    assert_eq!(services.tasks.tracked_count(), 0);
    let owner = Arc::downgrade(&services);
    drop(services);
    assert!(owner.upgrade().is_none());
}

#[test]
fn system_usage_zen_unmount는_캐시와_modal을_비우고_같은_pending을_복제하지_않는다() {
    let provider = Arc::new(Samples {
        gate: Mutex::new(true),
        released: Condvar::new(),
        started: Notify::new(),
        usage_calls: AtomicUsize::new(0),
        detail_calls: AtomicUsize::new(0),
        fail: AtomicBool::new(false),
    });
    let mut sampler = Sampler::new(Ports {
        usage: provider.clone(),
        root_pid: Arc::new(|| Ok(ROOT_PID)),
        cpu_count: Arc::new(|| 1),
        label_providers: Vec::new(),
    });
    let now = Instant::now();
    sampler.summary.gate(true, now);
    sampler.summary.data = Some(SystemUsage {
        cpu_percent: Some(CPU),
        memory_bytes: MEMORY as f64,
    });
    sampler.detail_open = true;
    sampler.detail.gate(true, now);
    sampler.detail.data = Some(Vec::new());
    let (sender, receiver) = oneshot::channel();
    sampler.summary.pending = Some(Pending {
        generation: sampler.summary.generation.clone(),
        receiver,
    });
    sampler.unmount(now);
    assert!(sampler.summary().is_none());
    assert!(sampler.summary.data.is_none());
    assert!(sampler.detail.data.is_none());
    assert!(!sampler.detail_open);
    assert!(sampler.summary.pending.is_some());
    sampler.summary.gate(true, now);
    sender
        .send(Ok(SystemUsage {
            cpu_percent: Some(CPU),
            memory_bytes: MEMORY as f64,
        }))
        .unwrap();
    sampler.summary.poll(now);
    assert!(sampler.summary().is_none());
    assert!(sampler.summary.pending.is_none());
    assert!(sampler.summary.initial);
    assert_eq!(provider.usage_calls.load(Ordering::SeqCst), 0);
}

#[tokio::test]
async fn 사용량_수집은_첫_sample_cpu_null과_라벨_provider_순서와_분류를_보존하고_감독_종료뒤_수집하지_않는다()
 {
    let services = recorded_services();
    let recorded = Recorded::new(true);
    let ports = Arc::new(recorded.ports());
    services.state.begin_shutdown();
    assert_eq!(
        collect_usage(&services, ports.clone()).await.unwrap(),
        SystemUsage {
            cpu_percent: None,
            memory_bytes: MEMORY as f64,
        }
    );
    recorded.trace.lock().unwrap().clear();
    let rows = collect_breakdown(&services, ports.clone()).await.unwrap();
    assert_eq!(
        *recorded.trace.lock().unwrap(),
        ["root", "terminal", "agent", "lsp", "cpu", "records"]
    );
    assert_eq!(rows.len(), 3);
    assert_eq!(
        rows[0],
        SystemUsageProcess {
            pid: CHILD_PID,
            kind: SystemUsageProcessKind::Lsp,
            label: "lsp".into(),
            cpu_percent: Some(CPU_EXPECTED),
            memory_bytes: (MEMORY * 4) as f64,
        }
    );
    assert_eq!(rows[1].kind, SystemUsageProcessKind::Lsp);
    assert_eq!(rows[1].label, "gopls");
    assert_eq!(rows[2].kind, SystemUsageProcessKind::App);
    assert_eq!(rows[2].label, "TAIDE");
    assert_eq!(rows[2].cpu_percent, None);
    assert!(!rows.iter().any(|row| row.pid == UNRELATED_PID));
    services.tasks.stop_all();
    let reads = recorded.reads.load(Ordering::Acquire);
    assert!(matches!(
        collect_usage(&services, ports.clone()).await,
        Err(AppError::Forbidden(_))
    ));
    assert!(matches!(
        collect_breakdown(&services, ports).await,
        Err(AppError::Forbidden(_))
    ));
    assert_eq!(recorded.reads.load(Ordering::Acquire), reads);
    tokio::time::timeout(DEADLINE, services.tasks.shutdown())
        .await
        .unwrap();
    assert_eq!(services.tasks.tracked_count(), 0);
}

#[tokio::test]
async fn 사용량_수집은_취소된_waiter_뒤에도_시작된_blocking_worker를_회수한다() {
    let services = recorded_services();
    let recorded = Recorded::new(false);
    let _release = ReleaseRecorded(recorded.clone());
    let ports = Arc::new(recorded.ports());
    assert_cancelled_waiter_reclaims_worker(&services, &recorded, collect_usage(&services, ports))
        .await;
    let services = recorded_services();
    let recorded = Recorded::new(false);
    let _release = ReleaseRecorded(recorded.clone());
    let ports = Arc::new(recorded.ports());
    assert_cancelled_waiter_reclaims_worker(
        &services,
        &recorded,
        collect_breakdown(&services, ports),
    )
    .await;
}

#[tokio::test]
async fn 상세_수집은_pid_실패를_전파하고_provider를_부르지_않으며_실제_라벨_provider_3개는_빈_결과를_준다()
 {
    let services = recorded_services();
    let recorded = Recorded::new(true);
    let mut ports = recorded.ports();
    ports.root_pid = Arc::new(|| Err(AppError::Internal("synthetic pid failure".into())));
    let error = collect_breakdown(&services, Arc::new(ports))
        .await
        .unwrap_err();
    assert!(matches!(error, AppError::Internal(message) if message == "synthetic pid failure"));
    assert!(recorded.trace.lock().unwrap().is_empty());
    assert_eq!(services.tasks.tracked_count(), 0);
    let production = Ports::new(&services, domain_label_providers());
    assert_eq!(production.label_providers.len(), DOMAIN_LABEL_PROVIDERS);
    for provider in &production.label_providers {
        assert!(provider(&services).is_empty());
    }
    assert_eq!(recorded.reads.load(Ordering::Acquire), 0);
    tokio::time::timeout(DEADLINE, services.tasks.shutdown())
        .await
        .unwrap();
    assert_eq!(services.tasks.tracked_count(), 0);
}
