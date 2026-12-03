use std::time::Duration;

use eframe::egui::{self, Color32, Event, Rect, Ui, layers::ShapeIdx, pos2, vec2};
use taide_native_terminal::Rgb;

pub(crate) const WIDTH: f32 = crate::terminal_ruler::WIDTH as f32;
const MINIMUM_SLIDER_SIZE: f64 = 20.0;
const SLIDER_CENTER_DIVISOR: f64 = 2.0;
const HIDE_DELAY: f64 = 0.5;
const FADE_IN: f64 = 0.1;
const FADE_OUT: f64 = 0.8;
const SLIDER_OPACITY: f64 = 0.2;
const SLIDER_HOVER_OPACITY: f64 = 0.4;
const SLIDER_ACTIVE_OPACITY: f64 = 0.5;
const CHANNEL_MAX: f64 = 255.0;
const POINTER_DRAG_RESET_DISTANCE: f32 = 140.0;
const ROUND_HALF: f64 = 0.5;

fn round(value: f64) -> f64 {
    (value + ROUND_HALF).floor()
}

#[derive(Clone, Copy)]
pub(crate) struct Extent {
    pub(crate) rows: usize,
    pub(crate) history: usize,
    pub(crate) cell_height: f32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct State {
    visible: f64,
    scroll: f64,
    position: f64,
}

impl State {
    fn new(extent: Extent, scroll_top: f64) -> Self {
        let height = f64::from(extent.cell_height);
        Self {
            visible: round(extent.rows as f64 * height),
            scroll: round((extent.history + extent.rows) as f64 * height),
            position: round(scroll_top),
        }
    }

    fn is_needed(&self) -> bool {
        self.scroll > 0.0 && self.scroll > self.visible
    }

    fn slider_size(&self) -> f64 {
        if !self.is_needed() {
            return self.visible;
        }
        round(MINIMUM_SLIDER_SIZE.max((self.visible * self.visible / self.scroll).floor()))
    }

    fn ratio(&self) -> f64 {
        (self.visible - self.slider_size()) / (self.scroll - self.visible)
    }

    fn slider_position(&self) -> f64 {
        if !self.is_needed() {
            return 0.0;
        }
        round(self.position * self.ratio())
    }

    fn desired_position_from_offset(&self, offset: f64) -> f64 {
        if !self.is_needed() {
            return 0.0;
        }
        round((offset - self.slider_size() / SLIDER_CENTER_DIVISOR) / self.ratio())
    }

    fn desired_position_from_delta(&self, delta: f64) -> f64 {
        if !self.is_needed() {
            return 0.0;
        }
        round((self.slider_position() + delta) / self.ratio())
    }
}

struct Bar {
    track: Rect,
    slider: Rect,
    state: State,
}

impl Bar {
    fn new(rect: Rect, extent: Extent, scroll_top: f64) -> Option<Self> {
        let state = State::new(extent, scroll_top);
        if !state.is_needed() || !rect.is_finite() {
            return None;
        }
        let track = Rect::from_min_size(
            pos2(rect.right() - WIDTH, rect.top()),
            vec2(WIDTH, state.visible as f32),
        );
        let slider = Rect::from_min_size(
            track.min + vec2(0.0, state.slider_position() as f32),
            vec2(WIDTH, state.slider_size() as f32),
        );
        Some(Self {
            track,
            slider,
            state,
        })
    }
}

/// The strip the scrollbar takes at the right edge of `rect` while the buffer has rows above the
/// screen, or `None` while it has none.
pub(crate) fn track(rect: Rect, extent: Extent) -> Option<Rect> {
    Bar::new(rect, extent, 0.0).map(|bar| bar.track)
}

#[derive(Clone, Copy)]
struct Drag {
    pointer: egui::Pos2,
    state: State,
}

#[derive(Default)]
struct Fade {
    is_shown: bool,
    from: f32,
    started: f64,
    duration: f64,
}

impl Fade {
    fn target(&self) -> f32 {
        if self.is_shown { 1.0 } else { 0.0 }
    }

    fn progress(&self, now: f64) -> Option<f32> {
        let elapsed = now - self.started;
        (elapsed < self.duration).then(|| (elapsed.max(0.0) / self.duration) as f32)
    }

    fn opacity(&self, now: f64) -> f32 {
        self.progress(now).map_or(self.target(), |progress| {
            self.from + (self.target() - self.from) * progress
        })
    }

