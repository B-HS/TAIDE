use std::collections::HashSet;
use std::ops::Range;
use std::sync::Arc;
use std::time::Duration;

use egui::{Color32, Event, FontId, Id, Key, Modifiers, Pos2, Rect, Ui, Vec2, pos2, vec2};
use taide_native_editor::decoration::{
    Decoration, DecorationKind, DecorationLayer, InlineStyle, Stickiness,
};
use taide_native_editor::diagnostics::{Marker, MarkerSet};
use taide_native_editor::document::{DocumentId, DocumentSnapshot, EditorError};
use taide_native_editor::documentation::{
    Command, Kind, RichDocument, SignatureCommand, SignatureTriggers, Signatures,
};
use taide_native_editor::editing::line_content_range;
use taide_native_editor::store::EditorStore;
use taide_native_editor::view::{SelectionSet, ViewId};

use crate::editor_geometry::EditorGeometry;
use crate::editor_surface::{EditorAppearance, EditorDisplayOptions, WidgetFrame};
use crate::sash;

use crate::editor_markup as markup;
pub use crate::editor_markup::Colors;

#[path = "editor-documentation-rows.rs"]
mod rows;

pub(crate) use rows::ProblemAction;

const HOVER_REQUEST_DELAY: f64 = 0.150;
const HOVER_VISIBLE_DELAY: f64 = 0.300;
const HOVER_HIDE_DELAY: f64 = 0.300;
const HOVER_LOADING_DELAY: f64 = 0.900;
const SIGNATURE_DELAY: f64 = 0.120;
const HOVER_MINIMUM_MAX_WIDTH: f32 = 750.0;
const HOVER_EDITOR_WIDTH_RATIO: f32 = 0.66;
const RESIZE_HORIZONTAL_PADDING: f32 = 14.0;
const SIGNATURE_WIDTH: f32 = 440.0;
const MINIMUM_MAX_HEIGHT: f32 = 250.0;
const HEIGHT_DIVISOR: f32 = 4.0;
const BORDER_WIDTH: f32 = 1.0;
const CHECKING_DELAY: f64 = 0.200;
const MINIMUM_HOVER_WIDTH: f32 = 150.0;
const MINIMUM_HOVER_HEIGHT_PADDING: f32 = 8.0;
const LAST_HOVER_SIZE: &str = "documentation-hover-last-size";
const HOVER_ID: &str = "documentation-hover";
const AREA_SALT: &str = "area";
const KEPT_KEYS: &str = "documentation-hover-kept-keys";
const CLOSER_TOLERANCE: f32 = 4.0;
const SCROLL_PAGE_FRACTION: f32 = 0.9;
const HOVER_FILTER: egui::EventFilter = egui::EventFilter {
    tab: true,
    horizontal_arrows: true,
    vertical_arrows: true,
    escape: true,
};
/// The [`crate::error_boundary::paint_point_at`] name inside the hover and signature popups' paint.
#[cfg(any(test, feature = "inspection"))]
pub const PAINT_POINT: &str = "editor.documentation";

#[derive(Clone)]
pub struct Part {
    pub range: Range<usize>,
    pub documents: Vec<Arc<RichDocument>>,
}

#[derive(Clone)]
pub enum Content {
    Hover(Vec<Part>),
    Signature {
        model: Arc<Signatures>,
        parameter: Option<Arc<RichDocument>>,
        documentation: Option<Arc<RichDocument>>,
    },
}

#[derive(Clone)]
pub struct Widget {
    pub token: String,
    pub byte: usize,
    pub keyboard: bool,
    pub pending: bool,
    pub content: Option<Content>,
}

#[derive(Debug, Clone, Copy, Default)]
pub struct Geometry {
    pub hover: Option<Rect>,
    pub signature: Option<Rect>,
}

/// What the quick fix slot under a problem shows (monaco `markerHoverParticipant.js`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum QuickFixes {
    Checking,
    Unavailable,
    Available,
}

pub trait Provider {
    /// The shortcut of an editor action, which its button in the hover names after the label.
    fn shortcut(&self, _action: &str) -> Option<String> {
        None
    }
    /// Looks for the quick fixes of `marker` and returns what is known of them; asked every frame the
    /// hover shows the problem.
    fn quick_fixes(&mut self, _store: &EditorStore, _view: ViewId, _marker: &Marker) -> QuickFixes {
        QuickFixes::Unavailable
    }
    /// Opens the quick fixes [`Self::quick_fixes`] found as a menu below `anchor`; the hover they
    /// were found for is closed only after this.
    fn show_quick_fixes(&mut self, _store: &EditorStore, _view: ViewId, _anchor: Rect) {}
    fn available(&self, store: &EditorStore, view: ViewId, kind: Kind) -> bool;
    fn version(&self, store: &EditorStore, view: ViewId) -> String;
    fn triggers(&self, store: &EditorStore, view: ViewId) -> SignatureTriggers;
    fn word(&self, store: &EditorStore, view: ViewId, byte: usize) -> Option<Range<usize>>;
    fn request(
        &mut self,
        store: &EditorStore,
        view: ViewId,
        kind: Kind,
        byte: usize,
        keyboard: bool,
    ) -> Result<bool, EditorError>;
    fn current(&self, store: &EditorStore, view: ViewId, kind: Kind) -> Option<Widget>;
    fn close(&mut self, view: ViewId, kind: Kind);
    fn cycle(&mut self, store: &EditorStore, view: ViewId, forward: bool) -> bool;
    fn open_link(&mut self, ui: &Ui, target: &str) -> bool;
    fn code(&mut self, _ui: &Ui, _language: &str, _text: &str) -> Option<egui::text::LayoutJob> {
        None
    }
    fn image(
        &mut self,
        _ui: &mut Ui,
        _source: &str,
        _alt: &str,
        _dimensions: taide_native_editor::documentation::ImageDimensions,
    ) -> Option<egui::Response> {
        None
    }
}

/// The provider of an editor without documentation, whose hover shows only problems.
pub(crate) struct NoDocumentation;

impl NoDocumentation {
    /// The provider for as long as any request; it has no size, so leaking it leaks nothing.
    pub(crate) fn provider() -> &'static mut dyn Provider {
        Box::leak(Box::new(Self))
    }
}

