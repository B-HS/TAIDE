use std::sync::Arc;

use egui::emath::GuiRounding;
use egui::epaint::TextShape;
use egui::epaint::text::{Glyph, Row};
use egui::text::{LayoutJob, TextWrapping};
use egui::text_selection::LabelSelectionState;
use egui::{
    Align, Color32, FontId, Galley, Painter, Pos2, Rangef, Rect, Response, Sense, Stroke, Ui, Vec2,
    Widget, WidgetInfo, WidgetText, WidgetType,
};

const LINE_SIDES: f32 = 2.0;
const FACE_CENTERING: f32 = 0.5;
const UNDERLINE_WIDTH: f32 = 1.0;
const ROUNDING_BIAS: f32 = 0.5;
const STRUT: &str = "x";
const GLYPH_VERTICES: usize = 4;

struct FontBox {
    ascent: f32,
    descent: f32,
}

impl FontBox {
    fn new(glyph: &Glyph) -> Self {
        Self {
            ascent: glyph.font_ascent,
            descent: glyph.font_height - glyph.font_ascent,
        }
    }
}

#[derive(Clone, Copy)]
struct Line {
    height: f32,
    valign: f32,
    pixels_per_point: f32,
}

impl Line {
    fn new(galley: &Galley, row: &Row) -> Self {
        Self {
            height: row.size.y,
            valign: galley
                .job
                .sections
                .first()
                .map_or(0.0, |section| section.format.valign.to_factor()),
            pixels_per_point: galley.pixels_per_point,
        }
    }

    fn face_offset(self, glyph: &Glyph) -> f32 {
        let lead = self.valign * (self.height - glyph.line_height);
        let face =
            glyph.font_face_ascent + FACE_CENTERING * (glyph.font_height - glyph.font_face_height);
        (glyph.font_ascent + lead).round_to_pixels(self.pixels_per_point)
            - (face + lead).round_to_pixels(self.pixels_per_point)
    }

    fn drawn_baseline(self, glyph: &Glyph) -> f32 {
        glyph.pos.y + self.face_offset(glyph)
    }

    fn offset(self, row: &Row) -> f32 {
        let height = |glyph: &Glyph| (glyph.line_height, glyph.font_height);
        let Some(glyph) = row
            .glyphs
            .iter()
            .reduce(|tallest, glyph| {
                if height(glyph) > height(tallest) {
                    glyph
                } else {
                    tallest
                }
            })
            .filter(|glyph| glyph.line_height != glyph.font_height)
        else {
            return 0.0;
        };
        let font = FontBox::new(glyph);
        let half_leading = (glyph.line_height - font.ascent - font.descent) / LINE_SIDES;
        font.ascent + half_leading - self.drawn_baseline(glyph)
    }
}

fn snapped(offset: f32, pixels_per_point: f32) -> f32 {
    (offset * pixels_per_point + ROUNDING_BIAS).floor() / pixels_per_point
}

/// `Painter::galley` for text with a `line_height`: `position` is the top left of the first CSS
/// line box and the text sits in the vertical middle of each line box, as [`centered`] puts it.
pub fn paint(painter: &Painter, position: Pos2, galley: Arc<Galley>, fallback_color: Color32) {
    let galley = centered_at(galley, position.y);
    painter.galley(position, galley, fallback_color);
}

fn move_glyphs(row: &mut Row, offset: Vec2) {
    for glyph in &mut row.glyphs {
        glyph.pos += offset;
    }
    row.visuals.mesh.translate(offset);
    row.visuals.mesh_bounds = row.visuals.mesh_bounds.translate(offset);
}

fn align_fallback_faces(row: &mut Row, line: Line) {
    let Row {
        glyphs, visuals, ..
    } = row;
    for glyph in glyphs {
        let offset = line.face_offset(glyph);
        glyph.font_face_ascent = glyph.font_ascent;
        glyph.font_face_height = glyph.font_height;
        if offset == 0.0 {
            continue;
        }
        glyph.pos.y += offset;
        if glyph.uv_rect.is_nothing() {
            continue;
        }
        let first = glyph.first_vertex as usize;
        for vertex in &mut visuals.mesh.vertices[first..first + GLYPH_VERTICES] {
            vertex.pos.y += offset;
        }
    }
    visuals.mesh_bounds = visuals.mesh.calc_bounds();
}

