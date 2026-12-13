use std::collections::{HashMap, HashSet};
use std::path::Path;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, OnceLock};
use std::time::Instant;

use eframe::egui;
use taide_model::error::{AppError, AppResult};
use taide_model::ids::TabId;
use taide_model::layout::PaneNode;

/// Native-only output file under the data directory. Tauri never reads it.
pub const FILE_NAME: &str = "native-latency.json";
pub const FORMAT: &str = "taide-native-latency";
pub const FORMAT_VERSION: u64 = 1;
/// Width of one histogram bucket in microseconds. 16.7ms, 33.3ms and 50ms fall on bucket edges.
pub const BUCKET_WIDTH_US: u64 = 100;
/// Number of fixed buckets; samples at or above `BUCKET_WIDTH_US * BUCKET_COUNT` go to overflow.
pub const BUCKET_COUNT: usize = 1_000;
const PERMILLE: u64 = 1_000;
const QUANTILES: [(&str, u64); 3] = [("p50_us", 500), ("p95_us", 950), ("p99_us", 990)];
const NONE: u64 = u64::MAX;
const TERMINAL_PENDING_TIMEOUT_US: u64 = 5_000_000;
const METRIC_COUNT: usize = Metric::ALL.len();
const COUNTER_COUNT: usize = Counter::ALL.len();

/// A latency metric recorded into its own fixed histogram.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Metric {
    KeypressPaint,
    ScrollFrame,
    LspResponsePaint,
    TerminalInputPaint,
}

impl Metric {
    pub const ALL: [Metric; 4] = [
        Metric::KeypressPaint,
        Metric::ScrollFrame,
        Metric::LspResponsePaint,
        Metric::TerminalInputPaint,
    ];

    /// Stable name written to [`FILE_NAME`].
    pub const fn name(self) -> &'static str {
        match self {
            Metric::KeypressPaint => "keypress_to_paint",
            Metric::ScrollFrame => "scroll_frame",
            Metric::LspResponsePaint => "lsp_response_to_paint",
            Metric::TerminalInputPaint => "terminal_input_to_paint",
        }
    }

    const fn index(self) -> usize {
        self as usize
    }
}

/// A running total recorded next to the histograms.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Counter {
    HiddenPaneRepaintRequests,
}

impl Counter {
    pub const ALL: [Counter; 1] = [Counter::HiddenPaneRepaintRequests];

    /// Stable name written to [`FILE_NAME`].
    pub const fn name(self) -> &'static str {
        match self {
            Counter::HiddenPaneRepaintRequests => "hidden_pane_repaint_requests",
        }
    }

    const fn index(self) -> usize {
        self as usize
    }
}

/// Fixed-size histogram of microsecond samples. Recording is a few relaxed atomic adds.
#[derive(Debug)]
pub struct Histogram {
    buckets: [AtomicU64; BUCKET_COUNT],
    overflow: AtomicU64,
    count: AtomicU64,
    max_us: AtomicU64,
}

impl Default for Histogram {
    fn default() -> Self {
        Self::new()
    }
}

impl Histogram {
    pub const fn new() -> Self {
        Self {
            buckets: [const { AtomicU64::new(0) }; BUCKET_COUNT],
            overflow: AtomicU64::new(0),
            count: AtomicU64::new(0),
            max_us: AtomicU64::new(0),
        }
    }

    pub fn record(&self, micros: u64) {
        let index = usize::try_from(micros / BUCKET_WIDTH_US).unwrap_or(usize::MAX);
        match self.buckets.get(index) {
            Some(bucket) => bucket.fetch_add(1, Ordering::Relaxed),
            None => self.overflow.fetch_add(1, Ordering::Relaxed),
        };
        self.count.fetch_add(1, Ordering::Relaxed);
        self.max_us.fetch_max(micros, Ordering::Relaxed);
    }

    pub fn count(&self) -> u64 {
        self.count.load(Ordering::Relaxed)
    }

    pub fn max_us(&self) -> u64 {
        self.max_us.load(Ordering::Relaxed)
    }

    pub fn overflow(&self) -> u64 {
        self.overflow.load(Ordering::Relaxed)
    }

