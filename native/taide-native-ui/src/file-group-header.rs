use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use crate::{line_text, ui_checkbox, ui_focus};
use egui::{
    self, Color32, FontId, Galley, Id, Painter, Pos2, Rect, Response, Sense, Ui, Vec2, pos2,
    text::{LayoutJob, TextFormat},
};
use taide_model::error::AppResult;

use crate::explorer::PaintIcon;
use crate::icons::glyphs::Glyph;

const TEXT_SIZE: f32 = 12.0;
/// Tailwind's `text-xs` line height as WebKit lays it out: `12px * calc(1 / 0.75)` falls just short
/// of 16px and is cut to a 1/64px layout unit. Stacked lines add the difference up, which moves the
/// baselines below them to the pixel the original draws them on.
pub const TEXT_XS_LINE_HEIGHT: f32 = 15.984_375;
const WIDEST_DIGIT: char = '0';
const GAP: f32 = 4.0;
const CHEVRON_SIZE: f32 = 12.0;
const FILE_ICON_SIZE: f32 = 14.0;
const ROW_PADDING: f32 = 8.0;
const SELECTABLE_BODY_PADDING: f32 = 4.0;
const CHECKBOX_SIZE: f32 = ui_checkbox::SIZE;
const SELECT_KEY: &str = "select";

/// The body of `file-group-header.tsx` (36 lines): chevron, file type icon, file name, its path,
/// and the result count pushed to the right with `ml-auto`.
pub struct Header<'a> {
    pub name: &'a str,
    pub path: &'a str,
    pub count: usize,
    pub is_expanded: bool,
    pub file_icon: Glyph,
    pub file_color: Color32,
}

pub struct Colors {
    pub foreground: Color32,
    pub muted: Color32,
    pub hover: Color32,
    pub focus: Color32,
}

/// The checkbox a selectable header puts before its body (`onToggleSelect`).
pub struct Selection<'a> {
    pub is_selected: bool,
    pub label: &'a str,
}

/// One `FileGroupHeader` row: `rect` is the whole row, `id` names its `role=button` body and
/// `label` is the body's accessible name.
pub struct Row<'a> {
    pub rect: Rect,
    pub id: Id,
    pub label: &'a str,
    pub header: Header<'a>,
    pub selection: Option<Selection<'a>>,
}

/// The positions, in this frame's input events, of each `onToggle` and `onToggleSelect`, so a
/// panel can apply them in the order they happened among its other buttons.
#[derive(Debug, Default)]
pub struct Output {
    pub toggles: Vec<usize>,
    pub selections: Vec<usize>,
}

/// Shows a `FileGroupHeader` row: `hover:bg-explorer-item-hover` over the whole row, `pl-2` and a
/// checkbox when selectable, then the body (`pl-1` after the checkbox, otherwise `pl-2`, and
/// `pr-2`) with an outline while it has keyboard focus. The body toggles on click, Enter and a
/// non-repeated Space press like `createActivationKeyDownHandler`, and the checkbox on click and
/// the same keys.
pub fn show(
    ui: &mut Ui,
    inputs: &mut ActivationInputs,
    row: &Row<'_>,
    colors: &Colors,
    icons: &mut impl PaintIcon<Glyph>,
) -> AppResult<Output> {
    let checkbox = row.selection.as_ref().map(|selection| {
        let bounds = Rect::from_min_size(
            pos2(
                row.rect.left() + ROW_PADDING,
                row.rect.center().y - CHECKBOX_SIZE / 2.0,
            ),
            Vec2::splat(CHECKBOX_SIZE),
        );
        let response = ui.interact(bounds, row.id.with(SELECT_KEY), Sense::click());
        (response, selection)
    });
    let (body_left, body_padding) = match &checkbox {
        Some((response, _)) => (response.rect.right(), SELECTABLE_BODY_PADDING),
        None => (row.rect.left(), ROW_PADDING),
    };
    let body = ui.interact(
        Rect::from_min_max(pos2(body_left, row.rect.top()), row.rect.max),
        row.id,
        Sense::click(),
    );
    if ui.rect_contains_pointer(row.rect) {
        ui.painter().rect_filled(row.rect, 0.0, colors.hover);
    }
    ui_focus::paint_outline(ui, &body, body.rect, 0.0, colors.focus);
    let mut output = Output::default();
    if let Some((response, selection)) = &checkbox {
        ui_checkbox::describe(response, selection.is_selected, selection.label);
        ui_checkbox::paint(
            ui,
            response.rect,
            selection.is_selected,
            true,
            ui_focus::is_visible(ui, response),
        );
        output.selections = inputs.activate(ui, response, SpaceActivation::Press);
    }
    describe(ui, &body, row.label, row.header.is_expanded);
    paint(
        ui,
        Rect::from_min_max(
            pos2(body_left + body_padding, row.rect.top()),
            pos2(row.rect.right() - ROW_PADDING, row.rect.bottom()),
        ),
        &row.header,
        colors,
        icons,
    )?;
    output.toggles = inputs.activate(ui, &body, SpaceActivation::Press);
    Ok(output)
}