/// The same galley with its text in the middle of its line boxes when its `line_height` is a CSS
/// `line-height`: CSS splits the space a line box has beyond the font evenly above and below the
/// text (and lets the font overflow both sides of a shorter one, `leading-none`), epaint puts all
/// of it below. Glyphs of a fallback face (Hangul in the system font) move onto the baseline of the
/// line, where epaint centers each face on its own height. Rows, size, cursor positions and
/// selection stay, so the galley still covers its CSS line boxes, and a galley with nothing to move
/// or already centered comes back as it is.
///
/// For the places where egui paints the galley itself: a `TextEdit` layouter or hint and the text of
/// an `egui::Button`. Elsewhere use [`paint`] or [`Label`].
pub fn centered(galley: Arc<Galley>) -> Arc<Galley> {
    centered_at(galley, 0.0)
}

/// [`centered`] for a galley painted at `top`, snapped to the same pixels as [`paint`] and [`Label`].
pub(crate) fn centered_at(mut galley: Arc<Galley>, top: f32) -> Arc<Galley> {
    let pixels_per_point = galley.pixels_per_point;
    let drawn_top = top.round_to_pixels(pixels_per_point);
    let lines = galley
        .rows
        .iter()
        .map(|row| Line::new(&galley, row))
        .collect::<Vec<_>>();
    let offsets = galley
        .rows
        .iter()
        .zip(&lines)
        .map(|(row, line)| {
            let offset = line.offset(row);
            if offset == 0.0 {
                return 0.0;
            }
            snapped(top + offset, pixels_per_point) - drawn_top
        })
        .collect::<Vec<_>>();
    let has_misplaced_face = galley.rows.iter().zip(&lines).any(|(row, line)| {
        row.glyphs
            .iter()
            .any(|glyph| line.face_offset(glyph) != 0.0)
    });
    if !has_misplaced_face && offsets.iter().all(|offset| *offset == 0.0) {
        return galley;
    }
    let moved = Arc::make_mut(&mut galley);
    let mut mesh_bounds = Rect::NOTHING;
    for (placed, (line, offset)) in moved.rows.iter_mut().zip(lines.into_iter().zip(offsets)) {
        let row = Arc::make_mut(&mut placed.row);
        if has_misplaced_face {
            align_fallback_faces(row, line);
        }
        move_glyphs(row, Vec2::new(0.0, offset));
        mesh_bounds |= row.visuals.mesh_bounds.translate(placed.pos.to_vec2());
    }
    moved.mesh_bounds = mesh_bounds;
    galley
}

/// The text style of a single-line CSS input.
#[derive(Clone, Debug)]
pub struct InputLine {
    pub font: FontId,
    pub line_height: f32,
    pub color: Color32,
    pub align: Align,
}

impl InputLine {
    fn job(&self, text: String, color: Color32) -> LayoutJob {
        let mut job = LayoutJob::simple_singleline(text, self.font.clone(), color);
        for section in &mut job.sections {
            section.format.line_height = Some(self.line_height);
        }
        job
    }

    /// The galley of a `TextEdit::singleline` layouter: `text` in the middle of its line box, with
    /// the caret as tall as the font rather than the line box, empty or not.
    pub fn text(&self, ui: &Ui, text: String) -> Arc<Galley> {
        let mut job = self.job(text, self.color);
        job.halign = self.align;
        job.keep_trailing_whitespace = true;
        let strut = self.job(STRUT.into(), self.color);
        let (galley, strut) =
            ui.fonts_mut(|fonts| (fonts.layout_job(job), fonts.layout_job(strut)));
        let mut galley = centered(galley);
        let Some(font) = strut.rows[0].glyphs.first().map(FontBox::new) else {
            return galley;
        };
        let height = font.ascent + font.descent;
        let inset = snapped(
            (self.line_height - height) / LINE_SIDES,
            galley.pixels_per_point,
        );
        if inset <= 0.0 {
            return galley;
        }
        let inset = Vec2::new(0.0, inset);
        for placed in &mut Arc::make_mut(&mut galley).rows {
            placed.pos += inset;
            let row = Arc::make_mut(&mut placed.row);
            row.size.y = height;
            move_glyphs(row, -inset);
        }
        galley
    }

    /// The `placeholder` for `TextEdit::hint_text`: on the same line box as [`Self::text`], in
    /// `color` and ending in an ellipsis at `max_width`, the inner width of the input.
    pub fn placeholder(&self, ui: &Ui, text: &str, color: Color32, max_width: f32) -> WidgetText {
        let mut job = self.job(text.to_owned(), color);
        job.wrap = TextWrapping::truncate_at_width(max_width.max(0.0));
        centered(ui.fonts_mut(|fonts| fonts.layout_job(job))).into()
    }
}

