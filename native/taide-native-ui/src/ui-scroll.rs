use std::fmt::Debug;
use std::hash::Hash;
use std::ops::Range;

use egui::scroll_area::{ScrollAreaOutput, ScrollBarVisibility};
use egui::{Rect, ScrollArea, Sense, Ui, pos2};

use crate::ui_tokens::Tokens;

use metrics::{
    AUTO_HIDE_SECONDS, Geometry, offset_for_thumb_delta, offset_for_track_click, thumb_metrics,
};

/// `w-2.5` / `h-2.5` of `overlay-scrollbar.tsx`.
pub const TRACK_SIZE: f32 = 10.0;
const VISIBILITY_TRANSITION_SECONDS: f32 = 0.2;
const STATE_KEY: &str = "ui-overlay-scrollbar";
const VERTICAL: usize = 1;
const HORIZONTAL: usize = 0;
const HALF: f32 = 0.5;

/// The pure geometry of `scrollbar-metrics.ts` and the constants of `constants/scrollbar.ts`.
pub mod metrics {
    /// `SCROLLBAR_AUTO_HIDE_MS` (1000ms).
    pub const AUTO_HIDE_SECONDS: f64 = 1.0;
    pub const MIN_THUMB: f32 = 24.0;
    pub const SCROLL_EPSILON: f32 = 1.0;
    pub const SCROLL_PERCENT_MAX: f32 = 100.0;

    #[derive(Clone, Copy, Debug, PartialEq)]
    pub struct Geometry {
        pub scroll_offset: f32,
        pub scroll_size: f32,
        pub client_size: f32,
        pub track_size: f32,
    }

    #[derive(Clone, Copy, Debug, PartialEq)]
    pub struct Thumb {
        pub scrollable: bool,
        pub size: f32,
        pub offset: f32,
    }

    /// `computeScrollbarThumbMetrics`.
    pub fn thumb_metrics(geometry: Geometry) -> Thumb {
        let max_scroll = geometry.scroll_size - geometry.client_size;
        if max_scroll <= SCROLL_EPSILON || geometry.track_size <= 0.0 {
            return Thumb {
                scrollable: false,
                size: geometry.track_size,
                offset: 0.0,
            };
        }
        let size = geometry
            .track_size
            .min(MIN_THUMB.max(geometry.client_size / geometry.scroll_size * geometry.track_size));
        let max_thumb = geometry.track_size - size;
        let scroll = geometry.scroll_offset.max(0.0).min(max_scroll);
        let offset = if max_thumb > 0.0 {
            scroll / max_scroll * max_thumb
        } else {
            0.0
        };
        Thumb {
            scrollable: true,
            size,
            offset,
        }
    }

    /// `computeScrollPercent`: the rounded `aria-valuenow`.
    pub fn scroll_percent(scroll_offset: f32, scroll_size: f32, client_size: f32) -> f32 {
        let max_scroll = scroll_size - client_size;
        if max_scroll <= 0.0 {
            return 0.0;
        }
        (scroll_offset / max_scroll * SCROLL_PERCENT_MAX).round()
    }

    /// `computeScrollOffsetForThumbDelta`.
    pub fn offset_for_thumb_delta(
        drag_start_offset: f32,
        delta: f32,
        geometry: Geometry,
        thumb_size: f32,
    ) -> f32 {
        let max_thumb = geometry.track_size - thumb_size;
        let max_scroll = geometry.scroll_size - geometry.client_size;
        if max_thumb <= 0.0 || max_scroll <= 0.0 {
            return drag_start_offset;
        }
        (drag_start_offset + delta * (max_scroll / max_thumb))
            .max(0.0)
            .min(max_scroll)
    }

    /// `computeScrollOffsetForTrackClick`: the offset that centers the thumb on the click.
    pub fn offset_for_track_click(click_offset: f32, thumb_size: f32, geometry: Geometry) -> f32 {
        let max_thumb = geometry.track_size - thumb_size;
        let max_scroll = geometry.scroll_size - geometry.client_size;
        if max_thumb <= 0.0 || max_scroll <= 0.0 {
            return 0.0;
        }
        let target = (click_offset - thumb_size / 2.0).max(0.0).min(max_thumb);
        target / max_thumb * max_scroll
    }
}

/// Which overlay tracks a `ScrollContainer` draws.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Orientation {
    Vertical,
    Horizontal,
    Both,
}

impl Orientation {
    fn axes(self) -> &'static [usize] {
        match self {
            Self::Vertical => &[VERTICAL],
            Self::Horizontal => &[HORIZONTAL],
            Self::Both => &[VERTICAL, HORIZONTAL],
        }
    }
}

