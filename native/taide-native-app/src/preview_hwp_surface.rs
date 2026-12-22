use eframe::egui::{self, FontId, Id, Stroke, Ui, vec2};
use taide_model::{ids::TabId, locale::ResolvedLocale};
use taide_native_ui::lucide_icons::Lucide;
use taide_native_ui::ui_button::Size;

use crate::presentation::message;
use crate::preview::Display;
use crate::preview_hwp::Cache;
pub use crate::preview_pdf_surface::Appearance;
use crate::preview_pdf_surface::Toolbar;

const TEXT_SIZE: f32 = 12.0;
const GAP: f32 = 8.0;
const HEADER_PADDING_X: i8 = 12;
const HEADER_PADDING_Y: i8 = 6;
const DIVIDER_WIDTH: f32 = 1.0;
const CANVAS_MARGIN: f32 = 16.0;

pub fn control_id(viewport: egui::ViewportId, tab: &TabId, key: &str) -> Id {
    if key == crate::preview_status::EXTERNAL_ACTION_KEY {
        return crate::preview_status::control_id(viewport, tab, key);
    }
    Id::new(("native-hwp-control", viewport, tab, key))
}

pub fn show(
    ui: &mut Ui,
    cache: &mut Cache,
    tab: &TabId,
    path: &str,
    file_name: &str,
    locale: &ResolvedLocale,
    appearance: &Appearance,
) -> bool {
    show_with_tooltips(ui, cache, tab, path, file_name, locale, appearance).external
}

pub(crate) fn show_with_tooltips(
    ui: &mut Ui,
    cache: &mut Cache,
    tab: &TabId,
    path: &str,
    file_name: &str,
    locale: &ResolvedLocale,
    appearance: &Appearance,
) -> crate::preview_pdf_surface::Output {
    let mut tooltips = Vec::new();
    cache.ensure(tab, path);
    ui.painter().rect_filled(
        ui.max_rect(),
        egui::CornerRadius::ZERO,
        appearance.background,
    );
    let status = crate::preview_status::Appearance {
        background: appearance.background,
        border: appearance.border,
        foreground: appearance.foreground,
        muted: appearance.muted,
    };
    let external = ui
        .scope(|ui| {
            ui.visuals_mut().override_text_color = Some(appearance.foreground);
            ui.spacing_mut().item_spacing.y = 0.0;
            if let Some(failure) = cache.error(tab) {
                return crate::preview_status::show(
                    ui,
                    tab,
                    Some(failure),
                    file_name,
                    locale,
                    &status,
                    "preview.hwp.loadFailed",
                );
            }
            let Some(pages) = cache.total_pages(tab) else {
                return cache.has_source(tab)
                    && crate::preview_status::show(
                        ui,
                        tab,
                        None,
                        file_name,
                        locale,
                        &status,
                        "preview.hwp.loadFailed",
                    );
            };
            if pages == 0 {
                crate::preview_status::show_empty(ui, locale, &status, "preview.hwp.noPages");
                return false;
            }
            let page = cache.selection(tab).unwrap_or_default();
            let label = message(
                locale,
                "preview.hwp.pageIndicator",
                &[
                    ("current", &(page + 1).to_string()),
                    ("total", &pages.to_string()),
                ],
            );
            let text_width = ui
                .painter()
                .layout_no_wrap(
                    label.clone(),
                    FontId::proportional(TEXT_SIZE),
                    appearance.foreground,
                )
                .size()
                .x;
            let width = Size::IconXs.height() * 2.0 + GAP * 2.0 + text_width;
            let mut toolbar = Toolbar {
                locale,
                foreground: appearance.foreground,
                tooltips: &mut tooltips,
            };
            let viewport = ui.ctx().viewport_id();
            let mut button = |ui: &mut Ui, key: &str, icon: Lucide, enabled: bool| {
                toolbar.button(ui, control_id(viewport, tab, key), key, icon, enabled)
            };
            let frame = egui::Frame::NONE
                .fill(appearance.header)
                .inner_margin(egui::Margin::symmetric(HEADER_PADDING_X, HEADER_PADDING_Y))
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.spacing_mut().item_spacing.x = GAP;
                    ui.horizontal(|ui| {
                        ui.add_space(((ui.available_width() - width) / 2.0 - GAP).max(0.0));
                        if button(
                            ui,
                            "preview.hwp.previousPage",
                            Lucide::ChevronLeft,
                            page > 0,
                        )
                        .clicked()
                        {
                            cache.change(tab, page - 1);
                        }
                        ui.label(egui::RichText::new(&label).size(TEXT_SIZE));
                        if button(
                            ui,
                            "preview.hwp.nextPage",
                            Lucide::ChevronRight,
                            page + 1 < pages,
                        )
                        .clicked()
                        {
                            cache.change(tab, page + 1);
                        }
                    });
                });
            ui.painter().hline(
                frame.response.rect.x_range(),
                frame.response.rect.bottom(),
                Stroke::new(DIVIDER_WIDTH, appearance.border),
            );
            if let Some(picture) = cache.picture(tab) {
                taide_native_ui::ui_scroll::show(
                    ui,
                    ("native-hwp-scroll", tab, cache.scroll_generation(tab)),
                    taide_native_ui::ui_scroll::Orientation::Both,
                    egui::ScrollArea::both(),
                    |ui| {
                        let available = ui.available_width();
                        let size = Display::page(available, ui.ctx()).drawn(picture.natural);
                        ui.add_space(CANVAS_MARGIN);
                        ui.allocate_ui_with_layout(
                            vec2(available, size.y),
                            egui::Layout::top_down(egui::Align::Center),
                            |ui| {
                                ui.add(
                                    egui::Image::new(&picture.texture)
                                        .maintain_aspect_ratio(false)
                                        .fit_to_exact_size(size)
                                        .alt_text(&label),
                                );
                            },
                        );
                        ui.add_space(CANVAS_MARGIN);
                    },
                );
            }
            false
        })
        .inner;
    crate::preview_pdf_surface::Output { external, tooltips }
}
