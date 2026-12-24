use std::borrow::Cow;
use std::collections::HashMap;
use std::ops::Range;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use eframe::egui::{self, Event, PointerButton, Pos2, Rect, pos2};
use taide_model::file::{FileSizeTier, LARGE_FILE_BYTES};
use taide_native_editor::color::{self, DocumentColor, Rgba};
use taide_native_editor::color_picker::{Model, PickerColor, Presentation};
use taide_native_editor::css_colors;
use taide_native_editor::decoration::{
    Decoration, DecorationKind, DecorationLayer, InlineStyle, Stickiness,
};
use taide_native_editor::default_colors::{self, ColorInformation};
use taide_native_editor::document::{
    DocumentId, DocumentKey, DocumentSnapshot, Edit, EditorError, UndoGroup,
};
use taide_native_editor::json_colors;
use taide_native_editor::json_completion::Environment;
use taide_native_editor::store::{EditorStore, Transaction};
use taide_native_editor::view::{SelectionSet, ViewId};
use taide_native_syntax::{JsonSchemaPatternCompiler, JsonSchemaValidationPatternCompiler};
use taide_native_ui::editor_color_decorators::ColorDecorations;
use taide_native_ui::editor_color_picker as picker;
use taide_native_ui::editor_geometry::EditorGeometry;
use taide_runtime::TaskSupervisor;
use tokio::sync::oneshot;

use crate::editor_json_validation::{SCHEMA_LIMITS, contributions, resource_uri};

const WORKER_NAME: &str = "native-document-colors";
const RECOMPUTE_DELAY: Duration = Duration::from_millis(1000);
pub(crate) const DECORATOR_LIMIT: usize = 500;
const MAX_COLORS: usize = 1024 * 1024;
const HOVER_DELAY: Duration = Duration::from_millis(300);
const HIDING_DELAY: Duration = Duration::from_millis(300);
const CHANNEL_MAX: f64 = 255.0;
const BLACK: DocumentColor = DocumentColor {
    red: 0.0,
    green: 0.0,
    blue: 0.0,
    alpha: 1.0,
};
const DEFAULT_LIMITS: default_colors::Limits = default_colors::Limits {
    max_bytes: LARGE_FILE_BYTES as usize,
    max_colors: MAX_COLORS,
};
const JSON_LIMITS: json_colors::Limits = json_colors::Limits {
    document: SCHEMA_LIMITS,
    max_colors: MAX_COLORS,
};

/// The color provider of a document: the language's built-in one, or the default provider that
/// Monaco registers for every language (`defaultDocumentColorProvider.js` 43-48).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Provider {
    Css,
    Json,
    Default,
}

pub(crate) fn provider(snapshot: &DocumentSnapshot) -> Option<Provider> {
    if snapshot.metadata.tier != FileSizeTier::Normal
        || matches!(
            snapshot.key,
            DocumentKey::AppFile(_) | DocumentKey::Virtual(_)
        )
    {
        return None;
    }
    if crate::editor_css::dialect(snapshot).is_some() {
        return Some(Provider::Css);
    }
    if crate::editor_completion::json::applies(snapshot) {
        return Some(Provider::Json);
    }
    Some(Provider::Default)
}

/// `provideColorPresentations` of each provider for one color.
pub(crate) fn presentations(provider: Provider, color: DocumentColor) -> Vec<Presentation> {
    let labels = |labels: Vec<String>| {
        labels
            .into_iter()
            .map(|label| Presentation { label, text: None })
            .collect()
    };
    match provider {
        Provider::Css => labels(css_colors::color_presentations(color).to_vec()),
        Provider::Json => vec![json_colors::color_presentation(color)],
        Provider::Default => labels(color::default_presentations(color).to_vec()),
    }
}

fn default_document_colors(
    snapshot: &DocumentSnapshot,
) -> Result<Vec<ColorInformation>, EditorError> {
    default_colors::document_colors(&snapshot.rope.to_string(), DEFAULT_LIMITS)
}

fn json_document_colors(
    snapshot: &DocumentSnapshot,
    cancelled: &AtomicBool,
) -> Result<Vec<ColorInformation>, EditorError> {
    let resource = resource_uri(&snapshot.key)?;
    json_colors::document_colors(
        &snapshot.rope.to_string(),
        Environment {
            resource: &resource,
            contributions: contributions()?,
            associations: &JsonSchemaPatternCompiler,
            patterns: &JsonSchemaValidationPatternCompiler,
            cancelled: &|| cancelled.load(Ordering::Acquire),
        },
        JSON_LIMITS,
    )
}

