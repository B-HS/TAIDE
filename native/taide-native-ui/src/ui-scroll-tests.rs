use egui::{Color32, Event, Modifiers, Pos2, RawInput, Rect, Vec2};

use super::metrics::*;
use super::*;

const SCREEN: [f32; 2] = [300.0, 300.0];
const AREA: [f32; 2] = [200.0, 100.0];
const CONTENT: f32 = 400.0;
const SHORT_CONTENT: f32 = 50.0;
const FRAME_SECONDS: f64 = 1.0 / 60.0;
const SETTLE_SECONDS: f64 = 0.6;
const WHEEL_DELTA: f32 = -60.0;
const DRAG_DELTA: f32 = 30.0;
const TOLERANCE: f32 = 0.01;
const THUMB: Color32 = Color32::from_rgb(120, 120, 120);
const THUMB_HOVER: Color32 = Color32::from_rgb(160, 160, 160);
const TRACK: Color32 = Color32::from_rgb(20, 20, 20);

fn geometry(scroll_offset: f32, scroll_size: f32, client_size: f32, track_size: f32) -> Geometry {
    Geometry {
        scroll_offset,
        scroll_size,
        client_size,
        track_size,
    }
}

#[test]
fn 원본_scrollbar_metrics_사례표를_그대로_만족한다() {
    assert!(!thumb_metrics(geometry(0.0, 100.0, 200.0, 200.0)).scrollable);
    assert!(!thumb_metrics(geometry(0.0, 1000.0, 200.0, 0.0)).scrollable);
    let thumb = thumb_metrics(geometry(0.0, 1000.0, 500.0, 200.0));
    assert!(thumb.scrollable);
    assert_eq!(thumb.size, 100.0);
    assert_eq!(
        thumb_metrics(geometry(0.0, 100_000.0, 200.0, 200.0)).size,
        MIN_THUMB
    );
    assert_eq!(
        thumb_metrics(geometry(800.0, 1000.0, 500.0, 200.0)).offset,
        100.0
    );
    assert_eq!(
        thumb_metrics(geometry(250.0, 1000.0, 500.0, 200.0)).offset,
        50.0
    );

    let drag = |start, delta, track, thumb| {
        offset_for_thumb_delta(start, delta, geometry(0.0, 1000.0, 500.0, track), thumb)
    };
    assert_eq!(drag(0.0, 50.0, 200.0, 100.0), 250.0);
    assert_eq!(drag(0.0, -50.0, 200.0, 100.0), 0.0);
    assert_eq!(drag(400.0, 1000.0, 200.0, 100.0), 500.0);
    assert_eq!(drag(10.0, 50.0, 100.0, 100.0), 10.0);

    assert_eq!(scroll_percent(0.0, 200.0, 200.0), 0.0);
    assert_eq!(scroll_percent(0.0, 1000.0, 500.0), 0.0);
    assert_eq!(scroll_percent(500.0, 1000.0, 500.0), 100.0);
    assert_eq!(scroll_percent(250.0, 1000.0, 500.0), 50.0);

    let click = |offset| offset_for_track_click(offset, 100.0, geometry(0.0, 1000.0, 500.0, 200.0));
    assert_eq!(click(100.0), 250.0);
    assert_eq!(click(0.0), 0.0);
    assert_eq!(click(200.0), 500.0);
    assert_eq!(AUTO_HIDE_SECONDS, 1.0);
    assert_eq!(SCROLL_EPSILON, 1.0);
    assert_eq!(SCROLL_PERCENT_MAX, 100.0);
}

struct Scene {
    context: egui::Context,
    time: f64,
    content: f32,
    area: Rect,
    offset: f32,
    content_clicked: bool,
}

impl Scene {
    fn new(content: f32) -> Self {
        let context = egui::Context::default();
        Tokens {
            scrollbar_thumb: THUMB,
            scrollbar_thumb_hover: THUMB_HOVER,
            scrollbar_track: TRACK,
            ..Tokens::from_visuals(&egui::Visuals::dark())
        }
        .store(&context);
        Self {
            context,
            time: 0.0,
            content,
            area: Rect::NOTHING,
            offset: 0.0,
            content_clicked: false,
        }
    }

