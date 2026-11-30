use std::collections::{HashMap, HashSet};

use eframe::egui::{self, Color32, FontId, Id, Rect, Response, Sense, Ui, Vec2, pos2};
use taide_model::error::AppResult;
use taide_native_ui::{ui_checkbox, ui_focus};

use crate::explorer::PaintIcon;
use crate::problems_icons::Glyph;

const TEXT_SIZE: f32 = 12.0;
const GAP: f32 = 4.0;
const CHEVRON_SIZE: f32 = 12.0;
const FILE_ICON_SIZE: f32 = 14.0;
const ROW_PADDING: f32 = 8.0;
const SELECTABLE_BODY_PADDING: f32 = 4.0;
const CHECKBOX_SIZE: f32 = ui_checkbox::SIZE;
const SELECT_KEY: &str = "select";

/// The body of `file-group-header.tsx` (36 lines): chevron, file type icon, file name, its path,
/// and the result count pushed to the right with `ml-auto`.
pub(crate) struct Header<'a> {
    pub(crate) name: &'a str,
    pub(crate) path: &'a str,
    pub(crate) count: usize,
    pub(crate) is_expanded: bool,
    pub(crate) file_icon: Glyph,
    pub(crate) file_color: Color32,
}

pub(crate) struct Colors {
    pub(crate) foreground: Color32,
    pub(crate) muted: Color32,
    pub(crate) hover: Color32,
}

/// The checkbox a selectable header puts before its body (`onToggleSelect`).
pub(crate) struct Selection<'a> {
    pub(crate) is_selected: bool,
    pub(crate) label: &'a str,
}

/// One `FileGroupHeader` row: `rect` is the whole row, `id` names its `role=button` body and
/// `label` is the body's accessible name.
pub(crate) struct Row<'a> {
    pub(crate) rect: Rect,
    pub(crate) id: Id,
    pub(crate) label: &'a str,
    pub(crate) header: Header<'a>,
    pub(crate) selection: Option<Selection<'a>>,
}

/// The positions, in this frame's input events, of each `onToggle` and `onToggleSelect`, so a
/// panel can apply them in the order they happened among its other buttons.
#[derive(Debug, Default)]
pub(crate) struct Output {
    pub(crate) toggles: Vec<usize>,
    pub(crate) selections: Vec<usize>,
}

/// Shows a `FileGroupHeader` row: `hover:bg-explorer-item-hover` over the whole row (also while
/// the body has focus), `pl-2` and a checkbox when selectable, then the body (`pl-1` after the
/// checkbox, otherwise `pl-2`, and `pr-2`). The body toggles on click, Enter and a non-repeated
/// Space press like `createActivationKeyDownHandler`, and the checkbox on click and the same keys.
pub(crate) fn show(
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
    if ui.rect_contains_pointer(row.rect) || body.has_focus() {
        ui.painter().rect_filled(row.rect, 0.0, colors.hover);
    }
    let mut output = Output::default();
    if let Some((response, selection)) = &checkbox {
        ui_checkbox::describe(response, selection.is_selected, selection.label);
        ui_checkbox::paint(
            ui,
            response.rect,
            selection.is_selected,
            response.enabled(),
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
    let count = header.count.to_string();
    let count_width = ui
        .painter()
        .layout_no_wrap(count.clone(), font.clone(), colors.muted)
        .size()
        .x;
    ui.painter().text(
        pos2(content.right(), middle),
        egui::Align2::RIGHT_CENTER,
        &count,
        font.clone(),
        colors.muted,
    );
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
        FontId::new(TEXT_SIZE, crate::ui_fonts::medium(ui)),
        colors.foreground,
    );
    text.min.x = (text.min.x + name_width + GAP).min(text.max.x);
    paint_line(ui, text, header.path, font, colors.muted);
    Ok(())
}

fn paint_line(ui: &Ui, rect: Rect, text: &str, font: FontId, color: Color32) -> f32 {
    let text = text.split_ascii_whitespace().collect::<Vec<_>>().join(" ");
    let mut job = egui::text::LayoutJob::simple(text, font, color, rect.width().max(0.0));
    job.wrap.max_rows = 1;
    job.wrap.break_anywhere = true;
    let galley = ui.painter().layout_job(job);
    let width = galley.size().x;
    let position = rect.left_center() - egui::vec2(0.0, galley.size().y / 2.0);
    ui.painter()
        .with_clip_rect(rect.intersect(ui.clip_rect()))
        .galley(position, galley, color);
    width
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
pub(crate) struct SpaceInputs {
    armed: HashMap<egui::ViewportId, Id>,
}

/// When Space activates: on the press, like a `role=button` element with
/// `createActivationKeyDownHandler`, or on the release, like a native `<button>`.
pub(crate) enum SpaceActivation<'a> {
    Press,
    Release(&'a mut SpaceInputs),
}

/// This frame's input events, shared by the buttons of one panel so each activation reports its
/// position among them and a key consumed by one button is not seen by the next.
pub(crate) struct ActivationInputs {
    events: Vec<egui::Event>,
    consumed: HashSet<usize>,
}

impl ActivationInputs {
    pub(crate) fn new(ui: &Ui) -> Self {
        Self {
            events: ui.input(|input| input.events.clone()),
            consumed: HashSet::new(),
        }
    }

    /// The event positions at which `response` was activated by a primary click, an accessibility
    /// click, Enter, or Space as `space` says, consuming the keys it used.
    pub(crate) fn activate(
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