/// `getColors`: the provider's colors, or the default provider's when the built-in provider
/// fails (`color.js` 54-83).
pub(crate) fn compute(
    snapshot: &DocumentSnapshot,
    provider: Provider,
    cancelled: &AtomicBool,
) -> Result<(Provider, Vec<ColorInformation>), EditorError> {
    let result = match provider {
        Provider::Css => crate::editor_css::document_colors(snapshot, MAX_COLORS),
        Provider::Json => json_document_colors(snapshot, cancelled),
        Provider::Default => default_document_colors(snapshot),
    };
    match result {
        Ok(colors) => Ok((provider, colors)),
        Err(EditorError::StaleRevision) => Err(EditorError::StaleRevision),
        Err(_) if provider != Provider::Default => {
            default_document_colors(snapshot).map(|colors| (Provider::Default, colors))
        }
        Err(error) => Err(error),
    }
}

fn swatch_color(color: DocumentColor) -> [u8; 4] {
    let rgba = Rgba::from_document(color);
    [rgba.r, rgba.g, rgba.b, (rgba.a * CHANNEL_MAX).round() as u8]
}

pub(crate) struct Computed {
    pub provider: Provider,
    pub layer: Arc<DecorationLayer>,
    pub colors: Vec<DocumentColor>,
}

/// The color decorators of one computation: the first `colorDecoratorsLimit` colors in provider
/// order, then sorted by position like the decorations (`colorDetector.js` 168-200).
pub(crate) fn decorated(
    revision: u64,
    provider: Provider,
    mut colors: Vec<ColorInformation>,
) -> Computed {
    colors.truncate(DECORATOR_LIMIT);
    colors.sort_by_key(|color| color.bytes.start);
    let items = colors
        .iter()
        .map(|color| Decoration {
            bytes: color.bytes.clone(),
            kind: DecorationKind::Inline(InlineStyle {
                background: Some(swatch_color(color.color)),
                ..Default::default()
            }),
            stickiness: Stickiness::AlwaysGrowsWhenTypingAtEdges,
        })
        .collect();
    Computed {
        provider,
        layer: Arc::new(DecorationLayer::new(revision, 0, items)),
        colors: colors.into_iter().map(|color| color.color).collect(),
    }
}

type ComputeResult = Result<(Provider, Vec<ColorInformation>), EditorError>;

struct Pending {
    revision: u64,
    cancelled: Arc<AtomicBool>,
    receiver: oneshot::Receiver<ComputeResult>,
}

impl Drop for Pending {
    fn drop(&mut self) {
        self.cancelled.store(true, Ordering::Release);
    }
}

struct Entry {
    owner: (Provider, String),
    observed_revision: u64,
    due: Option<Instant>,
    pending: Option<Pending>,
    computed: Option<Computed>,
}

fn spawn(
    tasks: &TaskSupervisor,
    snapshot: &DocumentSnapshot,
    provider: Provider,
    context: &egui::Context,
) -> Option<Pending> {
    let (sender, receiver) = oneshot::channel();
    let cancelled = Arc::new(AtomicBool::new(false));
    let worker_cancelled = cancelled.clone();
    let worker_snapshot = snapshot.clone();
    let repaint = context.clone();
    tasks.spawn_blocking_transient_handle(WORKER_NAME, move || {
        if worker_cancelled.load(Ordering::Acquire) {
            return;
        }
        let result = compute(&worker_snapshot, provider, &worker_cancelled);
        if !worker_cancelled.load(Ordering::Acquire) && !sender.is_closed() {
            drop(sender.send(result));
            repaint.request_repaint();
        }
    })?;
    Some(Pending {
        revision: snapshot.revision,
        cancelled,
        receiver,
    })
}

struct Session {
    id: egui::Id,
    view: ViewId,
    document: DocumentId,
    revision: u64,
    range: Range<usize>,
    position: usize,
    provider: Provider,
    kind: picker::Kind,
    model: Model,
    widget: picker::State,
    flushed: PickerColor,
    selection: SelectionSet,
    scroll: Option<egui::Vec2>,
    rect: Option<Rect>,
    hide_at: Option<Instant>,
    shown: Option<(egui::ViewportId, u64)>,
    focus_seen: bool,
    keyboard_opened: bool,
    from_keyboard: bool,
}