    /// Nearest-rank percentile, reported as the upper edge of the bucket holding that rank and
    /// capped at the largest sample, so it never reads lower than the true value.
    pub fn percentile_us(&self, permille: u64) -> u64 {
        let count = self.count();
        if count == 0 {
            return 0;
        }
        let rank = count.saturating_mul(permille).div_ceil(PERMILLE).max(1);
        let max = self.max_us();
        let mut seen = 0_u64;
        for (index, bucket) in self.buckets.iter().enumerate() {
            seen = seen.saturating_add(bucket.load(Ordering::Relaxed));
            if seen >= rank {
                let upper = u64::try_from(index + 1).unwrap_or(u64::MAX);
                return upper.saturating_mul(BUCKET_WIDTH_US).min(max);
            }
        }
        max
    }

    fn to_json(&self, name: &str) -> serde_json::Value {
        let mut metric = serde_json::Map::new();
        metric.insert("name".into(), name.into());
        metric.insert("count".into(), self.count().into());
        for (key, permille) in QUANTILES {
            metric.insert(key.into(), self.percentile_us(permille).into());
        }
        metric.insert("max_us".into(), self.max_us().into());
        metric.insert("overflow".into(), self.overflow().into());
        let buckets = self
            .buckets
            .iter()
            .enumerate()
            .filter_map(|(index, bucket)| {
                let count = bucket.load(Ordering::Relaxed);
                let lower = u64::try_from(index).ok()?.checked_mul(BUCKET_WIDTH_US)?;
                (count > 0).then(|| {
                    serde_json::json!({
                        "lower_us": lower,
                        "upper_us": lower + BUCKET_WIDTH_US,
                        "count": count,
                    })
                })
            })
            .collect::<Vec<_>>();
        metric.insert("buckets".into(), buckets.into());
        metric.into()
    }
}

/// Cross-frame latency recorder behind the `TAIDE_PERF` gate.
///
/// The gate is fixed at construction. When it is off `origin` is `None`, so no method reads the
/// clock and nothing is written. When it is on, every record is a relaxed atomic operation on
/// fixed arrays: no lock, no allocation per sample. [`Recorder::write_to`] is the only file write.
#[derive(Debug)]
pub struct Recorder {
    origin: Option<Instant>,
    pending: [AtomicU64; METRIC_COUNT],
    reflected: [AtomicBool; METRIC_COUNT],
    claimed: [AtomicU64; METRIC_COUNT],
    terminal_echoed: AtomicU64,
    scroll_input: AtomicBool,
    scroll_draw_started_us: AtomicU64,
    key_revisions: AtomicU64,
    histograms: [Histogram; METRIC_COUNT],
    counters: [AtomicU64; COUNTER_COUNT],
}

impl Recorder {
    pub fn new(enabled: bool) -> Self {
        Self {
            origin: enabled.then(Instant::now),
            pending: [const { AtomicU64::new(NONE) }; METRIC_COUNT],
            reflected: [const { AtomicBool::new(false) }; METRIC_COUNT],
            claimed: [const { AtomicU64::new(NONE) }; METRIC_COUNT],
            terminal_echoed: AtomicU64::new(NONE),
            scroll_input: AtomicBool::new(false),
            scroll_draw_started_us: AtomicU64::new(NONE),
            key_revisions: AtomicU64::new(0),
            histograms: [const { Histogram::new() }; METRIC_COUNT],
            counters: [const { AtomicU64::new(0) }; COUNTER_COUNT],
        }
    }

    pub fn is_enabled(&self) -> bool {
        self.origin.is_some()
    }

    fn now_us(&self) -> Option<u64> {
        self.origin
            .map(|origin| u64::try_from(origin.elapsed().as_micros()).unwrap_or(NONE - 1))
    }

    /// Notes the arrival of an input or response; the earliest unresolved arrival is kept.
    pub fn arrive(&self, metric: Metric) {
        let Some(now) = self.now_us() else {
            return;
        };
        self.arrive_at(metric, now);
    }

    fn arrive_at(&self, metric: Metric, now: u64) {
        let _ = self.pending[metric.index()].compare_exchange(
            NONE,
            now,
            Ordering::Relaxed,
            Ordering::Relaxed,
        );
    }

    fn has_pending(&self, metric: Metric) -> bool {
        self.pending[metric.index()].load(Ordering::Relaxed) != NONE
    }

