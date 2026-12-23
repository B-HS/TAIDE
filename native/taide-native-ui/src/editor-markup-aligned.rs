use egui::{Align, Ui};
use taide_native_editor::documentation::Inline;

use super::marks::{self, CHECKBOX_SIZE};
use super::text::{self, Decoration, Flow};
use super::{Colors, Provider, TextWeight, inline_font};
use crate::editor_surface::EditorAppearance;
use crate::line_text;

const CENTER_FRACTION: f32 = 0.5;

pub(super) fn show(
    ui: &mut Ui,
    contents: &[Inline],
    appearance: &EditorAppearance,
    colors: Colors,
    provider: &mut (impl Provider + ?Sized),
    size: f32,
    weight: TextWeight,
) -> bool {
    show_with_prefix(
        ui,
        contents,
        appearance,
        colors,
        provider,
        AlignedText {
            size,
            weight,
            prefix: None,
        },
    )
}

pub(super) struct AlignedText {
    pub(super) size: f32,
    pub(super) weight: TextWeight,
    pub(super) prefix: Option<bool>,
}

pub(super) fn show_with_prefix(
    ui: &mut Ui,
    contents: &[Inline],
    appearance: &EditorAppearance,
    colors: Colors,
    provider: &mut (impl Provider + ?Sized),
    AlignedText {
        size,
        weight,
        prefix,
    }: AlignedText,
) -> bool {
    let alignment = ui.layout().horizontal_align();
    if (alignment == Align::Min && prefix.is_none())
        || contents.iter().any(|inline| match inline {
            Inline::Text(span) => span.style.code,
            Inline::Image { .. } | Inline::Input { .. } => true,
            Inline::Break => false,
        })
    {
        return false;
    }
    let mut job = egui::text::LayoutJob::default();
    let mut links = Vec::new();
    let mut decorations = Vec::new();
    let mut character_count = 0;
    for inline in contents {
        match inline {
            Inline::Text(span) => {
                let mut format = egui::TextFormat {
                    font_id: inline_font(ui, span.style, appearance, size, weight, true),
                    color: colors.foreground,
                    italics: span.style.italic,
                    line_height: Some(appearance.line_height),
                    ..Default::default()
                };
                if span.link.is_some() {
                    format.color = colors.link;
                }
                job.append(&span.text, 0.0, format);
                let end = character_count + span.text.chars().count();
                decorations.push((character_count..end, Decoration::new(span, colors)));
                if let Some(link) = &span.link {
                    links.push((character_count..end, link));
                }
                character_count = end;
            }
            Inline::Break => {
                job.append(
                    "\n",
                    0.0,
                    egui::TextFormat {
                        font_id: egui::FontId::proportional(size),
                        line_height: Some(appearance.line_height),
                        ..Default::default()
                    },
                );
                character_count += 1;
            }
            Inline::Image { .. } | Inline::Input { .. } => unreachable!(),
        }
    }
    if prefix.is_some()
        && let Some(section) = job.sections.first_mut()
    {
        section.leading_space += CHECKBOX_SIZE + super::preview::space_width(ui);
    }
    job.halign = alignment;
    job.wrap.max_width = ui.available_width();
    let name = job.text.clone();
    let flow = Flow::new(ui, job);
    for (range, _) in &mut links {
        *range = flow.range(range.clone());
    }
    for (range, _) in &mut decorations {
        *range = flow.range(range.clone());
    }
    let galley = ui.fonts_mut(|fonts| fonts.layout_job(flow.job));
    let galley = if prefix.is_some() && alignment != Align::Min {
        let mut galley = std::sync::Arc::unwrap_or_clone(galley);
        let prefix_width = CHECKBOX_SIZE + super::preview::space_width(ui);
        if let Some(first) = galley.rows.first_mut()
            && alignment == Align::Center
        {
            first.pos.x += prefix_width * CENTER_FRACTION;
        }
        galley.rect =
            galley
                .rows
                .iter()
                .enumerate()
                .fold(egui::Rect::NOTHING, |rect, (index, row)| {
                    let mut bounds = row.rect();
                    if index == 0 {
                        bounds.min.x -= prefix_width;
                    }
                    rect.union(bounds)
                });
        galley.mesh_bounds = galley.rows.iter().fold(egui::Rect::NOTHING, |rect, row| {
            rect.union(row.visuals.mesh_bounds.translate(row.pos.to_vec2()))
        });
        std::sync::Arc::new(galley)
    } else {
        galley
    };
    let has_links = !links.is_empty();
    let mut label = line_text::Label::new(galley.clone())
        .selectable(false)
        .name(name);
    if has_links {
        label = label.sense(egui::Sense::click())
    }
    let response = ui.add(label);
    let origin = match alignment {
        Align::Min => response.rect.left_top(),
        Align::Center => response.rect.center_top(),
        Align::Max => response.rect.right_top(),
    };
    let galley = line_text::centered_at(galley, origin.y);
    text::paint_decorations(ui, origin, &galley, size, &decorations);
    if let Some(checked) = prefix
        && let Some(row) = galley.rows.first()
    {
        let baseline = row
            .glyphs
            .first()
            .map_or(appearance.line_height, |glyph| glyph.pos.y);
        let prefix_width = CHECKBOX_SIZE + super::preview::space_width(ui);
        let first_x = row.glyphs.first().map_or(prefix_width, |glyph| glyph.pos.x);
        marks::checkbox_on_line(
            ui,
            origin + row.pos.to_vec2() + egui::vec2(first_x - prefix_width, baseline),
            checked,
        );
    }
    if !has_links {
        return true;
    }
    ui.ctx()
        .register_pointer_preserves_keyboard_focus(response.id);
    let Some(position) = ui.input(|input| input.pointer.hover_pos()) else {
        return true;
    };
    if !response.contains_pointer() {
        return true;
    }
    let mut character = 0;
    for row in &galley.rows {
        for glyph in &row.glyphs {
            let rect = glyph
                .logical_rect()
                .translate(origin.to_vec2() + row.pos.to_vec2());
            if rect.contains(position)
                && let Some((_, link)) = links.iter().find(|(range, _)| range.contains(&character))
            {
                if response.clicked() {
                    provider.open_link(ui, &link.target);
                }
                let response = response.on_hover_cursor(egui::CursorIcon::PointingHand);
                if !link.title.is_empty() {
                    response.on_hover_text(&link.title);
                }
                return true;
            }
            character += 1;
        }
        if row.ends_with_newline {
            character += 1
        }
    }
    true
}
