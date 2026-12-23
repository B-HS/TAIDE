use std::collections::{HashMap, HashSet};

use egui::emath::TSTransform;
use egui::epaint::ClippedShape;
use egui::{
    Align, Context, Id, LayerId, Popup, Pos2, RawInput, RectAlign, Response, Ui, ViewportId,
};

use crate::css_motion::{fade, is_reduced_motion};
use crate::tooltips::motion::Motion;

const PLUGIN_NAME: &str = "ui-menu-motions";
const OPAQUE: f32 = 1.0;
const CLOSED_WINDOW_PASSES: u32 = 8;

/// Where a menu opened and which menu it hangs from.
#[derive(Clone, Copy)]
pub(super) struct Placement {
    pub(super) align: RectAlign,
    pub(super) parent: Option<Id>,
    pub(super) is_reopened: bool,
    pub(super) slides: bool,
}

type Key = (ViewportId, Id);

fn key(context: &Context, id: Id) -> Key {
    (context.viewport_id(), id)
}

struct Record {
    motion: Motion,
    layer: LayerId,
    parent: Option<Id>,
    pass: u64,
    origin: Pos2,
    transform: TSTransform,
    is_moving: bool,
    missed_passes: u32,
    shapes: Vec<ClippedShape>,
}

impl Record {
    fn paint_exit(&mut self, context: &Context, now: f64) {
        let sample = self.motion.sample_popup(now);
        self.transform = sample.transform(self.origin);
        context.graphics_mut(|layers| {
            let list = layers.entry(self.layer);
            for clipped in &self.shapes {
                let mut shape = clipped.shape.clone();
                fade(&mut shape, sample.opacity);
                list.add(clipped.clip_rect, shape);
            }
        });
    }
}

#[derive(Default)]
struct Motions {
    records: HashMap<Key, Record>,
    measured: HashSet<ViewportId>,
    opening: HashSet<ViewportId>,
}

impl Motions {
    fn place(&self, context: &Context, viewport: ViewportId) {
        for ((window, _), record) in &self.records {
            if *window == viewport {
                context.set_transform_layer(record.layer, record.transform);
            }
        }
    }

    fn close_with_parents(&mut self, now: f64) {
        while let Some(key) = self.records.iter().find_map(|(key, record)| {
            let parent = self.records.get(&(key.0, record.parent?))?;
            (record.motion.is_open() && !parent.motion.is_open()).then_some(*key)
        }) {
            if let Some(record) = self.records.get_mut(&key) {
                record.motion.target(false, now);
            }
        }
    }
}

impl egui::plugin::Plugin for Motions {
    fn debug_name(&self) -> &'static str {
        PLUGIN_NAME
    }

    fn input_hook(&mut self, context: &Context, input: &mut RawInput) {
        self.place(context, input.viewport_id);
    }

    fn on_end_pass(&mut self, ui: &mut Ui) {
        let context = ui.ctx().clone();
        let viewport = context.viewport_id();
        let now = context.input(|input| input.time);
        let pass = context.cumulative_pass_nr();
        if self.measured.remove(&viewport) {
            self.opening.insert(viewport);
        } else {
            self.opening.remove(&viewport);
        }
        for ((window, id), record) in &mut self.records {
            if *window == viewport
                && record.pass == pass
                && record.parent.is_none()
                && !Popup::is_id_open(&context, *id)
            {
                record.motion.target(false, now);
            }
        }
        self.close_with_parents(now);
        let live = context.input(|input| input.raw.viewports.keys().copied().collect::<Vec<_>>());
        self.records.retain(|(window, _), record| {
            if *window != viewport {
                record.missed_passes += 1;
                return live.contains(window) || record.missed_passes < CLOSED_WINDOW_PASSES;
            }
            record.missed_passes = 0;
            let is_drawn = record.pass == pass;
            let is_kept = if record.motion.is_open() {
                is_drawn
            } else {
                record.motion.is_present(now)
            };
            if !is_kept {
                context.set_transform_layer(record.layer, TSTransform::IDENTITY);
                return false;
            }
            if !record.motion.is_open() {
                record.is_moving = true;
                context.request_repaint();
                if !is_drawn {
                    record.paint_exit(&context, now);
                }
            }
            true
        });
        self.place(&context, viewport);
    }
}

fn with_motions<R>(context: &Context, change: impl FnOnce(&mut Motions) -> R) -> Option<R> {
    if context.with_plugin(|_: &mut Motions| ()).is_none() {
        context.add_plugin(Motions::default());
    }
    context.with_plugin(change)
}

