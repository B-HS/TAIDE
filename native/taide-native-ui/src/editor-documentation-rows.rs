use std::sync::Arc;

use egui::text::{LayoutJob, TextFormat};
use egui::{Color32, FontId, Id, Rect, Sense, Shape, Ui, Vec2, pos2, vec2};
use taide_native_editor::diagnostics::{Marker, Severity};
use taide_native_editor::documentation::{RichDocument, Signatures, plain_text};

use super::{Colors, DeferredLinks, Part, Provider, QuickFixes};
use crate::editor_markup as markup;
use crate::editor_surface::EditorAppearance;
use crate::line_text;

const ROW_SIDE: i8 = 8;
const ROW_EDGE: i8 = 4;
const COPY_ROOM: i8 = 20;
const COPY_INSET: f32 = 4.0;
const COPY_SIZE: Vec2 = vec2(24.0, 20.0);
const COPY_RADIUS: u8 = 3;
const ICON_SIZE: f32 = 16.0;
const COPY_LABEL: &str = "Copy";
const COPY_ICON: char = '\u{ebcc}';
const PREVIOUS_ICON: char = '\u{eab7}';
const NEXT_ICON: char = '\u{eab4}';
const LINE_WIDTH: f32 = 1.0;
const LINE_OPACITY: f32 = 0.5;
const BLOCK_MARGIN: f32 = 8.0;
const ACTION_TEXT_SIZE: f32 = 12.0;
const ACTION_HEIGHT: f32 = 22.0;
const ACTION_GAP: f32 = 16.0;
const SIGNATURE_SIDE: i8 = 5;
const DOCS_RIGHT: i8 = 10;
const DOCS_EDGE: i8 = 8;
const BUTTON_SIZE: f32 = 16.0;
const COUNT_HEIGHT: f32 = 12.0;
const CONTROLS_MINIMUM_WIDTH: f32 = 22.0;
const CONTROLS_SIDE: f32 = 2.0;
const NO_BREAK_SPACE: &str = "\u{a0}";
const COPY_ROW: egui::Margin = egui::Margin {
    left: ROW_SIDE,
    right: ROW_SIDE + COPY_ROOM,
    top: ROW_EDGE,
    bottom: ROW_EDGE,
};
const VIEW_PROBLEM_ACTION: &str = "editor.action.marker.next";
const QUICK_FIX_ACTION: &str = "editor.action.quickFix";

/// What the buttons under a problem ask for, done after the paint stage finished.
pub(crate) enum ProblemAction {
    View(Marker),
    QuickFixes(Rect),
}

/// The buttons' labels with their shortcuts.
#[derive(Clone)]
pub(super) struct StatusLabels {
    view_problem: String,
    quick_fix: String,
}

impl StatusLabels {
    pub(super) fn new(provider: &dyn Provider) -> Self {
        let label = |label: &str, action: &str| {
            provider
                .shortcut(action)
                .map_or_else(|| label.to_owned(), |keys| format!("{label} ({keys})"))
        };
        Self {
            view_problem: label("View Problem", VIEW_PROBLEM_ACTION),
            quick_fix: label("Quick Fix...", QUICK_FIX_ACTION),
        }
    }
}

/// The buttons monaco `markerHoverParticipant.js` `_renderMarkerStatusbar` puts under the problems.
pub(super) struct Status {
    pub(super) marker: Marker,
    pub(super) labels: StatusLabels,
    pub(super) can_view: bool,
    pub(super) quick_fixes: QuickFixes,
    pub(super) is_checking_shown: bool,
}

pub(super) struct Hover<'a> {
    pub(super) id: Id,
    pub(super) problems: &'a [Marker],
    pub(super) parts: &'a [Part],
    pub(super) is_loading: bool,
    pub(super) status: Option<&'a Status>,
    pub(super) status_background: Color32,
    pub(super) button_hover: Color32,
}

pub(super) struct Signature<'a> {
    pub(super) id: Id,
    pub(super) model: &'a Arc<Signatures>,
    pub(super) parameter: Option<&'a Arc<RichDocument>>,
    pub(super) documentation: Option<&'a Arc<RichDocument>>,
}

#[derive(Clone, Copy)]
pub(super) struct Look<'a> {
    pub(super) appearance: &'a EditorAppearance,
    pub(super) colors: Colors,
    /// Whether the popup has a width of its own instead of the one of its content.
    pub(super) has_width: bool,
}

#[derive(Default)]
pub(super) struct Shown {
    pub(super) unwrapped_width: f32,
    pub(super) action: Option<ProblemAction>,
}

