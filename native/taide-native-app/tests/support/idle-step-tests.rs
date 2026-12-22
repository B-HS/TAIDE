use super::asynchronous::idle_async_within;
use super::*;
use std::time::Instant;

const SIGNAL_AFTER: Duration = Duration::from_millis(200);
const REQUESTED_DELAY: Duration = Duration::from_millis(300);
const LONG_LIMIT: Duration = Duration::from_secs(30);
const RETURN_BOUND: Duration = Duration::from_secs(10);
const SETTLE_PASSES: usize = 8;

fn armed() -> egui::Context {
    let context = egui::Context::default();
    idle(&context);
    context
}

fn settled() -> egui::Context {
    let context = armed();
    for _ in 0..SETTLE_PASSES {
        if !context.has_requested_repaint() {
            break;
        }
        pass(&context, |_| {});
    }
    assert!(!context.has_requested_repaint());
    idle(&context);
    context
}

fn request_from_another_thread(context: &egui::Context) -> std::thread::JoinHandle<()> {
    let requester = context.clone();
    std::thread::spawn(move || {
        std::thread::sleep(SIGNAL_AFTER);
        requester.request_repaint();
    })
}

fn pass(context: &egui::Context, run: impl FnMut(&mut egui::Ui)) {
    let mut output = context.run_ui(egui::RawInput::default(), run);
    output.textures_delta.clear();
}

fn assert_rested(rested: Duration, at_least: Duration) {
    assert!(
        rested >= at_least && rested < RETURN_BOUND,
        "rested={rested:?}, at_least={at_least:?}"
    );
}

#[test]
fn 다시_그리기_요청이_없으면_상한만큼_쉬고_돌아온다() {
    let context = armed();
    let started = Instant::now();
    idle(&context);
    assert_rested(started.elapsed(), IDLE_STEP_LIMIT);
}

#[test]
fn 다른_스레드의_다시_그리기_요청은_쉬는_대기를_상한보다_먼저_깨운다() {
    let context = armed();
    let started = Instant::now();
    let requester = request_from_another_thread(&context);
    idle_within(Some(&context), LONG_LIMIT);
    let rested = started.elapsed();
    requester.join().unwrap();
    assert_rested(rested, SIGNAL_AFTER);
}

#[test]
fn 마지막_프레임이_요청한_지연이_상한보다_짧으면_그_지연에서_돌아온다() {
    let context = settled();
    let started = Instant::now();
    pass(&context, |ui| {
        ui.ctx().request_repaint_after(REQUESTED_DELAY)
    });
    idle_within(Some(&context), LONG_LIMIT);
    let predicted_frame = Duration::from_secs_f32(egui::RawInput::default().predicted_dt);
    assert_rested(
        started.elapsed(),
        REQUESTED_DELAY.saturating_sub(predicted_frame),
    );
}

#[test]
fn 이미_요청된_다시_그리기가_있으면_쉬지_않고_돌아온다() {
    let context = armed();
    context.request_repaint();
    let started = Instant::now();
    let has_rested = idle_within(Some(&context), LONG_LIMIT);
    assert!(!has_rested);
    assert_rested(started.elapsed(), Duration::ZERO);
}

#[test]
fn egui_context가_없는_대기도_상한만큼_쉬고_돌아온다() {
    let started = Instant::now();
    idle(None);
    assert_rested(started.elapsed(), IDLE_STEP_LIMIT);
}

#[tokio::test]
async fn tokio_대기도_egui_context가_없으면_상한만큼_쉬고_돌아온다() {
    let started = Instant::now();
    idle_async(None).await;
    assert_rested(started.elapsed(), IDLE_STEP_LIMIT);
}

#[tokio::test]
async fn tokio_대기도_다시_그리기_요청이_없으면_상한만큼_쉬고_돌아온다() {
    let context = armed();
    let started = Instant::now();
    idle_async(&context).await;
    assert_rested(started.elapsed(), IDLE_STEP_LIMIT);
}

#[tokio::test]
async fn tokio_대기도_다른_스레드의_다시_그리기_요청에_상한보다_먼저_깨어난다() {
    let context = armed();
    let started = Instant::now();
    let requester = request_from_another_thread(&context);
    idle_async_within(Some(&context), LONG_LIMIT).await;
    let rested = started.elapsed();
    requester.join().unwrap();
    assert_rested(rested, SIGNAL_AFTER);
}