impl Provider for NoDocumentation {
    fn available(&self, _: &EditorStore, _: ViewId, _: Kind) -> bool {
        false
    }
    fn version(&self, _: &EditorStore, _: ViewId) -> String {
        String::new()
    }
    fn triggers(&self, _: &EditorStore, _: ViewId) -> SignatureTriggers {
        SignatureTriggers::default()
    }
    fn word(&self, _: &EditorStore, _: ViewId, _: usize) -> Option<Range<usize>> {
        None
    }
    fn request(
        &mut self,
        _: &EditorStore,
        _: ViewId,
        _: Kind,
        _: usize,
        _: bool,
    ) -> Result<bool, EditorError> {
        Ok(false)
    }
    fn current(&self, _: &EditorStore, _: ViewId, _: Kind) -> Option<Widget> {
        None
    }
    fn close(&mut self, _: ViewId, _: Kind) {}
    fn cycle(&mut self, _: &EditorStore, _: ViewId, _: bool) -> bool {
        false
    }
    fn open_link(&mut self, _: &Ui, _: &str) -> bool {
        false
    }
}

/// The problems of the shown document and whether their hover may open the problem widget.
#[derive(Clone, Copy, Default)]
pub(crate) struct Problems<'a> {
    pub markers: Option<&'a MarkerSet>,
    pub can_view: bool,
    pub empty_width: f32,
}

impl Problems<'_> {
    fn at(self, byte: usize) -> Vec<Marker> {
        self.markers
            .into_iter()
            .flat_map(MarkerSet::markers)
            .filter(|marker| marker.bytes.start <= byte && byte <= marker.bytes.end)
            .cloned()
            .collect()
    }

    fn past_text(self, geometry: &EditorGeometry, position: Pos2) -> Option<usize> {
        if !geometry.content_rect.contains(position) {
            return None;
        }
        self.markers?.markers().iter().find_map(|marker| {
            let byte = marker.bytes.start;
            let caret = geometry
                .caret_rect(byte)
                .filter(|_| marker.bytes.is_empty())?;
            Rect::from_min_size(caret.min, vec2(self.empty_width, caret.height()))
                .contains(position)
                .then_some(byte)
        })
    }

    fn is_empty(self) -> bool {
        self.markers
            .is_none_or(|markers| markers.markers().is_empty())
    }
}

#[derive(Clone)]
struct Scene {
    document: DocumentId,
    revision: u64,
    language: String,
    selection: SelectionSet,
    providers: String,
    geometry: EditorGeometry,
}

#[derive(Clone)]
struct Hover {
    byte: usize,
    range: Range<usize>,
    started: f64,
    requested: bool,
    keyboard: bool,
    immediate: bool,
    origin: Option<Pos2>,
}

/// The mouse as monaco `contentHoverController.js` follows it: only a move starts or replaces a
/// hover (`_mouseMoveEvent`), and a move while one is open waits before it acts
/// (`_reactToEditorMouseMoveRunner`).
#[derive(Clone, Default)]
struct Mouse {
    position: Option<Pos2>,
    moved: Option<(usize, Pos2)>,
    react_at: Option<f64>,
    closest: Option<f32>,
    settled: Option<Pos2>,
    keys: Vec<usize>,
    is_inside: bool,
    has_moved: bool,
    is_down: bool,
    has_pressed_hover: bool,
    has_clicked_hover: bool,
}

impl Mouse {
    fn cancel(&mut self) {
        self.moved = None;
        self.react_at = None;
    }

    fn follow(&mut self, index: usize, event: &Event) {
        match event {
            Event::PointerMoved(position) if self.position != Some(*position) => {
                self.position = Some(*position);
                self.has_moved = true;
                if !self.is_down {
                    self.moved = Some((index, *position));
                }
            }
            Event::PointerButton { pressed, .. } => self.is_down = *pressed,
            Event::PointerGone => {
                self.position = None;
                self.has_moved = true;
                self.cancel();
            }
            Event::WindowFocused(false) => {
                self.is_down = false;
                self.cancel();
            }
            _ => {}
        }
    }
}

#[derive(Default, Clone)]
struct HoverResize {
    size: Option<Vec2>,
    start: Option<Vec2>,
    is_loading: bool,
    problems: Vec<Marker>,
    documents: Vec<Arc<RichDocument>>,
}

/// Marks the key event at `index` of this frame as one that leaves an open hover alone, as monaco
/// `contentHoverController.js` `_isPotentialKeyboardShortcut` does for the first key of a chord and
/// for the hover action itself.
pub fn keep_hover(context: &egui::Context, index: usize) {
    let id = Id::new(KEPT_KEYS).with(context.viewport_id());
    let frame = context.cumulative_frame_nr();
    context.data_mut(|data| {
        let kept = data.get_temp_mut_or_default::<(u64, Vec<usize>)>(id);
        if kept.0 != frame {
            *kept = (frame, Vec::new());
        }
        kept.1.push(index);
    });
}

/// Whether the hover of the editor `body` was painted this pass. A definition preview waits for it,
/// since monaco shows both in one widget.
pub(crate) fn is_shown(context: &egui::Context, body: Id) -> bool {
    let area = body.with(HOVER_ID).with(AREA_SALT);
    let layer = egui::LayerId::new(egui::Order::Tooltip, area);
    context.memory(|memory| memory.areas().is_visible(&layer))
}

fn is_modifier(key: Key) -> bool {
    matches!(
        key,
        Key::ShiftLeft
            | Key::ShiftRight
            | Key::ControlLeft
            | Key::ControlRight
            | Key::AltLeft
            | Key::AltRight
            | Key::SuperLeft
            | Key::SuperRight
    )
}

fn is_kept(context: &egui::Context, index: usize) -> bool {
    let id = Id::new(KEPT_KEYS).with(context.viewport_id());
    let frame = context.cumulative_frame_nr();
    context
        .data(|data| data.get_temp::<(u64, Vec<usize>)>(id))
        .is_some_and(|(kept, keys)| kept == frame && keys.contains(&index))
}

impl HoverResize {
    fn show(&mut self, parts: &[Part], problems: &[Marker], is_loading: bool) {
        let documents: Vec<_> = parts.iter().flat_map(|part| &part.documents).collect();
        let is_same = self.is_loading == is_loading
            && self.problems == problems
            && self.documents.len() == documents.len()
            && self
                .documents
                .iter()
                .zip(&documents)
                .all(|(shown, document)| Arc::ptr_eq(shown, document));
        if !is_same {
            self.size = None;
            self.is_loading = is_loading;
            self.problems = problems.to_vec();
            self.documents = documents.into_iter().cloned().collect();
        }
    }
}

