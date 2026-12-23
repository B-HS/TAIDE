use egui::{Align, Color32, FontId, Layout, Rect, RichText, Sense, Ui, Vec2, pos2, vec2};
use taide_model::locale::ResolvedLocale;

use crate::lucide_icons::{self, Lucide};
use crate::ui_button::{self, Size, Variant};
use crate::ui_tokens::Tokens;
use crate::{line_text, presentation};

const FONT_SIZE: f32 = 12.0;
const LINE_HEIGHT: f32 = 16.0;
const ICON_SIZE: f32 = 14.0;
const PADDING_X: i8 = 12;
const PADDING_Y: i8 = 6;
const BACKGROUND_ALPHA: f32 = 0.15;
const ITEM_GAP: f32 = 8.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BannerVariant {
    ChangedOnDisk,
    MirrorRestored,
    MirrorRestoredConflict,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BannerAction {
    ViewDisk,
    KeepMine,
    Dismiss,
}

pub struct BannerAppearance {
    pub error: Color32,
    pub warning: Color32,
}

pub struct BannerOutput {
    pub action: Option<BannerAction>,
    pub actions: Vec<(BannerAction, Rect)>,
    pub rect: Rect,
}

pub fn show(
    ui: &mut Ui,
    locale: &ResolvedLocale,
    appearance: &BannerAppearance,
    variant: BannerVariant,
) -> BannerOutput {
    let (key, color) = match variant {
        BannerVariant::ChangedOnDisk => ("editor.changedOnDisk", appearance.error),
        BannerVariant::MirrorRestored => ("editor.mirrorRestored", appearance.warning),
        BannerVariant::MirrorRestoredConflict => {
            ("editor.mirrorRestoredConflict", appearance.error)
        }
    };
    let choices: &[(BannerAction, &str, Variant)] = if variant == BannerVariant::MirrorRestored {
        &[(BannerAction::Dismiss, "common.close", Variant::Ghost)]
    } else {
        &[
            (BannerAction::KeepMine, "editor.keepMine", Variant::Ghost),
            (
                BannerAction::ViewDisk,
                "editor.viewDiskContent",
                Variant::Outline,
            ),
        ]
    };
    let icon = if variant == BannerVariant::MirrorRestored {
        Lucide::Info
    } else {
        Lucide::TriangleAlert
    };
    let labels = choices
        .iter()
        .map(|(_, label, _)| presentation::message(locale, label, &[]))
        .collect::<Vec<_>>();
    let button = |index: usize| {
        ui_button::Spec::new(&labels[index], choices[index].2, Size::Xs).color(Some(color))
    };
    let message = presentation::message(locale, key, &[]);
    let styled = |text: &str| {
        RichText::new(text)
            .size(FONT_SIZE)
            .line_height(Some(LINE_HEIGHT))
            .color(color)
    };
    let mut action = None;
    let mut actions = Vec::new();
    let width = ui.available_width();
    let response = egui::Frame::NONE
        .fill(color.gamma_multiply(BACKGROUND_ALPHA))
        .inner_margin(egui::Margin::symmetric(PADDING_X, PADDING_Y))
        .show(ui, |ui| {
            let inner = (width - f32::from(PADDING_X) * 2.0).max(0.0);
            let buttons = (0..choices.len())
                .map(|index| button(index).natural_width(ui) + ITEM_GAP)
                .sum::<f32>();
            let (narrowest, _) = crate::editor_markup::text_widths(
                ui,
                egui::text::LayoutJob::simple(
                    message.clone(),
                    FontId::proportional(FONT_SIZE),
                    color,
                    f32::INFINITY,
                ),
            );
            let message_width = (inner - ICON_SIZE - ITEM_GAP - buttons).max(narrowest.ceil());
            let message_height = egui::WidgetText::from(styled(&message))
                .into_galley(
                    ui,
                    Some(egui::TextWrapMode::Wrap),
                    message_width,
                    egui::TextStyle::Body,
                )
                .size()
                .y;
            let (row, _) = ui.allocate_exact_size(
                vec2(inner, message_height.max(Size::Xs.height())),
                Sense::hover(),
            );
            let center = row.center().y;
            lucide_icons::paint(
                ui.painter(),
                Rect::from_min_size(
                    pos2(row.left(), center - ICON_SIZE / 2.0),
                    Vec2::splat(ICON_SIZE),
                ),
                icon,
                color,
            );
            let text = Rect::from_min_size(
                pos2(
                    row.left() + ICON_SIZE + ITEM_GAP,
                    center - message_height / 2.0,
                ),
                vec2(message_width, message_height),
            );
            ui.new_child(egui::UiBuilder::new().max_rect(text))
                .add(line_text::Label::new(styled(&message)).wrap());
            let row = row.with_max_x(row.right().max(text.right() + buttons));
            let mut row = ui.new_child(
                egui::UiBuilder::new()
                    .max_rect(row)
                    .layout(Layout::right_to_left(Align::Center)),
            );
            row.spacing_mut().item_spacing.x = ITEM_GAP;
            let tokens = Tokens::resolve(row.ctx());
            for (index, (choice, _, _)) in choices.iter().enumerate() {
                let response = ui_button::show(&mut row, button(index), &tokens);
                actions.push((*choice, response.rect));
                if response.clicked() {
                    action = Some(*choice);
                }
            }
        });
    BannerOutput {
        action,
        actions,
        rect: response.response.rect,
    }
}

#[cfg(test)]
#[path = "conflict-banner-tests.rs"]
mod tests;
