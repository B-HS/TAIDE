use egui::accesskit::Role;
use egui::epaint::{ClippedShape, TextShape};
use egui::{Color32, FullOutput, Rect, Shape, TextureId, pos2};

/// The pixel-snapping tolerance of every position compared here.
pub const TOLERANCE: f32 = 0.5;
const COLOR_TOLERANCE: i16 = 2;
const ROW_NEIGHBOR_GAP: f32 = 12.0;
const COVERED_SHARE: f32 = 0.5;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Text,
    Icon,
}

/// The visible part (inside its clip rect) of one painted text line box or icon raster, with its
/// painted color.
#[derive(Clone, Copy, Debug)]
pub struct Content {
    pub kind: Kind,
    pub rect: Rect,
    pub color: Color32,
}

/// A `Role::Button` accessibility node and the content painted inside its bounds.
#[derive(Clone, Debug)]
pub struct Button {
    pub label: String,
    pub rect: Rect,
    pub content: Vec<Content>,
}

impl Button {
    /// The box around all the painted content (`None` when nothing measurable is painted).
    pub fn block(&self) -> Option<Rect> {
        self.content
            .iter()
            .map(|content| content.rect)
            .reduce(|block, rect| block.union(rect))
    }

    pub fn of_kind(&self, kind: Kind) -> impl Iterator<Item = &Content> {
        self.content
            .iter()
            .filter(move |content| content.kind == kind)
    }
}

/// The buttons of `output`'s accessibility tree that lie inside `area`. Each painted text and icon
/// raster belongs to the smallest button containing its center.
pub fn buttons(output: &FullOutput, area: Rect) -> Vec<Button> {
    controls(output, area, &[Role::Button])
}

/// The nodes of any of `roles` in `output`'s accessibility tree that lie inside `area`, measured
/// like [`buttons`]: press targets the original draws as other elements than `<button>` (a
/// `role='combobox'` trigger, a tab) keep the same `items-center` checks.
pub fn controls(output: &FullOutput, area: Rect, roles: &[Role]) -> Vec<Button> {
    targets(
        output,
        nodes(output, roles)
            .into_iter()
            .filter(|(_, rect)| rect.is_positive() && area.contains_rect(*rect)),
    )
}

/// Press targets drawn without an accessibility node (a list row the original renders as a
/// `cmdk` item), each a labeled rect, with the painted content attributed like [`buttons`].
pub fn targets(
    output: &FullOutput,
    rects: impl IntoIterator<Item = (String, Rect)>,
) -> Vec<Button> {
    let mut targets = rects
        .into_iter()
        .map(|(label, rect)| Button {
            label,
            rect,
            content: Vec::new(),
        })
        .collect::<Vec<_>>();
    for content in painted(output) {
        if let Some(owner) = targets
            .iter_mut()
            .filter(|target| target.rect.contains(content.rect.center()))
            .min_by(|a, b| a.rect.area().total_cmp(&b.rect.area()))
        {
            owner.content.push(content);
        }
    }
    targets
}

/// The texts with a `line_height` inside `area` that are not in the vertical middle of their line
/// boxes, where CSS puts them. The other checks here compare line boxes, so they miss it.
pub fn line_box_findings(output: &FullOutput, area: Rect) -> Vec<String> {
    fn visit(shape: &Shape, area: Rect, found: &mut Vec<String>) {
        let text = match shape {
            Shape::Vec(shapes) => {
                return shapes.iter().for_each(|shape| visit(shape, area, found));
            }
            Shape::Text(text) => text,
            _ => return,
        };
        let lines = text.galley.rect.translate(text.pos.to_vec2());
        let has_line_height = text
            .galley
            .job
            .sections
            .iter()
            .any(|section| section.format.line_height.is_some());
        let off = crate::line_text::content_area(text).center().y - lines.center().y;
        if has_line_height && area.contains(lines.center()) && off.abs() > TOLERANCE {
            found.push(format!(
                "{:?} is {off:+} off the middle of its line boxes {lines:?}",
                text.galley.text()
            ));
        }
    }
    let mut found = Vec::new();
    for clipped in &output.shapes {
        visit(&clipped.shape, area, &mut found);
    }
    found
}