/// The overlay tracks of a `ScrollContainer`, with the `trackClassName` overrides an
/// `OverlayScrollbar` takes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Tracks {
    orientation: Orientation,
    thickness: f32,
    end_inset: f32,
}

impl Tracks {
    /// 10px tracks along the viewport edges; with `both` each track stops 10px short of the
    /// other (`bottom-2.5` / `right-2.5`).
    pub fn new(orientation: Orientation) -> Self {
        let end_inset = if orientation == Orientation::Both {
            TRACK_SIZE
        } else {
            0.0
        };
        Self {
            orientation,
            thickness: TRACK_SIZE,
            end_inset,
        }
    }

    /// The cross-axis size of the tracks and their thumbs (`h-[3px]` on the tab bar).
    pub fn thickness(self, thickness: f32) -> Self {
        Self { thickness, ..self }
    }

    /// The gap between each track's far end and the viewport edge (`bottom-*` / `right-*`). A
    /// negative inset reaches past the viewport, as the tab bar track also spans the add menu.
    pub fn end_inset(self, end_inset: f32) -> Self {
        Self { end_inset, ..self }
    }
}

impl From<Orientation> for Tracks {
    fn from(orientation: Orientation) -> Self {
        Self::new(orientation)
    }
}

#[derive(Clone, Copy, Debug)]
struct Drag {
    pointer: f32,
    offset: f32,
}

#[derive(Clone, Copy, Debug)]
struct Smooth {
    from: f32,
    to: f32,
    started: f64,
    duration: f32,
}

impl Smooth {
    fn progress(&self, now: f64) -> f32 {
        if self.duration <= 0.0 {
            return 1.0;
        }
        (((now - self.started) as f32) / self.duration).clamp(0.0, 1.0)
    }

    fn sample(&self, now: f64) -> f32 {
        let eased = egui::emath::easing::cubic_out(self.progress(now));
        self.from + (self.to - self.from) * eased
    }
}

#[derive(Clone, Copy, Debug, Default)]
struct Track {
    last_offset: Option<f32>,
    visible_until: f64,
    is_hovering: bool,
    drag: Option<Drag>,
    smooth: Option<Smooth>,
    pending: Option<f32>,
}

impl Track {
    fn show(&mut self, now: f64) {
        self.visible_until = now + AUTO_HIDE_SECONDS;
    }
}

fn track_rect(inner: Rect, tracks: Tracks, axis: usize) -> Rect {
    if axis == VERTICAL {
        Rect::from_min_max(
            pos2(inner.right() - tracks.thickness, inner.top()),
            pos2(inner.right(), inner.bottom() - tracks.end_inset),
        )
    } else {
        Rect::from_min_max(
            pos2(inner.left(), inner.bottom() - tracks.thickness),
            pos2(inner.right() - tracks.end_inset, inner.bottom()),
        )
    }
}

fn thumb_rect(track: Rect, axis: usize, offset: f32, size: f32) -> Rect {
    if axis == VERTICAL {
        Rect::from_min_size(
            pos2(track.left(), track.top() + offset),
            egui::vec2(track.width(), size),
        )
    } else {
        Rect::from_min_size(
            pos2(track.left() + offset, track.top()),
            egui::vec2(size, track.height()),
        )
    }
}

/// A `ScrollContainer`: `area` with its native scrollbars hidden and the overlay tracks of
/// `use-overlay-scrollbar.ts` on top. A track appears while scrolling and hides
/// `SCROLLBAR_AUTO_HIDE_MS` after the last scroll, stays while hovered or while its thumb is
/// dragged, moves the content in proportion to a thumb drag, and smoothly scrolls so the thumb
/// centers on a track press. Only a scrollable track takes the pointer.
pub fn show<R>(
    ui: &mut Ui,
    id_salt: impl Hash + Debug + Copy,
    tracks: impl Into<Tracks>,
    area: ScrollArea,
    add_contents: impl FnOnce(&mut Ui) -> R,
) -> ScrollAreaOutput<R> {
    show_area(ui, id_salt, tracks.into(), area, |area, ui| {
        area.show(ui, add_contents)
    })
}

/// [`show`] for a virtualized list: `add_contents` also receives the visible viewport, like
/// `ScrollArea::show_viewport`.
pub fn show_viewport<R>(
    ui: &mut Ui,
    id_salt: impl Hash + Debug + Copy,
    tracks: impl Into<Tracks>,
    area: ScrollArea,
    add_contents: impl FnOnce(&mut Ui, Rect) -> R,
) -> ScrollAreaOutput<R> {
    show_area(ui, id_salt, tracks.into(), area, |area, ui| {
        area.show_viewport(ui, add_contents)
    })
}