struct Candidate {
    view: ViewId,
    range: Range<usize>,
    since: Instant,
}

struct StandaloneRequest {
    view: ViewId,
    selection: SelectionSet,
    position: usize,
    pending: Pending,
}

/// The document colors of the editors and the color picker hover, like Monaco's
/// `ColorDetector` and hover color picker participant.
#[derive(Default)]
pub(crate) struct State {
    entries: HashMap<DocumentId, Entry>,
    session: Option<Session>,
    candidate: Option<Candidate>,
    standalone: Option<StandaloneRequest>,
}

fn picker_id(view: ViewId) -> egui::Id {
    egui::Id::new(("native-editor-color-picker", view))
}

fn selected(selection: &SelectionSet) -> Range<usize> {
    let primary = &selection.selections[selection.primary];
    primary.anchor.min(primary.head)..primary.anchor.max(primary.head)
}

impl State {
    /// Keeps the colors of the view's document: computed at once, again one second after the
    /// first edit, tracked through edits in between; returns its color decorators.
    pub(crate) fn decorations(
        &mut self,
        store: &EditorStore,
        view: ViewId,
        tasks: &TaskSupervisor,
        context: &egui::Context,
        now: Instant,
    ) -> Option<ColorDecorations> {
        self.entries
            .retain(|document, _| store.documents().snapshot(*document).is_ok());
        if self
            .session
            .as_ref()
            .is_some_and(|session| store.views().get(session.view).is_none())
        {
            self.session = None;
        }
        if self
            .standalone
            .as_ref()
            .is_some_and(|request| store.views().get(request.view).is_none())
        {
            self.standalone = None;
        }
        let document = store.views().get(view)?.document;
        let snapshot = store.documents().snapshot(document).ok()?;
        let Some(provider) = provider(&snapshot) else {
            self.entries.remove(&document);
            return None;
        };
        let owner = (provider, snapshot.metadata.language_id.clone());
        let entry = self.entries.entry(document).or_insert_with(|| Entry {
            owner: owner.clone(),
            observed_revision: snapshot.revision,
            due: Some(now),
            pending: None,
            computed: None,
        });
        if entry.owner != owner {
            *entry = Entry {
                owner,
                observed_revision: snapshot.revision,
                due: Some(now),
                pending: None,
                computed: None,
            };
        }
        if entry.observed_revision != snapshot.revision {
            entry.observed_revision = snapshot.revision;
            entry.due.get_or_insert(now + RECOMPUTE_DELAY);
        }
        if let Some(pending) = &mut entry.pending {
            match pending.receiver.try_recv() {
                Ok(result) => {
                    let revision = pending.revision;
                    entry.pending = None;
                    entry.computed = result
                        .ok()
                        .map(|(provider, colors)| decorated(revision, provider, colors));
                }
                Err(oneshot::error::TryRecvError::Closed) => entry.pending = None,
                Err(oneshot::error::TryRecvError::Empty) => {}
            }
        }
        if let Some(computed) = &mut entry.computed
            && computed.layer.revision() != snapshot.revision
        {
            match store
                .changes_since(document, computed.layer.revision())
                .ok()
                .and_then(|changes| computed.layer.tracking(changes).map(Cow::into_owned))
                .filter(|layer| layer.revision() == snapshot.revision)
            {
                Some(layer) => computed.layer = Arc::new(layer),
                None => {
                    entry.computed = None;
                    entry.due = Some(now);
                }
            }
        }
        match entry.due {
            Some(due) if now >= due => {
                entry.due = None;
                entry.pending = spawn(tasks, &snapshot, provider, context);
            }
            Some(due) => context.request_repaint_after(due - now),
            None => {}
        }
        let computed = entry.computed.as_ref()?;
        Some(ColorDecorations {
            document,
            layer: computed.layer.clone(),
        })
    }

    pub(crate) fn is_visible(&self, view: ViewId) -> bool {
        self.session
            .as_ref()
            .is_some_and(|session| session.view == view)
    }

