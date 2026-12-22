use std::any::Any;
use std::backtrace::Backtrace;
use std::cell::Cell;
use std::ops::RangeInclusive;
use std::panic::{AssertUnwindSafe, PanicHookInfo};
use std::sync::{Arc, Once};

use egui::text::{LayoutJob, TextWrapping};
use egui::{
    Align, Color32, FontId, Galley, Layout, Rect, Sense, TextFormat, Ui, UiBuilder, Vec2, vec2,
};

const STATE_KEY: &str = "native-error-boundary";
const EPOCH_KEY: &str = "native-error-boundary-epoch";
const FALLBACK_KEY: &str = "native-error-boundary-fallback";
const ALERT_KEY: &str = "native-error-boundary-alert";
const STACK_KEY: &str = "native-error-boundary-stack";
const DISCARD_REASON: &str = "native error boundary replaced a panicked region";
const DESCRIPTION_KEY: &str = "errorBoundary.description";
const RETRY_KEY: &str = "common.retry";
const UNKNOWN_PANIC: &str = "Box<dyn Any>";
const GAP: f32 = 8.0;
const LABEL_FONT_SIZE: f32 = 14.0;
const LABEL_LINE_HEIGHT: f32 = 20.0;
const DESCRIPTION_FONT_SIZE: f32 = 12.0;
const DESCRIPTION_LINE_HEIGHT: f32 = 16.0;
const STACK_FONT_SIZE: f32 = 10.0;
const STACK_LINE_HEIGHT: f32 = STACK_FONT_SIZE * LABEL_LINE_HEIGHT / LABEL_FONT_SIZE;
const STACK_MAX_HEIGHT: f32 = 128.0;
const RETRY_FONT_SIZE: f32 = 12.0;
const RETRY_HEIGHT: f32 = 24.0;
const RETRY_PADDING_X: f32 = 8.0;
const FALLBACK_PADDING: f32 = 16.0;
const CJK_BREAKABLE: [RangeInclusive<char>; 10] = [
    '\u{4E00}'..='\u{9FFF}',
    '\u{3400}'..='\u{4DBF}',
    '\u{2B740}'..='\u{2B81F}',
    '\u{3040}'..='\u{309F}',
    '\u{30A0}'..='\u{30FF}',
    '\u{AC00}'..='\u{D7A3}',
    '\u{1100}'..='\u{11FF}',
    '\u{3130}'..='\u{318F}',
    '\u{A960}'..='\u{A97F}',
    '\u{D7B0}'..='\u{D7FF}',
];
#[cfg(any(test, feature = "inspection"))]
const INJECTION_KEY: &str = "native-error-boundary-injection";
#[cfg(any(test, feature = "inspection"))]
const PAINT_INJECTION_KEY: &str = "native-error-boundary-paint-injection";

static HOOK: Once = Once::new();

thread_local! {
    static DEPTH: Cell<usize> = const { Cell::new(0) };
    static CAUGHT: Cell<Option<String>> = const { Cell::new(None) };
}

#[cfg(any(test, feature = "inspection"))]
thread_local! {
    static ACTIVE: std::cell::RefCell<Vec<(Region, egui::Id)>> =
        const { std::cell::RefCell::new(Vec::new()) };
}

#[cfg(any(test, feature = "inspection"))]
struct Active;

#[cfg(any(test, feature = "inspection"))]
impl Active {
    fn enter(region: Region, instance: egui::Id) -> Self {
        ACTIVE.with(|active| active.borrow_mut().push((region, instance)));
        Self
    }
}