/// The texts of `painted` inside `area` that reach the screen. A text that an opaque shape drawn
/// later covers for the most part stays in the shape list but is not in the result.
pub fn visible_texts(painted: &[ClippedShape], area: Rect) -> Vec<String> {
    let mut shapes = Vec::new();
    for clipped in painted {
        flatten(
            &clipped.shape,
            clipped.clip_rect.intersect(area),
            &mut shapes,
        );
    }
    shapes
        .iter()
        .enumerate()
        .filter_map(|(index, (shape, clip))| {
            let Shape::Text(text) = shape else {
                return None;
            };
            let content = text_content(text).filter(|content| content.color.a() > 0)?;
            let visible = content.rect.intersect(*clip);
            let is_covered = |(shape, clip): &(&Shape, Rect)| {
                opaque_bounds(shape).is_some_and(|bounds| {
                    let covered = bounds.intersect(*clip).intersect(visible);
                    covered.is_positive() && covered.area() >= visible.area() * COVERED_SHARE
                })
            };
            (visible.is_positive() && !shapes[index + 1..].iter().any(is_covered))
                .then(|| text.galley.text().to_owned())
        })
        .collect()
}

fn flatten<'a>(shape: &'a Shape, clip: Rect, shapes: &mut Vec<(&'a Shape, Rect)>) {
    match shape {
        Shape::Vec(inner) => {
            for shape in inner {
                flatten(shape, clip, shapes);
            }
        }
        shape => shapes.push((shape, clip)),
    }
}

fn opaque_bounds(shape: &Shape) -> Option<Rect> {
    match shape {
        Shape::Rect(rect)
            if rect.fill.is_opaque() && rect.brush.is_none() && rect.blur_width == 0.0 =>
        {
            Some(rect.rect)
        }
        Shape::Mesh(mesh)
            if mesh.texture_id == TextureId::default()
                && !mesh.is_empty()
                && mesh.vertices.iter().all(|vertex| vertex.color.is_opaque()) =>
        {
            Some(mesh.calc_bounds())
        }
        _ => None,
    }
}

/// Every text line and icon raster painted with its center inside `area`.
pub fn content(output: &FullOutput, area: Rect) -> Vec<Content> {
    painted(output)
        .into_iter()
        .filter(|content| area.contains(content.rect.center()))
        .collect()
}

/// The box around every visible text line and icon raster, button and scroll bar whose center lies
/// inside `area` (`None` when nothing does): the content block a centered empty state
/// (`items-center justify-center`) centers, including lines wider than a narrow `area` and an
/// `overflow-auto` box whose bars take part of it.
pub fn content_block(output: &FullOutput, area: Rect) -> Option<Rect> {
    painted(output)
        .into_iter()
        .map(|content| content.rect)
        .chain(
            buttons(output, Rect::EVERYTHING)
                .into_iter()
                .map(|button| button.rect),
        )
        .chain(
            nodes(output, &[Role::ScrollBar])
                .into_iter()
                .map(|(_, rect)| rect),
        )
        .filter(|rect| area.contains(rect.center()))
        .reduce(|block, rect| block.union(rect))
}

/// The misalignments of a centered empty state drawn inside `area`: its content block off the
/// center of `area` (`items-center justify-center`), and every [`findings`] of its buttons.
pub fn empty_state_findings(output: &FullOutput, area: Rect) -> Vec<String> {
    let mut found = findings(&buttons(output, area), |_| true);
    match content_block(output, area) {
        Some(block) => {
            let off = block.center() - area.center();
            if off.x.abs() > TOLERANCE || off.y.abs() > TOLERANCE {
                found.push(format!(
                    "content {block:?} is {off:?} off the center of {area:?}"
                ));
            }
        }
        None => found.push(format!("nothing is drawn inside {area:?}")),
    }
    found
}

fn nodes(output: &FullOutput, roles: &[Role]) -> Vec<(String, Rect)> {
    output
        .platform_output
        .accesskit_update
        .as_ref()
        .map(|update| {
            update
                .nodes
                .iter()
                .filter(|(_, node)| roles.contains(&node.role()))
                .filter_map(|(_, node)| {
                    let bounds = node.bounds()?;
                    Some((
                        node.label().unwrap_or_default().to_owned(),
                        Rect::from_min_max(
                            pos2(bounds.x0 as f32, bounds.y0 as f32),
                            pos2(bounds.x1 as f32, bounds.y1 as f32),
                        ),
                    ))
                })
                .collect()
        })
        .unwrap_or_default()
}

fn painted(output: &FullOutput) -> Vec<Content> {
    let mut content = Vec::new();
    for clipped in &output.shapes {
        collect(&clipped.shape, clipped.clip_rect, &mut content);
    }
    content
}

fn collect(shape: &Shape, clip: Rect, content: &mut Vec<Content>) {
    let item = match shape {
        Shape::Vec(shapes) => {
            for shape in shapes {
                collect(shape, clip, content);
            }
            return;
        }
        Shape::Text(text) => text_content(text),
        Shape::Rect(rect)
            if rect
                .brush
                .as_ref()
                .is_some_and(|brush| brush.fill_texture_id != TextureId::default()) =>
        {
            Some(Content {
                kind: Kind::Icon,
                rect: rect.rect,
                color: rect.fill,
            })
        }
        Shape::Mesh(mesh) if mesh.texture_id != TextureId::default() => {
            mesh.vertices.first().map(|vertex| Content {
                kind: Kind::Icon,
                rect: mesh.calc_bounds(),
                color: vertex.color,
            })
        }
        _ => None,
    };
    content.extend(item.and_then(|item| {
        let visible = item.rect.intersect(clip);
        visible.is_positive().then_some(Content {
            rect: visible,
            ..item
        })
    }));
}

