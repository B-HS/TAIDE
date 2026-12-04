use taide_model::locale::ResolvedLocale;

pub use taide_native_ui::explorer_toolbar::{GAP, KEYS, WIDTH, button};

#[cfg(test)]
pub(crate) use taide_native_ui::egui;
#[cfg(test)]
pub(crate) use taide_native_ui::egui::vec2;

#[cfg(test)]
#[path = "explorer-tooltip-tests.rs"]
mod tests;

pub(crate) fn show_tooltips(
    output: &crate::explorer::Output,
    locale: &ResolvedLocale,
    tooltips: &crate::tooltips::Provider,
    appearance: &crate::tooltips::Appearance,
) {
    taide_native_ui::explorer_toolbar::show_tooltips(
        &output.toolbar,
        output.input.as_ref(),
        output.validation_error.as_deref(),
        locale,
        tooltips,
        appearance,
    );
}