#[derive(Default, Clone)]
pub(crate) struct State {
    scene: Option<Scene>,
    mouse: Mouse,
    hover: Option<Hover>,
    hover_resize: HoverResize,
    hover_rect: Option<Rect>,
    hover_focus: Option<Id>,
    focus_requested: bool,
    hover_scroll: Vec2,
    described: Option<Range<usize>>,
    checking_since: Option<f64>,
    status_labels: Option<rows::StatusLabels>,
    is_problem_at_caret: bool,
    signature_due: Option<f64>,
    signature: Option<Widget>,
    signature_rect: Option<Rect>,
    signature_scroll: Vec2,
}

#[derive(Default)]
pub(crate) struct Input {
    pub consumed: HashSet<usize>,
    pub release_at: Option<usize>,
    pub release_from_start: bool,
}

#[derive(Clone, Copy)]
pub(crate) struct PopupOptions<'a> {
    pub markup: Colors,
    /// The bar with the buttons of a problem (monaco `editorHoverWidget.statusBarBackground`).
    pub status_background: Color32,
    /// A button under the pointer (monaco `toolbar.hoverBackground`).
    pub button_hover: Color32,
    pub sash: Option<Color32>,
    pub problems: Problems<'a>,
}

/// The popups' colors out of an editor's `options`. An editor whose hover shows only problems may
/// come without documentation colors.
pub(crate) fn popup_colors(options: &EditorDisplayOptions) -> Option<PopupOptions<'static>> {
    let markup = options.documentation_colors.or_else(|| {
        options.diagnostic_colors.map(|colors| Colors {
            background: colors.background,
            foreground: colors.foreground,
            border: colors.border,
            highlight: colors.foreground,
            link: colors.foreground,
            code_background: colors.background,
            shadow: Color32::TRANSPARENT,
        })
    })?;
    let chrome = options.problem_colors;
    Some(PopupOptions {
        markup,
        status_background: chrome.map_or(markup.background, |colors| colors.background),
        button_hover: chrome.map_or(Color32::TRANSPARENT, |colors| colors.hover),
        sash: options.sash_hover,
        problems: Problems::default(),
    })
}

/// The popups' focus ids and what was clicked in them, done after the paint stage finished.
pub(crate) struct Output {
    pub focus_ids: Vec<Id>,
    pub links: Vec<String>,
    pub action: Option<ProblemAction>,
}

/// A markup provider that records the links clicked in its content instead of opening them, so
/// the pass that painted them opens them only when it finished.
pub(crate) struct DeferredLinks<'a, P: ?Sized> {
    pub provider: &'a mut P,
    pub links: &'a mut Vec<String>,
}

impl<P: markup::Provider + ?Sized> markup::Provider for DeferredLinks<'_, P> {
    fn open_link(&mut self, _: &Ui, target: &str) -> bool {
        self.links.push(target.to_owned());
        true
    }

    fn image_size(
        &self,
        source: &str,
        dimensions: taide_native_editor::documentation::ImageDimensions,
    ) -> Option<Vec2> {
        self.provider.image_size(source, dimensions)
    }

    fn code(&mut self, ui: &Ui, language: &str, text: &str) -> Option<egui::text::LayoutJob> {
        self.provider.code(ui, language, text)
    }

    fn image(
        &mut self,
        ui: &mut Ui,
        source: &str,
        alt: &str,
        dimensions: taide_native_editor::documentation::ImageDimensions,
    ) -> Option<egui::Response> {
        self.provider.image(ui, source, alt, dimensions)
    }
}

impl State {
    #[cfg(feature = "inspection")]
    pub(crate) fn geometry(&self) -> Geometry {
        Geometry {
            hover: self.hover_rect,
            signature: self.signature_rect,
        }
    }

    /// The text the shown hover describes, highlighted while it is open (monaco
    /// `contentHoverRendered.js` `_createEditorDecorations`).
    pub(crate) fn highlight(&self) -> Option<Range<usize>> {
        self.hover_rect.and(self.described.clone())
    }

    fn close_hover(
        &mut self,
        ui: &Ui,
        body: Id,
        provider: &mut dyn Provider,
        view: ViewId,
    ) -> bool {
        let restore = self
            .hover_focus
            .is_some_and(|id| ui.memory(|memory| memory.has_focus(id)));
        if restore {
            ui.memory_mut(|memory| memory.request_focus_with_filter(body, HOVER_FILTER));
        }
        self.reset_hover(provider, view);
        restore
    }

    fn reset_hover(&mut self, provider: &mut dyn Provider, view: ViewId) {
        provider.close(view, Kind::Hover);
        self.forget_hover();
    }

    fn forget_hover(&mut self) {
        self.mouse.react_at = None;
        self.mouse.closest = None;
        self.mouse.settled = None;
        self.mouse.has_pressed_hover = false;
        self.mouse.has_clicked_hover = false;
        self.hover = None;
        self.hover_resize = HoverResize::default();
        self.hover_rect = None;
        self.hover_scroll = Vec2::ZERO;
        self.described = None;
        self.checking_since = None;
        self.status_labels = None;
        self.focus_requested = false;
        self.hover_focus = None;
    }

    fn close_signature(&mut self, provider: &mut dyn Provider, view: ViewId) {
        provider.close(view, Kind::Signature);
        self.signature = None;
        self.signature_due = None;
        self.signature_rect = None;
        self.signature_scroll = Vec2::ZERO;
    }

    /// Settles the hover for the pointer at `position`, as monaco `contentHoverWidgetWrapper.js`
    /// `_startShowingOrUpdateHover` does: the hover of the same word stays, one the pointer is
    /// coming closer to stays until the pointer rests on another word, and any other is replaced.
    fn point_at(
        &mut self,
        ui: &Ui,
        WidgetFrame {
            store,
            view,
            editor: body,
            geometry,
        }: WidgetFrame<'_>,
        provider: &mut dyn Provider,
        problems: Problems<'_>,
        position: Pos2,
    ) {
        let time = ui.input(|input| input.time);
        let is_covered = ui
            .ctx()
            .layer_id_at(position)
            .is_some_and(|layer| layer != ui.layer_id());
        let byte = geometry
            .content_byte_at(position)
            .or_else(|| problems.past_text(geometry, position))
            .filter(|_| !is_covered);
        if let (Some(byte), Some(hover)) = (byte, &self.hover)
            && (hover.keyboard || hover.byte == byte || hover.range.contains(&byte))
        {
            return;
        }
        if self.is_getting_closer(position) {
            if byte.is_none() {
                return;
            }
            if self.mouse.settled.replace(position) != Some(position) {
                self.mouse.react_at = Some(time + HOVER_HIDE_DELAY);
                ui.ctx()
                    .request_repaint_after(Duration::from_secs_f64(HOVER_HIDE_DELAY));
                return;
            }
        }
        let shown = self
            .hover_rect
            .and(self.hover.as_ref())
            .map_or_else(Vec::new, |hover| problems.at(hover.byte));
        self.close_hover(ui, body, provider, view);
        if let Some(byte) = byte {
            self.hover = Some(Hover {
                byte,
                range: provider.word(store, view, byte).unwrap_or(byte..byte),
                started: time,
                requested: false,
                keyboard: false,
                immediate: problems
                    .at(byte)
                    .iter()
                    .any(|problem| shown.contains(problem)),
                origin: Some(position),
            });
        }
    }

