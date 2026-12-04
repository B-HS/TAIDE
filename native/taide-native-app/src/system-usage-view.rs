pub(crate) use taide_native_ui::system_usage_view::{
    Appearance, Icon, show_detail, show_prepared_status,
};

#[cfg(test)]
pub(crate) use eframe::egui;
#[cfg(test)]
pub(crate) use eframe::egui::{Color32, Rect, vec2};
#[cfg(test)]
pub(crate) use taide_model::locale::ResolvedLocale;
#[cfg(test)]
pub(crate) use taide_model::system::{SystemUsage, SystemUsageProcess, SystemUsageProcessKind};
#[cfg(test)]
pub(crate) use taide_native_ui::system_usage_view::{
    BORDER, BYTES_PER_MEBIBYTE, GROUPS, HEIGHT_RATIO, ICON_SIZE, MAX_WIDTH, show_status,
    summary_text,
};
#[cfg(test)]
pub(crate) use taide_native_ui::ui_tokens::Tokens;

#[cfg(test)]
#[path = "system-usage-view-tests.rs"]
mod tests;
