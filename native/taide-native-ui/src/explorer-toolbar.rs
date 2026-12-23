use std::collections::HashMap;

use egui::{self, Color32, Id, Rect, Response, Ui, Vec2, vec2};
use taide_model::locale::ResolvedLocale;

use crate::lucide_icons::{self, Lucide};
use crate::ui_focus;
use crate::ui_tokens::RADIUS_SM;

const BUTTON_SIZE: f32 = 24.0;
const ICON_SIZE: f32 = 16.0;
pub const GAP: f32 = 2.0;
pub const WIDTH: f32 = BUTTON_SIZE * 4.0 + GAP * 3.0;
pub const KEYS: [&str; 4] = [
    "explorer.newFile",
    "explorer.newFolder",
    "explorer.refresh",
    "explorer.collapseAll",
];

/// The colors of `TOOLBAR_BUTTON_CLASS` (`file-tree-toolbar.tsx`) and of the keyboard focus outline.
#[derive(Clone, Copy, Debug)]
pub struct Colors {
    pub icon: Color32,
    pub hovered_icon: Color32,
    pub hover: Color32,
    pub focus: Color32,
}

fn icon(key: &str) -> Option<Lucide> {
    match key {
        "explorer.newFile" => Some(Lucide::FilePlus),
        "explorer.newFolder" => Some(Lucide::FolderPlus),
        "explorer.refresh" => Some(Lucide::RefreshCw),
        "explorer.collapseAll" => Some(Lucide::ChevronsDownUp),
        _ => None,
    }
}

pub fn button(
    ui: &mut Ui,
    key: &str,
    id: Id,
    opacity: f32,
    colors: Colors,
    locale: &ResolvedLocale,
) -> Response {
    let label = crate::presentation::message(locale, key, &[]);
    let (_, rect) = ui.allocate_space(vec2(BUTTON_SIZE, BUTTON_SIZE));
    let response = ui.interact(rect, id, egui::Sense::click());
    response.widget_info(|| {
        egui::WidgetInfo::labeled(egui::WidgetType::Button, ui.is_enabled(), &label)
    });
    if ui.is_rect_visible(rect) {
        let mut painter = ui.painter().clone();
        painter.multiply_opacity(opacity);
        let is_hovered = response.hovered();
        if is_hovered {
            painter.rect_filled(rect, RADIUS_SM, colors.hover);
        }
        ui_focus::paint_outline(ui, &response, rect, RADIUS_SM, colors.focus);
        if let Some(icon) = icon(key) {
            lucide_icons::paint(
                &painter,
                Rect::from_center_size(rect.center(), Vec2::splat(ICON_SIZE)),
                icon,
                if is_hovered {
                    colors.hovered_icon
                } else {
                    colors.icon
                },
            );
        }
    }
    response
}

pub fn show_tooltips(
    toolbar: &HashMap<&'static str, Response>,
    input: Option<&Response>,
    validation_error: Option<&str>,
    locale: &ResolvedLocale,
    tooltips: &crate::tooltips::Provider,
    appearance: &crate::tooltips::Appearance,
) {
    for key in KEYS {
        if let Some(response) = toolbar.get(key) {
            tooltips.show(
                response,
                &crate::presentation::message(locale, key, &[]),
                egui::RectAlign::BOTTOM,
                appearance,
            );
        }
    }
    if let Some(input) = input {
        if validation_error.is_some() {
            input.ctx.accesskit_node_builder(input.id, |node| {
                node.set_invalid(egui::accesskit::Invalid::True);
            });
        }
        tooltips.show_controlled(input, validation_error, egui::RectAlign::BOTTOM, appearance);
    }
}