    fn is_getting_closer(&mut self, position: Pos2) -> bool {
        let Some(rect) = self.hover_rect else {
            return false;
        };
        let distance = rect.distance_to_pos(position);
        let origin = self.hover.as_ref().and_then(|hover| hover.origin);
        let Some(closest) = self
            .mouse
            .closest
            .or_else(|| origin.map(|origin| rect.distance_to_pos(origin)))
        else {
            self.mouse.closest = Some(distance);
            return false;
        };
        if distance > closest + CLOSER_TOLERANCE {
            return false;
        }
        self.mouse.closest = Some(closest.min(distance));
        true
    }

    fn is_hover_content(&self, ui: &Ui, position: Pos2) -> bool {
        self.hover_rect.is_some_and(|rect| rect.contains(position))
            && !self
                .hover_focus
                .is_some_and(|id| sash::edges_contain(ui.ctx(), id, position))
    }

    fn hover_contains(&self, ui: &Ui, position: Pos2) -> bool {
        self.hover_rect.is_some_and(|rect| rect.contains(position))
            || self
                .hover_focus
                .is_some_and(|id| sash::edges_contain(ui.ctx(), id, position))
    }

    pub(crate) fn contains_pointer(&self, ui: &Ui) -> bool {
        ui.input(|input| input.pointer.hover_pos())
            .is_some_and(|position| {
                self.hover_contains(ui, position)
                    || self
                        .signature_rect
                        .is_some_and(|rect| rect.contains(position))
            })
    }

    pub(crate) fn command(
        &mut self,
        ui: &Ui,
        store: &EditorStore,
        view: ViewId,
        provider: &mut dyn Provider,
        command: Command,
    ) -> Result<bool, EditorError> {
        let current = store.views().get(view).ok_or(EditorError::NotFound)?;
        if current.composition.is_some() || !ui.is_enabled() {
            return Ok(false);
        }
        let byte = current.selection.selections[current.selection.primary].head;
        match command {
            Command::ShowHover => {
                if self.hover_rect.is_some() {
                    self.focus_requested = true;
                    if let Some(hover) = &mut self.hover {
                        hover.keyboard = true;
                    }
                    return Ok(true);
                }
                let is_requested = provider.request(store, view, Kind::Hover, byte, true)?;
                if !is_requested && !self.is_problem_at_caret {
                    return Ok(false);
                }
                let time = ui.input(|input| input.time);
                self.hover = Some(Hover {
                    byte,
                    range: provider.word(store, view, byte).unwrap_or(byte..byte),
                    started: time,
                    requested: true,
                    keyboard: true,
                    immediate: true,
                    origin: None,
                });
                Ok(true)
            }
            Command::HideHover => {
                let is_open = self.hover.is_some();
                if is_open {
                    self.reset_hover(provider, view);
                }
                Ok(is_open)
            }
            Command::Signature(SignatureCommand::Trigger) => {
                self.signature_due = None;
                provider.request(store, view, Kind::Signature, byte, true)
            }
            Command::Signature(SignatureCommand::Close) => {
                self.close_signature(provider, view);
                Ok(true)
            }
            Command::Signature(SignatureCommand::Previous | SignatureCommand::Next) => Ok(provider
                .cycle(
                    store,
                    view,
                    command == Command::Signature(SignatureCommand::Next),
                )),
        }
    }

