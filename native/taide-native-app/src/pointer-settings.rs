use eframe::egui;

#[cfg(not(target_os = "macos"))]
const DOUBLE_CLICK_SECONDS: f64 = 0.5;

/// How far apart two presses may be and still be a double click: the interval the user set in the
/// system settings, which a browser's `dblclick` follows too.
#[cfg(target_os = "macos")]
pub(crate) fn double_click_seconds() -> f64 {
    objc2_app_kit::NSEvent::doubleClickInterval()
}

#[cfg(not(target_os = "macos"))]
pub(crate) fn double_click_seconds() -> f64 {
    DOUBLE_CLICK_SECONDS
}

pub(crate) fn apply(context: &egui::Context) {
    let seconds = double_click_seconds();
    context.options_mut(|options| options.input_options.max_double_click_delay = seconds);
}
