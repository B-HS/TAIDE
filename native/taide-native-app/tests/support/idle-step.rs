use eframe::egui;
use std::time::Duration;

#[path = "idle-step-async.rs"]
mod asynchronous;

pub(crate) use asynchronous::idle_async;
use asynchronous::{IDLE_STEP_LIMIT, signal};

pub(crate) fn idle<'a>(context: impl Into<Option<&'a egui::Context>>) {
    idle_within(context.into(), IDLE_STEP_LIMIT);
}

fn idle_within(context: Option<&egui::Context>, limit: Duration) -> bool {
    let has_rested = signal(context).is_some_and(|signal| signal.rest_within(limit));
    if !has_rested {
        std::thread::yield_now();
    }
    has_rested
}

#[cfg(test)]
#[path = "idle-step-tests.rs"]
mod tests;
