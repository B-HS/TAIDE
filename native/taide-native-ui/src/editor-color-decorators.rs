use std::sync::Arc;

use egui::{Color32, Painter, Rect, Stroke, StrokeKind, pos2, vec2};
use taide_native_editor::decoration::{DecorationKind, DecorationLayer};
use taide_native_editor::display_map::ColorSwatch;
use taide_native_editor::document::{DocumentId, DocumentSnapshot};
use taide_native_editor::store::EditorStore;

pub(crate) const CHARACTER: char = '\u{00a0}';
pub(crate) const ADVANCE_EM: f32 = 1.2;
const MARGIN_EM: f32 = 0.2;
const SIZE_EM: f32 = 0.8;
const BORDER_EM: f32 = 0.1;
const HALF: f32 = 0.5;
const LIGHT_THEME_BORDER: Color32 = Color32::BLACK;
const DARK_THEME_BORDER: Color32 = Color32::from_rgb(0xee, 0xee, 0xee);

/// The color decorators of one document: each item spans one color and its inline background
/// is the swatch color. The editor tracks the layer through edits made since its revision.
#[derive(Debug, Clone, PartialEq)]
pub struct ColorDecorations {
    pub document: DocumentId,
    pub layer: Arc<DecorationLayer>,
}

pub(crate) type Swatches = (u64, Arc<[ColorSwatch]>);

/// The swatches of `document`: the decorations at its revision, or tracked to it through the
/// edits `store` recorded since.
pub(crate) fn swatches(
    decorations: Option<&ColorDecorations>,
    store: &EditorStore,
    document: &DocumentSnapshot,
) -> Option<Swatches> {
    let decorations = decorations.filter(|decorations| decorations.document == document.id)?;
    let tracked;
    let layer = if decorations.layer.revision() == document.revision {
        &*decorations.layer
    } else {
        let changes = store
            .changes_since(document.id, decorations.layer.revision())
            .ok()?;
        tracked = decorations
            .layer
            .tracking(changes)
            .filter(|layer| layer.revision() == document.revision)?
            .into_owned();
        &tracked
    };
    let items = layer
        .items()
        .iter()
        .filter(|item| {
            let start = item.bytes.start;
            !item.bytes.is_empty()
                && start < document.rope.len_bytes()
                && document
                    .rope
                    .char_to_byte(document.rope.byte_to_char(start))
                    == start
        })
        .filter_map(|item| match item.kind {
            DecorationKind::Inline(style) => style.background.map(|color| ColorSwatch {
                byte: item.bytes.start,
                color,
            }),
            _ => None,
        })
        .collect::<Arc<[_]>>();
    Some((document.revision, items))
}

/// The box of a swatch whose [`ADVANCE_EM`] wide room starts at `left`
/// (`.colorpicker-color-decoration`: 0.8em square with 0.2em side margins).
pub(crate) fn swatch_box(left: f32, center_y: f32, font_size: f32) -> Rect {
    let size = SIZE_EM * font_size;
    Rect::from_min_size(
        pos2(left + MARGIN_EM * font_size, center_y - size * HALF),
        vec2(size, size),
    )
}

pub(crate) fn paint_swatch(painter: &Painter, rect: Rect, color: [u8; 4], font_size: f32) {
    let [red, green, blue, alpha] = color;
    let border = if painter.ctx().global_style().visuals.dark_mode {
        DARK_THEME_BORDER
    } else {
        LIGHT_THEME_BORDER
    };
    painter.rect_filled(
        rect,
        0.0,
        Color32::from_rgba_unmultiplied(red, green, blue, alpha),
    );
    painter.rect_stroke(
        rect,
        0.0,
        Stroke::new(BORDER_EM * font_size, border),
        StrokeKind::Inside,
    );
}