    /// Keypress arrival that remembers the document revisions seen when the key came in.
    /// `revisions` runs only for the first unresolved key.
    pub fn arrive_key(&self, revisions: impl FnOnce() -> u64) {
        if !self.is_enabled() || self.has_pending(Metric::KeypressPaint) {
            return;
        }
        let Some(now) = self.now_us() else {
            return;
        };
        self.key_revisions.store(revisions(), Ordering::Relaxed);
        self.arrive_at(Metric::KeypressPaint, now);
    }

    /// Marks the pending keypress reflected when the document revisions changed since it arrived.
    /// `revisions` runs only while a key is pending.
    pub fn reflect_key(&self, revisions: impl FnOnce() -> u64) {
        if !self.is_enabled()
            || !self.has_pending(Metric::KeypressPaint)
            || self.key_revisions.load(Ordering::Relaxed) == revisions()
        {
            return;
        }
        self.reflect(Metric::KeypressPaint);
    }

    /// Marks that the current frame applied the pending input of `metric`.
    pub fn reflect(&self, metric: Metric) {
        if !self.is_enabled() {
            return;
        }
        self.reflected[metric.index()].store(true, Ordering::Relaxed);
    }

    /// Notes terminal output that follows a pending terminal input, tied to that input's arrival so
    /// an echo of an input the timeout already dropped never claims a later one.
    pub fn terminal_echo(&self) {
        if !self.is_enabled() {
            return;
        }
        let arrived = self.pending[Metric::TerminalInputPaint.index()].load(Ordering::Relaxed);
        if arrived != NONE {
            self.terminal_echoed.store(arrived, Ordering::Relaxed);
        }
    }

    /// Marks the current frame as a scroll frame. Call it with input the widgets have not
    /// consumed yet: the raw input hook and the start of the frame.
    pub fn note_scroll(&self) {
        if !self.is_enabled() {
            return;
        }
        self.scroll_input.store(true, Ordering::Relaxed);
    }

    /// Starts timing the drawing of the current frame when it is a scroll frame. Call it at the
    /// start of the frame's drawing, after both [`Recorder::note_scroll`] points. Other frames and
    /// a recorder with the gate off never read the clock here.
    pub fn begin_draw(&self) {
        if !self.scroll_input.load(Ordering::Relaxed) {
            return;
        }
        let Some(now) = self.now_us() else {
            return;
        };
        self.begin_draw_at(now);
    }

    fn begin_draw_at(&self, now: u64) {
        if self.scroll_input.load(Ordering::Relaxed) {
            self.scroll_draw_started_us.store(now, Ordering::Relaxed);
        }
    }

    pub fn add(&self, counter: Counter, amount: u64) {
        if !self.is_enabled() {
            return;
        }
        self.counters[counter.index()].fetch_add(amount, Ordering::Relaxed);
    }

    /// Claims the LSP responses and terminal echoes that arrived before this frame began; later
    /// arrivals wait for the next frame. No clock read.
    pub fn begin_frame(&self) {
        if !self.is_enabled() {
            return;
        }
        self.claim(Metric::LspResponsePaint);
        let terminal = Metric::TerminalInputPaint.index();
        let echoed = self.terminal_echoed.swap(NONE, Ordering::Relaxed);
        if echoed != NONE
            && self.pending[terminal]
                .compare_exchange(echoed, NONE, Ordering::Relaxed, Ordering::Relaxed)
                .is_ok()
        {
            self.claimed[terminal].fetch_min(echoed, Ordering::Relaxed);
        }
    }

    fn claim(&self, metric: Metric) {
        let arrived = self.pending[metric.index()].swap(NONE, Ordering::Relaxed);
        self.claimed[metric.index()].fetch_min(arrived, Ordering::Relaxed);
    }

    /// Resolves the metrics this frame reflected, using one clock read for the frame end.
    pub fn finish_frame(&self) {
        let Some(now) = self.now_us() else {
            return;
        };
        self.finish_frame_at(now);
    }