    fn frame_at(&mut self, time: f64, events: Vec<Event>) -> egui::FullOutput {
        self.time = time;
        let content = self.content;
        let mut shown = None;
        let mut output = self.context.run_ui(
            RawInput {
                screen_rect: Some(Rect::from_min_size(
                    Pos2::ZERO,
                    egui::vec2(SCREEN[0], SCREEN[1]),
                )),
                time: Some(time),
                focused: true,
                events,
                ..Default::default()
            },
            |ui| {
                ui.allocate_ui(egui::vec2(AREA[0], AREA[1]), |ui| {
                    let output = show(
                        ui,
                        "overlay-scroll-test",
                        Orientation::Vertical,
                        egui::ScrollArea::vertical().auto_shrink([false, false]),
                        |ui| {
                            ui.allocate_response(
                                egui::vec2(ui.available_width(), content),
                                Sense::click(),
                            )
                            .clicked()
                        },
                    );
                    shown = Some((output.inner_rect, output.state.offset.y, output.inner));
                });
            },
        );
        output.textures_delta.clear();
        (self.area, self.offset, self.content_clicked) = shown.unwrap();
        output
    }

    fn frame(&mut self, events: Vec<Event>) -> egui::FullOutput {
        self.frame_at(self.time + FRAME_SECONDS, events)
    }

    fn settle(&mut self, seconds: f64) -> egui::FullOutput {
        let end = self.time + seconds;
        let mut output = self.frame(Vec::new());
        while self.time < end {
            output = self.frame(Vec::new());
        }
        output
    }

    fn track(&self) -> Rect {
        track_rect(self.area, Tracks::new(Orientation::Vertical), VERTICAL)
    }
}

fn scrolled_tracks(
    tracks: Tracks,
    area: impl Fn() -> egui::ScrollArea,
    content: Vec2,
) -> (Rect, Vec<(Rect, Rect)>) {
    const SETTLE_FRAMES: usize = 36;
    let context = egui::Context::default();
    Tokens {
        scrollbar_thumb: THUMB,
        scrollbar_thumb_hover: THUMB_HOVER,
        scrollbar_track: TRACK,
        ..Tokens::from_visuals(&egui::Visuals::dark())
    }
    .store(&context);
    let center = Pos2::new(AREA[0] / 4.0, AREA[1] / 2.0);
    let mut inner = Rect::NOTHING;
    let mut shapes = Vec::new();
    for frame in 0..SETTLE_FRAMES {
        let events = if frame == 1 {
            vec![
                Event::PointerMoved(center),
                Event::MouseWheel {
                    unit: egui::MouseWheelUnit::Point,
                    delta: Vec2::splat(WHEEL_DELTA),
                    phase: egui::TouchPhase::Move,
                    modifiers: Modifiers::NONE,
                },
            ]
        } else {
            Vec::new()
        };
        let mut output = context.run_ui(
            RawInput {
                screen_rect: Some(Rect::from_min_size(
                    Pos2::ZERO,
                    egui::vec2(SCREEN[0], SCREEN[1]),
                )),
                time: Some(frame as f64 * FRAME_SECONDS),
                focused: true,
                events,
                ..Default::default()
            },
            |ui| {
                ui.allocate_ui(egui::vec2(AREA[0], AREA[1]), |ui| {
                    inner = show(ui, "overlay-tracks-test", tracks, area(), |ui| {
                        ui.allocate_space(content);
                    })
                    .inner_rect;
                });
            },
        );
        output.textures_delta.clear();
        shapes = output.shapes;
    }
    (inner, inspection_tracks(&context, &shapes))
}

#[test]
fn both는_세로_track이_아래_10px_가로_track이_오른쪽_10px_앞에서_끝나_서로_비켜_간다() {
    let (inner, tracks) = scrolled_tracks(
        Tracks::new(Orientation::Both),
        || egui::ScrollArea::both().auto_shrink([false, false]),
        Vec2::splat(CONTENT),
    );
    let close = |left: f32, right: f32| (left - right).abs() < TOLERANCE;
    let vertical = tracks
        .iter()
        .find(|(track, _)| close(track.width(), TRACK_SIZE) && close(track.top(), inner.top()))
        .expect("vertical track");
    assert!(close(vertical.0.right(), inner.right()));
    assert!(close(vertical.0.bottom(), inner.bottom() - TRACK_SIZE));
    let horizontal = tracks
        .iter()
        .find(|(track, _)| close(track.height(), TRACK_SIZE) && close(track.left(), inner.left()))
        .expect("horizontal track");
    assert!(close(horizontal.0.bottom(), inner.bottom()));
    assert!(close(horizontal.0.right(), inner.right() - TRACK_SIZE));
    assert_eq!(tracks.len(), 2);
}