fn paint(
    ui: &Ui,
    content: Rect,
    header: &Header<'_>,
    colors: &Colors,
    icons: &mut impl PaintIcon<Glyph>,
) -> AppResult<()> {
    let middle = content.center().y;
    let chevron = Rect::from_center_size(
        pos2(content.left() + CHEVRON_SIZE / 2.0, middle),
        Vec2::splat(CHEVRON_SIZE),
    );
    icons.paint(
        ui,
        chevron,
        Glyph::ChevronRight,
        colors.foreground,
        if header.is_expanded {
            std::f32::consts::FRAC_PI_2
        } else {
            0.0
        },
    )?;
    let file_icon = Rect::from_center_size(
        pos2(chevron.right() + GAP + FILE_ICON_SIZE / 2.0, middle),
        Vec2::splat(FILE_ICON_SIZE),
    );
    icons.paint(ui, file_icon, header.file_icon, header.file_color, 0.0)?;
    let font = FontId::proportional(TEXT_SIZE);
    let count = TabularText::new(
        ui,
        &header.count.to_string(),
        font.clone(),
        TEXT_XS_LINE_HEIGHT,
        colors.muted,
    );
    let count_width = count.width;
    count.paint(ui.painter(), pos2(content.right() - count_width, middle));
    let mut text = Rect::from_min_max(
        pos2(file_icon.right() + GAP, content.top()),
        pos2(
            (content.right() - count_width - GAP).max(file_icon.right()),
            content.bottom(),
        ),
    );
    let name_width = paint_line(
        ui,
        text,
        header.name,
        FontId::new(TEXT_SIZE, crate::font_families::medium(ui)),
        colors.foreground,
    );
    text.min.x = (text.min.x + name_width + GAP).min(text.max.x);
    paint_line(ui, text, header.path, font, colors.muted);
    Ok(())
}

fn paint_line(ui: &Ui, rect: Rect, text: &str, font: FontId, color: Color32) -> f32 {
    let text = text.split_ascii_whitespace().collect::<Vec<_>>().join(" ");
    let mut job = LayoutJob::simple(text, font, color, rect.width().max(0.0));
    job.wrap.max_rows = 1;
    job.wrap.break_anywhere = true;
    for section in &mut job.sections {
        section.format.line_height = Some(TEXT_XS_LINE_HEIGHT);
    }
    let galley = ui.painter().layout_job(job);
    let width = galley.size().x;
    let position = rect.left_center() - egui::vec2(0.0, galley.size().y / 2.0);
    let painter = ui.painter().with_clip_rect(rect.intersect(ui.clip_rect()));
    line_text::paint(&painter, position, galley, color);
    width
}

/// One line of CSS `tabular-nums` text: every digit takes the width of `0` and sits in the middle
/// of it, since egui cannot turn the font feature on.
pub struct TabularText {
    pub width: f32,
    galley: Arc<Galley>,
    color: Color32,
}

impl TabularText {
    pub fn new(ui: &Ui, text: &str, font: FontId, line_height: f32, color: Color32) -> Self {
        let format = TextFormat {
            line_height: Some(line_height),
            ..TextFormat::simple(font.clone(), color)
        };
        ui.fonts_mut(|fonts| {
            let digit_width = fonts.glyph_width(&font, WIDEST_DIGIT);
            let mut job = LayoutJob::default();
            let mut trailing = 0.0;
            for character in text.chars() {
                let side = if character.is_ascii_digit() {
                    (digit_width - fonts.glyph_width(&font, character)) / 2.0
                } else {
                    0.0
                };
                job.append(&character.to_string(), trailing + side, format.clone());
                trailing = side;
            }
            let galley = fonts.layout_job(job);
            Self {
                width: galley.size().x + trailing,
                galley,
                color,
            }
        })
    }

    /// Paints the text with the middle of its left edge at `left_center`.
    pub fn paint(self, painter: &Painter, left_center: Pos2) {
        let position = left_center - egui::vec2(0.0, self.galley.size().y / 2.0);
        line_text::paint(painter, position, self.galley, self.color);
    }
}

fn describe(ui: &Ui, response: &Response, label: &str, is_expanded: bool) {
    response.widget_info(|| {
        egui::WidgetInfo::labeled(egui::WidgetType::Button, ui.is_enabled(), label)
    });
    ui.ctx()
        .accesskit_node_builder(response.id, |node| node.set_expanded(is_expanded));
}

/// The viewport-scoped Space press waiting for its release on a native `<button>`.
#[derive(Clone, Default)]
pub struct SpaceInputs {
    armed: HashMap<egui::ViewportId, Id>,
}

/// When Space activates: on the press, like a `role=button` element with
/// `createActivationKeyDownHandler`, or on the release, like a native `<button>`.
pub enum SpaceActivation<'a> {
    Press,
    Release(&'a mut SpaceInputs),
}

/// This frame's input events, shared by the buttons of one panel so each activation reports its
/// position among them and a key consumed by one button is not seen by the next.
pub struct ActivationInputs {
    events: Vec<egui::Event>,
    consumed: HashSet<usize>,
}