    #[cfg(test)]
    pub(crate) fn model(&self, view: ViewId) -> Option<(&Model, Option<Rect>, picker::Kind)> {
        self.session
            .as_ref()
            .filter(|session| session.view == view)
            .map(|session| (&session.model, session.rect, session.kind))
    }

    #[cfg(test)]
    pub(crate) fn is_computing(&self, document: DocumentId) -> bool {
        self.entries
            .get(&document)
            .is_some_and(|entry| entry.pending.is_some() || entry.due.is_some())
    }

    #[cfg(test)]
    pub(crate) fn has_document(&self, document: DocumentId) -> bool {
        self.entries.contains_key(&document)
    }

    fn close(&mut self, context: &egui::Context) {
        let Some(session) = self.session.take() else {
            return;
        };
        if matches!(session.kind, picker::Kind::Standalone { .. })
            && let Some(body) = crate::editor_context_menu::body(context, session.view)
        {
            context.memory_mut(|memory| memory.request_focus(body));
        }
    }

    fn computed(&self, document: DocumentId, revision: u64) -> Option<&Computed> {
        self.entries
            .get(&document)?
            .computed
            .as_ref()
            .filter(|computed| computed.layer.revision() == revision)
    }

    fn color_under(
        &self,
        geometry: &EditorGeometry,
        snapshot: &DocumentSnapshot,
        point: Pos2,
    ) -> Option<usize> {
        let computed = self.computed(snapshot.id, snapshot.revision)?;
        let items = computed.layer.items();
        if let Some((byte, _, _)) = geometry
            .color_swatches()
            .into_iter()
            .find(|(_, _, rect)| rect.contains(point))
        {
            return items.iter().position(|item| item.bytes.start == byte);
        }
        let byte = geometry.content_byte_at(point)?;
        items.iter().position(|item| {
            !item.bytes.is_empty() && item.bytes.start <= byte && byte <= item.bytes.end
        })
    }

    fn open(
        &mut self,
        store: &EditorStore,
        view: ViewId,
        snapshot: &DocumentSnapshot,
        scroll: Option<egui::Vec2>,
        color: (Range<usize>, DocumentColor, Provider),
        kind: picker::Kind,
    ) -> Result<(), EditorError> {
        let (range, document_color, provider) = color;
        let original = snapshot
            .rope
            .get_byte_slice(range.clone())
            .ok_or(EditorError::InvalidBoundary)?
            .to_string();
        let mut model = Model::new(
            PickerColor::from_document(document_color),
            presentations(provider, document_color),
            &original,
        );
        if matches!(kind, picker::Kind::Standalone { .. }) {
            model.set_presentations(presentations(provider, model.color().to_document()));
        }
        let selection = store
            .views()
            .get(view)
            .ok_or(EditorError::NotFound)?
            .selection
            .clone();
        self.candidate = None;
        self.session = Some(Session {
            id: picker_id(view),
            view,
            document: snapshot.id,
            revision: snapshot.revision,
            position: range.start,
            range,
            provider,
            kind,
            flushed: model.color(),
            model,
            widget: picker::State::default(),
            selection,
            scroll,
            rect: None,
            hide_at: None,
            shown: None,
            focus_seen: false,
            keyboard_opened: false,
            from_keyboard: false,
        });
        Ok(())
    }

    fn open_color(
        &mut self,
        store: &EditorStore,
        view: ViewId,
        snapshot: &DocumentSnapshot,
        geometry: &EditorGeometry,
        index: usize,
    ) -> Result<(), EditorError> {
        let Some(computed) = self.computed(snapshot.id, snapshot.revision) else {
            return Ok(());
        };
        let color = (
            computed.layer.items()[index].bytes.clone(),
            computed.colors[index],
            computed.provider,
        );
        self.open(
            store,
            view,
            snapshot,
            Some(geometry.scroll),
            color,
            picker::Kind::Hover,
        )
    }