#[test]
fn track_두께와_끝_여백은_가로_track을_3px로_그리고_음수_여백이면_viewport_밖까지_늘린다() {
    const THICKNESS: f32 = 3.0;
    const VIEWPORT_WIDTH: f32 = 150.0;
    const REACH: f32 = AREA[0] - VIEWPORT_WIDTH;
    let (inner, tracks) = scrolled_tracks(
        Tracks::new(Orientation::Horizontal)
            .thickness(THICKNESS)
            .end_inset(-REACH),
        || {
            egui::ScrollArea::horizontal()
                .max_width(VIEWPORT_WIDTH)
                .auto_shrink([false, false])
        },
        egui::vec2(CONTENT, SHORT_CONTENT),
    );
    let close = |left: f32, right: f32| (left - right).abs() < TOLERANCE;
    assert!(close(inner.width(), VIEWPORT_WIDTH));
    let [(track, thumb)] = tracks.as_slice() else {
        panic!("one horizontal track: {tracks:?}");
    };
    assert!(close(track.height(), THICKNESS));
    assert!(close(track.bottom(), inner.bottom()));
    assert!(close(track.left(), inner.left()));
    assert!(close(track.right(), inner.right() + REACH));
    assert!(close(thumb.height(), THICKNESS));
    let expected = thumb_metrics(geometry(0.0, CONTENT, VIEWPORT_WIDTH, track.width()));
    assert!(
        close(thumb.width(), expected.size),
        "{thumb:?} {expected:?}"
    );
}

#[test]
fn inspection_area_at은_마지막_pass에_그린_가장_안쪽_viewport와_방향을_돌려준다() {
    const INNER: [f32; 2] = [120.0, 40.0];
    let context = egui::Context::default();
    let run = |is_drawn: bool| {
        let mut rects = (Rect::NOTHING, Rect::NOTHING);
        let mut output = context.run_ui(
            RawInput {
                screen_rect: Some(Rect::from_min_size(
                    Pos2::ZERO,
                    egui::vec2(SCREEN[0], SCREEN[1]),
                )),
                ..Default::default()
            },
            |ui| {
                if !is_drawn {
                    return;
                }
                ui.allocate_ui(egui::vec2(AREA[0], AREA[1]), |ui| {
                    let outer = egui::ScrollArea::vertical().auto_shrink([false, false]);
                    rects.0 = show(ui, "outer", Orientation::Vertical, outer, |ui| {
                        let inner = egui::ScrollArea::horizontal()
                            .max_width(INNER[0])
                            .max_height(INNER[1])
                            .auto_shrink([false, false]);
                        rects.1 = show(ui, "inner", Orientation::Horizontal, inner, |ui| {
                            ui.allocate_space(egui::vec2(CONTENT, INNER[1]));
                        })
                        .inner_rect;
                        ui.allocate_space(egui::vec2(AREA[0], CONTENT));
                    })
                    .inner_rect;
                });
            },
        );
        output.textures_delta.clear();
        rects
    };
    let (outer, inner) = run(true);
    assert_eq!(
        inspection_area_at(&context, inner.center()),
        Some((inner, Orientation::Horizontal))
    );
    let below_inner = egui::pos2(outer.center().x, inner.bottom() + 1.0);
    assert_eq!(
        inspection_area_at(&context, below_inner),
        Some((outer, Orientation::Vertical))
    );
    assert_eq!(
        inspection_area_at(&context, Pos2::new(SCREEN[0], SCREEN[1]) - Vec2::splat(1.0)),
        None
    );
    run(false);
    assert_eq!(inspection_area_at(&context, inner.center()), None);
}

fn faded(fill: Color32, base: Color32) -> bool {
    const CHANNEL_TOLERANCE: i16 = 1;
    let opacity = f32::from(fill.a()) / f32::from(u8::MAX);
    let expected = base.gamma_multiply(opacity);
    fill.a() > 0
        && fill
            .to_array()
            .iter()
            .zip(expected.to_array())
            .all(|(actual, expected)| {
                (i16::from(*actual) - i16::from(expected)).abs() <= CHANNEL_TOLERANCE
            })
}

fn filled(output: &egui::FullOutput, base: Color32) -> Option<Rect> {
    output
        .shapes
        .iter()
        .find_map(|clipped| match &clipped.shape {
            egui::Shape::Rect(rect) if faded(rect.fill, base) => Some(rect.rect),
            _ => None,
        })
}

fn wheel(at: Pos2) -> Vec<Event> {
    vec![
        Event::PointerMoved(at),
        Event::MouseWheel {
            unit: egui::MouseWheelUnit::Point,
            delta: egui::vec2(0.0, WHEEL_DELTA),
            phase: egui::TouchPhase::Move,
            modifiers: Modifiers::NONE,
        },
    ]
}

fn press(at: Pos2, pressed: bool) -> Vec<Event> {
    vec![
        Event::PointerMoved(at),
        Event::PointerButton {
            pos: at,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: Modifiers::NONE,
        },
    ]
}

