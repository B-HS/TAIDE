use egui::{CursorIcon, Id, InteractOptions, PointerButton, Rect, Response, Sense, Ui, pos2};
use taide_model::layout::SplitDir;

pub const MIN_PANE_SIZE: f32 = 120.0;
pub const RESIZE_HIT_SIZE: f32 = 8.0;
pub const PERCENT_TOTAL: f32 = 100.0;
pub const KEYBOARD_RESIZE_STEP: f32 = 8.0;
const DIVIDER_POINTER_SALT: &str = "divider-pointer";

/// The original `PaneSeparator` cursor (`pane-separator.tsx` 18): `col-resize` between panes side
/// by side, `row-resize` between stacked panes.
pub fn divider_cursor(dir: SplitDir) -> CursorIcon {
    match dir {
        SplitDir::Horizontal => CursorIcon::ResizeColumn,
        SplitDir::Vertical => CursorIcon::ResizeRow,
    }
}

/// The pointer side of a divider, kept apart from its focusable keyboard handle so it can sit
/// above the panes drawn after it, like react-resizable-panels hit-testing its separators' 8px
/// regions before any panel content.
#[derive(Clone, Copy)]
pub struct DividerPointer {
    id: Id,
    hit: Rect,
    cursor: Option<CursorIcon>,
}

/// Whether a divider shows its ring color: while it is dragged, or while the pointer is over the
/// painted `line` itself. The original `PaneSeparator` (`pane-separator.tsx` 18) colors only its
/// own `thickness` box on `:hover`; the wider resize target around it changes the cursor alone.
pub fn is_divider_ring(response: &Response, line: Rect) -> bool {
    response.dragged()
        || response
            .hover_pos()
            .is_some_and(|pointer| line.contains(pointer))
}

/// Senses pointer hover and drags over `hit` for the divider whose keyboard handle is `handle`,
/// focusing the handle when the primary button presses the divider like the original separator's
/// `pointerdown` (react-resizable-panels) and keeping it through the release, so the arrow keys
/// resize it afterwards. Call [`DividerPointer::raise`] once the panes around it are drawn.
pub fn divider_pointer(
    ui: &Ui,
    handle: Id,
    hit: Rect,
    cursor: CursorIcon,
) -> (Response, DividerPointer) {
    let id = handle.with(DIVIDER_POINTER_SALT);
    let response = ui.interact(hit, id, Sense::DRAG);
    if response.drag_started_by(PointerButton::Primary)
        || response.drag_stopped_by(PointerButton::Primary)
    {
        ui.memory_mut(|memory| memory.request_focus(handle));
    }
    let is_active = response.hovered() || response.dragged();
    (
        response,
        DividerPointer {
            id,
            hit,
            cursor: is_active.then_some(cursor),
        },
    )
}

impl DividerPointer {
    /// Puts the target above everything drawn since [`divider_pointer`] for the next frame's hit
    /// test, and shows the divider cursor while it is hovered or dragged, the drag included after
    /// the pointer leaves the target (the library sets the cursor on the whole document then).
    pub fn raise(self, ui: &Ui) {
        ui.interact_opt(
            self.hit,
            self.id,
            Sense::DRAG,
            InteractOptions { move_to_top: true },
        );
        if let Some(cursor) = self.cursor {
            ui.ctx().set_cursor_icon(cursor);
        }
    }
}

pub fn normalized_sizes(sizes: &[f32], count: usize) -> Vec<f32> {
    if count == 0 {
        return Vec::new();
    }
    if sizes.len() != count || sizes.iter().any(|size| !size.is_finite() || *size <= 0.0) {
        return vec![PERCENT_TOTAL / count as f32; count];
    }
    let sum = sizes.iter().copied().sum::<f32>();
    if !sum.is_finite() || sum <= 0.0 {
        return vec![PERCENT_TOTAL / count as f32; count];
    }
    sizes
        .iter()
        .map(|size| *size / sum * PERCENT_TOTAL)
        .collect()
}

pub fn child_rects(rect: Rect, dir: SplitDir, sizes: &[f32], thickness: f32) -> Vec<Rect> {
    let count = sizes.len();
    if count == 0 {
        return Vec::new();
    }
    let axis_size = match dir {
        SplitDir::Horizontal => rect.width(),
        SplitDir::Vertical => rect.height(),
    };
    let gap = thickness.max(0.0).min(axis_size.max(0.0) / count as f32);
    let available = (axis_size - gap * count.saturating_sub(1) as f32).max(0.0);
    let mut offset = 0.0;
    normalized_sizes(sizes, count)
        .into_iter()
        .enumerate()
        .map(|(index, percent)| {
            let extent = available * percent / PERCENT_TOTAL;
            let result = match dir {
                SplitDir::Horizontal => Rect::from_min_max(
                    pos2(rect.left() + offset, rect.top()),
                    pos2(
                        (rect.left() + offset + extent).min(rect.right()),
                        rect.bottom(),
                    ),
                ),
                SplitDir::Vertical => Rect::from_min_max(
                    pos2(rect.left(), rect.top() + offset),
                    pos2(
                        rect.right(),
                        (rect.top() + offset + extent).min(rect.bottom()),
                    ),
                ),
            };
            offset += extent;
            if index + 1 < count {
                offset += gap;
            }
            result
        })
        .collect()
}

pub fn resized_pair(
    sizes: &[f32],
    divider: usize,
    delta: f32,
    content_extent: f32,
) -> Option<Vec<f32>> {
    if divider + 1 >= sizes.len()
        || !delta.is_finite()
        || !content_extent.is_finite()
        || content_extent <= 0.0
    {
        return None;
    }
    let mut result = normalized_sizes(sizes, sizes.len());
    let pair_total = result[divider] + result[divider + 1];
    let minimum = (MIN_PANE_SIZE / content_extent * PERCENT_TOTAL).min(pair_total / 2.0);
    let left = (result[divider] + delta / content_extent * PERCENT_TOTAL)
        .clamp(minimum, pair_total - minimum);
    result[divider] = left;
    result[divider + 1] = pair_total - left;
    Some(result)
}