    /// `editor.action.showHover` with the cursor on a color: the color picker part of the
    /// keyboard hover (`hoverColorPickerParticipant.js` 81-91, source Keyboard).
    pub(crate) fn show_hover_at_cursor(
        &mut self,
        store: &EditorStore,
        view: ViewId,
    ) -> Result<(), EditorError> {
        let current = store.views().get(view).ok_or(EditorError::NotFound)?;
        let snapshot = store.documents().snapshot(current.document)?;
        let head = current.selection.selections[current.selection.primary].head;
        let Some(computed) = self.computed(snapshot.id, snapshot.revision) else {
            return Ok(());
        };
        let Some((item, color)) = computed
            .layer
            .items()
            .iter()
            .zip(&computed.colors)
            .find(|(item, _)| item.bytes.start <= head && head <= item.bytes.end)
        else {
            return Ok(());
        };
        let color = (item.bytes.clone(), *color, computed.provider);
        self.open(store, view, &snapshot, None, color, picker::Kind::Hover)?;
        if let Some(session) = &mut self.session {
            session.keyboard_opened = true;
            session.from_keyboard = true;
        }
        Ok(())
    }

    /// `editor.action.showOrFocusStandaloneColorPicker`: focuses the open standalone picker while
    /// it is drawn (an off-viewport content widget is hidden and cannot take the focus), or
    /// asks the document's colors anew and opens one at the cursor for the last color that
    /// contains the selection, else for black with the default provider
    /// (`standaloneColorPickerWidget.js` 60-153, `standaloneColorPickerParticipant.js` 62-85).
    pub(crate) fn show_or_focus_standalone(
        &mut self,
        context: &egui::Context,
        store: &mut EditorStore,
        view: ViewId,
        tasks: &TaskSupervisor,
    ) -> Result<(), EditorError> {
        if let Some(session) = self.session.as_mut().filter(|session| {
            session.view == view && matches!(session.kind, picker::Kind::Standalone { .. })
        }) {
            if session.rect.is_some() {
                let focus = picker::focus_id(session.id);
                context.memory_mut(|memory| memory.request_focus(focus));
                session.focus_seen = true;
            }
            return Ok(());
        }
        if self
            .standalone
            .as_ref()
            .is_some_and(|request| request.view == view)
        {
            return Ok(());
        }
        self.close(context);
        let current = store
            .views()
            .get(view)
            .ok_or(EditorError::NotFound)?
            .clone();
        let snapshot = store.documents().snapshot(current.document)?;
        let position = current.selection.selections[current.selection.primary].head;
        let Some(provider) = provider(&snapshot) else {
            return self.open_standalone(store, view, position, None);
        };
        self.standalone =
            spawn(tasks, &snapshot, provider, context).map(|pending| StandaloneRequest {
                view,
                selection: current.selection,
                position,
                pending,
            });
        Ok(())
    }

    /// `editor.action.hideColorPicker`: Escape hides the visible standalone picker while the
    /// editor text has the keyboard focus, before the editor sees the key
    /// (`standaloneColorPickerActions.js` 31-52); the focused picker handles its own Escape.
    pub(crate) fn hide_standalone_on_escape(&mut self, ui: &egui::Ui, view: ViewId) {
        let is_standalone = self.session.as_ref().is_some_and(|session| {
            session.view == view && matches!(session.kind, picker::Kind::Standalone { .. })
        });
        if !is_standalone || !ui.is_enabled() {
            return;
        }
        let has_body_focus = crate::editor_context_menu::body(ui.ctx(), view)
            .is_some_and(|body| ui.ctx().memory(|memory| memory.has_focus(body)));
        if has_body_focus
            && ui.input_mut(|input| input.consume_key(egui::Modifiers::NONE, egui::Key::Escape))
        {
            self.close(ui.ctx());
        }
    }

    fn resolve_standalone(
        &mut self,
        store: &mut EditorStore,
        view: ViewId,
    ) -> Result<(), EditorError> {
        let Some(request) = self
            .standalone
            .as_mut()
            .filter(|request| request.view == view)
        else {
            return Ok(());
        };
        let current = store.views().get(view).ok_or(EditorError::NotFound)?;
        let revision = store.documents().snapshot(current.document)?.revision;
        if request.pending.revision != revision || request.selection != current.selection {
            self.standalone = None;
            return Ok(());
        }
        let result = match request.pending.receiver.try_recv() {
            Ok(result) => result,
            Err(oneshot::error::TryRecvError::Empty) => return Ok(()),
            Err(oneshot::error::TryRecvError::Closed) => {
                self.standalone = None;
                return Ok(());
            }
        };
        let position = request.position;
        let selection = selected(&current.selection);
        self.standalone = None;
        let Ok((provider, colors)) = result else {
            return Ok(());
        };
        let found = colors
            .into_iter()
            .rev()
            .find(|color| color.bytes.start <= selection.start && selection.end <= color.bytes.end)
            .map(|color| (color.bytes, color.color, provider));
        self.open_standalone(store, view, position, found)
    }

