use egui::{Color32, Context, Id, Shape};

const REDUCED_MOTION_KEY: &str = "css-reduced-motion";
pub(crate) const EASE_X: [f64; 2] = [0.25, 0.25];
pub(crate) const EASE_Y: [f64; 2] = [0.1, 1.0];
const BEZIER_ITERATIONS: usize = 48;

fn reduced_motion_id() -> Id {
    Id::new(REDUCED_MOTION_KEY)
}

/// Whether menus and dialogs open and close at once instead of over their CSS transition, from the
/// system's reduced motion setting. The host sets it every frame.
pub fn set_reduced_motion(context: &Context, is_reduced: bool) {
    context.data_mut(|data| data.insert_temp(reduced_motion_id(), is_reduced));
}

pub(crate) fn is_reduced_motion(context: &Context) -> bool {
    context
        .data(|data| data.get_temp(reduced_motion_id()))
        .unwrap_or_default()
}

/// CSS `opacity` on a shape that is already painted.
pub(crate) fn fade(shape: &mut Shape, opacity: f32) {
    egui::epaint::shape_transform::adjust_colors(shape, move |color| {
        if *color != Color32::PLACEHOLDER {
            *color = color.gamma_multiply(opacity);
        }
    });
}

pub fn ease(progress: f32) -> f32 {
    cubic_bezier(progress, EASE_X, EASE_Y)
}

pub fn cubic_bezier(progress: f32, x: [f64; 2], y: [f64; 2]) -> f32 {
    if progress <= 0.0 || progress >= 1.0 {
        return progress.clamp(0.0, 1.0);
    }
    let coordinate = |t: f64, [first, second]: [f64; 2]| {
        let inverse = 1.0 - t;
        3.0 * inverse * inverse * t * first + 3.0 * inverse * t * t * second + t * t * t
    };
    let mut low = 0.0;
    let mut high = 1.0;
    for _ in 0..BEZIER_ITERATIONS {
        let t = (low + high) * 0.5;
        if coordinate(t, x) < f64::from(progress) {
            low = t;
        } else {
            high = t;
        }
    }
    coordinate((low + high) * 0.5, y) as f32
}