enum Copied<'a> {
    Problem(&'a String),
    Documents(&'a [Arc<RichDocument>]),
}

#[derive(Default)]
struct Rows {
    count: usize,
    lines: Vec<f32>,
}

impl Rows {
    fn begin(&mut self, ui: &mut Ui) {
        if self.count > 0 {
            let (_, line) = ui.allocate_space(vec2(0.0, LINE_WIDTH));
            self.lines.push(line.top());
        }
        self.count += 1;
    }
}

fn line(ui: &Ui, rect: Rect, color: Color32) {
    ui.painter()
        .rect_filled(rect, 0.0, color.gamma_multiply(LINE_OPACITY));
}

fn row_width(content: f32) -> f32 {
    content + f32::from(COPY_ROW.left) + f32::from(COPY_ROW.right)
}

fn icon(ui: &Ui, rect: Rect, glyph: char, color: Color32) {
    ui.painter().text(
        rect.center(),
        egui::Align2::CENTER_CENTER,
        glyph,
        FontId::new(ICON_SIZE, crate::font_families::codicons(ui)),
        color,
    );
}

pub(super) fn show_hover(
    ui: &mut Ui,
    hover: Hover<'_>,
    look: Look<'_>,
    provider: &mut dyn Provider,
    links: &mut Vec<String>,
) -> Shown {
    let Look {
        appearance, colors, ..
    } = look;
    let mut shown = Shown::default();
    let mut rows = Rows::default();
    let mut copies = Vec::new();
    ui.spacing_mut().item_spacing = Vec2::ZERO;
    for problem in hover.problems {
        rows.begin(ui);
        let job = crate::editor_diagnostics::message_job(
            &problem.message,
            &appearance.font,
            appearance.line_height,
            colors.foreground,
        );
        let width = ui.fonts_mut(|fonts| fonts.layout_job(job.clone())).size().x;
        shown.unwrapped_width = shown.unwrapped_width.max(row_width(width));
        let row = egui::Frame::NONE.inner_margin(COPY_ROW).show(ui, |ui| {
            ui.add(line_text::Label::new(job).wrap().selectable(true));
        });
        copies.push((row.response.rect, Copied::Problem(&problem.message.text)));
    }
    for part in hover.parts {
        rows.begin(ui);
        let row = egui::Frame::NONE.inner_margin(COPY_ROW).show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = BLOCK_MARGIN;
            for document in &part.documents {
                let width = markup::unwrapped_width(ui, document, appearance, provider);
                shown.unwrapped_width = shown.unwrapped_width.max(row_width(width));
                markup::show(
                    ui,
                    document,
                    appearance,
                    colors,
                    &mut DeferredLinks {
                        provider: &mut *provider,
                        links: &mut *links,
                    },
                );
            }
        });
        copies.push((row.response.rect, Copied::Documents(&part.documents)));
    }
    if hover.is_loading {
        rows.begin(ui);
        egui::Frame::NONE.inner_margin(COPY_ROW).show(ui, |ui| {
            ui.label("Loading...");
        });
    }
    let status_background = ui.painter().add(Shape::Noop);
    let mut status_row = None;
    if let Some(status) = hover.status {
        rows.begin(ui);
        let (width, action) = show_status(ui, hover.id, status, colors);
        let (_, rect) = ui.allocate_space(vec2(width, ACTION_HEIGHT));
        shown.unwrapped_width = shown.unwrapped_width.max(width);
        shown.action = action;
        status_row = Some(rect);
    }
    let area = Rect::from_min_max(
        ui.min_rect().min,
        pos2(
            if look.has_width {
                ui.max_rect().right()
            } else {
                ui.min_rect().right()
            },
            ui.min_rect().bottom(),
        ),
    );
    for top in rows.lines {
        let rect = Rect::from_x_y_ranges(area.x_range(), top..=top + LINE_WIDTH);
        line(ui, rect, colors.border);
    }
    if let Some(row) = status_row {
        let rect = Rect::from_x_y_ranges(area.x_range(), row.y_range());
        ui.painter().set(
            status_background,
            Shape::rect_filled(rect, 0.0, hover.status_background),
        );
    }
    for (index, (row, copied)) in copies.into_iter().enumerate() {
        let row = Rect::from_x_y_ranges(area.x_range(), row.y_range());
        let id = hover.id.with(("copy", index));
        if !show_copy(ui, id, row, colors.foreground, hover.button_hover) {
            continue;
        }
        let text = match copied {
            Copied::Problem(text) => text.clone(),
            Copied::Documents(documents) => plain_text(documents.iter().map(Arc::as_ref)),
        };
        if !text.is_empty() {
            ui.ctx().copy_text(text);
        }
    }
    shown
}