    fn open_standalone(
        &mut self,
        store: &mut EditorStore,
        view: ViewId,
        position: usize,
        found: Option<(Range<usize>, DocumentColor, Provider)>,
    ) -> Result<(), EditorError> {
        let current = store
            .views()
            .get(view)
            .ok_or(EditorError::NotFound)?
            .clone();
        let snapshot = store.documents().snapshot(current.document)?;
        let found_in_editor = found.is_some();
        let color = found.unwrap_or((selected(&current.selection), BLACK, Provider::Default));
        if found_in_editor {
            let mut selection = current.selection.clone();
            selection.primary = 0;
            selection.selections = vec![taide_native_editor::view::Selection {
                anchor: color.0.start,
                head: color.0.end,
            }];
            store.set_view_state(view, selection, current.scroll, current.folds.clone())?;
        }
        self.open(
            store,
            view,
            &snapshot,
            None,
            color,
            picker::Kind::Standalone { found_in_editor },
        )?;
        if let Some(session) = &mut self.session {
            session.position = position;
        }
        Ok(())
    }

    fn apply_color(
        store: &mut EditorStore,
        session: &mut Session,
        color: PickerColor,
        read_only: bool,
    ) -> Result<(), EditorError> {
        session
            .model
            .set_presentations(presentations(session.provider, color.to_document()));
        let Some(text) = session
            .model
            .presentation()
            .map(|presentation| presentation.replacement().to_owned())
        else {
            return Ok(());
        };
        if read_only {
            return Ok(());
        }
        let mut transaction = Transaction {
            revision: session.revision,
            edits: vec![Edit {
                bytes: session.range.clone(),
                text: text.clone(),
            }],
            group: UndoGroup(session.revision),
            origin: Some(session.view),
            selection_after: None,
        };
        let trims = store.trim_auto_whitespace(session.document, &mut transaction)?;
        let start = trims.shifted(session.range.start);
        let revision = store.apply_separate(session.document, transaction)?;
        session.range = start..start + text.len();
        session.revision = revision;
        if let Some(view) = store.views().get(session.view) {
            session.selection = view.selection.clone();
        }
        Ok(())
    }

    fn pointer_events(
        &mut self,
        ui: &egui::Ui,
        store: &EditorStore,
        PaintedEditor {
            view,
            geometry,
            hovered,
        }: PaintedEditor<'_>,
        snapshot: &DocumentSnapshot,
    ) -> Result<(), EditorError> {
        let events = ui.input(|input| input.raw.events.clone());
        for event in &events {
            match event {
                Event::PointerButton {
                    pos,
                    button: PointerButton::Primary,
                    pressed: true,
                    ..
                } => {
                    let picker_rect = self.session.as_ref().and_then(|session| session.rect);
                    if picker_rect.is_some_and(|rect| rect.contains(*pos)) {
                        continue;
                    }
                    let swatch = geometry
                        .color_swatches()
                        .into_iter()
                        .find(|(_, _, rect)| hovered && rect.contains(*pos));
                    if let Some(session) = &self.session {
                        if session.kind == picker::Kind::Hover && swatch.is_some() {
                            continue;
                        }
                        self.close(ui.ctx());
                    }
                    if let Some((byte, _, _)) = swatch
                        && let Some(index) =
                            self.computed(snapshot.id, snapshot.revision)
                                .and_then(|computed| {
                                    computed
                                        .layer
                                        .items()
                                        .iter()
                                        .position(|item| item.bytes.start == byte)
                                })
                    {
                        self.open_color(store, view, snapshot, geometry, index)?;
                    }
                }
                Event::Key { pressed: true, .. }
                    if self.session.as_ref().is_some_and(|session| {
                        session.kind == picker::Kind::Hover && !session.keyboard_opened
                    }) =>
                {
                    self.close(ui.ctx());
                }
                Event::WindowFocused(false) => self.close(ui.ctx()),
                _ => {}
            }
        }
        Ok(())
    }