#[cfg(any(test, feature = "inspection"))]
impl Drop for Active {
    fn drop(&mut self) {
        ACTIVE.with(|active| active.borrow_mut().pop());
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Region {
    Welcome,
    ActivityBar,
    StatusBar,
    SidebarPanel,
    EditorArea,
    App,
}

impl Region {
    pub fn label_key(self) -> &'static str {
        match self {
            Self::Welcome => "errorBoundary.welcome",
            Self::ActivityBar => "errorBoundary.sidebar",
            Self::StatusBar => "errorBoundary.statusBar",
            Self::SidebarPanel => "errorBoundary.sidebarPanel",
            Self::EditorArea => "errorBoundary.editorArea",
            Self::App => "errorBoundary.app",
        }
    }

    /// The catalog keys this region's fallback shows, for a host that resolves them before the
    /// boundary because the contents borrow it.
    pub(crate) fn fallback_keys(self) -> [&'static str; 3] {
        [self.label_key(), DESCRIPTION_KEY, RETRY_KEY]
    }

    fn is_row(self) -> bool {
        self == Self::StatusBar
    }

    fn is_unmounted_while_hidden(self) -> bool {
        self != Self::SidebarPanel
    }
}

#[derive(Clone, Copy)]
pub struct FallbackColors {
    pub background: Color32,
    pub foreground: Color32,
    pub muted: Color32,
}

pub enum Outcome<T> {
    Shown(T),
    Caught,
    Fallback,
}

#[derive(Clone, Default)]
struct State {
    generation: u64,
    epoch: u64,
    frame: Option<u64>,
    failure: Option<Failure>,
}

fn epoch_id(viewport: egui::ViewportId) -> egui::Id {
    egui::Id::new((EPOCH_KEY, viewport))
}

/// Remounts every boundary of `viewport` on its next pass, as reloading a window remounts its
/// React tree: fallbacks clear and the regions start with fresh egui state. Other windows keep
/// their boundaries.
pub fn reset_viewport(context: &egui::Context, viewport: egui::ViewportId) {
    context.data_mut(|data| {
        let epoch = data.get_temp_mut_or_default::<u64>(epoch_id(viewport));
        *epoch = epoch.wrapping_add(1);
    });
    context.request_repaint_of(viewport);
}

#[derive(Clone)]
struct Failure {
    stack: Option<String>,
    is_focus_pending: bool,
}

struct Uncaught;

/// Runs host work that changes state shared beyond the enclosing boundaries (documents, terminal
/// input, settings, caches other windows use). A panic in it is not caught by any of them and
/// ends the app as it would without boundaries, so no boundary keeps a half-applied change. The
/// panic hook has already reported the original panic when it passes the boundaries.
pub fn uncaught<T>(run: impl FnOnce() -> T) -> T {
    match std::panic::catch_unwind(AssertUnwindSafe(run)) {
        Ok(value) => value,
        Err(payload) if is_uncaught(&*payload) => std::panic::resume_unwind(payload),
        Err(_) => std::panic::resume_unwind(Box::new(Uncaught)),
    }
}

fn is_uncaught(payload: &(dyn Any + Send)) -> bool {
    payload.is::<Uncaught>()
}

pub fn show<T>(
    ui: &mut Ui,
    rect: Rect,
    region: Region,
    colors: FallbackColors,
    text: &dyn Fn(&str) -> String,
    contents: impl FnOnce(&mut Ui) -> T,
) -> Outcome<T> {
    show_instance(ui, rect, (region, egui::Id::NULL), colors, text, contents)
}

/// Like [`show`] for a region that appears once per `instance` in a window (one sidebar panel
/// per shell slot), each with its own failure state.
pub fn show_instance<T>(
    ui: &mut Ui,
    rect: Rect,
    (region, instance): (Region, egui::Id),
    colors: FallbackColors,
    text: &dyn Fn(&str) -> String,
    contents: impl FnOnce(&mut Ui) -> T,
) -> Outcome<T> {
    let (id, mut state) = mounted_state(ui.ctx(), region, instance);
    state.frame = Some(ui.ctx().cumulative_frame_nr());
    let outcome = if state.failure.is_some() {
        Outcome::Fallback
    } else {
        let caught = ui
            .scope_builder(
                UiBuilder::new()
                    .id_salt((region, instance, state.generation))
                    .max_rect(rect)
                    .layout(Layout::top_down(Align::Min)),
                |ui| {
                    capture(|| {
                        #[cfg(any(test, feature = "inspection"))]
                        let _active = Active::enter(region, instance);
                        let value = contents(ui);
                        #[cfg(any(test, feature = "inspection"))]
                        injected_panic_point(ui.ctx(), region, instance);
                        value
                    })
                },
            )
            .inner;
        match caught {
            Ok(value) => Outcome::Shown(value),
            Err(failure) => {
                state.failure = Some(failure);
                crate::ui_menu::unmount(ui.ctx());
                ui.ctx().request_discard(DISCARD_REASON);
                Outcome::Caught
            }
        }
    };
    if let Some(failure) = state.failure.as_mut()
        && fallback(ui, rect, region, failure, colors, text)
    {
        state.failure = None;
        state.generation += 1;
        ui.ctx().request_repaint();
    }
    ui.data_mut(|data| data.insert_temp(id, state));
    outcome
}

fn mounted_state(context: &egui::Context, region: Region, instance: egui::Id) -> (egui::Id, State) {
    let viewport = context.viewport_id();
    let id = egui::Id::new((STATE_KEY, region, instance, viewport));
    let frame = context.cumulative_frame_nr();
    let epoch = context
        .data(|data| data.get_temp::<u64>(epoch_id(viewport)))
        .unwrap_or_default();
    let state = context
        .data(|data| data.get_temp::<State>(id))
        .unwrap_or_default();
    if state.epoch != epoch
        || region.is_unmounted_while_hidden()
            && state
                .frame
                .is_some_and(|drawn| drawn.saturating_add(1) < frame)
    {
        return (
            id,
            State {
                generation: state.generation + 1,
                epoch,
                ..State::default()
            },
        );
    }
    (id, state)
}

/// Whether [`show_instance`] for this region shows its fallback on this pass, so the caller skips
/// work that must only run while the contents are mounted.
pub(crate) fn is_failed(ui: &Ui, boundary: (Region, egui::Id)) -> bool {
    is_fallback_shown(ui.ctx(), boundary)
}

/// Whether the region instance of the current viewport shows its fallback, so a host stops the
/// input its original subtree handled (window shortcuts, file drops) while that subtree is
/// unmounted.
pub fn is_fallback_shown(context: &egui::Context, (region, instance): (Region, egui::Id)) -> bool {
    mounted_state(context, region, instance).1.failure.is_some()
}

/// Paints host UI that belongs inside the region instance in the original tree but that the
/// host draws outside its contents, as the window overlays (palette, dialogs, toasts) the
/// original root boundary wraps with the shell. `paint` does not run while the instance shows its
/// fallback, and a panic in it becomes the instance's failure: this pass is discarded and the
/// instance shows its fallback from the next pass. `None` means `paint` did not finish, so the
/// host drops its output.
pub fn catch_outside<T>(
    context: &egui::Context,
    (region, instance): (Region, egui::Id),
    paint: impl FnOnce() -> T,
) -> Option<T> {
    if is_fallback_shown(context, (region, instance)) {
        return None;
    }
    let caught = capture(|| {
        #[cfg(any(test, feature = "inspection"))]
        let _active = Active::enter(region, instance);
        paint()
    });
    match caught {
        Ok(value) => Some(value),
        Err(failure) => {
            let (id, mut state) = mounted_state(context, region, instance);
            state.failure = Some(failure);
            context.data_mut(|data| data.insert_temp(id, state));
            crate::ui_menu::unmount(context);
            context.request_discard(DISCARD_REASON);
            None
        }
    }
}

fn capture<T>(run: impl FnOnce() -> T) -> Result<T, Failure> {
    if cfg!(debug_assertions) {
        HOOK.call_once(|| {
            let previous = std::panic::take_hook();
            std::panic::set_hook(Box::new(move |info| {
                if DEPTH.with(Cell::get) > 0 {
                    CAUGHT.with(|caught| caught.set(Some(stack(info))));
                }
                previous(info);
            }));
        });
    }
    DEPTH.with(|depth| depth.set(depth.get() + 1));
    let result = std::panic::catch_unwind(AssertUnwindSafe(run));
    DEPTH.with(|depth| depth.set(depth.get() - 1));
    let stack = CAUGHT.with(Cell::take);
    match result {
        Ok(value) => Ok(value),
        Err(payload) if is_uncaught(&*payload) => std::panic::resume_unwind(payload),
        Err(_) => Err(Failure {
            stack,
            is_focus_pending: true,
        }),
    }
}

fn stack(info: &PanicHookInfo<'_>) -> String {
    let location = info.location().map(ToString::to_string).unwrap_or_default();
    format!(
        "panicked at {location}:\n{}\n{}",
        info.payload_as_str().unwrap_or(UNKNOWN_PANIC),
        Backtrace::force_capture()
    )
}

fn layout(
    ui: &Ui,
    text: String,
    format: TextFormat,
    halign: Align,
    wrap_width: f32,
) -> Arc<Galley> {
    let mut job = LayoutJob::single_section(text, format);
    job.halign = halign;
    job.wrap = TextWrapping::wrap_at_width(wrap_width);
    ui.fonts_mut(|fonts| fonts.layout_job(job))
}

fn line_box(ui: &Ui, text: &str, font_id: &FontId, width: f32) -> f32 {
    text.split_whitespace()
        .filter(|word| {
            !word
                .chars()
                .any(|chr| CJK_BREAKABLE.iter().any(|range| range.contains(&chr)))
        })
        .map(|word| {
            ui.painter()
                .layout_no_wrap(word.to_owned(), font_id.clone(), Color32::PLACEHOLDER)
                .size()
                .x
        })
        .fold((width - FALLBACK_PADDING * 2.0).max(0.0), f32::max)
}

fn stack_box_size(content: Vec2, max: Vec2) -> Vec2 {
    let bar = crate::ui_scroll::DEFAULT_BAR_SIZE;
    let is_wide = content.x > max.x;
    let is_tall = content.y > max.y;
    let is_scrolled_x = is_wide || (is_tall && content.x > max.x - bar);
    let is_scrolled_y = is_tall || (is_wide && content.y > max.y - bar);
    let gutter = vec2(
        if is_scrolled_y { bar } else { 0.0 },
        if is_scrolled_x { bar } else { 0.0 },
    );
    (content + gutter).min(max)
}

fn format(font_id: FontId, line_height: f32, color: Color32) -> TextFormat {
    TextFormat {
        font_id,
        line_height: Some(line_height),
        color,
        ..Default::default()
    }
}

fn fallback(
    ui: &mut Ui,
    rect: Rect,
    region: Region,
    failure: &mut Failure,
    colors: FallbackColors,
    text: &dyn Fn(&str) -> String,
) -> bool {
    ui.scope_builder(
        UiBuilder::new()
            .id_salt((FALLBACK_KEY, region))
            .max_rect(rect),
        |ui| {
            ui.set_clip_rect(rect.intersect(ui.clip_rect()));
            ui.painter().rect_filled(rect, 0.0, colors.background);
            let name = text(region.label_key());
            let explanation = text(DESCRIPTION_KEY);
            let alert = ui.interact(
                rect,
                ui.id().with(ALERT_KEY),
                Sense::focusable_noninteractive(),
            );
            ui.ctx().accesskit_node_builder(alert.id, |node| {
                node.set_role(egui::accesskit::Role::Alert);
                node.set_label(name.clone());
                node.set_description(explanation.clone());
            });
            if failure.is_focus_pending {
                alert.request_focus();
                failure.is_focus_pending = ui.ctx().will_discard();
            }
            let wrap_width = |text: &str, font_id: &FontId| {
                if region.is_row() {
                    f32::INFINITY
                } else {
                    line_box(ui, text, font_id, rect.width())
                }
            };
            let label_font = FontId::proportional(LABEL_FONT_SIZE);
            let label_width = wrap_width(&name, &label_font);
            let label = layout(
                ui,
                name,
                format(label_font, LABEL_LINE_HEIGHT, colors.foreground),
                Align::Center,
                label_width,
            );
            let description_font = FontId::proportional(DESCRIPTION_FONT_SIZE);
            let description_width = wrap_width(&explanation, &description_font);
            let description = layout(
                ui,
                explanation,
                format(description_font, DESCRIPTION_LINE_HEIGHT, colors.muted),
                Align::Center,
                description_width,
            );
            let stack = failure
                .stack
                .clone()
                .filter(|_| !region.is_row())
                .map(|stack| {
                    let galley = layout(
                        ui,
                        stack,
                        format(
                            FontId::monospace(STACK_FONT_SIZE),
                            STACK_LINE_HEIGHT,
                            ui.visuals().error_fg_color,
                        ),
                        Align::Min,
                        f32::INFINITY,
                    );
                    let size = stack_box_size(galley.size(), vec2(rect.width(), STACK_MAX_HEIGHT));
                    (galley, size)
                });
            let retry_font = FontId::new(RETRY_FONT_SIZE, crate::font_families::medium(ui));
            let retry = text(RETRY_KEY);
            let retry_width = ui
                .painter()
                .layout_no_wrap(retry.clone(), retry_font.clone(), colors.foreground)
                .size()
                .x
                + (RETRY_PADDING_X + crate::ui_tokens::BORDER_WIDTH) * 2.0;
            let content = if region.is_row() {
                vec2(
                    label.size().x + description.size().x + retry_width + GAP * 2.0,
                    RETRY_HEIGHT.max(label.size().y),
                )
            } else {
                let stack_height = stack.as_ref().map_or(0.0, |(_, size)| size.y + GAP);
                vec2(
                    rect.width(),
                    label.size().y + description.size().y + stack_height + RETRY_HEIGHT + GAP * 2.0,
                )
            };
            let arrangement = if region.is_row() {
                Layout::left_to_right(Align::Center)
            } else {
                Layout::top_down(Align::Center)
            };
            ui.scope_builder(
                UiBuilder::new()
                    .max_rect(Rect::from_center_size(rect.center(), content))
                    .layout(arrangement),
                |ui| {
                    ui.spacing_mut().item_spacing = vec2(GAP, GAP);
                    ui.add(crate::line_text::Label::new(label).selectable(false));
                    ui.add(crate::line_text::Label::new(description).selectable(false));
                    if let Some((stack, size)) = stack {
                        ui.allocate_ui_with_layout(size, Layout::top_down(Align::Min), |ui| {
                            crate::ui_scroll::show_default(
                                ui,
                                STACK_KEY,
                                crate::ui_scroll::Orientation::Both,
                                egui::ScrollArea::both()
                                    .max_height(STACK_MAX_HEIGHT)
                                    .max_width(rect.width())
                                    .min_scrolled_width(0.0)
                                    .min_scrolled_height(0.0),
                                |ui| ui.add(crate::line_text::Label::new(stack).selectable(false)),
                            )
                        });
                    }
                    crate::ui_button::show(
                        ui,
                        crate::ui_button::Spec::new(
                            &retry,
                            crate::ui_button::Variant::Outline,
                            crate::ui_button::Size::Xs,
                        ),
                        &crate::ui_tokens::Tokens::resolve(ui.ctx()),
                    )
                    .clicked()
                },
            )
            .inner
        },
    )
    .inner
}

#[cfg(any(test, feature = "inspection"))]
pub fn inject_panic(context: &egui::Context, region: Region) {
    inject_instance_panic(context, region, egui::Id::NULL);
}

#[cfg(any(test, feature = "inspection"))]
pub fn inject_instance_panic(context: &egui::Context, region: Region, instance: egui::Id) {
    context
        .data_mut(|data| data.insert_temp(egui::Id::new((INJECTION_KEY, region, instance)), true));
}

/// Arms a panic at the next [`paint_point`] of the region instance: in the middle of its host's
/// paint stage, after the paint wrote region-owned state and output, where
/// [`inject_instance_panic`] fires only after the contents returned.
#[cfg(any(test, feature = "inspection"))]
pub fn inject_paint_panic(context: &egui::Context, region: Region, instance: egui::Id) {
    context.data_mut(|data| {
        data.insert_temp(egui::Id::new((PAINT_INJECTION_KEY, region, instance)), true)
    });
}

/// The innermost boundary running its contents on this thread, the one [`paint_point`] fires
/// for, so a host can arm a panic in the region it paints without knowing its instance.
#[cfg(any(test, feature = "inspection"))]
pub fn active_boundary() -> Option<(Region, egui::Id)> {
    ACTIVE.with(|active| active.borrow().last().copied())
}

/// A point inside a region's paint stage where a panic armed by [`inject_paint_panic`] for the
/// innermost boundary running its contents fires.
#[cfg(any(test, feature = "inspection"))]
pub fn paint_point(context: &egui::Context) {
    let Some((region, instance)) = active_boundary() else {
        return;
    };
    if context
        .data_mut(|data| {
            data.remove_temp::<bool>(egui::Id::new((PAINT_INJECTION_KEY, region, instance)))
        })
        .unwrap_or(false)
    {
        panic!("synthetic native error boundary paint panic in {region:?}");
    }
}

/// Arms a panic at the next [`paint_point_at`] of the region instance named `point`, so a check
/// can fail one part of a paint stage that has several.
#[cfg(any(test, feature = "inspection"))]
pub fn inject_paint_panic_at(
    context: &egui::Context,
    region: Region,
    instance: egui::Id,
    point: &'static str,
) {
    context.data_mut(|data| {
        data.insert_temp(
            egui::Id::new((PAINT_INJECTION_KEY, region, instance, point)),
            true,
        )
    });
}

/// A named point inside a region's paint stage where a panic armed by [`inject_paint_panic_at`]
/// with the same name fires for the innermost boundary running its contents.
#[cfg(any(test, feature = "inspection"))]
pub fn paint_point_at(context: &egui::Context, point: &'static str) {
    let Some((region, instance)) = active_boundary() else {
        return;
    };
    if context
        .data_mut(|data| {
            data.remove_temp::<bool>(egui::Id::new((
                PAINT_INJECTION_KEY,
                region,
                instance,
                point,
            )))
        })
        .unwrap_or(false)
    {
        panic!("synthetic native error boundary paint panic in {region:?} at {point}");
    }
}

#[cfg(any(test, feature = "inspection"))]
fn injected_panic_point(context: &egui::Context, region: Region, instance: egui::Id) {
    if context
        .data_mut(|data| data.remove_temp::<bool>(egui::Id::new((INJECTION_KEY, region, instance))))
        .unwrap_or(false)
    {
        panic!("synthetic native error boundary panic in {region:?}");
    }
}

#[cfg(test)]
#[path = "error-boundary-tests.rs"]
mod tests;