impl ActivationInputs {
    pub fn new(ui: &Ui) -> Self {
        Self {
            events: ui.input(|input| input.events.clone()),
            consumed: HashSet::new(),
        }
    }

    /// The event positions at which `response` was activated by a primary click, an accessibility
    /// click, Enter, or Space as `space` says, consuming the keys it used.
    pub fn activate(
        &mut self,
        ui: &mut Ui,
        response: &Response,
        space: SpaceActivation<'_>,
    ) -> Vec<usize> {
        let viewport = ui.ctx().viewport_id();
        let has_focus_requests = self.events.iter().any(|event| {
            matches!(
                event,
                egui::Event::AccessKitActionRequest(egui::accesskit::ActionRequest {
                    action: egui::accesskit::Action::Focus,
                    target_tree: egui::accesskit::TreeId::ROOT,
                    data: None,
                    ..
                })
            )
        });
        let window_focused = ui.input(|input| input.focused);
        let mut has_focus = response.enabled()
            && window_focused
            && if has_focus_requests {
                ui.memory(|memory| memory.had_focus_last_frame(response.id))
            } else {
                response.has_focus()
            };
        let mut spaces = match space {
            SpaceActivation::Press => None,
            SpaceActivation::Release(spaces) => Some(spaces),
        };
        let mut activations = ui.input_mut(|input| {
            if let Some(spaces) = spaces.as_deref_mut() {
                spaces
                    .armed
                    .retain(|id, _| input.raw.viewports.contains_key(id));
            }
            let mut armed = has_focus
                && spaces
                    .as_deref()
                    .is_some_and(|spaces| spaces.armed.get(&viewport) == Some(&response.id));
            let mut originals = self
                .events
                .iter()
                .enumerate()
                .filter(|(index, _)| !self.consumed.contains(index));
            let positions = input
                .events
                .iter()
                .map(|event| {
                    originals
                        .find(|(_, original)| *original == event)
                        .map(|(index, _)| index)
                })
                .collect::<Vec<_>>();
            let available = positions.iter().flatten().copied().collect::<HashSet<_>>();
            let mut used = HashSet::new();
            let mut activations = Vec::new();
            for (order, event) in self.events.iter().enumerate() {
                if let egui::Event::AccessKitActionRequest(egui::accesskit::ActionRequest {
                    action: egui::accesskit::Action::Focus,
                    target_node,
                    target_tree: egui::accesskit::TreeId::ROOT,
                    data: None,
                }) = event
                {
                    has_focus = response.enabled()
                        && window_focused
                        && *target_node == response.id.accesskit_id();
                    if !has_focus {
                        armed = false;
                    }
                    continue;
                }
                if !available.contains(&order) {
                    continue;
                }
                if response.enabled()
                    && matches!(
                        event,
                        egui::Event::AccessKitActionRequest(egui::accesskit::ActionRequest {
                            action: egui::accesskit::Action::Click,
                            target_node,
                            target_tree: egui::accesskit::TreeId::ROOT,
                            ..
                        }) if *target_node == response.id.accesskit_id()
                    )
                {
                    activations.push(order);
                    used.insert(order);
                }
                if !has_focus {
                    continue;
                }
                match event {
                    egui::Event::Key {
                        key: egui::Key::Space,
                        pressed: true,
                        repeat: false,
                        ..
                    } => {
                        if spaces.is_some() {
                            armed = true;
                        } else {
                            activations.push(order);
                        }
                    }
                    egui::Event::Key {
                        key: egui::Key::Space,
                        pressed: false,
                        ..
                    } => {
                        if armed {
                            activations.push(order);
                        }
                        armed = false;
                    }
                    egui::Event::Key {
                        key: egui::Key::Enter,
                        pressed: true,
                        ..
                    } => activations.push(order),
                    _ => {}
                }
                if matches!(
                    event,
                    egui::Event::Key {
                        key: egui::Key::Space | egui::Key::Enter,
                        ..
                    }
                ) {
                    used.insert(order);
                }
            }
            let mut position = 0;
            input.events.retain(|_| {
                let keep = !positions[position].is_some_and(|index| used.contains(&index));
                position += 1;
                keep
            });
            self.consumed.extend(used);
            if let Some(spaces) = spaces {
                if armed {
                    spaces.armed.insert(viewport, response.id);
                } else if spaces.armed.get(&viewport) == Some(&response.id) {
                    spaces.armed.remove(&viewport);
                }
            }
            activations
        });
        if response.clicked_by(egui::PointerButton::Primary) {
            activations.push(
                self.events
                    .iter()
                    .rposition(|event| {
                        matches!(
                            event,
                            egui::Event::PointerButton {
                                button: egui::PointerButton::Primary,
                                pressed: false,
                                ..
                            }
                        )
                    })
                    .unwrap_or(self.events.len()),
            );
            activations.sort_unstable();
        }
        activations
    }
}

#[cfg(test)]
#[path = "file-group-header-tests.rs"]
mod tests;