    fn mouse_hover(
        &mut self,
        ui: &egui::Ui,
        store: &EditorStore,
        PaintedEditor {
            view,
            geometry,
            hovered,
        }: PaintedEditor<'_>,
        snapshot: &DocumentSnapshot,
        now: Instant,
    ) -> Result<(), EditorError> {
        let pointer = ui.input(|input| input.pointer.hover_pos());
        let target = pointer
            .filter(|_| hovered)
            .and_then(|point| self.color_under(geometry, snapshot, point));
        let target_range = target.and_then(|index| {
            self.computed(snapshot.id, snapshot.revision)
                .map(|computed| computed.layer.items()[index].bytes.clone())
        });
        if let Some(session) = &mut self.session {
            if session.kind != picker::Kind::Hover {
                let over_swatch = pointer.is_some_and(|point| {
                    geometry
                        .color_swatches()
                        .iter()
                        .any(|(_, _, rect)| rect.contains(point))
                });
                if over_swatch {
                    self.close(ui.ctx());
                }
                return Ok(());
            }
            let keep = session.from_keyboard
                || pointer
                    .is_some_and(|point| session.rect.is_some_and(|rect| rect.contains(point)))
                || session.widget.is_dragging()
                || target_range.as_ref().is_some_and(|range| {
                    range.start < session.range.end && session.range.start < range.end
                });
            if keep {
                session.hide_at = None;
                return Ok(());
            }
            let hide_at = *session.hide_at.get_or_insert(now + HIDING_DELAY);
            if now >= hide_at {
                self.close(ui.ctx());
            } else {
                ui.ctx().request_repaint_after(hide_at - now);
            }
            return Ok(());
        }
        let (Some(index), Some(range)) = (target, target_range) else {
            if self
                .candidate
                .as_ref()
                .is_some_and(|candidate| candidate.view == view)
            {
                self.candidate = None;
            }
            return Ok(());
        };
        let since = match &self.candidate {
            Some(candidate) if candidate.view == view && candidate.range == range => {
                candidate.since
            }
            _ => {
                self.candidate = Some(Candidate {
                    view,
                    range,
                    since: now,
                });
                now
            }
        };
        let due = since + HOVER_DELAY;
        if now >= due {
            self.open_color(store, view, snapshot, geometry, index)?;
        } else {
            ui.ctx().request_repaint_after(due - now);
        }
        Ok(())
    }

    /// The color picker's input stage for one editor before it paints: a standalone picker
    /// whose requested colors arrived opens, selecting the color it found.
    pub(crate) fn prepare(
        &mut self,
        ui: &egui::Ui,
        store: &mut EditorStore,
        view: ViewId,
    ) -> Result<(), EditorError> {
        if !ui.is_enabled() || store.views().get(view).is_none() {
            return Ok(());
        }
        self.resolve_standalone(store, view)
    }

    /// Forgets the picker, the hover candidate and the standalone request of `view`, as its
    /// remounted editor starts without them.
    pub(crate) fn discard(&mut self, view: ViewId) {
        if self
            .session
            .as_ref()
            .is_some_and(|session| session.view == view)
        {
            self.session = None;
        }
        if self
            .candidate
            .as_ref()
            .is_some_and(|candidate| candidate.view == view)
        {
            self.candidate = None;
        }
        if self
            .standalone
            .as_ref()
            .is_some_and(|request| request.view == view)
        {
            self.standalone = None;
        }
    }

    /// Writes the color the picker of `edit`'s editor chose while it painted, as one undo step
    /// (`colorPickerParticipantUtils.js` 26-38), and hides a standalone picker that inserted
    /// it.
    pub(crate) fn apply(
        &mut self,
        context: &egui::Context,
        store: &mut EditorStore,
        edit: ColorEdit,
    ) -> Result<(), EditorError> {
        let read_only = store
            .views()
            .get(edit.view)
            .and_then(|current| store.documents().snapshot(current.document).ok())
            .is_none_or(|snapshot| snapshot.metadata.read_only);
        if let Some(session) = self
            .session
            .as_mut()
            .filter(|session| session.view == edit.view)
        {
            Self::apply_color(store, session, edit.color, read_only)?;
        }
        if edit.close {
            self.close(context);
        }
        Ok(())
    }