fn show_copy(ui: &Ui, id: Id, row: Rect, color: Color32, hover_background: Color32) -> bool {
    let rect = Rect::from_min_size(
        pos2(
            row.right() - COPY_INSET - COPY_SIZE.x,
            row.top() + COPY_INSET,
        ),
        COPY_SIZE,
    );
    let response = ui.interact(rect, id, Sense::CLICK);
    ui.ctx()
        .register_pointer_preserves_keyboard_focus(response.id);
    response.widget_info(|| {
        egui::WidgetInfo::labeled(egui::WidgetType::Button, ui.is_enabled(), COPY_LABEL)
    });
    if !ui.rect_contains_pointer(row) {
        return false;
    }
    if response.hovered() {
        ui.painter()
            .rect_filled(rect, COPY_RADIUS, hover_background);
    }
    icon(ui, rect, COPY_ICON, color);
    let is_clicked = response.clicked();
    response
        .on_hover_cursor(egui::CursorIcon::PointingHand)
        .on_hover_text(COPY_LABEL);
    is_clicked
}

fn action_text(ui: &Ui, text: String, color: Color32) -> Arc<egui::Galley> {
    let format = TextFormat {
        font_id: FontId::proportional(ACTION_TEXT_SIZE),
        color,
        line_height: Some(ACTION_HEIGHT),
        ..Default::default()
    };
    ui.fonts_mut(|fonts| fonts.layout_job(LayoutJob::single_section(text, format)))
}

fn show_status(ui: &Ui, id: Id, status: &Status, colors: Colors) -> (f32, Option<ProblemAction>) {
    let origin = ui.cursor().min;
    let mut left = f32::from(ROW_SIDE);
    let mut chosen = None;
    let button = |left: &mut f32, name: &str, label: &str| {
        let text = action_text(ui, label.to_owned(), colors.link);
        let rect = Rect::from_min_size(origin + vec2(*left, 0.0), text.size());
        *left = rect.right() - origin.x + ACTION_GAP;
        let response = ui
            .interact(rect, id.with(name), Sense::CLICK)
            .on_hover_cursor(egui::CursorIcon::PointingHand);
        ui.ctx()
            .register_pointer_preserves_keyboard_focus(response.id);
        let color = if response.hovered() {
            colors.highlight
        } else {
            colors.link
        };
        line_text::paint(
            ui.painter(),
            rect.min,
            action_text(ui, label.to_owned(), color),
            color,
        );
        response.widget_info(|| {
            egui::WidgetInfo::labeled(egui::WidgetType::Button, ui.is_enabled(), label)
        });
        response.clicked().then_some(rect)
    };
    if status.can_view
        && status.marker.message.severity != Severity::Hint
        && button(&mut left, "view-problem", &status.labels.view_problem).is_some()
    {
        chosen = Some(ProblemAction::View(status.marker.clone()));
    }
    match status.quick_fixes {
        QuickFixes::Available => {
            if let Some(rect) = button(&mut left, "quick-fix", &status.labels.quick_fix) {
                chosen = Some(ProblemAction::QuickFixes(rect));
            }
        }
        state => {
            let text = match state {
                QuickFixes::Unavailable => "No quick fixes available",
                _ if status.is_checking_shown => "Checking for quick fixes...",
                _ => NO_BREAK_SPACE,
            };
            let text = action_text(ui, text.to_owned(), colors.foreground);
            let width = text.size().x;
            line_text::paint(
                ui.painter(),
                origin + vec2(left, 0.0),
                text,
                colors.foreground,
            );
            left += width;
        }
    }
    (left + f32::from(ROW_SIDE), chosen)
}

fn signature_label(ui: &Ui, model: &Signatures, look: Look<'_>) -> LayoutJob {
    let Look {
        appearance, colors, ..
    } = look;
    let label = &model.active().label;
    let normal = TextFormat {
        font_id: appearance.font.clone(),
        color: colors.foreground,
        line_height: Some(appearance.line_height),
        ..Default::default()
    };
    let mut job = LayoutJob::default();
    let Some(range) = model.parameter_range() else {
        job.append(label, 0.0, normal);
        return job;
    };
    let bold = FontId::new(appearance.font.size, crate::font_families::editor_bold(ui));
    job.append(&label[..range.start], 0.0, normal.clone());
    job.append(
        &label[range.clone()],
        0.0,
        TextFormat {
            font_id: bold,
            color: colors.highlight,
            ..normal.clone()
        },
    );
    job.append(&label[range.end..], 0.0, normal);
    job
}