    fn show(&mut self, now: f64, is_shown: bool, duration: f64) {
        if self.is_shown == is_shown {
            return;
        }
        *self = Self {
            is_shown,
            from: self.opacity(now),
            started: now,
            duration,
        };
    }
}

#[derive(Default)]
pub(crate) struct Scrollbar {
    drag: Option<Drag>,
    owns_pointer: bool,
    last: Option<State>,
    revealed_until: Option<f64>,
    is_hovered: bool,
    fade: Fade,
}

impl Scrollbar {
    /// Whether the pointer press, drag or release of this frame belongs to the scrollbar.
    pub(crate) fn owns_pointer(&self) -> bool {
        self.owns_pointer
    }

    fn end_drag(&mut self) {
        if self.drag.take().is_some() {
            self.revealed_until = None;
        }
    }
}

/// Handles a press on the track or slider and an ongoing slider drag. `scroll_to` applies a
/// desired scroll top in pixels and returns the scroll top it settled on.
pub(crate) fn pointer(
    ui: &Ui,
    response: &egui::Response,
    rect: Rect,
    extent: Extent,
    scroll_top: f64,
    scrollbar: &mut Scrollbar,
    mut scroll_to: impl FnMut(f64) -> f64,
) {
    scrollbar.owns_pointer = false;
    let Some(bar) = Bar::new(rect, extent, scroll_top).filter(|_| ui.is_enabled()) else {
        scrollbar.end_drag();
        return;
    };
    if let Some(drag) = scrollbar.drag {
        scrollbar.owns_pointer = true;
        let (position, is_moved, is_down) = ui.input(|input| {
            (
                input.pointer.latest_pos(),
                input
                    .events
                    .iter()
                    .any(|event| matches!(event, Event::PointerMoved(_))),
                input.pointer.primary_down(),
            )
        });
        let top = match position.filter(|_| is_moved) {
            Some(position)
                if cfg!(windows)
                    && (position.x - drag.pointer.x).abs() > POINTER_DRAG_RESET_DISTANCE =>
            {
                scroll_to(drag.state.position)
            }
            Some(position) => scroll_to(
                drag.state
                    .desired_position_from_delta(f64::from(position.y - drag.pointer.y)),
            ),
            None => scroll_top,
        };
        if !is_down {
            scrollbar.last = Some(State::new(extent, top));
            scrollbar.end_drag();
        }
        return;
    }
    if !response.is_pointer_button_down_on() && !response.clicked() {
        return;
    }
    let press = ui.input(|input| {
        input.events.iter().find_map(|event| match event {
            Event::PointerButton {
                pos,
                button,
                pressed: true,
                ..
            } if bar.track.contains(*pos) => Some((*pos, *button)),
            _ => None,
        })
    });
    let Some((position, button)) = press else {
        return;
    };
    let state = if bar.slider.contains(position) {
        bar.state
    } else {
        let offset = f64::from(position.y - bar.track.top());
        State::new(
            extent,
            scroll_to(bar.state.desired_position_from_offset(offset)),
        )
    };
    if button == egui::PointerButton::Primary {
        scrollbar.drag = Some(Drag {
            pointer: position,
            state,
        });
        scrollbar.owns_pointer = true;
    }
}

/// Paints the slider over the right edge of `rect` while the pointer is over the terminal, while
/// the slider is dragged and for a moment after the scroll position or extent changes. A shown
/// slider is added on top of the overview ruler painted before this call, and a slider fading
/// out is placed into `below_ruler`, a shape slot reserved before the ruler.
pub(crate) fn paint(
    ui: &Ui,
    rect: Rect,
    extent: Extent,
    scroll_top: f64,
    scrollbar: &mut Scrollbar,
    foreground: Rgb,
    below_ruler: ShapeIdx,
) {
    let now = ui.input(|input| input.time);
    let state = State::new(extent, scroll_top);
    let is_hovered = ui.rect_contains_pointer(rect);
    let is_dragging = scrollbar.drag.is_some();
    if scrollbar.is_hovered && !is_hovered && !is_dragging {
        scrollbar.revealed_until = None;
    }
    scrollbar.is_hovered = is_hovered;
    if scrollbar.last != Some(state) {
        scrollbar.last = Some(state);
        scrollbar.revealed_until = Some(now + HIDE_DELAY);
    }
    let Some(bar) = Bar::new(rect, extent, scroll_top) else {
        scrollbar.fade = Fade::default();
        return;
    };
    let is_revealed = scrollbar.revealed_until.is_some_and(|until| now < until);
    if is_hovered || is_dragging || is_revealed {
        scrollbar.fade.show(now, true, FADE_IN);
    } else {
        scrollbar.fade.show(now, false, FADE_OUT);
    }
    if scrollbar.fade.progress(now).is_some() {
        ui.ctx().request_repaint();
    }
    if is_revealed
        && !is_hovered
        && !is_dragging
        && let Some(until) = scrollbar.revealed_until
    {
        ui.ctx()
            .request_repaint_after(Duration::from_secs_f64(until - now));
    }
    let opacity = scrollbar.fade.opacity(now);
    if opacity <= 0.0 {
        return;
    }
    let slider_opacity = if is_dragging {
        SLIDER_ACTIVE_OPACITY
    } else if ui.rect_contains_pointer(bar.slider) {
        SLIDER_HOVER_OPACITY
    } else {
        SLIDER_OPACITY
    };
    let color = Color32::from_rgba_unmultiplied(
        foreground.r,
        foreground.g,
        foreground.b,
        round(slider_opacity * CHANNEL_MAX) as u8,
    )
    .gamma_multiply(opacity);
    let painter = ui.painter().with_clip_rect(rect.intersect(ui.clip_rect()));
    let slider = egui::Shape::rect_filled(bar.slider, 0.0, color);
    if scrollbar.fade.is_shown {
        painter.add(slider);
    } else {
        painter.set(below_ruler, slider);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    include!("../tests/fixtures/xterm-scrollbar-oracle.rs");

    const SCREEN: [f32; 2] = [200.0, 100.0];
    const ROWS: usize = 5;
    const HISTORY: usize = 3;
    const CELL_HEIGHT: f32 = 16.0;
    const FOREGROUND: Rgb = Rgb {
        r: 200,
        g: 100,
        b: 50,
    };
    const BASE_ALPHA: u8 = 51;
    const HOVER_ALPHA: u8 = 102;
    const ACTIVE_ALPHA: u8 = 128;
    const HALF: f32 = 0.5;
    const COLOR_TOLERANCE: u8 = 1;

    fn extent(history: usize) -> Extent {
        Extent {
            rows: ROWS,
            history,
            cell_height: CELL_HEIGHT,
        }
    }

    fn slider_color(alpha: u8, opacity: f32) -> Color32 {
        Color32::from_rgba_unmultiplied(FOREGROUND.r, FOREGROUND.g, FOREGROUND.b, alpha)
            .gamma_multiply(opacity)
    }

    #[test]
    fn state는_xterm_scrollbar_state의_needed_크기_위치_트랙_클릭_끌기_값을_보존한다() {
        for &(rows, history, cell_height, scroll_top, is_needed, size, position, track) in
            GEOMETRY_CASES
        {
            let extent = Extent {
                rows,
                history,
                cell_height: cell_height as f32,
            };
            let state = State::new(extent, scroll_top);
            assert_eq!(
                (
                    state.is_needed(),
                    state.slider_size(),
                    state.slider_position(),
                    state.visible
                ),
                (is_needed, size, position, track),
                "rows={rows} history={history} cell={cell_height} top={scroll_top}"
            );
            assert_eq!(
                Bar::new(Rect::ZERO, extent, scroll_top).is_some(),
                is_needed
            );
        }
        for &(rows, history, cell_height, scroll_top, offset, desired) in TRACK_CASES {
            let state = State::new(
                Extent {
                    rows,
                    history,
                    cell_height: cell_height as f32,
                },
                scroll_top,
            );
            assert_eq!(
                state.desired_position_from_offset(offset),
                desired,
                "track {offset}"
            );
        }
        for &(rows, history, cell_height, scroll_top, delta, desired) in DRAG_CASES {
            let state = State::new(
                Extent {
                    rows,
                    history,
                    cell_height: cell_height as f32,
                },
                scroll_top,
            );
            assert_eq!(
                state.desired_position_from_delta(delta),
                desired,
                "drag {delta}"
            );
        }
    }

    #[test]
    fn paint는_scroll_후_500ms와_hover_drag동안_보이고_100ms_800ms로_나타나고_사라진다() {
        let context = egui::Context::default();
        let rect = Rect::from_min_size(pos2(0.0, 0.0), vec2(SCREEN[0], SCREEN[1]));
        let mut scrollbar = Scrollbar::default();
        let bottom = HISTORY as f64 * f64::from(CELL_HEIGHT);
        let frame = |time: f64, events, history, scrollbar: &mut Scrollbar| {
            let mut output = context.run_ui(
                egui::RawInput {
                    time: Some(time),
                    screen_rect: Some(rect),
                    events,
                    ..Default::default()
                },
                |ui| {
                    let below_ruler = ui.painter().add(egui::Shape::Noop);
                    paint(
                        ui,
                        rect,
                        extent(history),
                        bottom,
                        scrollbar,
                        FOREGROUND,
                        below_ruler,
                    );
                },
            );
            output.textures_delta.clear();
            output
                .shapes
                .into_iter()
                .filter_map(|shape| match shape.shape {
                    egui::Shape::Rect(slider) if slider.rect.left() == rect.right() - WIDTH => {
                        Some((slider.rect, slider.fill))
                    }
                    _ => None,
                })
                .collect::<Vec<_>>()
        };
        let bar = Bar::new(rect, extent(HISTORY), bottom).unwrap();
        let shown = |painted: Vec<(Rect, Color32)>, alpha, opacity| {
            let [(painted_rect, color)] = painted.as_slice() else {
                panic!("expected one slider, painted {painted:?}")
            };
            assert_eq!(*painted_rect, bar.slider);
            let expected = slider_color(alpha, opacity);
            for (actual, wanted) in color.to_array().into_iter().zip(expected.to_array()) {
                assert!(
                    actual.abs_diff(wanted) <= COLOR_TOLERANCE,
                    "{color:?} != {expected:?}"
                );
            }
        };
        assert_eq!(bar.track.height(), ROWS as f32 * CELL_HEIGHT);
        assert!(frame(0.0, Vec::new(), HISTORY, &mut scrollbar).is_empty());
        let half_in = FADE_IN * f64::from(HALF);
        shown(
            frame(half_in, Vec::new(), HISTORY, &mut scrollbar),
            BASE_ALPHA,
            HALF,
        );
        shown(
            frame(FADE_IN, Vec::new(), HISTORY, &mut scrollbar),
            BASE_ALPHA,
            1.0,
        );
        let before_hide = HIDE_DELAY - FADE_IN;
        shown(
            frame(before_hide, Vec::new(), HISTORY, &mut scrollbar),
            BASE_ALPHA,
            1.0,
        );
        shown(
            frame(HIDE_DELAY, Vec::new(), HISTORY, &mut scrollbar),
            BASE_ALPHA,
            1.0,
        );
        let half_out = HIDE_DELAY + FADE_OUT * f64::from(HALF);
        shown(
            frame(half_out, Vec::new(), HISTORY, &mut scrollbar),
            BASE_ALPHA,
            HALF,
        );
        assert!(frame(HIDE_DELAY + FADE_OUT, Vec::new(), HISTORY, &mut scrollbar).is_empty());

        let hovered = 2.0;
        let body = pos2(rect.center().x, bar.slider.top() - 1.0);
        let entered = frame(hovered, vec![Event::PointerMoved(body)], 0, &mut scrollbar);
        assert!(entered.is_empty());
        assert!(frame(hovered + FADE_IN, Vec::new(), 0, &mut scrollbar).is_empty());
        frame(hovered + FADE_IN, Vec::new(), HISTORY, &mut scrollbar);
        let resting = hovered + HIDE_DELAY + FADE_OUT;
        shown(
            frame(resting, Vec::new(), HISTORY, &mut scrollbar),
            BASE_ALPHA,
            1.0,
        );
        let on_slider = resting + FADE_IN;
        let over = vec![Event::PointerMoved(bar.slider.center())];
        shown(
            frame(on_slider, over, HISTORY, &mut scrollbar),
            HOVER_ALPHA,
            1.0,
        );
        scrollbar.drag = Some(Drag {
            pointer: bar.slider.center(),
            state: bar.state,
        });
        let left = on_slider + FADE_IN;
        let gone = vec![Event::PointerGone];
        shown(
            frame(left, gone, HISTORY, &mut scrollbar),
            ACTIVE_ALPHA,
            1.0,
        );
        scrollbar.end_drag();
        let released = left + FADE_IN;
        shown(
            frame(released, Vec::new(), HISTORY, &mut scrollbar),
            BASE_ALPHA,
            1.0,
        );
        let fading = released + FADE_OUT * f64::from(HALF);
        shown(
            frame(fading, Vec::new(), HISTORY, &mut scrollbar),
            BASE_ALPHA,
            HALF,
        );
        assert!(frame(released + FADE_OUT, Vec::new(), HISTORY, &mut scrollbar).is_empty());
    }
}
