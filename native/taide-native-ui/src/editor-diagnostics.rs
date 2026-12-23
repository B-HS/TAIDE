use egui::text::{LayoutJob, TextFormat};
use egui::{Color32, FontId, Rect, Ui, pos2};
use taide_native_editor::diagnostics::{Marker, Message, Severity};

use crate::editor_geometry::Row;

const HINT_DOTS: usize = 3;
const HINT_DOT_SIZE: f32 = 1.0;
const HINT_DOT_SPACING: f32 = 4.0;
const HINT_BOTTOM_OFFSET: f32 = 2.0;
const DETAIL_LEFT: f32 = 6.0;
const DETAIL_OPACITY: f32 = 0.6;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DiagnosticColors {
    pub error: Color32,
    pub warning: Color32,
    pub information: Color32,
    pub hint: Color32,
    pub background: Color32,
    pub foreground: Color32,
    pub border: Color32,
}

impl DiagnosticColors {
    pub(crate) fn severity(self, severity: Severity) -> Color32 {
        match severity {
            Severity::Error => self.error,
            Severity::Warning => self.warning,
            Severity::Information => self.information,
            Severity::Hint => self.hint,
        }
    }
}

pub(crate) fn row_rect(row: &Row, marker: &Marker, height: f32, empty_width: f32) -> Option<Rect> {
    let extent = row.extent(&marker.bytes).or_else(|| {
        (marker.bytes.is_empty()
            && (row.segment.bytes.contains(&marker.bytes.start)
                || marker.bytes.start == row.segment.bytes.end && !row.wraps))
            .then(|| {
                let x = row.caret_rect(marker.bytes.start).left();
                egui::Rangef::new(x, x + empty_width)
            })
    })?;
    Some(Rect::from_min_max(
        pos2(extent.min, row.origin.y),
        pos2(extent.max, row.origin.y + height),
    ))
}

pub(crate) struct DiagnosticFrame<'a> {
    pub(crate) rows: &'a [Row],
    pub(crate) markers: &'a [Marker],
    pub(crate) rect: Rect,
    pub(crate) height: f32,
    pub(crate) font: &'a FontId,
    pub(crate) colors: DiagnosticColors,
    pub(crate) read_only: bool,
}

pub(crate) fn paint(ui: &Ui, frame: DiagnosticFrame<'_>) {
    let painter = ui.painter().with_clip_rect(frame.rect);
    let width = painter
        .layout_no_wrap("n".into(), frame.font.clone(), frame.colors.foreground)
        .size()
        .x;
    let mut markers = frame.markers.iter().collect::<Vec<_>>();
    markers.sort_by_key(|marker| std::cmp::Reverse(marker.message.severity));
    for marker in markers {
        for row in frame.rows {
            let Some(rect) = row_rect(row, marker, frame.height, width) else {
                continue;
            };
            if !rect.intersects(frame.rect) || frame.read_only {
                continue;
            }
            let color = frame.colors.severity(marker.message.severity);
            if marker.message.severity == Severity::Hint {
                if marker.bytes.start < row.segment.bytes.start {
                    continue;
                }
                for index in 0..HINT_DOTS {
                    let x = rect.left() + HINT_DOT_SIZE + index as f32 * HINT_DOT_SPACING;
                    if x <= rect.right() {
                        painter.circle_filled(
                            pos2(x, rect.bottom() - HINT_BOTTOM_OFFSET),
                            HINT_DOT_SIZE,
                            color,
                        );
                    }
                }
            } else {
                crate::editor_paint::squiggle(&painter, rect.x_range(), rect.bottom(), color);
            }
        }
    }
}

pub(crate) fn message_details(message: &Message) -> String {
    match (message.source.as_deref(), message.code.as_deref()) {
        (Some(source), Some(code)) => format!("{source}({code})"),
        (Some(source), None) => source.into(),
        (None, Some(code)) => format!("({code})"),
        (None, None) => String::new(),
    }
}

/// The message of a problem as monaco `markerHoverParticipant.js` writes it: its source and code follow
/// on the same line, 6px away and faded.
pub(crate) fn message_job(
    message: &Message,
    font: &FontId,
    line_height: f32,
    foreground: Color32,
) -> LayoutJob {
    let format = TextFormat {
        font_id: font.clone(),
        color: foreground,
        line_height: Some(line_height),
        ..Default::default()
    };
    let mut job = LayoutJob::default();
    job.append(&message.text, 0.0, format.clone());
    let details = message_details(message);
    if !details.is_empty() {
        job.append(
            &details,
            DETAIL_LEFT,
            TextFormat {
                color: foreground.gamma_multiply(DETAIL_OPACITY),
                ..format
            },
        );
    }
    job
}