    pub(crate) fn input(
        &mut self,
        ui: &Ui,
        store: &EditorStore,
        view: ViewId,
        body: Id,
        provider: &mut dyn Provider,
        commands: &[Command],
    ) -> Result<Input, EditorError> {
        let mut result = Input::default();
        let current = store.views().get(view).ok_or(EditorError::NotFound)?;
        let document = store.documents().snapshot(current.document)?;
        let changed_owner = self.scene.as_ref().is_some_and(|scene| {
            scene.document != document.id
                || scene.language != document.metadata.language_id
                || scene.providers != provider.version(store, view)
        });
        if changed_owner || !ui.is_enabled() || current.composition.is_some() {
            result.release_from_start |= self.close_hover(ui, body, provider, view);
            self.close_signature(provider, view);
        }
        if self.scene.as_ref().is_some_and(|scene| {
            scene.revision != document.revision || scene.selection != current.selection
        }) {
            result.release_from_start |= self.close_hover(ui, body, provider, view);
            self.mouse.cancel();
            if self.signature.is_some() {
                self.signature_due = Some(ui.input(|input| input.time) + SIGNATURE_DELAY);
            }
        }
        for command in commands {
            self.command(ui, store, view, provider, *command)?;
        }
        let events = ui.input(|input| input.raw.events.clone());
        let hover_route = self
            .hover_focus
            .and_then(|id| ui.ctx().keyboard_input_route(id));
        let hover_start = self.hover_focus == ui.ctx().keyboard_focus_before_events();
        let body_route = ui.ctx().keyboard_input_route(body);
        let body_start = Some(body) == ui.ctx().keyboard_focus_before_events();
        let mut released = result.release_from_start;
        if !events
            .iter()
            .any(|event| matches!(event, Event::PointerButton { .. }))
        {
            self.mouse.is_down = ui.input(|input| input.pointer.any_down());
        }
        for (index, event) in events.iter().enumerate() {
            self.mouse.follow(index, event);
            let hover_owned = !released
                && self.hover_rect.is_some()
                && hover_route
                    .as_ref()
                    .and_then(|route| route.0.get(index))
                    .and_then(|(owned, _)| *owned)
                    .unwrap_or(hover_start);
            let body_owned = released
                || body_route
                    .as_ref()
                    .and_then(|route| route.0.get(index))
                    .and_then(|(owned, _)| *owned)
                    .unwrap_or(body_start);
            if matches!(event, Event::WindowFocused(false)) {
                self.close_hover(ui, body, provider, view);
                self.close_signature(provider, view);
            }
            if let Event::PointerButton {
                pos, pressed: true, ..
            } = event
            {
                self.mouse.has_pressed_hover = self.is_hover_content(ui, *pos);
                if self.hover_contains(ui, *pos) {
                    continue;
                }
                self.close_hover(ui, body, provider, view);
                self.mouse.cancel();
                if self.signature_rect.is_some_and(|rect| rect.contains(*pos)) {
                    continue;
                }
                self.close_signature(provider, view);
            }
            if matches!(event, Event::PointerButton { pressed: false, .. })
                && std::mem::take(&mut self.mouse.has_pressed_hover)
            {
                self.mouse.has_clicked_hover = true;
            }
            if matches!(event, Event::MouseWheel { .. }) && !self.contains_pointer(ui) {
                self.close_hover(ui, body, provider, view);
                self.mouse.cancel();
            }
            if hover_owned
                && let Event::Key {
                    key,
                    pressed: true,
                    modifiers,
                    ..
                } = event
            {
                if *key == Key::Escape {
                    self.close_hover(ui, body, provider, view);
                    ui.memory_mut(|memory| memory.request_focus_with_filter(body, HOVER_FILTER));
                    result.release_at = Some(index);
                    released = true;
                } else {
                    let step = self
                        .scene
                        .as_ref()
                        .map_or(0.0, |scene| scene.geometry.line_height);
                    let page = self
                        .hover_rect
                        .map_or(0.0, |rect| rect.height() * SCROLL_PAGE_FRACTION);
                    match key {
                        Key::ArrowUp => self.hover_scroll.y = (self.hover_scroll.y - step).max(0.0),
                        Key::ArrowDown => self.hover_scroll.y += step,
                        Key::PageUp => self.hover_scroll.y = (self.hover_scroll.y - page).max(0.0),
                        Key::PageDown => self.hover_scroll.y += page,
                        Key::ArrowLeft => {
                            self.hover_scroll.x = (self.hover_scroll.x - step).max(0.0)
                        }
                        Key::ArrowRight => self.hover_scroll.x += step,
                        Key::Home if modifiers.command || modifiers.ctrl => {
                            self.hover_scroll = Vec2::ZERO
                        }
                        Key::End if modifiers.command || modifiers.ctrl => {
                            self.hover_scroll.y = f32::MAX
                        }
                        _ => continue,
                    }
                }
                result.consumed.insert(index);
                ui.ctx().request_repaint();
                continue;
            }
            if body_owned
                && matches!(
                    event,
                    Event::Text(_) | Event::Copy | Event::Cut | Event::Paste(_) | Event::Ime(_)
                )
            {
                self.close_hover(ui, body, provider, view);
                self.mouse.cancel();
            }
            if body_owned
                && matches!(event, Event::Key { key, pressed: true, .. } if !is_modifier(*key))
            {
                self.mouse.keys.push(index);
            }
            if !body_owned && ui.ctx().keyboard_focus_request_at(index).is_some() && !hover_owned {
                self.close_hover(ui, body, provider, view);
                self.close_signature(provider, view);
            }
        }
        Ok(result)
    }

    pub(crate) fn event(
        &mut self,
        ui: &Ui,
        store: &EditorStore,
        view: ViewId,
        provider: &mut dyn Provider,
        event: &Event,
    ) -> Result<bool, EditorError> {
        if store
            .views()
            .get(view)
            .is_some_and(|view| view.composition.is_none())
            && self.signature.is_some()
            && let Some(command) =
                signature_shortcut(event, ui.ctx().os().is_mac(), self.signature.as_ref())
        {
            self.command(ui, store, view, provider, Command::Signature(command))?;
            ui.ctx().request_repaint();
            return Ok(true);
        }
        Ok(false)
    }

    pub(crate) fn after_event(
        &mut self,
        ui: &Ui,
        store: &EditorStore,
        view: ViewId,
        provider: &mut dyn Provider,
        event: &Event,
        changed: bool,
    ) {
        let active = self.signature.is_some()
            || self.signature_due.is_some()
            || provider.current(store, view, Kind::Signature).is_some();
        let trigger = match event {
            Event::Text(text) => provider.triggers(store, view).matches(text, active),
            Event::Ime(egui::ImeEvent::Commit(text)) => {
                provider.triggers(store, view).matches(text, active)
            }
            _ => false,
        };
        if (trigger || active && changed) && provider.available(store, view, Kind::Signature) {
            self.signature_due = Some(ui.input(|input| input.time) + SIGNATURE_DELAY);
            ui.ctx()
                .request_repaint_after(Duration::from_secs_f64(SIGNATURE_DELAY));
        }
    }