/// The signature popup as monaco `parameterHints.css` lays it out; the arrow the user pressed asks for
/// the next (`true`) or the previous signature.
pub(super) fn show_signature(
    ui: &mut Ui,
    signature: Signature<'_>,
    look: Look<'_>,
    provider: &mut dyn Provider,
    links: &mut Vec<String>,
) -> Option<bool> {
    let Look {
        appearance, colors, ..
    } = look;
    let total = signature.model.value().signatures.len();
    ui.spacing_mut().item_spacing = Vec2::ZERO;
    let count = (total > 1).then(|| {
        let digits = total.to_string().len();
        let text = format!("{:0digits$}/{total}", signature.model.index() + 1);
        ui.fonts_mut(|fonts| {
            fonts.layout_no_wrap(
                text,
                FontId::monospace(appearance.font.size),
                colors.foreground,
            )
        })
    });
    let controls_width = count.as_ref().map_or(0.0, |count| {
        (count.size().x + CONTROLS_SIDE * 2.0).max(CONTROLS_MINIMUM_WIDTH)
    });
    let origin = ui.cursor().min;
    let mut docs_line = None;
    let body = ui
        .horizontal_top(|ui| {
            ui.add_space(controls_width);
            ui.vertical(|ui| {
                let label = signature_label(ui, signature.model, look);
                let margin = egui::Margin::symmetric(SIGNATURE_SIDE, ROW_EDGE);
                let row = egui::Frame::NONE.inner_margin(margin).show(ui, |ui| {
                    ui.add(line_text::Label::new(label).wrap().selectable(true));
                });
                if signature.parameter.is_none() && signature.documentation.is_none() {
                    return;
                }
                docs_line = Some(row.response.rect.bottom());
                let margin = egui::Margin {
                    left: SIGNATURE_SIDE,
                    right: DOCS_RIGHT,
                    top: DOCS_EDGE,
                    bottom: DOCS_EDGE,
                };
                egui::Frame::NONE.inner_margin(margin).show(ui, |ui| {
                    ui.spacing_mut().item_spacing.y = BLOCK_MARGIN;
                    for document in signature
                        .parameter
                        .into_iter()
                        .chain(signature.documentation)
                    {
                        markup::show(
                            ui,
                            document,
                            appearance,
                            colors,
                            &mut DeferredLinks {
                                provider: &mut *provider,
                                links: &mut *links,
                            },
                        );
                    }
                });
            });
        })
        .response
        .rect;
    let body_left = origin.x + controls_width;
    if let Some(top) = docs_line {
        let rect = Rect::from_x_y_ranges(body_left..=body.right(), top..=top + LINE_WIDTH);
        line(ui, rect, colors.border);
    }
    let count = count?;
    let missing = BUTTON_SIZE * 2.0 + COUNT_HEIGHT - body.height();
    if missing > 0.0 {
        ui.allocate_space(vec2(0.0, missing));
    }
    let bottom = body.bottom() + missing.max(0.0);
    line(
        ui,
        Rect::from_x_y_ranges(body_left..=body_left + LINE_WIDTH, origin.y..=bottom),
        colors.border,
    );
    let center = origin.x + controls_width / 2.0;
    let next = Rect::from_min_size(
        pos2(center - BUTTON_SIZE / 2.0, bottom - BUTTON_SIZE),
        Vec2::splat(BUTTON_SIZE),
    );
    let previous = next.translate(vec2(0.0, -COUNT_HEIGHT - BUTTON_SIZE));
    ui.painter().galley(
        pos2(
            center - count.size().x / 2.0,
            next.top() - (COUNT_HEIGHT + count.size().y) / 2.0,
        ),
        count,
        colors.foreground,
    );
    let mut pressed = None;
    for (name, rect, glyph, forward) in [
        ("previous", previous, PREVIOUS_ICON, false),
        ("next", next, NEXT_ICON, true),
    ] {
        let response = ui
            .interact(rect, signature.id.with(name), Sense::CLICK)
            .on_hover_cursor(egui::CursorIcon::PointingHand);
        ui.ctx()
            .register_pointer_preserves_keyboard_focus(response.id);
        icon(ui, rect, glyph, colors.foreground);
        if response.clicked() {
            pressed = Some(forward);
        }
    }
    pressed
}
