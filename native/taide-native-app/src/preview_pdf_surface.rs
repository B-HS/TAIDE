use eframe::egui::emath::GuiRounding;
use eframe::egui::{self, Color32, FontId, Id, Rect, Response, TextureHandle, Ui, pos2, vec2};
use taide_model::ids::TabId;
use taide_model::locale::ResolvedLocale;
use taide_native_ui::line_text;
use taide_native_ui::lucide_icons::{self, Lucide};
use taide_native_ui::ui_button::{self, Size, Spec, Variant};
use taide_native_ui::ui_tokens::{self, Tokens};

use crate::presentation::message;
use crate::preview_pdf::{Cache, MAX_ZOOM, MIN_ZOOM, Selection, ZOOM_DIVISOR};

const ICON_SIZE: f32 = 14.0;
pub(crate) const TEXT_SIZE: f32 = 12.0;
const TEXT_LINE_HEIGHT: f32 = 16.0;
pub(crate) const GAP: f32 = 8.0;
const HEADER_PADDING_X: i8 = 12;
const HEADER_PADDING_Y: i8 = 6;
const HEADER_BORDER: i8 = 1;
const DIVIDER_HEIGHT: f32 = 16.0;
const DIVIDER_WIDTH: f32 = 1.0;
const DIVIDER_MARGIN: f32 = 4.0;
const CANVAS_MARGIN: f32 = 16.0;
const PERCENT: u16 = 100;
const CONTROLS: usize = 7;
const BUTTONS: usize = 4;

pub struct Appearance {
    pub background: Color32,
    pub header: Color32,
    pub border: Color32,
    pub foreground: Color32,
    pub muted: Color32,
}

pub(crate) struct Output {
    pub(crate) external: bool,
    pub(crate) tooltips: Vec<crate::tooltips::Trigger>,
}

pub fn control_id(viewport: egui::ViewportId, tab: &TabId, key: &str) -> Id {
    if key == crate::preview_status::EXTERNAL_ACTION_KEY {
        return crate::preview_status::control_id(viewport, tab, key);
    }
    Id::new(("native-pdf-control", viewport, tab, key))
}

/// The page and zoom toolbar of the pdf and hwp previews: its text color, the
/// `text-editor-foreground` the ghost buttons inherit, and the tooltips its buttons own.
pub(crate) struct Toolbar<'a> {
    pub(crate) locale: &'a ResolvedLocale,
    pub(crate) foreground: Color32,
    pub(crate) tooltips: &'a mut Vec<crate::tooltips::Trigger>,
}

impl Toolbar<'_> {
    /// One `<Button variant='ghost' size='icon-xs'>` (`pdf-preview.tsx` 144-197,
    /// `hwp-preview.tsx` 133-156): a `size-3.5` lucide icon named by its `aria-label`, under the
    /// fixed control id that tooltips, focus return and tests address.
    pub(crate) fn button(
        &mut self,
        ui: &mut Ui,
        id: Id,
        key: &str,
        icon: Lucide,
        enabled: bool,
    ) -> Response {
        let label = message(self.locale, key, &[]);
        let spec = Spec {
            label: None,
            ..Spec::new("", Variant::Ghost, Size::IconXs)
        }
        .icon(
            lucide_icons::image(ui.ctx(), icon, ICON_SIZE, self.foreground),
            Some(ICON_SIZE),
        )
        .enabled(enabled)
        .color(Some(self.foreground));
        let tokens = Tokens::resolve(ui.ctx());
        let response = ui_button::show_with_id(ui, id, &label, spec, &tokens);
        self.tooltips.push(crate::tooltips::Trigger {
            response: response.clone(),
            label,
            align: egui::RectAlign::BOTTOM,
            focus_target: None,
        });
        response
    }
}

/// The bar above the page of the pdf and hwp previews: `contents`, `width` wide, in the middle of
/// the bar and the border below them.
pub(crate) fn bar(
    ui: &mut Ui,
    appearance: &Appearance,
    width: f32,
    contents: impl FnOnce(&mut Ui),
) {
    let frame = egui::Frame::NONE
        .fill(appearance.header)
        .inner_margin(egui::Margin {
            bottom: HEADER_PADDING_Y + HEADER_BORDER,
            ..egui::Margin::symmetric(HEADER_PADDING_X, HEADER_PADDING_Y)
        })
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.spacing_mut().item_spacing.x = GAP;
            ui.horizontal(|ui| {
                let start = ((ui.available_width() - width) / 2.0).max(0.0);
                ui.add_space(start.round_to_pixels(ui.pixels_per_point()));
                contents(ui);
            });
        });
    let rect = frame.response.rect;
    ui.painter().rect_filled(
        Rect::from_min_max(
            pos2(rect.left(), rect.bottom() - f32::from(HEADER_BORDER)),
            rect.max,
        ),
        egui::CornerRadius::ZERO,
        appearance.border,
    );
}

/// The `text-xs` label between the buttons of [`bar`].
pub(crate) fn bar_label(ui: &mut Ui, text: &str) {
    ui.add(line_text::Label::new(
        egui::RichText::new(text)
            .size(TEXT_SIZE)
            .line_height(Some(TEXT_LINE_HEIGHT)),
    ));
}

