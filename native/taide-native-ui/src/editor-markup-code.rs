use std::collections::HashMap;
use std::ops::Range;
use std::sync::Arc;

use egui::{Color32, CornerRadius, Galley, Pos2, Rect, RichText, Shape, Ui};
use taide_native_editor::documentation::{Inline, Span};

use super::preview::{CORNER_RADIUS, INLINE_CODE_PADDING};

pub(super) type Parents = HashMap<usize, Option<usize>>;

pub(super) fn parents(contents: &[Inline]) -> Parents {
    contents
        .iter()
        .filter_map(|inline| match inline {
            Inline::Text(span) => Some((span.code_element?, span.code_parent)),
            _ => None,
        })
        .collect()
}

/// The `<code>` elements enclosing `element`, innermost first and ending with the outermost one.
pub(super) fn chain(parents: &Parents, element: usize) -> Vec<usize> {
    let mut chain = vec![element];
    while let Some(&Some(parent)) = chain.last().and_then(|last| parents.get(last))
        && !chain.contains(&parent)
    {
        chain.push(parent);
    }
    chain
}

fn is_member(parents: &Parents, inline: &Inline, element: usize) -> bool {
    matches!(inline, Inline::Text(span) if span.code_element.is_some_and(|own| chain(parents, own).contains(&element)))
}

pub(super) fn group_len(parents: &Parents, contents: &[Inline], element: usize) -> usize {
    contents
        .iter()
        .take_while(|inline| is_member(parents, inline, element))
        .count()
}

/// The job a wrapping [`egui::Label`] of `text` placed at the cursor would lay out.
pub(super) fn wrapped_job(ui: &Ui, text: &RichText) -> egui::text::LayoutJob {
    let mut job = Arc::unwrap_or_clone(egui::WidgetText::from(text.clone()).into_layout_job(
        ui.style(),
        egui::FontSelection::Default,
        ui.text_valign(),
    ));
    let available_width = ui.available_width();
    job.wrap.max_width = available_width;
    job.first_row_min_height = ui.cursor().height();
    job.halign = egui::Align::Min;
    job.justify = false;
    if let Some(section) = job.sections.first_mut() {
        section.leading_space = available_width - ui.available_size_before_wrap().x;
    }
    job
}

/// The font content area (ascent to descent, not the line height) of `characters` in every row,
/// like the area an inline CSS background covers; soft-wrapped rows drop their trailing spaces.
pub(super) fn rows(origin: Pos2, galley: &Galley, characters: Range<usize>) -> Vec<Rect> {
    let last = galley.rows.len().saturating_sub(1);
    let mut character = 0;
    galley
        .rows
        .iter()
        .enumerate()
        .filter_map(|(index, row)| {
            let visible = if index == last {
                row.glyphs.len()
            } else {
                row.glyphs
                    .iter()
                    .rposition(|glyph| !glyph.chr.is_whitespace())
                    .map_or(0, |end| end + 1)
            };
            let start = characters.start.saturating_sub(character).min(visible);
            let end = characters.end.saturating_sub(character).min(visible);
            character += row.glyphs.len() + usize::from(row.ends_with_newline);
            row.glyphs[start..end]
                .iter()
                .map(|glyph| {
                    Rect::from_min_size(
                        glyph.pos - egui::vec2(0.0, glyph.font_ascent),
                        egui::vec2(glyph.advance_width, glyph.font_height),
                    )
                })
                .reduce(|left, right| left.union(right))
                .map(|rect| rect.translate(origin.to_vec2() + row.pos.to_vec2()))
        })
        .collect()
}

fn lines(pieces: Vec<Rect>) -> Vec<Rect> {
    let mut lines: Vec<Rect> = Vec::new();
    for piece in pieces {
        match lines.last_mut() {
            Some(line)
                if line.y_range().contains(piece.center().y)
                    || piece.y_range().contains(line.center().y) =>
            {
                *line = line.union(piece)
            }
            _ => lines.push(piece),
        }
    }
    lines
}

pub(super) fn frame(fragments: &mut [Rect], background: Color32) -> Shape {
    let last = fragments.len().saturating_sub(1);
    if let Some(first) = fragments.first_mut() {
        first.min.x -= f32::from(INLINE_CODE_PADDING.left);
    }
    if let Some(end) = fragments.last_mut() {
        end.max.x += f32::from(INLINE_CODE_PADDING.right);
    }
    let mut shapes = fragments
        .iter()
        .enumerate()
        .map(|(index, fragment)| {
            let start = if index == 0 { CORNER_RADIUS } else { 0 };
            let end = if index == last { CORNER_RADIUS } else { 0 };
            Shape::rect_filled(
                Rect::from_min_max(
                    egui::pos2(
                        fragment.left(),
                        fragment.top() - f32::from(INLINE_CODE_PADDING.top),
                    ),
                    egui::pos2(
                        fragment.right(),
                        fragment.bottom() + f32::from(INLINE_CODE_PADDING.bottom),
                    ),
                ),
                CornerRadius {
                    nw: start,
                    sw: start,
                    ne: end,
                    se: end,
                },
                background,
            )
        })
        .collect::<Vec<_>>();
    if shapes.len() == 1 {
        return shapes.remove(0);
    }
    Shape::Vec(shapes)
}

/// Shows the spans of one `<code>` element (and the elements nested in it) in the surrounding
/// inline flow. Like CSS `box-decoration-break: slice`, every line gets its own background and
/// only the first and last fragments carry the horizontal padding and rounded corners. Returns
/// the fragments without their vertical padding so an enclosing element can wrap them.
pub(super) fn show(
    ui: &mut Ui,
    contents: &[Inline],
    element: usize,
    parents: &Parents,
    background: Color32,
    span: &mut impl FnMut(&mut Ui, &Span) -> Vec<Rect>,
) -> Vec<Rect> {
    ui.add_space(f32::from(INLINE_CODE_PADDING.left));
    let slot = ui.painter().add(Shape::Noop);
    let mut pieces = Vec::new();
    let mut index = 0;
    while let Some(inline) = contents.get(index) {
        let Inline::Text(text) = inline else {
            index += 1;
            continue;
        };
        let child = chain(parents, text.code_element.unwrap_or(element))
            .into_iter()
            .take_while(|ancestor| *ancestor != element)
            .last();
        let Some(child) = child else {
            pieces.extend(span(ui, text));
            index += 1;
            continue;
        };
        let count = group_len(parents, &contents[index..], child).max(1);
        pieces.extend(show(
            ui,
            &contents[index..index + count],
            child,
            parents,
            background,
            span,
        ));
        index += count;
    }
    ui.add_space(f32::from(INLINE_CODE_PADDING.right));
    let mut fragments = lines(pieces);
    let shape = frame(&mut fragments, background);
    ui.painter().set(slot, shape);
    fragments
}