    /// The color picker's paint stage for one editor after the editor painted, reading the
    /// editor without changing it: opens the hover picker on a swatch click or after hovering a
    /// color, draws it and hides it like the content hover. Returns the color to write.
    pub(crate) fn paint(
        &mut self,
        ui: &egui::Ui,
        store: &EditorStore,
        PaintedEditor {
            view,
            geometry,
            hovered,
        }: PaintedEditor<'_>,
        colors: picker::Colors,
        now: Instant,
    ) -> Result<Option<ColorEdit>, EditorError> {
        if !ui.is_enabled() {
            return Ok(None);
        }
        let Some(current) = store.views().get(view).cloned() else {
            return Ok(None);
        };
        let snapshot = store.documents().snapshot(current.document)?;
        if let Some(session) = &self.session
            && session.view != view
        {
            let is_drawn = session.shown.is_none_or(|(viewport, pass)| {
                ui.ctx().cumulative_pass_nr_for(viewport) <= pass + 1
            });
            if is_drawn {
                return Ok(None);
            }
            self.session = None;
        }
        if let Some(session) = &self.session {
            let standalone = matches!(session.kind, picker::Kind::Standalone { .. });
            let blurred =
                standalone && session.focus_seen && !picker::has_focus(ui.ctx(), session.id);
            if session.document != snapshot.id
                || session.revision != snapshot.revision
                || (!standalone
                    && session
                        .scroll
                        .is_some_and(|scroll| scroll != geometry.scroll))
                || (standalone && session.selection != current.selection)
                || blurred
            {
                self.close(ui.ctx());
            }
        }
        self.pointer_events(
            ui,
            store,
            PaintedEditor {
                view,
                geometry,
                hovered,
            },
            &snapshot,
        )?;
        self.mouse_hover(
            ui,
            store,
            PaintedEditor {
                view,
                geometry,
                hovered,
            },
            &snapshot,
            now,
        )?;
        let Some(session) = &mut self.session else {
            return Ok(None);
        };
        session.shown = Some((ui.ctx().viewport_id(), ui.ctx().cumulative_pass_nr()));
        let anchor = if session.kind == picker::Kind::Hover {
            geometry
                .range_rects(session.range.clone())
                .into_iter()
                .next()
                .or_else(|| {
                    geometry
                        .color_swatches()
                        .into_iter()
                        .find(|(byte, _, _)| *byte == session.range.start)
                        .map(|(_, _, rect)| rect)
                })
                .or_else(|| geometry.caret_rect(session.range.start))
        } else {
            geometry.caret_rect(session.position)
        };
        let Some(anchor) = anchor else {
            session.rect = None;
            if session.kind == picker::Kind::Hover {
                self.close(ui.ctx());
            }
            return Ok(None);
        };
        let size = picker::size();
        let bounds = geometry.rect;
        let top = if anchor.top() - size.y >= bounds.top() {
            anchor.top() - size.y
        } else {
            anchor.bottom()
        };
        let position = pos2(
            anchor
                .left()
                .min(bounds.right() - size.x)
                .max(bounds.left()),
            top,
        );
        let provider = session.provider;
        let output = picker::show(
            ui.ctx(),
            picker::Anchor {
                id: session.id,
                position,
            },
            session.kind,
            colors,
            &mut session.model,
            &mut session.widget,
            &|color| presentations(provider, color),
        );
        session.rect = Some(output.rect);
        session.scroll.get_or_insert(geometry.scroll);
        session.keyboard_opened = false;
        session.focus_seen |= picker::has_focus(ui.ctx(), session.id);
        match session.kind {
            picker::Kind::Hover => Ok(output.flushed.then(|| ColorEdit {
                view,
                color: session.model.color(),
                close: false,
            })),
            picker::Kind::Standalone { .. } => {
                if output.flushed {
                    session.flushed = session.model.color();
                }
                if output.inserted {
                    return Ok(Some(ColorEdit {
                        view,
                        color: session.flushed,
                        close: true,
                    }));
                }
                if output.closed {
                    self.close(ui.ctx());
                }
                Ok(None)
            }
        }
    }
}

/// The color a picker chose while it painted, written into its editor's document by
/// [`State::apply`] once the pass finished painting.
pub(crate) struct ColorEdit {
    view: ViewId,
    color: PickerColor,
    close: bool,
}

pub(crate) struct PaintedEditor<'a> {
    pub view: ViewId,
    pub geometry: &'a EditorGeometry,
    pub hovered: bool,
}

#[cfg(test)]
#[path = "editor-colors-tests.rs"]
mod tests;