#[test]
fn 스크롤하면_10px_track과_thumb가_보이고_1초_뒤_숨으며_hover_중에는_남는다() {
    let mut scene = Scene::new(CONTENT);
    let output = scene.settle(SETTLE_SECONDS);
    assert!(filled(&output, THUMB).is_none(), "hidden before any scroll");
    let center = scene.area.center();
    scene.frame(wheel(center));
    let output = scene.settle(SETTLE_SECONDS);
    assert!(scene.offset > 0.0);
    let track = filled(&output, TRACK).expect("visible track");
    assert!((track.width() - TRACK_SIZE).abs() < TOLERANCE);
    assert!((track.right() - scene.area.right()).abs() < TOLERANCE);
    let thumb = filled(&output, THUMB).expect("visible thumb");
    let expected = thumb_metrics(geometry(
        scene.offset,
        CONTENT,
        AREA[1],
        scene.area.height(),
    ));
    assert!((thumb.height() - expected.size).abs() < TOLERANCE);
    assert!((thumb.top() - (scene.area.top() + expected.offset)).abs() < TOLERANCE);
    let output = scene.settle(AUTO_HIDE_SECONDS + SETTLE_SECONDS);
    assert!(
        filled(&output, THUMB).is_none(),
        "hidden after the auto hide delay"
    );

    let over_track = scene.track().center_bottom() - Vec2::Y;
    scene.frame(vec![Event::PointerMoved(over_track)]);
    let output = scene.settle(AUTO_HIDE_SECONDS * 2.0);
    assert!(filled(&output, THUMB).is_some(), "hovering keeps the track");
    scene.frame(vec![Event::PointerMoved(
        Pos2::new(SCREEN[0], SCREEN[1]) - Vec2::splat(1.0),
    )]);
    let output = scene.settle(AUTO_HIDE_SECONDS + SETTLE_SECONDS);
    assert!(
        filled(&output, THUMB).is_none(),
        "leaving restarts the delay"
    );
}

#[test]
fn thumb_drag는_원본_비율로_옮기고_track_누름은_thumb_중심이_누른_곳에_오게_부드럽게_스크롤한다() {
    let mut scene = Scene::new(CONTENT);
    scene.settle(SETTLE_SECONDS);
    let height = scene.area.height();
    let geometry_at = move |offset| geometry(offset, CONTENT, AREA[1], height);
    let thumb = thumb_metrics(geometry_at(0.0));
    let grab = Pos2::new(
        scene.track().center().x,
        scene.area.top() + thumb.size / 2.0,
    );
    scene.frame(vec![Event::PointerMoved(grab)]);
    scene.frame(press(grab, true));
    let moved = grab + Vec2::Y * DRAG_DELTA;
    scene.frame(vec![Event::PointerMoved(
        grab + Vec2::Y * (DRAG_DELTA / 2.0),
    )]);
    let output = scene.frame(vec![Event::PointerMoved(moved)]);
    assert!(
        filled(&output, THUMB_HOVER).is_some(),
        "dragged thumb uses the hover color"
    );
    scene.frame(Vec::new());
    let expected = offset_for_thumb_delta(0.0, DRAG_DELTA, geometry_at(0.0), thumb.size);
    assert!(
        (scene.offset - expected).abs() < TOLERANCE,
        "{} {expected}",
        scene.offset
    );
    scene.frame(press(moved, false));
    assert!(!scene.content_clicked);

    let start = scene.offset;
    let target_point = scene.track().center_bottom() - Vec2::Y * 2.0;
    scene.frame(vec![Event::PointerMoved(target_point)]);
    scene.frame(press(target_point, true));
    scene.frame(press(target_point, false));
    scene.settle(SETTLE_SECONDS);
    let expected = offset_for_track_click(
        target_point.y - scene.area.top(),
        thumb_metrics(geometry_at(start)).size,
        geometry_at(start),
    );
    assert!(
        (scene.offset - expected).abs() < TOLERANCE,
        "{} {expected}",
        scene.offset
    );
    assert!(
        !scene.content_clicked,
        "the scrollable track takes the press"
    );
}

#[test]
fn 스크롤할_수_없으면_track이_포인터를_받지_않고_그리지도_않는다() {
    let mut scene = Scene::new(SHORT_CONTENT);
    scene.settle(SETTLE_SECONDS);
    let point = scene.track().center();
    let point = Pos2::new(point.x, scene.area.top() + SHORT_CONTENT / 2.0);
    scene.frame(vec![Event::PointerMoved(point)]);
    scene.frame(press(point, true));
    let output = scene.frame(press(point, false));
    assert!(
        scene.content_clicked,
        "the content under the track gets the click"
    );
    assert!(filled(&output, TRACK).is_none());
}