    fn finish_frame_at(&self, now: u64) {
        let is_stale = |arrived: u64| now.saturating_sub(arrived) > TERMINAL_PENDING_TIMEOUT_US;
        let terminal = Metric::TerminalInputPaint.index();
        let terminal_arrived = self.pending[terminal].load(Ordering::Relaxed);
        if terminal_arrived != NONE && is_stale(terminal_arrived) {
            let _ = self.pending[terminal].compare_exchange(
                terminal_arrived,
                NONE,
                Ordering::Relaxed,
                Ordering::Relaxed,
            );
        }
        let keypress = Metric::KeypressPaint.index();
        let arrived = self.pending[keypress].swap(NONE, Ordering::Relaxed);
        if self.reflected[keypress].swap(false, Ordering::Relaxed) && arrived != NONE {
            self.record(Metric::KeypressPaint, now.saturating_sub(arrived));
        }
        for metric in [Metric::LspResponsePaint, Metric::TerminalInputPaint] {
            let arrived = self.claimed[metric.index()].swap(NONE, Ordering::Relaxed);
            let is_dropped = metric == Metric::TerminalInputPaint && is_stale(arrived);
            if arrived != NONE && !is_dropped {
                self.record(metric, now.saturating_sub(arrived));
            }
        }
        self.scroll_input.store(false, Ordering::Relaxed);
        let draw_started = self.scroll_draw_started_us.swap(NONE, Ordering::Relaxed);
        if draw_started != NONE {
            self.record(Metric::ScrollFrame, now.saturating_sub(draw_started));
        }
    }

    fn record(&self, metric: Metric, micros: u64) {
        self.histograms[metric.index()].record(micros);
    }

    pub fn histogram(&self, metric: Metric) -> &Histogram {
        &self.histograms[metric.index()]
    }

    pub fn counter(&self, counter: Counter) -> u64 {
        self.counters[counter.index()].load(Ordering::Relaxed)
    }

    pub fn to_json(&self) -> serde_json::Value {
        let metrics = Metric::ALL
            .iter()
            .map(|metric| self.histogram(*metric).to_json(metric.name()))
            .collect::<Vec<_>>();
        let counters = Counter::ALL
            .iter()
            .map(|counter| serde_json::json!({ "name": counter.name(), "value": self.counter(*counter) }))
            .collect::<Vec<_>>();
        serde_json::json!({
            "format": FORMAT,
            "version": FORMAT_VERSION,
            "bucket_width_us": BUCKET_WIDTH_US,
            "bucket_count": BUCKET_COUNT,
            "metrics": metrics,
            "counters": counters,
        })
    }

    /// Writes [`FILE_NAME`] into `directory`. Returns `false` without touching the file system
    /// when the gate is off.
    pub fn write_to(&self, directory: &Path) -> AppResult<bool> {
        if !self.is_enabled() {
            return Ok(false);
        }
        let bytes = serde_json::to_vec_pretty(&self.to_json()).map_err(|error| {
            AppError::Internal(format!("native latency encode failed: {error}"))
        })?;
        std::fs::write(directory.join(FILE_NAME), bytes)?;
        Ok(true)
    }
}

static GLOBAL: OnceLock<Arc<Recorder>> = OnceLock::new();

/// The recorder the running app uses, gated by `taide_infra::perf`'s `TAIDE_PERF` decision.
pub fn global() -> &'static Arc<Recorder> {
    GLOBAL.get_or_init(|| Arc::new(Recorder::new(taide_infra::perf::global().is_enabled())))
}

pub fn is_key_input(event: &egui::Event) -> bool {
    matches!(
        event,
        egui::Event::Text(_)
            | egui::Event::Paste(_)
            | egui::Event::Key { pressed: true, .. }
            | egui::Event::Ime(egui::ImeEvent::Commit(_))
    )
}

/// A wheel event that moves content, as the raw input hook sees it before a terminal captures it.
pub fn is_wheel_input(event: &egui::Event) -> bool {
    matches!(event, egui::Event::MouseWheel { delta, .. } if *delta != egui::Vec2::ZERO)
}

/// Wraps an LSP repaint callback so each reply delivery is an arrival. Gate off returns it as is.
pub fn lsp_repaint(
    recorder: &Arc<Recorder>,
    repaint: Arc<dyn Fn() + Send + Sync>,
) -> Arc<dyn Fn() + Send + Sync> {
    if !recorder.is_enabled() {
        return repaint;
    }
    let recorder = recorder.clone();
    Arc::new(move || {
        recorder.arrive(Metric::LspResponsePaint);
        repaint();
    })
}

