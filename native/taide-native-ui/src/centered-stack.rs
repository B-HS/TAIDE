use std::sync::Arc;

use egui::{Align, FontSelection, Galley, Layout, Rect, RichText, Ui, UiBuilder, WidgetText};

/// The rows of `heights` stacked `gap` apart and centered in `area` the way an empty state's
/// `flex flex-col items-center justify-center gap-*` centers its children. Each row spans the
/// width of `area`; a stack taller than `area` overflows both edges equally, as flex centering does.
pub fn rows<const N: usize>(area: Rect, heights: [f32; N], gap: f32) -> [Rect; N] {
    let mut top = top(area, &heights, gap);
    heights.map(|height| {
        let row = Rect::from_x_y_ranges(area.x_range(), top..=top + height);
        top = row.bottom() + gap;
        row
    })
}

/// The top edge of the first of [`rows`] when the number of rows is only known at run time.
pub fn top(area: Rect, heights: &[f32], gap: f32) -> f32 {
    let total = heights.iter().sum::<f32>() + gap * heights.len().saturating_sub(1) as f32;
    area.center().y - total / 2.0
}

/// `text` laid out `text-center` and wrapped at `width`, sized for one stacked row.
pub fn galley(ui: &Ui, text: RichText, width: f32) -> Arc<Galley> {
    let mut job = Arc::unwrap_or_clone(WidgetText::from(text).into_layout_job(
        ui.style(),
        FontSelection::Default,
        Align::Center,
    ));
    job.wrap.max_width = width;
    job.halign = Align::Center;
    ui.painter().layout_job(job)
}

/// Runs `add_contents` inside `row` with every widget centered horizontally (`items-center`).
pub fn place<R>(ui: &mut Ui, row: Rect, add_contents: impl FnOnce(&mut Ui) -> R) -> R {
    add_contents(
        &mut ui.new_child(
            UiBuilder::new()
                .max_rect(row)
                .layout(Layout::top_down(Align::Center)),
        ),
    )
}

#[cfg(test)]
#[path = "centered-stack-tests.rs"]
mod tests;
