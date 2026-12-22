use std::time::Duration;

use egui::{Color32, Context, CursorIcon, Id, Painter, Pos2, Rect, Response, Sense, Ui, Vec2};

pub(crate) const SIZE: f32 = 4.0;
const CORNER_SIZE: f32 = SIZE * 2.0;
const HOVER_DELAY: f64 = 0.3;
const TRANSITION: f64 = 0.1;
const EASE_OUT_X: [f64; 2] = [0.0, 0.58];
const EASE_OUT_Y: [f64; 2] = [0.0, 1.0];
const HIGHLIGHT_SALT: &str = "sash-highlight";
const EDGES: [(bool, bool); 3] = [(true, false), (false, true), (true, true)];

#[derive(Clone, Copy)]
struct Highlight {
    entered: Option<(Id, f64)>,
    is_shown: bool,
    faded_from: f32,
    changed_at: f64,
    frame: u64,
}

impl Highlight {
    fn new(frame: u64) -> Self {
        Self {
            entered: None,
            is_shown: false,
            faded_from: 0.0,
            changed_at: f64::NEG_INFINITY,
            frame,
        }
    }

    fn update(&mut self, target: Option<Id>, is_active: bool, time: f64) {
        self.entered = target.map(|target| match self.entered {
            Some((entered, shows_at)) if entered == target => (target, shows_at),
            _ if is_active => (target, time),
            _ => (target, time + HOVER_DELAY),
        });
        let is_shown = is_active || self.entered.is_some_and(|(_, shows_at)| time >= shows_at);
        if is_shown != self.is_shown {
            self.faded_from = self.opacity(time);
            self.is_shown = is_shown;
            self.changed_at = time;
        }
    }

    fn opacity(&self, time: f64) -> f32 {
        let progress = ((time - self.changed_at) / TRANSITION).clamp(0.0, 1.0) as f32;
        let eased = crate::css_motion::cubic_bezier(progress, EASE_OUT_X, EASE_OUT_Y);
        let target = if self.is_shown { 1.0 } else { 0.0 };
        self.faded_from + (target - self.faded_from) * eased
    }

    fn next_change(&self, time: f64) -> Option<f64> {
        if time - self.changed_at < TRANSITION {
            return Some(0.0);
        }
        self.entered
            .filter(|_| !self.is_shown)
            .map(|(_, shows_at)| shows_at - time)
    }
}

fn animated_opacity(context: &Context, id: Id, target: Option<Id>, is_active: bool) -> f32 {
    let id = id.with(HIGHLIGHT_SALT);
    let time = context.input(|input| input.time);
    let frame = context.cumulative_frame_nr();
    let mut highlight = context
        .data(|data| data.get_temp::<Highlight>(id))
        .filter(|highlight| frame.saturating_sub(highlight.frame) <= 1)
        .unwrap_or_else(|| Highlight::new(frame));
    highlight.frame = frame;
    highlight.update(target, is_active, time);
    context.data_mut(|data| data.insert_temp(id, highlight));
    if let Some(delay) = highlight.next_change(time) {
        context.request_repaint_after(Duration::from_secs_f64(delay.max(0.0)));
    }
    highlight.opacity(time)
}

fn is_over(response: &Response) -> bool {
    response
        .hover_pos()
        .is_some_and(|pointer| response.rect.contains(pointer))
}

pub(crate) fn opacity(response: &Response) -> f32 {
    animated_opacity(
        &response.ctx,
        response.id,
        is_over(response).then_some(response.id),
        response.is_pointer_button_down_on(),
    )
}

pub(crate) fn paint(painter: &Painter, rect: Rect, color: Color32, opacity: f32) {
    if opacity > 0.0 {
        painter.rect_filled(rect, 0.0, color.gamma_multiply(opacity));
    }
}

fn edge_id(widget: Id, (width, height): (bool, bool)) -> Id {
    widget.with(("resize", width, height))
}

#[derive(Clone, Copy)]
pub(crate) struct Corner {
    pub(crate) above: bool,
    pub(crate) left: bool,
}

pub(crate) fn edges(
    ui: &Ui,
    widget: Id,
    rect: Rect,
    corner: Corner,
    sense: Sense,
    color: Option<Color32>,
) -> [(bool, bool, Response); 3] {
    let Corner { above, left } = corner;
    let x = if left { rect.left() } else { rect.right() };
    let y = if above { rect.top() } else { rect.bottom() };
    let is_mac = ui.ctx().os().is_mac();
    let edges = EDGES.map(|edge| {
        let (center, size, cursor) = match edge {
            (true, false) => (
                Pos2::new(x, rect.center().y),
                Vec2::new(SIZE, rect.height()),
                if is_mac {
                    CursorIcon::ResizeColumn
                } else {
                    CursorIcon::ResizeHorizontal
                },
            ),
            (false, _) => (
                Pos2::new(rect.center().x, y),
                Vec2::new(rect.width(), SIZE),
                if is_mac {
                    CursorIcon::ResizeRow
                } else {
                    CursorIcon::ResizeVertical
                },
            ),
            (true, true) => (
                Pos2::new(x, y),
                Vec2::splat(CORNER_SIZE),
                if above != left {
                    CursorIcon::ResizeNeSw
                } else {
                    CursorIcon::ResizeNwSe
                },
            ),
        };
        let response = ui.interact(
            Rect::from_center_size(center, size),
            edge_id(widget, edge),
            sense,
        );
        let (width, height) = edge;
        let cursor = if width && height && response.dragged() {
            CursorIcon::AllScroll
        } else {
            cursor
        };
        let response = response.on_hover_and_drag_cursor(cursor);
        ui.ctx()
            .register_pointer_preserves_keyboard_focus(response.id);
        (width, height, response)
    });
    if let Some(color) = color {
        paint_edges(ui, &edges, color);
    }
    edges
}

fn paint_edges(ui: &Ui, edges: &[(bool, bool, Response); 3], color: Color32) {
    let [(_, _, side), (_, _, end), (_, _, corner)] = edges;
    let is_corner_over = is_over(corner);
    let is_corner_active = corner.is_pointer_button_down_on();
    let side_target = if is_corner_over {
        Some(corner.id)
    } else {
        is_over(side).then_some(side.id)
    };
    let end_target = (is_corner_over || is_over(end)).then_some(end.id);
    for (sash, target) in [(side, side_target), (end, end_target)] {
        let is_active = is_corner_active || sash.is_pointer_button_down_on();
        let opacity = animated_opacity(ui.ctx(), sash.id, target, is_active);
        paint(ui.painter(), sash.rect, color, opacity);
    }
}

pub(crate) fn edges_contain(context: &Context, widget: Id, position: Pos2) -> bool {
    EDGES.into_iter().any(|edge| {
        context
            .read_response(edge_id(widget, edge))
            .is_some_and(|response| response.rect.contains(position))
    })
}

pub(crate) fn is_edge_dragged(context: &Context, widget: Id) -> bool {
    let dragged = context.dragged_id();
    EDGES
        .into_iter()
        .any(|edge| dragged == Some(edge_id(widget, edge)))
}

#[cfg(test)]
#[path = "sash-tests.rs"]
mod tests;