    pub(crate) fn paint(
        &mut self,
        ui: &Ui,
        WidgetFrame {
            store,
            view,
            editor: body,
            geometry,
        }: WidgetFrame<'_>,
        appearance: &EditorAppearance,
        PopupOptions {
            markup: colors,
            status_background,
            button_hover,
            sash: sash_color,
            problems,
        }: PopupOptions<'_>,
        provider: &mut dyn Provider,
        definition_active: bool,
    ) -> Result<Output, EditorError> {
        let frame = || WidgetFrame {
            store,
            view,
            editor: body,
            geometry,
        };
        let highlighted = self.highlight();
        let current = store.views().get(view).ok_or(EditorError::NotFound)?;
        let document = store.documents().snapshot(current.document)?;
        let time = ui.input(|input| input.time);
        let problems = if document.metadata.read_only {
            Problems::default()
        } else {
            Problems {
                empty_width: ui.fonts_mut(|fonts| fonts.glyph_width(&appearance.font, 'n')),
                ..problems
            }
        };
        let is_available = provider.available(store, view, Kind::Hover) || !problems.is_empty();
        if self.scene.as_ref().is_some_and(|scene| {
            scene.geometry.scroll != geometry.scroll || scene.geometry.rect != geometry.rect
        }) {
            self.close_hover(ui, body, provider, view);
        }
        if let Some(due) = self.signature_due {
            if time >= due && current.composition.is_none() {
                let byte = current.selection.selections[current.selection.primary].head;
                provider.request(store, view, Kind::Signature, byte, false)?;
                self.signature_due = None;
            } else {
                ui.ctx()
                    .request_repaint_after(Duration::from_secs_f64((due - time).max(0.0)));
            }
        }
        if let Some(widget) = provider.current(store, view, Kind::Signature)
            && (widget.content.is_some() || !widget.pending)
        {
            self.signature = widget.content.as_ref().map(|_| widget.clone());
        }
        if !provider.available(store, view, Kind::Signature) {
            self.close_signature(provider, view);
        }
        let modifiers = ui.input(|input| input.modifiers);
        let definition_key = if ui.ctx().os().is_mac() {
            modifiers.mac_cmd
        } else {
            modifiers.ctrl
        };
        if let Some(closing) = std::mem::take(&mut self.mouse.keys)
            .into_iter()
            .rfind(|index| !is_kept(ui.ctx(), *index))
        {
            self.close_hover(ui, body, provider, view);
            self.mouse.moved = self.mouse.moved.filter(|(index, _)| *index > closing);
        }
        let moved = self.mouse.moved.take().map(|(_, position)| position);
        if definition_active
            || definition_key
                && moved.is_some()
                && self.hover.as_ref().is_none_or(|hover| !hover.keyboard)
            || !is_available
        {
            self.close_hover(ui, body, provider, view);
        }
        let is_edge_dragged = self
            .hover_focus
            .is_some_and(|id| sash::is_edge_dragged(ui.ctx(), id));
        let is_inside = self.mouse.position.is_some_and(|position| {
            geometry.rect.contains(position) || self.hover_contains(ui, position)
        });
        if std::mem::take(&mut self.mouse.has_moved)
            && !self.mouse.is_down
            && std::mem::replace(&mut self.mouse.is_inside, is_inside)
            && !is_inside
        {
            self.close_hover(ui, body, provider, view);
        }
        let can_start = !definition_active
            && !definition_key
            && is_available
            && current.composition.is_none()
            && ui.is_enabled()
            && !crate::ui_menu::is_open(ui.ctx());
        if let Some(position) = moved.filter(|_| can_start && is_inside) {
            let is_held = is_edge_dragged
                || self.hover_contains(ui, position)
                || self
                    .hover_focus
                    .is_some_and(|id| ui.memory(|memory| memory.has_focus(id)));
            if is_held {
                self.mouse.react_at = None;
            } else if self.hover_rect.is_some() {
                self.mouse.react_at.get_or_insert(time + HOVER_HIDE_DELAY);
            } else {
                self.point_at(ui, frame(), provider, problems, position);
            }
        }
        if let Some(due) = self.mouse.react_at {
            if time < due {
                ui.ctx()
                    .request_repaint_after(Duration::from_secs_f64(due - time));
            } else {
                self.mouse.react_at = None;
                if let Some(position) = self.mouse.position.filter(|_| can_start) {
                    self.point_at(ui, frame(), provider, problems, position);
                }
            }
        }
        if let Some(hover) = &mut self.hover
            && !hover.requested
        {
            let due = hover.started + HOVER_REQUEST_DELAY;
            if time >= due {
                hover.requested =
                    provider.request(store, view, Kind::Hover, hover.byte, hover.keyboard)?;
            } else {
                ui.ctx()
                    .request_repaint_after(Duration::from_secs_f64(due - time));
            }
        }
        let mut focus_ids = Vec::new();
        let mut links = Vec::new();
        let mut action = None;
        if let Some(hover) = &self.hover {
            let visible = hover.started
                + if hover.immediate {
                    0.0
                } else {
                    HOVER_VISIBLE_DELAY
                };
            let byte = hover.byte;
            let started = hover.started;
            if time < visible {
                ui.ctx()
                    .request_repaint_after(Duration::from_secs_f64(visible - time));
            } else {
                let widget = provider.current(store, view, Kind::Hover);
                let is_pending = widget.as_ref().is_some_and(|widget| widget.pending);
                let parts = match widget.and_then(|widget| widget.content) {
                    Some(Content::Hover(parts)) => parts,
                    _ => Vec::new(),
                };
                let shown_problems = problems.at(byte);
                let loading = is_pending && time >= started + HOVER_LOADING_DELAY;
                if !parts.is_empty() || !shown_problems.is_empty() || loading {
                    let id = body.with(HOVER_ID);
                    let status = self.status(ui, frame(), provider, problems, &shown_problems);
                    self.hover_focus = Some(id);
                    self.hover_resize.show(&parts, &shown_problems, loading);
                    let width = (geometry.rect.width() * HOVER_EDITOR_WIDTH_RATIO)
                        .max(HOVER_MINIMUM_MAX_WIDTH);
                    let shown = popup(
                        ui,
                        frame(),
                        Popup {
                            byte,
                            left: hover_start(geometry, &document, byte, &parts, &shown_problems),
                            id,
                            width,
                            appearance,
                            colors,
                            content: PopupContent::Hover(rows::Hover {
                                id,
                                problems: &shown_problems,
                                parts: &parts,
                                is_loading: loading,
                                status: status.as_ref(),
                                status_background,
                                button_hover,
                            }),
                            scroll: self.hover_scroll,
                            resize: Some(&mut self.hover_resize),
                            sash_color,
                        },
                        provider,
                        &mut links,
                    );
                    self.hover_rect = shown.rect;
                    self.described = described(&document, byte, &parts, &shown_problems);
                    self.hover_scroll = shown.scroll;
                    action = shown.action;
                    if shown.rect.is_some() {
                        let is_clicked = std::mem::take(&mut self.mouse.has_clicked_hover);
                        if std::mem::take(&mut self.focus_requested)
                            || is_clicked && links.is_empty()
                        {
                            ui.memory_mut(|memory| {
                                memory.request_focus_with_filter(id, HOVER_FILTER)
                            });
                        }
                        focus_ids.push(id);
                    }
                } else {
                    self.hover_rect = None;
                }
                if is_pending && !loading {
                    ui.ctx().request_repaint_after(Duration::from_secs_f64(
                        (started + HOVER_LOADING_DELAY - time).max(0.0),
                    ));
                }
            }
        }
        if let Some(action) = &action {
            focus_ids.clear();
            self.forget_hover();
            if matches!(action, ProblemAction::View(_)) {
                provider.close(view, Kind::Hover);
            }
            ui.memory_mut(|memory| memory.request_focus_with_filter(body, HOVER_FILTER));
            ui.ctx().request_repaint();
        }
        let caret = current.selection.selections[current.selection.primary].head;
        if let Some(signature) = &self.signature
            && let Some(Content::Signature {
                model,
                parameter,
                documentation,
            }) = &signature.content
        {
            let id = body.with("documentation-signature");
            let shown = popup(
                ui,
                frame(),
                Popup {
                    byte: caret,
                    left: None,
                    id,
                    width: SIGNATURE_WIDTH,
                    appearance,
                    colors,
                    content: PopupContent::Signature(rows::Signature {
                        id,
                        model,
                        parameter: parameter.as_ref(),
                        documentation: documentation.as_ref(),
                    }),
                    scroll: self.signature_scroll,
                    resize: None,
                    sash_color: None,
                },
                provider,
                &mut links,
            );
            self.signature_rect = shown.rect;
            self.signature_scroll = shown.scroll;
        } else {
            self.signature_rect = None;
        }
        self.is_problem_at_caret = !problems.at(caret).is_empty();
        self.scene = Some(Scene {
            document: document.id,
            revision: document.revision,
            language: document.metadata.language_id.clone(),
            selection: current.selection.clone(),
            providers: provider.version(store, view),
            geometry: geometry.clone(),
        });
        if self.highlight() != highlighted {
            ui.ctx().request_repaint();
        }
        #[cfg(any(test, feature = "inspection"))]
        if self.hover_rect.is_some() || self.signature_rect.is_some() {
            crate::error_boundary::paint_point_at(ui.ctx(), PAINT_POINT);
        }
        Ok(Output {
            focus_ids,
            links,
            action,
        })
    }