/// [`show`] for rows of one height: `add_contents` receives the visible row range, like
/// `ScrollArea::show_rows`.
pub fn show_rows<R>(
    ui: &mut Ui,
    id_salt: impl Hash + Debug + Copy,
    tracks: impl Into<Tracks>,
    area: ScrollArea,
    row_height: f32,
    total_rows: usize,
    add_contents: impl FnOnce(&mut Ui, Range<usize>) -> R,
) -> ScrollAreaOutput<R> {
    show_area(ui, id_salt, tracks.into(), area, |area, ui| {
        area.show_rows(ui, row_height, total_rows, add_contents)
    })
}

fn show_area<R>(
    ui: &mut Ui,
    id_salt: impl Hash + Debug + Copy,
    tracks: Tracks,
    area: ScrollArea,
    show: impl FnOnce(ScrollArea, &mut Ui) -> ScrollAreaOutput<R>,
) -> ScrollAreaOutput<R> {
    let orientation = tracks.orientation;
    let context = ui.ctx().clone();
    let key = ui.make_persistent_id(id_salt).with(STATE_KEY);
    let now = context.input(|input| input.time);
    let mut states = context
        .data(|data| data.get_temp::<[Track; 2]>(key))
        .unwrap_or_default();
    let mut area = area
        .id_salt(id_salt)
        .scroll_bar_visibility(ScrollBarVisibility::AlwaysHidden);
    for &axis in orientation.axes() {
        let track = &mut states[axis];
        let smooth = track.smooth.map(|smooth| smooth.sample(now));
        if track
            .smooth
            .is_some_and(|smooth| smooth.progress(now) >= 1.0)
        {
            track.smooth = None;
        }
        if let Some(offset) = track.pending.take().or(smooth) {
            area = if axis == VERTICAL {
                area.vertical_scroll_offset(offset)
            } else {
                area.horizontal_scroll_offset(offset)
            };
        }
    }
    let output = show(area, ui);
    #[cfg(any(test, feature = "inspection"))]
    record_area(&context, output.inner_rect, orientation);
    let tokens = Tokens::resolve(&context);
    for &axis in orientation.axes() {
        overlay(ui, &output, tracks, axis, &mut states[axis], now, &tokens);
    }
    context.data_mut(|data| data.insert_temp(key, states));
    output
}

fn overlay<R>(
    ui: &Ui,
    output: &ScrollAreaOutput<R>,
    tracks: Tracks,
    axis: usize,
    track: &mut Track,
    now: f64,
    tokens: &Tokens,
) {
    let rect = track_rect(output.inner_rect, tracks, axis);
    let offset = output.state.offset[axis];
    let geometry = Geometry {
        scroll_offset: offset,
        scroll_size: output.content_size[axis],
        client_size: output.inner_rect.size()[axis],
        track_size: rect.size()[axis],
    };
    let thumb = thumb_metrics(geometry);
    if track.last_offset.is_some_and(|last| last != offset) {
        track.show(now);
    }
    track.last_offset = Some(offset);
    let thumb_rect = thumb_rect(rect, axis, thumb.offset, thumb.size);
    let mut is_thumb_hovered = false;
    if thumb.scrollable {
        let track_response = ui.interact(
            rect,
            output.id.with(("overlay-track", axis)),
            Sense::click(),
        );
        let thumb_response = ui.interact(
            thumb_rect,
            output.id.with(("overlay-thumb", axis)),
            Sense::drag(),
        );
        is_thumb_hovered = thumb_response.hovered() || thumb_response.dragged();
        let is_hovering = ui.rect_contains_pointer(rect);
        if is_hovering != track.is_hovering {
            track.is_hovering = is_hovering;
            track.show(now);
        }
        let pointer = ui.input(|input| input.pointer.interact_pos());
        if thumb_response.drag_started()
            && let Some(pointer) = pointer
        {
            track.drag = Some(Drag {
                pointer: pointer[axis],
                offset,
            });
            track.smooth = None;
            track.show(now);
        }
        if let Some(drag) = track.drag {
            if thumb_response.dragged()
                && let Some(pointer) = pointer
            {
                track.pending = Some(offset_for_thumb_delta(
                    drag.offset,
                    pointer[axis] - drag.pointer,
                    geometry,
                    thumb.size,
                ));
            } else {
                track.drag = None;
                track.show(now);
            }
        }
        let pressed = ui.input(|input| {
            input
                .pointer
                .press_origin()
                .filter(|_| input.pointer.primary_pressed())
        });
        if let Some(origin) = pressed
            && rect.contains(origin)
            && !thumb_rect.contains(origin)
            && track_response.contains_pointer()
        {
            let target =
                offset_for_track_click(origin[axis] - rect.min[axis], thumb.size, geometry);
            let animation = ui.style().scroll_animation;
            track.smooth = Some(Smooth {
                from: offset,
                to: target,
                started: now,
                duration: ((target - offset).abs() / animation.points_per_second)
                    .clamp(animation.duration.min, animation.duration.max),
            });
            ui.ctx().request_repaint();
        }
    } else {
        track.is_hovering = false;
        track.drag = None;
    }
    let is_pinned = track.is_hovering || track.drag.is_some();
    let is_visible = is_pinned || now < track.visible_until;
    if !is_pinned && is_visible {
        ui.ctx()
            .request_repaint_after_secs((track.visible_until - now) as f32);
    }
    if track.smooth.is_some() {
        ui.ctx().request_repaint();
    }
    let opacity = ui.ctx().animate_bool_with_time(
        output.id.with(("overlay-visible", axis)),
        is_visible,
        VISIBILITY_TRANSITION_SECONDS,
    );
    if opacity <= 0.0 {
        return;
    }
    let painter = ui.painter();
    painter.rect_filled(rect, 0.0, tokens.scrollbar_track.gamma_multiply(opacity));
    if thumb.scrollable {
        let color = if is_thumb_hovered {
            tokens.scrollbar_thumb_hover
        } else {
            tokens.scrollbar_thumb
        };
        painter.rect_filled(
            thumb_rect,
            thumb_rect.size().min_elem() * HALF,
            color.gamma_multiply(opacity),
        );
    }
}