fn controls(
    ui: &mut Ui,
    tab: &TabId,
    selection: Selection,
    pages: usize,
    locale: &ResolvedLocale,
    appearance: &Appearance,
    tooltips: &mut Vec<crate::tooltips::Trigger>,
) -> Selection {
    let mut selected = selection;
    let page_label = message(
        locale,
        "preview.pdf.pageIndicator",
        &[
            ("current", &selection.page.to_string()),
            ("total", &pages.to_string()),
        ],
    );
    let percent_label = format!(
        "{}%",
        u16::from(selection.zoom) * PERCENT / u16::from(ZOOM_DIVISOR)
    );
    let font = FontId::proportional(TEXT_SIZE);
    let text_width = [page_label.as_str(), percent_label.as_str()]
        .iter()
        .map(|text| {
            ui.painter()
                .layout_no_wrap((*text).into(), font.clone(), appearance.foreground)
                .size()
                .x
        })
        .sum::<f32>();
    let width = Size::IconXs.height() * BUTTONS as f32
        + text_width
        + DIVIDER_WIDTH
        + DIVIDER_MARGIN * 2.0
        + GAP * (CONTROLS - 1) as f32;
    let mut toolbar = Toolbar {
        locale,
        foreground: appearance.foreground,
        tooltips,
    };
    let viewport = ui.ctx().viewport_id();
    let mut button = |ui: &mut Ui, key: &str, icon: Lucide, enabled: bool| {
        toolbar.button(ui, control_id(viewport, tab, key), key, icon, enabled)
    };
    bar(ui, appearance, width, |ui| {
        if button(
            ui,
            "preview.pdf.previousPage",
            Lucide::ChevronLeft,
            selection.page > 1,
        )
        .clicked()
        {
            selected.page -= 1;
        }
        bar_label(ui, &page_label);
        if button(
            ui,
            "preview.pdf.nextPage",
            Lucide::ChevronRight,
            selection.page < pages,
        )
        .clicked()
        {
            selected.page += 1;
        }
        let (rect, _) = ui.allocate_exact_size(
            vec2(DIVIDER_WIDTH + DIVIDER_MARGIN * 2.0, DIVIDER_HEIGHT),
            egui::Sense::hover(),
        );
        ui.painter().rect_filled(
            Rect::from_min_size(
                pos2(rect.left() + DIVIDER_MARGIN, rect.top()),
                vec2(DIVIDER_WIDTH, DIVIDER_HEIGHT),
            )
            .round_to_pixels(ui.pixels_per_point()),
            egui::CornerRadius::ZERO,
            appearance.border,
        );
        if button(
            ui,
            "preview.pdf.zoomOut",
            Lucide::ZoomOut,
            selection.zoom > MIN_ZOOM,
        )
        .clicked()
        {
            selected.zoom -= 1;
        }
        bar_label(ui, &percent_label);
        if button(
            ui,
            "preview.pdf.zoomIn",
            Lucide::ZoomIn,
            selection.zoom < MAX_ZOOM,
        )
        .clicked()
        {
            selected.zoom += 1;
        }
    });
    selected
}

fn canvas(ui: &mut Ui, tab: &TabId, generation: u64, texture: &TextureHandle, file_name: &str) {
    taide_native_ui::ui_scroll::show(
        ui,
        ("native-pdf-scroll", tab, generation),
        taide_native_ui::ui_scroll::Orientation::Both,
        egui::ScrollArea::both(),
        |ui| {
            let size = texture.size_vec2();
            let width = ui.available_width().max(size.x);
            ui.add_space(CANVAS_MARGIN);
            ui.allocate_ui_with_layout(
                vec2(width, size.y),
                egui::Layout::top_down(egui::Align::Center),
                |ui| {
                    let (rect, _) = ui.allocate_exact_size(size, egui::Sense::hover());
                    let shadow = ui_tokens::css_shadow([0, 1], 3, Color32::from_black_alpha(26));
                    ui.painter()
                        .add(shadow.as_shape(rect, egui::CornerRadius::ZERO));
                    ui.put(
                        rect,
                        egui::Image::new(texture)
                            .fit_to_exact_size(size)
                            .alt_text(file_name),
                    );
                },
            );
            ui.add_space(CANVAS_MARGIN);
        },
    );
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
) -> Output {
    let mut tooltips = Vec::new();
    cache.ensure(tab, path);
    ui.painter().rect_filled(
        ui.max_rect(),
        egui::CornerRadius::ZERO,
        appearance.background,
    );
    let status_appearance = crate::preview_status::Appearance {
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
                    &status_appearance,
                    "preview.pdf.loadFailed",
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
                        &status_appearance,
                        "preview.pdf.loadFailed",
                    );
            };
            let selection = cache.selection(tab).unwrap_or_default();
            let next = controls(ui, tab, selection, pages, locale, appearance, &mut tooltips);
            cache.change(tab, next);
            if let Some(texture) = cache.texture(tab) {
                canvas(ui, tab, cache.scroll_generation(tab), texture, file_name);
            }
            false
        })
        .inner;
    Output { external, tooltips }
}