    fn status(
        &mut self,
        ui: &Ui,
        WidgetFrame { store, view, .. }: WidgetFrame<'_>,
        provider: &mut dyn Provider,
        problems: Problems<'_>,
        shown: &[Marker],
    ) -> Option<rows::Status> {
        let marker = shown
            .iter()
            .min_by_key(|marker| marker.message.severity)?
            .clone();
        let quick_fixes = provider.quick_fixes(store, view, &marker);
        let mut is_checking_shown = false;
        if quick_fixes == QuickFixes::Checking {
            let time = ui.input(|input| input.time);
            let elapsed = time - *self.checking_since.get_or_insert(time);
            is_checking_shown = elapsed >= CHECKING_DELAY;
            if !is_checking_shown {
                ui.ctx()
                    .request_repaint_after(Duration::from_secs_f64(CHECKING_DELAY - elapsed));
            }
        } else {
            self.checking_since = None;
        }
        let labels = self
            .status_labels
            .get_or_insert_with(|| rows::StatusLabels::new(provider))
            .clone();
        Some(rows::Status {
            marker,
            labels,
            can_view: problems.can_view,
            quick_fixes,
            is_checking_shown,
        })
    }
}

pub(crate) fn highlight_layer(
    revision: u64,
    bytes: Range<usize>,
    is_dark: bool,
) -> DecorationLayer {
    const DARK: [u8; 4] = [38, 79, 120, 64];
    const LIGHT: [u8; 4] = [173, 214, 255, 38];
    DecorationLayer::new(
        revision,
        0,
        vec![Decoration {
            bytes,
            kind: DecorationKind::Inline(InlineStyle {
                background: Some(if is_dark { DARK } else { LIGHT }),
                ..Default::default()
            }),
            stickiness: Stickiness::default(),
        }],
    )
}

fn described(
    document: &DocumentSnapshot,
    byte: usize,
    parts: &[Part],
    problems: &[Marker],
) -> Option<Range<usize>> {
    let line = line_content_range(document, document.rope.byte_to_line(byte));
    parts
        .iter()
        .map(|part| part.range.clone())
        .chain(
            problems
                .iter()
                .map(|marker| marker.bytes.start.max(line.start)..marker.bytes.end.min(line.end)),
        )
        .reduce(|all, range| all.start.min(range.start)..all.end.max(range.end))
        .filter(|range| !range.is_empty())
}

fn hover_start(
    geometry: &EditorGeometry,
    document: &DocumentSnapshot,
    byte: usize,
    parts: &[Part],
    problems: &[Marker],
) -> Option<f32> {
    let row = geometry.row_bytes(byte)?;
    let line = line_content_range(document, document.rope.byte_to_line(byte));
    let start = parts
        .iter()
        .map(|part| &part.range)
        .filter(|range| line.start <= range.start && range.end <= line.end)
        .chain(problems.iter().map(|marker| &marker.bytes))
        .map(|range| range.start.max(row.start))
        .filter(|start| *start <= byte)
        .min()?;
    Some(geometry.caret_rect(start)?.left())
}

fn signature_shortcut(
    event: &Event,
    mac: bool,
    widget: Option<&Widget>,
) -> Option<SignatureCommand> {
    let Event::Key {
        key,
        pressed: true,
        modifiers,
        ..
    } = event
    else {
        return None;
    };
    let plain = !modifiers.command && !modifiers.ctrl && !modifiers.mac_cmd && !modifiers.shift;
    if *key == Key::Escape
        && !modifiers.command
        && !modifiers.ctrl
        && !modifiers.mac_cmd
        && !modifiers.alt
    {
        return Some(SignatureCommand::Close);
    }
    let multiple = matches!(widget.and_then(|widget| widget.content.as_ref()), Some(Content::Signature { model, .. }) if model.value().signatures.len() > 1);
    if !multiple {
        return None;
    }
    match key {
        Key::ArrowUp if plain => Some(SignatureCommand::Previous),
        Key::ArrowDown if plain => Some(SignatureCommand::Next),
        Key::P if mac && *modifiers == Modifiers::CTRL => Some(SignatureCommand::Previous),
        Key::N if mac && *modifiers == Modifiers::CTRL => Some(SignatureCommand::Next),
        _ => None,
    }
}

enum PopupContent<'a> {
    Hover(rows::Hover<'a>),
    Signature(rows::Signature<'a>),
}

struct Popup<'a> {
    byte: usize,
    left: Option<f32>,
    id: Id,
    width: f32,
    appearance: &'a EditorAppearance,
    colors: Colors,
    content: PopupContent<'a>,
    scroll: Vec2,
    resize: Option<&'a mut HoverResize>,
    sash_color: Option<Color32>,
}

struct ShownPopup {
    rect: Option<Rect>,
    scroll: Vec2,
    action: Option<ProblemAction>,
}