fn text_content(text: &TextShape) -> Option<Content> {
    if text.galley.text().trim().is_empty() {
        return None;
    }
    let painted = text
        .galley
        .rows
        .iter()
        .flat_map(|row| row.visuals.mesh.vertices.first())
        .map(|vertex| vertex.color)
        .find(|color| *color != Color32::PLACEHOLDER);
    let color = text
        .override_text_color
        .or(painted)
        .unwrap_or(text.fallback_color);
    Some(Content {
        kind: Kind::Text,
        rect: text.galley.rect.translate(text.pos.to_vec2()),
        color: color.gamma_multiply(text.opacity_factor),
    })
}

fn is_same_line(a: &Content, b: &Content) -> bool {
    a.rect.top() < b.rect.bottom() - TOLERANCE && b.rect.top() < a.rect.bottom() - TOLERANCE
}

fn is_close(a: Color32, b: Color32) -> bool {
    a.to_array()
        .into_iter()
        .zip(b.to_array())
        .all(|(a, b)| (i16::from(a) - i16::from(b)).abs() <= COLOR_TOLERANCE)
}

/// The `items-center justify-center` misalignments of `buttons`: content whose box is off the
/// button's vertical center (or horizontal center when `is_centered_x` holds), items on one line
/// with different vertical centers, an icon painted in another color than the text beside it, and
/// neighbouring buttons on one row off each other's vertical center or of different heights (equal
/// centers and heights mean equal tops).
pub fn findings(buttons: &[Button], is_centered_x: impl Fn(&Button) -> bool) -> Vec<String> {
    let mut findings = Vec::new();
    for button in buttons {
        let Some(block) = button.block() else {
            continue;
        };
        let label = &button.label;
        let rect = button.rect;
        let off_y = block.center().y - rect.center().y;
        if off_y.abs() > TOLERANCE {
            findings.push(format!(
                "{label}: content {block:?} is {off_y:+} off the vertical center of {rect:?}"
            ));
        }
        let off_x = block.center().x - rect.center().x;
        if is_centered_x(button) && off_x.abs() > TOLERANCE {
            findings.push(format!(
                "{label}: content {block:?} is {off_x:+} off the horizontal center of {rect:?}"
            ));
        }
        for (index, a) in button.content.iter().enumerate() {
            for b in &button.content[index + 1..] {
                let apart = a.rect.center().y - b.rect.center().y;
                if is_same_line(a, b) && apart.abs() > TOLERANCE {
                    findings.push(format!(
                        "{label}: {:?} {:?} and {:?} {:?} on one line are {apart:+} apart",
                        a.kind, a.rect, b.kind, b.rect
                    ));
                }
            }
        }
        for icon in button.of_kind(Kind::Icon) {
            let beside = button
                .of_kind(Kind::Text)
                .filter(|text| is_same_line(icon, text))
                .min_by(|a, b| {
                    let distance = |text: &Content| (text.rect.left() - icon.rect.right()).abs();
                    distance(a).total_cmp(&distance(b))
                });
            if let Some(text) = beside
                && !is_close(icon.color, text.color)
            {
                findings.push(format!(
                    "{label}: icon {:?} painted {:?}, its text {:?}",
                    icon.rect, icon.color, text.color
                ));
            }
        }
    }
    for (index, a) in buttons.iter().enumerate() {
        for b in &buttons[index + 1..] {
            let gap = a.rect.left().max(b.rect.left()) - a.rect.right().min(b.rect.right());
            let is_neighbour = a.rect.y_range().intersects(b.rect.y_range())
                && (-TOLERANCE..=ROW_NEIGHBOR_GAP).contains(&gap);
            if !is_neighbour {
                continue;
            }
            if (a.rect.center().y - b.rect.center().y).abs() > TOLERANCE {
                findings.push(format!(
                    "{} {:?} and {} {:?} sit side by side off each other's vertical center",
                    a.label, a.rect, b.label, b.rect
                ));
            }
            if (a.rect.height() - b.rect.height()).abs() > TOLERANCE {
                findings.push(format!(
                    "{} {:?} and {} {:?} sit side by side with different heights",
                    a.label, a.rect, b.label, b.rect
                ));
            }
        }
    }
    findings
}

#[cfg(test)]
#[path = "button-audit-tests.rs"]
mod tests;