#[cfg(any(test, feature = "inspection"))]
const INSPECTION_AREAS_KEY: &str = "ui-overlay-scrollbar-areas";

#[cfg(any(test, feature = "inspection"))]
type InspectionAreas = (u64, Vec<(Rect, Orientation)>);

#[cfg(any(test, feature = "inspection"))]
fn record_area(context: &egui::Context, viewport: Rect, orientation: Orientation) {
    let pass = context.cumulative_pass_nr();
    context.data_mut(|data| {
        let areas =
            data.get_temp_mut_or_default::<InspectionAreas>(egui::Id::new(INSPECTION_AREAS_KEY));
        if areas.0 != pass {
            *areas = (pass, Vec::new());
        }
        areas.1.push((viewport, orientation));
    });
}

/// The innermost viewport that [`show`], [`show_viewport`] or [`show_rows`] drew around
/// `position` in the last completed pass, with the orientation of its overlay tracks.
#[cfg(any(test, feature = "inspection"))]
pub fn inspection_area_at(
    context: &egui::Context,
    position: egui::Pos2,
) -> Option<(Rect, Orientation)> {
    let last = context.cumulative_pass_nr().checked_sub(1)?;
    let (pass, areas) = context
        .data(|data| data.get_temp::<InspectionAreas>(egui::Id::new(INSPECTION_AREAS_KEY)))?;
    if pass != last {
        return None;
    }
    areas
        .into_iter()
        .filter(|(viewport, _)| viewport.contains(position))
        .min_by(|left, right| left.0.area().total_cmp(&right.0.area()))
}

/// The overlay tracks fully shown in `shapes` with the thumb that spans each track's thickness.
#[cfg(any(test, feature = "inspection"))]
pub fn inspection_tracks(
    context: &egui::Context,
    shapes: &[egui::epaint::ClippedShape],
) -> Vec<(Rect, Rect)> {
    let tokens = Tokens::resolve(context);
    let filled = |colors: &[egui::Color32]| -> Vec<Rect> {
        shapes
            .iter()
            .filter_map(|clipped| match &clipped.shape {
                egui::Shape::Rect(rect) if colors.contains(&rect.fill) => Some(rect.rect),
                _ => None,
            })
            .collect()
    };
    let thumbs = filled(&[tokens.scrollbar_thumb, tokens.scrollbar_thumb_hover]);
    filled(&[tokens.scrollbar_track])
        .into_iter()
        .filter_map(|track| {
            let thumb = thumbs.iter().copied().find(|thumb| {
                track.contains_rect(*thumb)
                    && (thumb.x_range() == track.x_range() || thumb.y_range() == track.y_range())
            })?;
            Some((track, thumb))
        })
        .collect()
}

#[cfg(test)]
#[path = "ui-scroll-tests.rs"]
mod tests;
