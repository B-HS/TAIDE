use egui::epaint::RectShape;
use egui::{Color32, FullOutput, Mesh, Rect, Shape, TextFormat, TextureId, pos2};

use crate::font_families::{BOLD_FAMILY, CODE_BOLD_FAMILY, MEDIUM_FAMILY, SEMIBOLD_FAMILY};

pub(crate) struct Text {
    pub(crate) value: String,
    pub(crate) rect: Rect,
    pub(crate) formats: Vec<TextFormat>,
    pub(crate) color: Color32,
    pub(crate) is_elided: bool,
}

impl Text {
    pub(crate) fn format(&self) -> &TextFormat {
        &self.formats[0]
    }

    pub(crate) fn family(&self) -> String {
        self.format().font_id.family.to_string()
    }
}

pub(crate) fn shapes(drawing: &FullOutput) -> Vec<Shape> {
    let mut pending = drawing
        .shapes
        .iter()
        .rev()
        .map(|clipped| clipped.shape.clone())
        .collect::<Vec<_>>();
    let mut flat = Vec::new();
    while let Some(shape) = pending.pop() {
        match shape {
            Shape::Vec(shapes) => pending.extend(shapes.into_iter().rev()),
            shape => flat.push(shape),
        }
    }
    flat
}

pub(crate) fn texts(drawing: &FullOutput) -> Vec<Text> {
    shapes(drawing)
        .into_iter()
        .filter_map(|shape| match shape {
            Shape::Text(text) => {
                let formats = text
                    .galley
                    .job
                    .sections
                    .iter()
                    .map(|section| section.format.clone())
                    .collect::<Vec<_>>();
                let painted = text
                    .galley
                    .rows
                    .iter()
                    .flat_map(|row| row.visuals.mesh.vertices.first())
                    .map(|vertex| vertex.color)
                    .find(|color| *color != Color32::PLACEHOLDER);
                Some(Text {
                    value: text.galley.job.text.clone(),
                    rect: text.galley.rect.translate(text.pos.to_vec2()),
                    color: text
                        .override_text_color
                        .or(painted)
                        .unwrap_or(text.fallback_color),
                    is_elided: text.galley.elided,
                    formats: (!formats.is_empty()).then_some(formats)?,
                })
            }
            _ => None,
        })
        .collect()
}

pub(crate) fn text(drawing: &FullOutput, value: &str) -> Text {
    text_in(drawing, value, Rect::EVERYTHING)
}

pub(crate) fn text_in(drawing: &FullOutput, value: &str, area: Rect) -> Text {
    texts(drawing)
        .into_iter()
        .find(|text| text.value == value && area.contains(text.rect.center()))
        .unwrap_or_else(|| panic!("{value} is not painted in {area:?}"))
}

pub(crate) fn boxes(drawing: &FullOutput) -> Vec<RectShape> {
    shapes(drawing)
        .into_iter()
        .filter_map(|shape| match shape {
            Shape::Rect(rect) => Some(rect),
            _ => None,
        })
        .collect()
}

pub(crate) fn bordered(drawing: &FullOutput, rect: Rect) -> RectShape {
    boxes(drawing)
        .into_iter()
        .find(|shape| shape.stroke.width > 0.0 && is_near(shape.rect, rect))
        .unwrap_or_else(|| panic!("no border is painted at {rect:?}"))
}

pub(crate) fn is_near(left: Rect, right: Rect) -> bool {
    const TOLERANCE: f32 = 0.1;
    (left.min - right.min).abs().max_elem() <= TOLERANCE
        && (left.max - right.max).abs().max_elem() <= TOLERANCE
}

pub(crate) fn meshes(drawing: &FullOutput) -> Vec<Mesh> {
    shapes(drawing)
        .into_iter()
        .filter_map(|shape| match shape {
            Shape::Mesh(mesh) => Some(std::sync::Arc::unwrap_or_clone(mesh)),
            _ => None,
        })
        .collect()
}

pub(crate) fn has_edge_fade(drawing: &FullOutput, area: Rect) -> bool {
    meshes(drawing).iter().any(|mesh| {
        mesh.texture_id == TextureId::default()
            && area.contains(mesh.calc_bounds().center())
            && mesh.vertices.iter().any(|vertex| vertex.color.a() == 0)
            && mesh.vertices.iter().any(|vertex| vertex.color.a() > 0)
    })
}

pub(crate) fn register_weights(context: &egui::Context) {
    let mut fonts = egui::FontDefinitions::default();
    let proportional = fonts.families[&egui::FontFamily::Proportional].clone();
    let monospace = fonts.families[&egui::FontFamily::Monospace].clone();
    for (name, faces) in [
        (MEDIUM_FAMILY, &proportional),
        (SEMIBOLD_FAMILY, &proportional),
        (BOLD_FAMILY, &proportional),
        (CODE_BOLD_FAMILY, &monospace),
    ] {
        fonts
            .families
            .insert(egui::FontFamily::Name(name.into()), faces.clone());
    }
    context.set_fonts(fonts);
}

pub(crate) fn screen(size: [f32; 2]) -> Rect {
    Rect::from_min_max(pos2(0.0, 0.0), pos2(size[0], size[1]))
}