/// Repaint callback for terminal output that also notes echoes and hidden-pane requests.
pub fn terminal_updated(
    context: egui::Context,
    visible: Arc<AtomicBool>,
) -> Arc<dyn Fn() + Send + Sync> {
    Arc::new(move || {
        let recorder = global();
        if recorder.is_enabled() {
            recorder.terminal_echo();
            if !visible.load(Ordering::Relaxed) {
                recorder.add(Counter::HiddenPaneRepaintRequests, 1);
            }
        }
        context.request_repaint();
    })
}

/// The shown flag a terminal's output callback reads. Only a recorder with the gate on keeps it in
/// `flags`; with the gate off nothing reads or clears it, so it stays out of the map.
pub fn visibility(
    recorder: &Recorder,
    flags: &mut HashMap<TabId, Arc<AtomicBool>>,
    tab: &TabId,
) -> Arc<AtomicBool> {
    if !recorder.is_enabled() {
        return Arc::new(AtomicBool::new(true));
    }
    flags
        .entry(tab.clone())
        .or_insert_with(|| Arc::new(AtomicBool::new(true)))
        .clone()
}

/// Drops flags of closed tabs and stores the current visibility of the rest. No allocation.
pub fn mark_visibility(
    flags: &mut HashMap<TabId, Arc<AtomicBool>>,
    live: &HashSet<TabId>,
    is_visible: impl Fn(&TabId) -> bool,
) {
    flags.retain(|tab, _| live.contains(tab));
    for (tab, flag) in flags.iter() {
        flag.store(is_visible(tab), Ordering::Relaxed);
    }
}

/// Whether `tab` is the active tab of a pane leaf in any layout, walked without allocating.
pub fn is_tab_shown(snapshot: &taide_native_ui::snapshot::ShellSnapshot, tab: &TabId) -> bool {
    snapshot
        .layouts
        .values()
        .flat_map(taide_layout::service::all_roots)
        .any(|root| is_active_in(root, tab))
}