fn popup(
    ui: &Ui,
    WidgetFrame {
        store,
        view,
        geometry,
        ..
    }: WidgetFrame<'_>,
    Popup {
        byte,
        left,
        id,
        width,
        appearance,
        colors,
        content,
        scroll,
        resize,
        sash_color,
    }: Popup<'_>,
    provider: &mut dyn Provider,
    links: &mut Vec<String>,
) -> ShownPopup {
    let Some(anchor) = geometry.caret_rect(byte) else {
        return ShownPopup {
            rect: None,
            scroll,
            action: None,
        };
    };
    let bounds = ui.ctx().content_rect();
    let frame_padding = BORDER_WIDTH * 2.0;
    let last_resized = resize
        .is_some()
        .then(|| {
            ui.ctx()
                .data(|data| data.get_temp::<Vec2>(Id::new(LAST_HOVER_SIZE)))
        })
        .flatten()
        .unwrap_or_default();
    let width = width.max(last_resized.x - frame_padding);
    let height = (geometry.rect.height() / HEIGHT_DIVISOR)
        .max(MINIMUM_MAX_HEIGHT)
        .max(last_resized.y - frame_padding)
        .min(bounds.height());
    let manual = resize.as_ref().and_then(|resize| resize.size);
    let size = manual.unwrap_or_else(|| {
        ui.ctx()
            .data(|data| data.get_temp::<Vec2>(id.with("size")))
            .unwrap_or(vec2(width, appearance.line_height))
    });
    let above = anchor.top() - size.y >= bounds.top();
    let y = if above {
        anchor.top() - size.y
    } else {
        anchor.bottom()
    };
    let left = left.map_or(anchor.left(), |left| {
        left.max(anchor.left() - size.x + appearance.font.size)
    });
    let position = pos2(
        left.min(bounds.right() - size.x).max(bounds.left()),
        y.min(bounds.bottom() - size.y).max(bounds.top()),
    );
    let mut offset = scroll;
    let mut action = None;
    let mut maximum = bounds.size();
    let output = egui::Area::new(id.with(AREA_SALT))
        .fade_in(
            matches!(content, PopupContent::Hover(_))
                && !crate::css_motion::is_reduced_motion(ui.ctx()),
        )
        .fixed_pos(position)
        .order(egui::Order::Tooltip)
        .movable(false)
        .show(ui.ctx(), |ui| {
            let content_width = manual
                .map_or(width, |size| size.x - frame_padding)
                .min(bounds.width() - frame_padding)
                .max(0.0);
            ui.set_max_width(content_width);
            ui.style_mut().override_font_id = Some(FontId::proportional(appearance.font.size));
            ui.visuals_mut().override_text_color = Some(colors.foreground);
            egui::Frame::new()
                .fill(colors.background)
                .stroke(egui::Stroke::new(BORDER_WIDTH, colors.border))
                .show(ui, |ui| {
                    if manual.is_some() {
                        ui.set_width(content_width);
                    }
                    let content_height = manual
                        .map_or(height, |size| size.y - frame_padding)
                        .min(bounds.height() - frame_padding)
                        .max(0.0);
                    ui.set_max_height(content_height);
                    let mut unwrapped_width = 0.0f32;
                    let output = egui::ScrollArea::both()
                        .id_salt(id.with("scroll"))
                        .min_scrolled_width(0.0)
                        .min_scrolled_height(0.0)
                        .max_height(content_height)
                        .auto_shrink([manual.is_none(), true])
                        .scroll_offset(scroll)
                        .show(ui, |ui| {
                            let look = rows::Look {
                                appearance,
                                colors,
                                has_width: manual.is_some(),
                            };
                            match content {
                                PopupContent::Hover(hover) => {
                                    let shown = rows::show_hover(ui, hover, look, provider, links);
                                    unwrapped_width = shown.unwrapped_width;
                                    action = shown.action;
                                }
                                PopupContent::Signature(signature) => {
                                    let pressed =
                                        rows::show_signature(ui, signature, look, provider, links);
                                    if let Some(forward) = pressed {
                                        provider.cycle(store, view, forward);
                                        ui.ctx().request_repaint();
                                    }
                                }
                            }
                        });
                    offset = output.state.offset;
                    let available_height = if above {
                        anchor.top() - bounds.top()
                    } else {
                        bounds.bottom() - anchor.bottom()
                    };
                    maximum.y = (output.content_size.y + frame_padding).min(available_height);
                    maximum.x = if unwrapped_width + frame_padding > width
                        || output.content_size.x > output.inner_rect.width()
                    {
                        bounds.width() - RESIZE_HORIZONTAL_PADDING
                    } else {
                        (unwrapped_width + frame_padding).max(output.content_size.x + frame_padding)
                    };
                });
            ui.interact(ui.min_rect(), id, egui::Sense::focusable_noninteractive());
            markup::keep_default_cursor(ui, ui.min_rect());
            ui.memory_mut(|memory| memory.set_focus_lock_filter(id, HOVER_FILTER));
            if let Some(resize) = resize {
                let rect = ui.min_rect();
                ui.ctx().layer_painter(ui.layer_id()).rect_stroke(
                    rect,
                    0.0,
                    egui::Stroke::new(BORDER_WIDTH, colors.border),
                    egui::StrokeKind::Inside,
                );
                let maximum = maximum.min(bounds.size());
                let minimum = vec2(
                    MINIMUM_HOVER_WIDTH,
                    appearance.line_height + MINIMUM_HOVER_HEIGHT_PADDING,
                );
                let limits = [minimum.min(maximum), maximum];
                resize_hover(ui, id, rect, above, limits, sash_color, resize);
            }
        });
    ui.ctx()
        .data_mut(|data| data.insert_temp(id.with("size"), output.response.rect.size()));
    ShownPopup {
        rect: Some(output.response.rect),
        scroll: offset,
        action,
    }
}

fn resize_hover(
    ui: &Ui,
    id: Id,
    rect: Rect,
    above: bool,
    [minimum, maximum]: [Vec2; 2],
    sash_color: Option<Color32>,
    resize: &mut HoverResize,
) {
    let corner = sash::Corner { above, left: false };
    for (width, height, response) in
        sash::edges(ui, id, rect, corner, egui::Sense::DRAG, sash_color)
    {
        if response.drag_started() {
            resize.start = Some(rect.size());
        }
        if let Some(delta) = response.total_drag_delta()
            && let Some(start) = resize.start
        {
            let mut size = start;
            if width {
                size.x += delta.x;
            }
            if height {
                size.y += if above { -delta.y } else { delta.y };
            }
            let size = size.clamp(minimum, maximum);
            resize.size = Some(size);
            ui.ctx()
                .data_mut(|data| data.insert_temp(Id::new(LAST_HOVER_SIZE), size));
            ui.ctx().request_repaint();
        }
    }
}
