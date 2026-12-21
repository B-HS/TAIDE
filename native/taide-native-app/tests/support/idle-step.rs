use eframe::egui;
use std::sync::{Arc, Condvar, Mutex};
use std::time::{Duration, Instant};

pub(crate) const IDLE_STEP_LIMIT: Duration = Duration::from_millis(10);
const IDLE_STEP_SLICE: Duration = Duration::from_micros(100);
const REPAINT_SIGNAL: &str = "taide-test-idle-step";

#[derive(Default)]
struct RepaintSignal {
    earliest: Mutex<Option<Instant>>,
    changed: Condvar,
}

impl RepaintSignal {
    fn record(&self, delay: Duration) {
        let Some(at) = Instant::now().checked_add(delay) else {
            return;
        };
        let mut earliest = self.earliest.lock().unwrap();
        if earliest.is_some_and(|earliest| earliest <= at) {
            return;
        }
        *earliest = Some(at);
        drop(earliest);
        self.changed.notify_all();
    }

    fn rest_within(&self, limit: Duration) -> bool {
        let limit = Instant::now() + limit;
        let mut earliest = self.earliest.lock().unwrap();
        let mut has_rested = false;
        while let Some(left) = remaining(*earliest, limit) {
            earliest = self
                .changed
                .wait_timeout(earliest, left.min(IDLE_STEP_SLICE))
                .unwrap()
                .0;
            has_rested = true;
        }
        *earliest = None;
        has_rested
    }
}

fn remaining(earliest: Option<Instant>, limit: Instant) -> Option<Duration> {
    earliest
        .map_or(limit, |at| at.min(limit))
        .checked_duration_since(Instant::now())
        .filter(|left| !left.is_zero())
}

fn installed(context: &egui::Context) -> Option<Arc<RepaintSignal>> {
    let id = egui::Id::new(REPAINT_SIGNAL);
    if let Some(signal) = context.data(|data| data.get_temp::<Arc<RepaintSignal>>(id)) {
        return Some(signal);
    }
    let signal = Arc::new(RepaintSignal::default());
    context.data_mut(|data| data.insert_temp(id, signal.clone()));
    let recorder = signal.clone();
    context.set_request_repaint_callback(move |info| recorder.record(info.delay));
    None
}

pub(crate) fn idle<'a>(context: impl Into<Option<&'a egui::Context>>) {
    idle_within(context.into(), IDLE_STEP_LIMIT);
}

pub(crate) async fn idle_async<'a>(context: impl Into<Option<&'a egui::Context>>) {
    idle_async_within(context.into(), IDLE_STEP_LIMIT).await;
}

fn signal(context: Option<&egui::Context>) -> Option<Arc<RepaintSignal>> {
    context.map_or_else(|| Some(Arc::default()), installed)
}

fn idle_within(context: Option<&egui::Context>, limit: Duration) -> bool {
    let has_rested = signal(context).is_some_and(|signal| signal.rest_within(limit));
    if !has_rested {
        std::thread::yield_now();
    }
    has_rested
}

async fn idle_async_within(context: Option<&egui::Context>, limit: Duration) {
    let has_rested = match signal(context) {
        Some(signal) => tokio::task::spawn_blocking(move || signal.rest_within(limit))
            .await
            .unwrap_or_default(),
        None => false,
    };
    if !has_rested {
        tokio::task::yield_now().await;
    }
}

#[cfg(test)]
#[path = "idle-step-tests.rs"]
mod tests;