pub fn is_active_in(node: &PaneNode, tab: &TabId) -> bool {
    match node {
        PaneNode::Leaf { active, .. } => active.as_ref() == Some(tab),
        PaneNode::Split { children, .. } => children.iter().any(|child| is_active_in(child, tab)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE_COUNT: u64 = 100;
    const STALE_INPUT_AGE: std::time::Duration =
        std::time::Duration::from_micros(TERMINAL_PENDING_TIMEOUT_US * 2);
    const ATTACH_COUNT: usize = 3;
    const SCROLL_FRAMES: usize = 3;

    fn aged_recorder() -> Recorder {
        let mut recorder = Recorder::new(true);
        recorder.origin = Instant::now().checked_sub(STALE_INPUT_AGE);
        assert!(recorder.origin.is_some());
        recorder
    }

    #[test]
    fn 프레임이_없던_동안_5초를_넘긴_터미널_입력은_뒤늦은_출력이_와도_표본으로_만들지_않는다() {
        let recorder = aged_recorder();
        recorder.arrive_at(Metric::TerminalInputPaint, 0);
        recorder.terminal_echo();
        recorder.begin_frame();
        recorder.finish_frame();

        assert_eq!(recorder.histogram(Metric::TerminalInputPaint).count(), 0);
        assert!(!recorder.has_pending(Metric::TerminalInputPaint));
    }

    #[test]
    fn 스크롤_프레임은_그리기_시작부터_끝까지의_작업_시간을_기록하고_프레임_사이_vsync_대기는_넣지_않는다()
     {
        const VSYNC_60HZ_US: u64 = 16_667;
        const JITTER_US: u64 = 45;
        const DRAW_US: u64 = 3_000;
        const IDLE_FRAME: u64 = SAMPLE_COUNT / 2;
        const P95_PERMILLE: u64 = 950;
        let recorder = Recorder::new(true);
        let mut vsync = 0_u64;
        for frame in 0..SAMPLE_COUNT {
            vsync += if frame % 2 == 0 {
                VSYNC_60HZ_US - JITTER_US
            } else {
                VSYNC_60HZ_US + JITTER_US
            };
            if frame != IDLE_FRAME {
                recorder.note_scroll();
            }
            recorder.begin_draw_at(vsync);
            recorder.finish_frame_at(vsync + DRAW_US);
        }

        let histogram = recorder.histogram(Metric::ScrollFrame);
        assert_eq!(
            histogram.count(),
            SAMPLE_COUNT - 1,
            "스크롤 입력이 든 프레임마다 표본 하나, 스크롤 없는 프레임은 표본 없음"
        );
        assert_eq!(
            histogram.max_us(),
            DRAW_US,
            "프레임 끝에서 다음 vsync 까지 기다린 시간은 표본에 들지 않는다"
        );
        assert_eq!(histogram.percentile_us(P95_PERMILLE), DRAW_US);
        assert_eq!(
            recorder.scroll_draw_started_us.load(Ordering::Relaxed),
            NONE
        );
    }

    #[test]
    fn 시간_초과로_지운_입력의_늦은_echo는_그_뒤_새_입력을_echo_없이_가져가지_않는다() {
        let recorder = aged_recorder();
        recorder.arrive_at(Metric::TerminalInputPaint, 0);
        let seen_by_output_thread =
            recorder.pending[Metric::TerminalInputPaint.index()].load(Ordering::Relaxed);
        recorder.finish_frame();
        assert!(!recorder.has_pending(Metric::TerminalInputPaint));
        recorder
            .terminal_echoed
            .store(seen_by_output_thread, Ordering::Relaxed);
        recorder.arrive(Metric::TerminalInputPaint);
        recorder.begin_frame();
        recorder.finish_frame();

        assert_eq!(recorder.histogram(Metric::TerminalInputPaint).count(), 0);
        assert!(
            recorder.has_pending(Metric::TerminalInputPaint),
            "새 입력은 자기 echo 를 기다린다"
        );
        recorder.terminal_echo();
        recorder.begin_frame();
        recorder.finish_frame();
        assert_eq!(recorder.histogram(Metric::TerminalInputPaint).count(), 1);
    }

    #[test]
    fn 게이트가_꺼지면_터미널_attach가_표시_flag를_남기지_않아_닫힌_탭이_쌓이지_않는다() {
        let off = Recorder::new(false);
        let mut flags = HashMap::new();
        for _ in 0..ATTACH_COUNT {
            assert!(visibility(&off, &mut flags, &TabId::new()).load(Ordering::Relaxed));
        }
        assert!(flags.is_empty());

        let on = Recorder::new(true);
        let tab = TabId::new();
        let flag = visibility(&on, &mut flags, &tab);
        assert!(Arc::ptr_eq(&flag, &flags[&tab]));
    }

    #[test]
    fn 게이트가_꺼진_기록기는_아무것도_기록하지_않고_파일을_쓰지_않는다() {
        let recorder = Recorder::new(false);
        recorder.begin_frame();
        for metric in Metric::ALL {
            recorder.arrive(metric);
            recorder.reflect(metric);
        }
        recorder.terminal_echo();
        recorder.add(Counter::HiddenPaneRepaintRequests, 1);
        for _ in 0..SCROLL_FRAMES {
            recorder.note_scroll();
            recorder.begin_draw();
            recorder.finish_frame();
        }

        assert!(!recorder.is_enabled());
        assert!(
            recorder.origin.is_none(),
            "게이트 off 는 시각 기준점도 만들지 않는다"
        );
        for metric in Metric::ALL {
            assert_eq!(recorder.histogram(metric).count(), 0, "{}", metric.name());
            assert_eq!(
                recorder.pending[metric.index()].load(Ordering::Relaxed),
                NONE
            );
            assert_eq!(
                recorder.claimed[metric.index()].load(Ordering::Relaxed),
                NONE
            );
        }
        assert_eq!(recorder.terminal_echoed.load(Ordering::Relaxed), NONE);
        assert!(!recorder.scroll_input.load(Ordering::Relaxed));
        assert_eq!(
            recorder.scroll_draw_started_us.load(Ordering::Relaxed),
            NONE
        );
        assert_eq!(recorder.counter(Counter::HiddenPaneRepaintRequests), 0);

        let directory =
            std::env::temp_dir().join(format!("taide-native-latency-off-{}", TabId::new()));
        std::fs::create_dir_all(&directory).unwrap();
        assert!(!recorder.write_to(&directory).unwrap());
        assert!(!directory.join(FILE_NAME).exists());
        std::fs::remove_dir_all(&directory).unwrap();
    }

    #[test]
    fn 히스토그램은_표본을_구간에_더하고_넘치는_표본은_overflow_로_센다() {
        let histogram = Histogram::new();
        histogram.record(0);
        histogram.record(BUCKET_WIDTH_US - 1);
        histogram.record(BUCKET_WIDTH_US);
        histogram.record(16_700);
        histogram.record(BUCKET_WIDTH_US * BUCKET_COUNT as u64);

        assert_eq!(histogram.count(), 5);
        assert_eq!(histogram.buckets[0].load(Ordering::Relaxed), 2);
        assert_eq!(histogram.buckets[1].load(Ordering::Relaxed), 1);
        assert_eq!(
            histogram.buckets[167].load(Ordering::Relaxed),
            1,
            "16.7ms 는 167번 구간의 하한이다"
        );
        assert_eq!(histogram.overflow(), 1);
        assert_eq!(histogram.max_us(), BUCKET_WIDTH_US * BUCKET_COUNT as u64);
    }

    #[test]
    fn 백분위는_nearest_rank_구간_상한이고_최댓값을_넘지_않는다() {
        let histogram = Histogram::new();
        assert_eq!(histogram.percentile_us(500), 0, "표본이 없으면 0 이다");
        for sample in 1..=SAMPLE_COUNT {
            histogram.record(sample * 1_000);
        }

        assert_eq!(histogram.count(), SAMPLE_COUNT);
        assert_eq!(histogram.percentile_us(500), 50_100);
        assert_eq!(histogram.percentile_us(950), 95_100);
        assert_eq!(histogram.percentile_us(990), 99_100);
        assert_eq!(histogram.max_us(), 100_000);

        let single = Histogram::new();
        single.record(5_000);
        for (_, permille) in QUANTILES {
            assert_eq!(
                single.percentile_us(permille),
                5_000,
                "구간 상한은 최댓값으로 잘린다"
            );
        }

        let overflowing = Histogram::new();
        overflowing.record(1_000);
        overflowing.record(250_000);
        assert_eq!(
            overflowing.percentile_us(990),
            250_000,
            "overflow 순위는 최댓값으로 보고한다"
        );
    }

    #[test]
    fn 프레임_끝은_반영된_입력과_프레임_시작_전에_도착한_응답만_표본으로_만든다() {
        let recorder = Recorder::new(true);
        recorder.begin_frame();
        recorder.arrive(Metric::KeypressPaint);
        recorder.finish_frame();
        assert_eq!(
            recorder.histogram(Metric::KeypressPaint).count(),
            0,
            "반영되지 않은 키는 버린다"
        );

        recorder.arrive(Metric::KeypressPaint);
        recorder.arrive(Metric::KeypressPaint);
        recorder.reflect(Metric::KeypressPaint);
        recorder.arrive(Metric::LspResponsePaint);
        recorder.finish_frame();
        assert_eq!(recorder.histogram(Metric::KeypressPaint).count(), 1);
        assert_eq!(
            recorder.histogram(Metric::LspResponsePaint).count(),
            0,
            "프레임 시작 뒤에 도착한 응답은 다음 프레임 몫이다"
        );

        recorder.begin_frame();
        recorder.finish_frame();
        assert_eq!(recorder.histogram(Metric::LspResponsePaint).count(), 1);

        recorder.terminal_echo();
        assert_eq!(
            recorder.terminal_echoed.load(Ordering::Relaxed),
            NONE,
            "입력 전 출력은 echo 가 아니다"
        );
        recorder.arrive(Metric::TerminalInputPaint);
        recorder.begin_frame();
        recorder.finish_frame();
        assert_eq!(
            recorder.histogram(Metric::TerminalInputPaint).count(),
            0,
            "echo 가 오기 전 프레임은 터미널 입력을 반영하지 않는다"
        );
        recorder.terminal_echo();
        recorder.finish_frame();
        assert_eq!(
            recorder.histogram(Metric::TerminalInputPaint).count(),
            0,
            "프레임 시작 뒤에 온 echo 는 다음 프레임 몫이다"
        );
        recorder.begin_frame();
        recorder.finish_frame();
        assert_eq!(recorder.histogram(Metric::TerminalInputPaint).count(), 1);

        for is_scroll_frame in [true, true, true, false, true] {
            if is_scroll_frame {
                recorder.note_scroll();
            }
            recorder.begin_draw();
            recorder.finish_frame();
        }
        assert_eq!(
            recorder.histogram(Metric::ScrollFrame).count(),
            4,
            "스크롤 프레임마다 그 프레임의 작업 시간 표본 하나"
        );
    }

    #[test]
    fn 숨김_표시는_pane_활성_탭만_보이는_것으로_두고_닫힌_탭을_지운다() {
        let shown = TabId::new();
        let hidden = TabId::new();
        let other = TabId::new();
        let tree = PaneNode::Split {
            id: taide_model::ids::PaneId::new(),
            dir: taide_model::layout::SplitDir::Horizontal,
            sizes: vec![0.5, 0.5],
            children: vec![
                PaneNode::Leaf {
                    id: taide_model::ids::PaneId::new(),
                    active: Some(other.clone()),
                    tabs: Vec::new(),
                },
                PaneNode::Leaf {
                    id: taide_model::ids::PaneId::new(),
                    active: Some(shown.clone()),
                    tabs: Vec::new(),
                },
            ],
        };
        assert!(is_active_in(&tree, &shown));
        assert!(!is_active_in(&tree, &hidden));

        let live = HashSet::from([shown.clone(), hidden.clone()]);
        let mut flags = HashMap::new();
        let on = Recorder::new(true);
        let shown_flag = visibility(&on, &mut flags, &shown);
        let hidden_flag = visibility(&on, &mut flags, &hidden);
        assert!(
            hidden_flag.load(Ordering::Relaxed),
            "붙는 중인 탭은 보이는 것으로 시작한다"
        );
        visibility(&on, &mut flags, &TabId::new());
        mark_visibility(&mut flags, &live, |tab| is_active_in(&tree, tab));

        assert_eq!(flags.len(), 2, "닫힌 탭의 표시는 지운다");
        assert!(shown_flag.load(Ordering::Relaxed));
        assert!(!hidden_flag.load(Ordering::Relaxed));
    }

    #[test]
    fn 키_revision_합은_키가_대기_중일_때만_계산하고_바뀐_프레임만_반영으로_본다() {
        let calls = std::cell::Cell::new(0_u32);
        let revisions = |value: u64| {
            calls.set(calls.get() + 1);
            value
        };
        let recorder = Recorder::new(true);
        recorder.reflect_key(|| revisions(1));
        assert_eq!(
            calls.get(),
            0,
            "대기 중인 키가 없으면 revision 합을 계산하지 않는다"
        );

        recorder.arrive_key(|| revisions(1));
        recorder.arrive_key(|| revisions(2));
        assert_eq!(calls.get(), 1, "가장 이른 키의 revision 만 기억한다");
        recorder.reflect_key(|| revisions(1));
        recorder.finish_frame();
        assert_eq!(
            recorder.histogram(Metric::KeypressPaint).count(),
            0,
            "문서가 바뀌지 않은 키는 버린다"
        );

        recorder.arrive_key(|| revisions(1));
        recorder.reflect_key(|| revisions(2));
        recorder.finish_frame();
        assert_eq!(recorder.histogram(Metric::KeypressPaint).count(), 1);

        let off = Recorder::new(false);
        off.arrive_key(|| revisions(1));
        off.reflect_key(|| revisions(2));
        assert_eq!(
            calls.get(),
            4,
            "게이트 off 는 revision 합을 계산하지 않는다"
        );
    }

    #[test]
    fn lsp_repaint_는_게이트_on_에서만_도착을_기록하고_원래_콜백을_부른다() {
        let repaints = Arc::new(AtomicU64::new(0));
        let counted = repaints.clone();
        let repaint: Arc<dyn Fn() + Send + Sync> = Arc::new(move || {
            counted.fetch_add(1, Ordering::Relaxed);
        });

        let off = Arc::new(Recorder::new(false));
        assert!(Arc::ptr_eq(&lsp_repaint(&off, repaint.clone()), &repaint));

        let on = Arc::new(Recorder::new(true));
        let wrapped = lsp_repaint(&on, repaint);
        wrapped();
        assert_eq!(repaints.load(Ordering::Relaxed), 1);
        assert!(on.has_pending(Metric::LspResponsePaint));
        on.begin_frame();
        on.finish_frame();
        assert_eq!(on.histogram(Metric::LspResponsePaint).count(), 1);
    }
}
