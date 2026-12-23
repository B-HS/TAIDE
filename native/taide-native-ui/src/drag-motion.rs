use egui::{Context, Pos2, Rect};

use crate::button_color_motion::{Motion, Timing};
use crate::css_motion;

const SORTING: Timing = Timing {
    duration: 0.2,
    x: css_motion::EASE_X,
    y: css_motion::EASE_Y,
};
const LANDING_SECONDS: f64 = 0.25;

#[derive(Clone, Copy, Debug)]
pub(crate) struct Clock {
    time: f64,
    frame: u64,
    is_reduced: bool,
}

impl Clock {
    pub(crate) fn read(context: &Context) -> Self {
        Self {
            time: context.input(|input| input.time),
            frame: context.cumulative_frame_nr(),
            is_reduced: css_motion::is_reduced_motion(context),
        }
    }
}

#[derive(Clone, Debug)]
struct Shifted<T> {
    item: T,
    motion: Motion,
    moving_frame: Option<u64>,
}

#[derive(Clone, Debug)]
pub(crate) struct Offsets<T>(Vec<Shifted<T>>);

impl<T> Default for Offsets<T> {
    fn default() -> Self {
        Self(Vec::new())
    }
}

impl<T: Clone + PartialEq> Offsets<T> {
    pub(crate) fn sample(&mut self, item: &T, target: f32, clock: Clock) -> f32 {
        if clock.is_reduced {
            self.0.clear();
            return target;
        }
        let index = match self.0.iter().position(|shifted| &shifted.item == item) {
            Some(index) => index,
            None if target == 0.0 => return 0.0,
            None => {
                self.0.push(Shifted {
                    item: item.clone(),
                    motion: Motion::resting(SORTING, [0.0; 4], clock.time, clock.frame),
                    moving_frame: None,
                });
                self.0.len() - 1
            }
        };
        let shifted = &mut self.0[index];
        let (value, is_moving) =
            shifted
                .motion
                .sample_value([target, 0.0, 0.0, 0.0], clock.time, clock.frame);
        shifted.moving_frame = is_moving.then_some(clock.frame);
        if !is_moving && target == 0.0 {
            self.0.swap_remove(index);
        }
        value[0]
    }

    pub(crate) fn clear(&mut self) {
        self.0.clear();
    }

    pub(crate) fn is_moving(&self, clock: Clock) -> bool {
        self.0
            .iter()
            .any(|shifted| shifted.moving_frame == Some(clock.frame))
    }
}

#[derive(Clone, Debug)]
pub(crate) struct Landing<P> {
    pub(crate) press: P,
    from: Option<Rect>,
    started: f64,
}

impl<P> Landing<P> {
    pub(crate) fn new(press: P, from: Option<Rect>, clock: Clock) -> Option<Self> {
        (!clock.is_reduced).then_some(Self {
            press,
            from,
            started: clock.time,
        })
    }

    pub(crate) fn has_preview(&self) -> bool {
        self.from.is_some()
    }

    pub(crate) fn is_over(&self, clock: Clock) -> bool {
        clock.is_reduced || clock.time - self.started >= LANDING_SECONDS
    }

    pub(crate) fn preview(&self, to: Pos2, clock: Clock) -> Option<Rect> {
        let progress = ((clock.time - self.started) / LANDING_SECONDS) as f32;
        self.from
            .map(|from| from.translate((to - from.min) * css_motion::ease(progress)))
    }
}