fn side(align: RectAlign) -> RectAlign {
    let (parent, child) = (align.parent, align.child);
    if parent.x() != child.x() && parent.y() == child.y() {
        return if child.x() == Align::Min {
            RectAlign::RIGHT
        } else {
            RectAlign::LEFT
        };
    }
    if child.y() == Align::Max {
        RectAlign::TOP
    } else {
        RectAlign::BOTTOM
    }
}

fn forget(context: &Context, id: Id) {
    let key = key(context, id);
    let forgotten = with_motions(context, |motions| motions.records.remove(&key)).flatten();
    if let Some(record) = forgotten {
        context.set_transform_layer(record.layer, TSTransform::IDENTITY);
    }
}

/// Applies the `animate-in` of the Radix menu contents to the menu `id` just shown as `shown`:
/// `fade-in-0`, `zoom-in-95` around the corner at its trigger and, when it `slides`, the 8px slide
/// away from it. Its shapes are kept for the `animate-out` that follows once it closes.
pub(super) fn present(shown: &Response, id: Id, placement: Placement) {
    let context = &shown.ctx;
    if is_reduced_motion(context) {
        forget(context, id);
        return;
    }
    let layer = shown.layer_id;
    let (now, pass, key) = (
        context.input(|input| input.time),
        context.cumulative_pass_nr(),
        key(context, id),
    );
    let shapes = context.graphics(|layers| {
        layers
            .get(layer)
            .map_or_else(Vec::new, |list| list.all_entries().cloned().collect())
    });
    let origin = placement.align.child.pos_in_rect(&shown.rect);
    let shown = with_motions(context, |motions| {
        let motion = motions
            .records
            .get(&key)
            .map(|record| record.motion)
            .filter(|motion| motion.is_open() && !placement.is_reopened)
            .unwrap_or_else(|| Motion::new(true, now));
        let sample = if placement.slides {
            motion.sample(now, side(placement.align))
        } else {
            motion.sample_popup(now)
        };
        let transform = sample.transform(origin);
        motions.records.insert(
            key,
            Record {
                motion,
                layer,
                parent: placement.parent,
                pass,
                origin,
                transform,
                is_moving: sample.active,
                missed_passes: 0,
                shapes,
            },
        );
        (sample, transform)
    });
    let Some((sample, transform)) = shown else {
        return;
    };
    context.set_transform_layer(layer, transform);
    if sample.opacity < OPAQUE {
        context.graphics_mut(|layers| {
            let list = layers.entry(layer);
            for index in 0..list.next_idx().0 {
                list.mutate_shape(egui::layers::ShapeIdx(index), |clipped| {
                    fade(&mut clipped.shape, sample.opacity);
                });
            }
        });
    }
    if sample.active {
        context.request_repaint();
    }
}

/// Starts the `animate-out` of the menu `id` when it was open: `fade-out-0` and `zoom-out-95`
/// without input. A menu whose owner stops drawing it while open unmounts at once instead.
pub(super) fn close(context: &Context, id: Id) {
    let key = key(context, id);
    let was_open = context.with_plugin(|motions: &mut Motions| motions.records.contains_key(&key));
    if was_open != Some(true) {
        return;
    }
    if is_reduced_motion(context) {
        forget(context, id);
        return;
    }
    let now = context.input(|input| input.time);
    with_motions(context, |motions| {
        if let Some(record) = motions.records.get_mut(&key) {
            record.motion.target(false, now);
        }
    });
}

/// Notes the invisible pass that measures a menu before its transition starts.
pub(super) fn measure(context: &Context) {
    let viewport = context.viewport_id();
    with_motions(context, |motions| motions.measured.insert(viewport));
}

/// Drops the menus of this window without a transition, as when an error boundary unmounts the
/// region that owns them.
pub(crate) fn unmount(context: &Context) {
    let viewport = context.viewport_id();
    let unmounted = context.with_plugin(|motions: &mut Motions| {
        let layers: Vec<_> = motions
            .records
            .iter()
            .filter(|((window, _), _)| *window == viewport)
            .map(|(_, record)| record.layer)
            .collect();
        motions.records.retain(|(window, _), _| *window != viewport);
        layers
    });
    for layer in unmounted.unwrap_or_default() {
        context.set_transform_layer(layer, TSTransform::IDENTITY);
    }
}

/// Whether a menu is about to open or in its open or close transition, so what it draws is not yet
/// where it will be.
pub fn is_moving(context: &Context) -> bool {
    context
        .with_plugin(|motions: &mut Motions| {
            !motions.measured.is_empty()
                || !motions.opening.is_empty()
                || motions.records.values().any(|record| record.is_moving)
        })
        .unwrap_or_default()
}