/// The CSS content area of painted text: the galley's width, from the font's ascent above its first
/// baseline to its descent below its last one. Text drawn as CSS does has it in the middle of its
/// line box.
pub fn content_area(text: &TextShape) -> Rect {
    let pixels_per_point = text.galley.pixels_per_point;
    let bounds = text.galley.rect.translate(text.pos.to_vec2());
    let top = text.pos.y.round_to_pixels(pixels_per_point);
    text.galley
        .rows
        .iter()
        .filter_map(|row| {
            let glyph = row.glyphs.first()?;
            let font = FontBox::new(glyph);
            let line = Line::new(&text.galley, row);
            let baseline = top + row.pos.y + line.drawn_baseline(glyph);
            Some(Rangef::new(baseline - font.ascent, baseline + font.descent))
        })
        .reduce(|all, line| Rangef::new(all.min.min(line.min), all.max.max(line.max)))
        .map_or(bounds, |range| {
            Rect::from_x_y_ranges(bounds.x_range(), range)
        })
}

/// `egui::Label` for text with a `line_height`: it takes the same space (rows times line height)
/// and draws the text in the middle of each line box, like a CSS block of text.
#[must_use = "You should put this widget in a ui with `ui.add(widget);`"]
pub struct Label {
    label: egui::Label,
    sense: Option<Sense>,
    selectable: Option<bool>,
    has_elided_tooltip: bool,
    name: Option<String>,
}

impl Label {
    pub fn new(text: impl Into<WidgetText>) -> Self {
        Self {
            label: egui::Label::new(text),
            sense: None,
            selectable: None,
            has_elided_tooltip: true,
            name: None,
        }
    }

    fn map(self, change: impl FnOnce(egui::Label) -> egui::Label) -> Self {
        Self {
            label: change(self.label),
            ..self
        }
    }

    /// Wraps at the available width.
    pub fn wrap(self) -> Self {
        self.map(egui::Label::wrap)
    }

    /// Stays on one line and ends in an ellipsis where the available width ends (`truncate`).
    pub fn truncate(self) -> Self {
        self.map(egui::Label::truncate)
    }

    /// Stays on one line and grows the parent (`whitespace-nowrap`).
    pub fn extend(self) -> Self {
        self.map(egui::Label::extend)
    }

    pub fn halign(self, align: Align) -> Self {
        self.map(|label| label.halign(align))
    }

    pub fn selectable(mut self, selectable: bool) -> Self {
        self.selectable = Some(selectable);
        self.map(|label| label.selectable(selectable))
    }

    /// Makes the label respond to clicks or drags.
    pub fn sense(mut self, sense: Sense) -> Self {
        self.sense = Some(sense);
        self.map(|label| label.sense(sense))
    }

    /// Whether hovering truncated text shows all of it (on by default, like `egui::Label`).
    pub fn show_tooltip_when_elided(mut self, is_shown: bool) -> Self {
        self.has_elided_tooltip = is_shown;
        self
    }

    /// The accessible name when it differs from the text.
    pub fn name(mut self, name: impl Into<String>) -> Self {
        self.name = Some(name.into());
        self
    }
}

impl Widget for Label {
    fn ui(self, ui: &mut Ui) -> Response {
        let Self {
            label,
            sense,
            selectable,
            has_elided_tooltip,
            name,
        } = self;
        let is_interactive = sense.is_some_and(|sense| sense != Sense::hover());
        let (position, galley, mut response) = label.layout_in_ui(ui);
        response.widget_info(|| {
            WidgetInfo::labeled(
                WidgetType::Label,
                ui.is_enabled(),
                name.as_deref().unwrap_or(galley.text()),
            )
        });
        if !ui.is_rect_visible(response.rect) {
            return response;
        }
        if has_elided_tooltip && galley.elided {
            response = response.on_hover_text(LayoutJob {
                sections: galley.job.sections.clone(),
                text: galley.job.text.clone(),
                ..Default::default()
            });
        }
        let color = if is_interactive {
            ui.style().interact(&response).text_color()
        } else {
            ui.visuals().text_color()
        };
        let underline = if response.has_focus() || response.highlighted() {
            Stroke::new(UNDERLINE_WIDTH, color)
        } else {
            Stroke::NONE
        };
        let galley = centered_at(galley, position.y);
        if selectable.unwrap_or(ui.style().interaction.selectable_labels) {
            LabelSelectionState::label_text_selection(
                ui, &response, position, galley, color, underline,
            );
        } else {
            ui.painter()
                .add(TextShape::new(position, galley, color).with_underline(underline));
        }
        response
    }
}

#[cfg(test)]
#[path = "line-text-tests.rs"]
pub(crate) mod tests;
