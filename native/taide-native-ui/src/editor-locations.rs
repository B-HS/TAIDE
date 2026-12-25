use std::collections::HashSet;
use std::sync::Arc;

use egui::text::{LayoutJob, TextFormat, TextWrapping};
use egui::{
    Align2, Color32, Event, FontId, Id, InteractOptions, Key, PointerButton, Pos2, Rect, Sense,
    Stroke, StrokeKind, Ui, UiBuilder, Vec2, pos2, vec2,
};
use taide_native_editor::document::{DocumentId, EditorError};
use taide_native_editor::store::EditorStore;
use taide_native_editor::symbol_locations::{Command, Locations, Target};
use taide_native_editor::view::ViewId;

use crate::editor_surface::JoinedBoundary;
use crate::sash;

pub const DEFAULT_LINES: f32 = 18.0;
/// The [`crate::error_boundary::paint_point_at`] name inside the peek widget's paint, before its
/// preview editor.
#[cfg(any(test, feature = "inspection"))]
pub const PAINT_POINT: &str = "editor.peek";
/// The [`crate::error_boundary::paint_point_at`] name inside the definition link's paint, after
/// its underline.
#[cfg(any(test, feature = "inspection"))]
pub const LINK_PAINT_POINT: &str = "editor.definitionLink";
const DEFAULT_RATIO: f32 = 0.7;
const PREVIEW_MINIMUM_WIDTH: f32 = 200.0;
const TREE_MINIMUM_WIDTH: f32 = 100.0;
const ROW_HEIGHT: f32 = 23.0;
const HEADER_LINES: f32 = 1.2;
const BORDER_WIDTH: f32 = 1.0;
const TITLE_LEFT: f32 = 20.0;
const TEXT_SIZE: f32 = 13.0;
const DESCRIPTION_SIZE: f32 = 11.7;
const BASELINE_SAMPLE: &str = "x";
const DESCRIPTION_LEFT: f32 = DESCRIPTION_SIZE / 2.0;
const META_PADDING: f32 = TEXT_SIZE * 0.3;
const CLOSE_SIZE: f32 = 16.0;
const CLOSE_RIGHT: f32 = 2.0;
const CLOSE_ICON_CENTER: f32 = 11.0;
const MESSAGE_TOP: f32 = TEXT_SIZE * 3.0;
const ROW_TEXT_LEFT: f32 = 30.0;
const NESTED_TEXT_LEFT: f32 = 38.0;
const TWISTIE_CENTER: f32 = 19.0;
const TWISTIE_OPEN: char = '\u{eab4}';
const TWISTIE_CLOSED: char = '\u{eab6}';
const DARK_DESCRIPTION_OPACITY: f32 = 0.7;
const LIGHT_DESCRIPTION_OPACITY: f32 = 0.95;
const SELECTED_DESCRIPTION_OPACITY: f32 = 0.8;
const BADGE_RIGHT: f32 = 12.0;
const BADGE_TOP: f32 = 3.7;
const BADGE_SIZE: f32 = 18.0;
const BADGE_PADDING: f32 = 5.0;
const BADGE_RADIUS: u8 = 11;
const BADGE_TEXT_SIZE: f32 = 11.0;
const CONTEXT_UNITS: u32 = 8;
const MINIMUM_LINES: f32 = 5.0;
const MAXIMUM_LINES: f32 = 35.0;
const ICON_SIZE: f32 = 16.0;
const ARROW_RATIO: f32 = 1.0 / 3.0;
const CLOSE_ICON: char = '\u{ea76}';
const TREE_EVENT_FILTER: egui::EventFilter = egui::EventFilter {
    tab: false,
    horizontal_arrows: true,
    vertical_arrows: true,
    escape: true,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Focus {
    Body,
    Tree,
    Preview,
}

#[derive(Clone)]
pub struct Widget {
    pub token: String,
    pub position: usize,
    pub title: String,
    pub model: Arc<Locations>,
    pub selected: Option<usize>,
    pub focus: Option<(u64, Focus)>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Colors {
    pub border: Color32,
    pub background: Color32,
    pub heading_background: Color32,
    pub heading: Color32,
    pub detail: Color32,
    /// The text the title inherits from the editor (monaco `editor.foreground`).
    pub foreground: Color32,
    pub tree_background: Color32,
    pub selection_background: Color32,
    pub selection_foreground: Color32,
    /// A row or button under the pointer, and the selected row of a tree without focus.
    pub hover_background: Color32,
    pub focus: Color32,
    pub badge: Color32,
    pub badge_foreground: Color32,
    pub highlight: Color32,
    pub highlight_border: Color32,
    pub link: Color32,
}

pub trait Provider {
    fn definition_available(&self, _store: &EditorStore, _view: ViewId) -> bool {
        false
    }
    fn source_word(
        &self,
        _store: &EditorStore,
        _view: ViewId,
        _byte: usize,
    ) -> Option<std::ops::Range<usize>> {
        None
    }
    fn request_at(
        &mut self,
        _store: &mut EditorStore,
        _view: ViewId,
        _byte: usize,
        _mode: taide_native_editor::symbol_locations::Mode,
    ) -> Result<bool, EditorError> {
        Ok(false)
    }
    fn link_preview(
        &mut self,
        _store: &EditorStore,
        _view: ViewId,
        _byte: usize,
    ) -> Option<LinkPreview> {
        None
    }
    fn clear_link(&mut self, _view: ViewId) {}
    fn keyboard_link(&self, _store: &EditorStore, _view: ViewId) -> Option<(String, usize)> {
        None
    }
    fn preserve_focus(&mut self, _view: ViewId, _focus: Focus) {}
    fn clear_preview_chord(&mut self, _view: ViewId) {}
    fn preview_find_visible(&self, _view: ViewId) -> bool {
        false
    }
    fn preview_input_active(&self, _view: ViewId) -> bool {
        false
    }
    fn current(&mut self, store: &EditorStore, view: ViewId) -> Option<Widget>;
    fn execute(
        &mut self,
        store: &mut EditorStore,
        view: ViewId,
        command: Command,
    ) -> Result<bool, EditorError>;
    /// Shows the preview editor of `view`'s widget in `rect`. With `boundary` (the editor area
    /// boundary of the pass hosting the widget) the preview paints in it, as
    /// [`crate::editor_surface::NativeEditor::show_request_joined`] does, so a panic there fails
    /// the hosting editor's area.
    fn render_preview(
        &mut self,
        ui: &mut Ui,
        store: &mut EditorStore,
        view: ViewId,
        rect: Rect,
        focus: bool,
        boundary: Option<JoinedBoundary>,
    ) -> Result<Vec<Id>, EditorError>;
    fn preview_document(&self, store: &EditorStore, target: &Target) -> Option<DocumentId>;
    fn file_label(&self, target: &Target) -> String;
    fn file_description(&self, _target: &Target) -> String {
        String::new()
    }
    fn word_start(&self, store: &EditorStore, document: DocumentId, byte: usize) -> usize;
}

pub struct LinkPreview {
    pub bytes: std::ops::Range<usize>,
    pub text: String,
    pub code: Option<egui::text::LayoutJob>,
}

#[derive(Clone, PartialEq, Eq)]
enum Action {
    Command(Command),
    Group(usize),
}

#[derive(Clone)]
struct Hit {
    id: Id,
    rect: Rect,
    action: Action,
}

#[derive(Clone)]
struct Scene {
    document: DocumentId,
    revision: u64,
    token: String,
    rect: Rect,
    scroll: egui::Vec2,
    word_wrap: bool,
    folds: Vec<std::ops::Range<usize>>,
    tree: Id,
    preview: Vec<Id>,
    hits: Vec<Hit>,
}

#[derive(Clone)]
pub(crate) struct State {
    scene: Option<Scene>,
    pressed: Option<Id>,
    collapsed: HashSet<usize>,
    ratio: f32,
    lines: f32,
    is_resized: bool,
    resized_from: f32,
    scroll: f32,
    chord: bool,
    focus_preview: bool,
    selected: Option<usize>,
    applied_focus: Option<(u64, Focus)>,
    tree_focus: Option<Action>,
    painted_focus: Option<Action>,
}

#[derive(Default)]
pub(crate) struct Input {
    pub(crate) consumed: HashSet<usize>,
    pub(crate) release_at: Option<usize>,
}

pub(crate) struct InputOptions<'a> {
    pub(crate) rect: Rect,
    pub(crate) word_wrap: bool,
    pub(crate) widget: Option<&'a Widget>,
}

impl Default for State {
    fn default() -> Self {
        Self {
            scene: None,
            pressed: None,
            collapsed: HashSet::new(),
            ratio: DEFAULT_RATIO,
            lines: DEFAULT_LINES,
            is_resized: false,
            resized_from: DEFAULT_LINES,
            scroll: 0.0,
            chord: false,
            focus_preview: false,
            selected: None,
            applied_focus: None,
            tree_focus: None,
            painted_focus: None,
        }
    }
}

pub(crate) fn shortcut(event: &Event, composing: bool, visible: bool) -> Option<Command> {
    if composing || !visible {
        return None;
    }
    let Event::Key {
        key,
        pressed: true,
        modifiers,
        ..
    } = event
    else {
        return None;
    };
    if *key == Key::Escape && modifiers.is_none() {
        return Some(Command::Close);
    }
    if matches!(key, Key::F4 | Key::F12)
        && !modifiers.alt
        && !modifiers.command
        && !modifiers.ctrl
        && !modifiers.mac_cmd
    {
        return Some(if modifiers.shift {
            Command::Previous
        } else {
            Command::Next
        });
    }
    None
}

fn owns_event(context: &egui::Context, id: Id, index: usize) -> bool {
    let before = context.keyboard_focus_before_events() == Some(id);
    context.keyboard_input_route(id).map_or(before, |route| {
        route
            .0
            .get(index)
            .and_then(|entry| entry.0)
            .unwrap_or(before)
    })
}

fn preview_width(width: f32, ratio: f32) -> f32 {
    (width * ratio)
        .round()
        .min((width - TREE_MINIMUM_WIDTH).floor())
        .max(PREVIEW_MINIMUM_WIDTH)
}

impl State {
    pub(crate) fn height(&self, line_height: f32, viewport_height: f32) -> f32 {
        if self.is_resized {
            return self.lines * line_height;
        }
        let maximum = crate::editor_problems::maximum_lines(line_height, viewport_height);
        self.lines.min(maximum) * line_height
    }

    pub(crate) fn focus_ids(&self) -> Vec<Id> {
        self.scene.as_ref().map_or_else(Vec::new, |scene| {
            std::iter::once(scene.tree)
                .chain(scene.preview.iter().copied())
                .chain(scene.hits.iter().map(|hit| hit.id))
                .collect()
        })
    }

    pub(crate) fn clear(&mut self) {
        self.scene = None;
        self.pressed = None;
        self.collapsed.clear();
        self.is_resized = false;
        self.scroll = 0.0;
        self.chord = false;
        self.applied_focus = None;
        self.tree_focus = None;
        self.painted_focus = None;
    }

    pub(crate) fn input(
        &mut self,
        ui: &mut Ui,
        store: &mut EditorStore,
        view: ViewId,
        body: Id,
        InputOptions {
            rect,
            word_wrap,
            widget,
        }: InputOptions<'_>,
        provider: &mut Option<&mut dyn Provider>,
    ) -> Result<Input, EditorError> {
        let Some(widget) = widget else {
            self.clear();
            return Ok(Input::default());
        };
        let current = store.views().get(view).ok_or(EditorError::NotFound)?;
        let document = store.documents().snapshot(current.document)?;
        let valid = self.scene.as_ref().is_some_and(|scene| {
            scene.token == widget.token
                && scene.document == document.id
                && scene.revision == document.revision
                && scene.rect == rect
                && scene.scroll == vec2(current.scroll.x, current.scroll.y)
                && scene.word_wrap == word_wrap
                && scene.folds == current.folds
        });
        if !valid {
            self.pressed = None;
        }
        if !ui.is_enabled() {
            self.pressed = None;
            self.chord = false;
            return Ok(Input::default());
        }
        let ids = self.focus_ids();
        let raw = ui.input(|input| input.raw.events.clone());
        let mut next = 0;
        let mut tree_owned = false;
        let events = ui.input(|input| input.events.clone());
        let mut input = Input::default();
        let mut released = false;
        for event in events {
            let index = egui::Context::raw_event_index(&raw, &event, &mut next);
            let owns =
                !released && (tree_owned || ids.iter().any(|id| owns_event(ui.ctx(), *id, index)));
            let body_owns = released || owns_event(ui.ctx(), body, index);
            let preview_owned = !tree_owned
                && self.scene.as_ref().is_some_and(|scene| {
                    scene
                        .preview
                        .iter()
                        .any(|id| owns_event(ui.ctx(), *id, index))
                });
            if preview_owned
                && provider
                    .as_deref()
                    .is_some_and(|provider| provider.preview_input_active(view))
                && matches!(
                    event,
                    Event::Key { .. }
                        | Event::Text(_)
                        | Event::Paste(_)
                        | Event::Copy
                        | Event::Cut
                        | Event::Ime(_)
                )
            {
                continue;
            }
            let widget = provider
                .as_deref_mut()
                .and_then(|provider| provider.current(store, view))
                .unwrap_or_else(|| widget.clone());
            let composing = store
                .views()
                .get(view)
                .is_some_and(|view| view.composition.is_some());
            let close_key = owns
                && self.scene.as_ref().is_some_and(|scene| {
                    scene.hits.iter().any(|hit| {
                        matches!(hit.action, Action::Command(Command::Close))
                            && owns_event(ui.ctx(), hit.id, index)
                    })
                })
                && matches!(&event, Event::Key { key: Key::Enter | Key::Space, pressed: true, modifiers, .. } if modifiers.is_none());
            let find_escape = preview_owned
                && provider
                    .as_deref()
                    .is_some_and(|provider| provider.preview_find_visible(view))
                && matches!(
                    &event,
                    Event::Key {
                        key: Key::Escape,
                        pressed: true,
                        ..
                    }
                );
            if !find_escape
                && (owns || body_owns)
                && let Some(command) = shortcut(&event, composing, true)
                    .or_else(|| close_key.then_some(Command::Close))
            {
                if let Some(provider) = provider.as_deref_mut() {
                    if matches!(command, Command::Next | Command::Previous) {
                        provider.preserve_focus(
                            view,
                            if preview_owned {
                                Focus::Preview
                            } else if body_owns {
                                Focus::Body
                            } else {
                                Focus::Tree
                            },
                        );
                    }
                    provider.execute(store, view, command)?;
                    if matches!(command, Command::Next | Command::Previous)
                        && let Some(current) = provider.current(store, view)
                    {
                        self.tree_focus = current.selected.map(|index| {
                            Action::Command(Command::Select {
                                index,
                                focus_preview: false,
                            })
                        });
                        if let Some(selected) = current.selected
                            && let Some(group) = current
                                .model
                                .groups()
                                .iter()
                                .position(|group| group.references.contains(&selected))
                        {
                            self.collapsed.remove(&group);
                        }
                    }
                }
                if command == Command::Close {
                    ui.memory_mut(|memory| memory.request_focus(body));
                    self.clear();
                    input.release_at = Some(index);
                    released = true;
                    tree_owned = false;
                }
                input.consumed.insert(index);
                continue;
            }
            if owns
                && !composing
                && let Event::Key {
                    key,
                    pressed: true,
                    modifiers,
                    ..
                } = &event
            {
                if self.chord && *key == Key::F2 && modifiers.is_none() {
                    self.chord = false;
                    if let Some(provider) = provider.as_deref_mut() {
                        provider.clear_preview_chord(view);
                    }
                    let tree = self.scene.as_ref().map(|scene| scene.tree);
                    let in_tree =
                        tree_owned || tree.is_some_and(|id| owns_event(ui.ctx(), id, index));
                    if in_tree {
                        self.focus_preview = true;
                    } else if let Some(tree) = tree {
                        ui.memory_mut(|memory| {
                            memory.request_focus_with_filter(tree, TREE_EVENT_FILTER)
                        });
                        tree_owned = true;
                    }
                    input.consumed.insert(index);
                    continue;
                }
                self.chord =
                    *key == Key::K && modifiers.command && !modifiers.alt && !modifiers.shift;
                if self.chord && !preview_owned {
                    input.consumed.insert(index);
                    continue;
                }
                let in_tree = tree_owned
                    || self
                        .scene
                        .as_ref()
                        .is_some_and(|scene| owns_event(ui.ctx(), scene.tree, index));
                if in_tree {
                    if self.tree_focus.is_none() {
                        self.tree_focus = widget.selected.map(|index| {
                            Action::Command(Command::Select {
                                index,
                                focus_preview: false,
                            })
                        });
                    }
                    if modifiers.is_none()
                        && matches!(key, Key::ArrowDown | Key::ArrowUp | Key::Home | Key::End)
                    {
                        let mut rows = Vec::new();
                        for (group_index, group) in widget.model.groups().iter().enumerate() {
                            if widget.model.groups().len() > 1 {
                                rows.push(Action::Group(group_index));
                                if self.collapsed.contains(&group_index) {
                                    continue;
                                }
                            }
                            rows.extend(group.references.clone().map(|index| {
                                Action::Command(Command::Select {
                                    index,
                                    focus_preview: false,
                                })
                            }));
                        }
                        let current = rows
                            .iter()
                            .position(|row| Some(row) == self.tree_focus.as_ref())
                            .unwrap_or(0);
                        let next = match key {
                            Key::ArrowUp => current.saturating_sub(1),
                            Key::ArrowDown => (current + 1).min(rows.len().saturating_sub(1)),
                            Key::Home => 0,
                            _ => rows.len().saturating_sub(1),
                        };
                        self.tree_focus = rows.get(next).cloned();
                        if let Some(Action::Command(command)) = self.tree_focus
                            && let Some(provider) = provider.as_deref_mut()
                        {
                            provider.execute(store, view, command)?;
                        }
                        input.consumed.insert(index);
                        continue;
                    }
                    let command = match key {
                        Key::Enter
                            if modifiers.is_none()
                                && matches!(self.tree_focus, Some(Action::Group(_))) =>
                        {
                            if let Some(Action::Group(group)) = self.tree_focus
                                && !self.collapsed.remove(&group)
                            {
                                self.collapsed.insert(group);
                            }
                            None
                        }
                        Key::Enter if !modifiers.alt && !modifiers.shift => {
                            Some(if modifiers.command || modifiers.ctrl {
                                Command::OpenSelected { side: true }
                            } else {
                                Command::GotoSelected
                            })
                        }
                        Key::ArrowRight | Key::ArrowLeft if modifiers.is_none() => {
                            match self.tree_focus {
                                Some(Action::Group(group)) if *key == Key::ArrowLeft => {
                                    self.collapsed.insert(group);
                                }
                                Some(Action::Group(group)) => {
                                    if !self.collapsed.remove(&group)
                                        && let Some(group) = widget.model.groups().get(group)
                                    {
                                        let command = Command::Select {
                                            index: group.references.start,
                                            focus_preview: false,
                                        };
                                        self.tree_focus = Some(Action::Command(command));
                                        if let Some(provider) = provider.as_deref_mut() {
                                            provider.execute(store, view, command)?;
                                        }
                                    }
                                }
                                Some(Action::Command(Command::Select { index, .. }))
                                    if *key == Key::ArrowLeft
                                        && widget.model.groups().len() > 1 =>
                                {
                                    self.tree_focus = widget
                                        .model
                                        .groups()
                                        .iter()
                                        .position(|group| group.references.contains(&index))
                                        .map(Action::Group);
                                }
                                _ => {}
                            }
                            None
                        }
                        _ => None,
                    };
                    if let Some(command) = command
                        && let Some(provider) = provider.as_deref_mut()
                    {
                        provider.execute(store, view, command)?;
                    }
                    input.consumed.insert(index);
                    continue;
                }
            }
            if valid
                && let Event::PointerButton {
                    pos,
                    button: PointerButton::Primary,
                    pressed,
                    modifiers,
                    ..
                } = &event
            {
                let hit = self
                    .scene
                    .as_ref()
                    .and_then(|scene| {
                        scene.hits.iter().find(|hit| {
                            hit.rect.contains(*pos)
                                && ui.ctx().pointer_focus_preserving_trigger_at(index)
                                    == Some(hit.id)
                        })
                    })
                    .cloned();
                if *pressed {
                    self.pressed = hit.as_ref().map(|hit| hit.id);
                    if hit.is_some() {
                        tree_owned = true;
                    }
                } else if let Some(hit) = hit
                    && self.pressed.take() == Some(hit.id)
                {
                    match hit.action {
                        Action::Group(index) => {
                            self.tree_focus = Some(Action::Group(index));
                            if !self.collapsed.remove(&index) {
                                self.collapsed.insert(index);
                            }
                        }
                        Action::Command(command) => {
                            if matches!(command, Command::Select { .. }) {
                                self.tree_focus = Some(Action::Command(command));
                            }
                            if let Some(provider) = provider.as_deref_mut() {
                                let command = if matches!(command, Command::OpenSelected { .. }) {
                                    Command::OpenSelected {
                                        side: modifiers.command || modifiers.ctrl || modifiers.alt,
                                    }
                                } else {
                                    command
                                };
                                provider.execute(store, view, command)?;
                                if matches!(command, Command::Select { .. })
                                    && (modifiers.command
                                        || modifiers.ctrl
                                        || modifiers.alt
                                        || ui.input(|input| {
                                            input
                                                .pointer
                                                .button_double_clicked(PointerButton::Primary)
                                        }))
                                {
                                    provider.execute(
                                        store,
                                        view,
                                        if modifiers.command || modifiers.ctrl || modifiers.alt {
                                            Command::OpenSelected { side: true }
                                        } else {
                                            Command::GotoSelected
                                        },
                                    )?;
                                }
                            }
                            if command == Command::Close {
                                ui.memory_mut(|memory| memory.request_focus(body));
                                self.clear();
                                input.release_at = Some(index);
                                released = true;
                            }
                        }
                    }
                    tree_owned = !released;
                    if let Some(scene) = &self.scene {
                        ui.memory_mut(|memory| {
                            memory.request_focus_with_filter(scene.tree, TREE_EVENT_FILTER)
                        });
                    }
                    input.consumed.insert(index);
                    continue;
                }
            }
            if !released
                && owns
                && !preview_owned
                && matches!(event, Event::Text(_) | Event::Paste(_) | Event::Ime(_))
            {
                input.consumed.insert(index);
                continue;
            }
        }
        Ok(input)
    }

    /// Paints the widget and its preview editor, each part in `boundary` when there is one;
    /// `false` means a part did not finish there, so the caller ends its pass.
    pub(crate) fn paint(
        &mut self,
        ui: &mut Ui,
        store: &mut EditorStore,
        view: ViewId,
        provider: &mut dyn Provider,
        frame: Frame<'_>,
        boundary: Option<JoinedBoundary>,
    ) -> Result<bool, EditorError> {
        let mut ui = ui.new_child(
            UiBuilder::new()
                .id_salt(frame.id.with("location-widget"))
                .max_rect(frame.rect),
        );
        ui.set_clip_rect(frame.rect.intersect(frame.clip));
        let chrome = {
            let store: &EditorStore = store;
            let provider: &dyn Provider = provider;
            JoinedBoundary::join(boundary, &mut ui, |ui| {
                self.paint_chrome(ui, store, view, provider, &frame)
            })
        };
        let Some(chrome) = chrome else {
            return Ok(false);
        };
        let Some(area) = chrome? else {
            return Ok(true);
        };
        let preview = provider.render_preview(
            &mut ui,
            store,
            view,
            area.rect,
            std::mem::take(&mut self.focus_preview),
            boundary,
        )?;
        if boundary.is_some_and(|boundary| boundary.is_failed(ui.ctx())) {
            return Ok(false);
        }
        let store: &EditorStore = store;
        JoinedBoundary::join(boundary, &mut ui, |ui| {
            self.paint_tail(ui, store, view, &frame, area, preview)
        })
        .transpose()
        .map(|finished| finished.is_some())
    }

    fn paint_chrome(
        &mut self,
        ui: &mut Ui,
        store: &EditorStore,
        view: ViewId,
        provider: &dyn Provider,
        frame: &Frame<'_>,
    ) -> Result<Option<PreviewArea>, EditorError> {
        let fresh = self
            .scene
            .as_ref()
            .is_none_or(|scene| scene.token != frame.widget.token);
        if fresh {
            self.collapsed.clear();
            self.is_resized = false;
            self.scroll = 0.0;
            self.focus_preview = false;
            self.tree_focus = None;
        }
        let backdrop = ui.interact(
            frame.rect,
            frame.id.with("location-backdrop"),
            Sense::CLICK | Sense::DRAG,
        );
        ui.ctx()
            .register_pointer_preserves_keyboard_focus(backdrop.id);
        let colors = frame.colors;
        ui.painter().rect_filled(frame.rect, 0.0, colors.background);
        let arrow = frame.line_height * ARROW_RATIO;
        let anchor = frame
            .anchor_x
            .clamp(frame.rect.left() + arrow, frame.rect.right() - arrow);
        ui.painter()
            .with_clip_rect(frame.clip)
            .add(egui::epaint::Shape::convex_polygon(
                vec![
                    pos2(anchor, frame.rect.top() - arrow),
                    pos2(anchor - arrow, frame.rect.top()),
                    pos2(anchor + arrow, frame.rect.top()),
                ],
                colors.border,
                Stroke::NONE,
            ));
        let header = Rect::from_min_size(
            frame.rect.min + vec2(0.0, BORDER_WIDTH),
            vec2(
                frame.rect.width(),
                (frame.line_height * HEADER_LINES).ceil(),
            ),
        );
        ui.painter()
            .rect_filled(header, 0.0, colors.heading_background);
        for top in [
            frame.rect.top(),
            header.bottom(),
            frame.rect.bottom() - BORDER_WIDTH,
        ] {
            ui.painter().hline(
                frame.rect.x_range(),
                top + BORDER_WIDTH / 2.0,
                Stroke::new(BORDER_WIDTH, colors.border),
            );
        }
        let close = Rect::from_center_size(
            pos2(
                header.right() - CLOSE_RIGHT - CLOSE_SIZE / 2.0,
                header.center().y,
            ),
            Vec2::splat(CLOSE_SIZE),
        );
        let close_id = frame.id.with("location-close");
        let response = ui
            .interact(close, close_id, Sense::click())
            .on_hover_cursor(egui::CursorIcon::PointingHand);
        ui.ctx()
            .register_pointer_preserves_keyboard_focus(response.id);
        let mut hits = vec![Hit {
            id: close_id,
            rect: close.intersect(ui.clip_rect()),
            action: Action::Command(Command::Close),
        }];
        if response.hovered() {
            ui.painter()
                .rect_filled(close, 0.0, colors.hover_background);
        }
        let icon_font = FontId::new(ICON_SIZE, crate::font_families::codicons(ui));
        ui.painter().text(
            pos2(close.left() + CLOSE_ICON_CENTER, close.center().y),
            Align2::CENTER_CENTER,
            CLOSE_ICON,
            icon_font.clone(),
            colors.foreground,
        );
        let target = frame
            .widget
            .selected
            .and_then(|index| frame.widget.model.targets().get(index));
        let title_rect = Rect::from_min_max(header.min, pos2(close.left(), header.bottom()))
            .intersect(ui.clip_rect());
        let mut job = LayoutJob::default();
        if let Some(target) = target {
            append_file(
                &mut job,
                ui.painter(),
                provider,
                target,
                colors.heading,
                colors.detail,
            );
        }
        if !frame.widget.model.targets().is_empty() {
            let format = text_format(TEXT_SIZE, colors.foreground);
            job.append("-", META_PADDING, format.clone());
            job.append(
                &format!(
                    "{} ({})",
                    frame.widget.title,
                    frame.widget.model.targets().len()
                ),
                META_PADDING,
                format,
            );
        }
        let galley = ui.painter().layout_job(job);
        let title_left = header.left() + TITLE_LEFT;
        if target.is_some() {
            let title_id = frame.id.with("location-title");
            let title_hit = Rect::from_min_max(
                pos2(title_left, header.top()),
                pos2(title_left + galley.size().x, header.bottom()),
            )
            .intersect(title_rect);
            let title_response = ui
                .interact(title_hit, title_id, Sense::click())
                .on_hover_cursor(egui::CursorIcon::PointingHand);
            ui.ctx()
                .register_pointer_preserves_keyboard_focus(title_response.id);
            hits.push(Hit {
                id: title_id,
                rect: title_hit,
                action: Action::Command(Command::OpenSelected { side: false }),
            });
        }
        ui.painter().with_clip_rect(title_rect).galley(
            pos2(title_left, header.center().y - galley.size().y / 2.0),
            galley,
            colors.heading,
        );
        let body = Rect::from_min_max(
            pos2(frame.rect.left(), header.bottom() + BORDER_WIDTH),
            frame.rect.max - vec2(0.0, BORDER_WIDTH),
        );
        if frame.widget.model.targets().is_empty() {
            let tree = frame.id.with("location-tree");
            if fresh {
                ui.memory_mut(|memory| memory.request_focus(frame.id));
            }
            ui.painter().text(
                pos2(body.center().x, body.top() + MESSAGE_TOP),
                Align2::CENTER_TOP,
                "No results",
                FontId::proportional(TEXT_SIZE),
                colors.foreground,
            );
            let current = store.views().get(view).ok_or(EditorError::NotFound)?;
            let document = store.documents().snapshot(current.document)?;
            self.scene = Some(Scene {
                document: document.id,
                revision: document.revision,
                token: frame.widget.token.clone(),
                rect: frame.owner_rect,
                scroll: vec2(current.scroll.x, current.scroll.y),
                word_wrap: frame.word_wrap,
                folds: current.folds.clone(),
                tree,
                preview: Vec::new(),
                hits,
            });
            return Ok(None);
        }
        let sash_x = body.left() + preview_width(body.width(), self.ratio);
        let split = (body.width() > PREVIEW_MINIMUM_WIDTH + TREE_MINIMUM_WIDTH).then(|| Split {
            id: frame.id.with("location-sash"),
            rect: Rect::from_x_y_ranges(
                sash_x - sash::SIZE / 2.0..=sash_x + sash::SIZE / 2.0,
                body.y_range(),
            ),
        });
        if let Some(Split { id, rect }) = split {
            let response = ui.interact(rect, id, Sense::drag());
            if response.dragged()
                && let Some(pointer) = response.interact_pointer_pos()
            {
                let ratio = (pointer.x - body.left()) / body.width();
                self.ratio = preview_width(body.width(), ratio) / body.width();
                ui.ctx().request_repaint();
            }
            let preview = preview_width(body.width(), self.ratio);
            response.on_hover_and_drag_cursor(if preview <= PREVIEW_MINIMUM_WIDTH {
                egui::CursorIcon::ResizeEast
            } else if preview >= (body.width() - TREE_MINIMUM_WIDTH).floor() {
                egui::CursorIcon::ResizeWest
            } else if ui.ctx().os().is_mac() {
                egui::CursorIcon::ResizeColumn
            } else {
                egui::CursorIcon::ResizeHorizontal
            });
        }
        let preview_rect =
            Rect::from_min_max(body.min, pos2(sash_x.min(body.right()), body.bottom()));
        let tree_rect = Rect::from_min_max(pos2(sash_x.min(body.right()), body.top()), body.max);
        ui.painter()
            .rect_filled(tree_rect, 0.0, colors.tree_background);
        let tree = frame.id.with("location-tree");
        ui.interact(tree_rect, tree, Sense::click_and_drag());
        ui.ctx().register_pointer_keyboard_focus(tree);
        let is_on_sash = |pointer: Pos2| {
            height_sash(frame.rect).contains(pointer)
                || split
                    .as_ref()
                    .is_some_and(|split| split.rect.contains(pointer))
        };
        if fresh
            || backdrop.is_pointer_button_down_on()
                && ui.input(|input| {
                    input.pointer.any_pressed()
                        && !input.pointer.press_origin().is_some_and(is_on_sash)
                })
        {
            ui.memory_mut(|memory| memory.request_focus_with_filter(tree, TREE_EVENT_FILTER));
        }
        if fresh || self.applied_focus != frame.widget.focus {
            if let Some((_, focus)) = frame.widget.focus {
                match focus {
                    Focus::Body => ui.memory_mut(|memory| memory.request_focus(frame.id)),
                    Focus::Tree => ui.memory_mut(|memory| {
                        memory.request_focus_with_filter(tree, TREE_EVENT_FILTER)
                    }),
                    Focus::Preview => self.focus_preview = true,
                }
            }
            self.applied_focus = frame.widget.focus;
        }
        if ui.memory(|memory| memory.has_focus(tree)) {
            ui.memory_mut(|memory| memory.set_focus_lock_filter(tree, TREE_EVENT_FILTER));
        }
        if fresh || self.selected != frame.widget.selected {
            self.tree_focus = frame.widget.selected.map(|index| {
                Action::Command(Command::Select {
                    index,
                    focus_preview: false,
                })
            });
            if let Some(selected) = frame.widget.selected
                && let Some(group) = frame
                    .widget
                    .model
                    .groups()
                    .iter()
                    .position(|group| group.references.contains(&selected))
            {
                self.collapsed.remove(&group);
            }
        }
        let is_grouped = frame.widget.model.groups().len() > 1;
        let mut rows = Vec::new();
        for (group_index, group) in frame.widget.model.groups().iter().enumerate() {
            if is_grouped {
                let action = Action::Group(group_index);
                rows.push(TreeRow {
                    is_selected: self.tree_focus.as_ref() == Some(&action),
                    action,
                });
                if self.collapsed.contains(&group_index) {
                    continue;
                }
            }
            rows.extend(group.references.clone().map(|index| TreeRow {
                action: Action::Command(Command::Select {
                    index,
                    focus_preview: false,
                }),
                is_selected: !matches!(self.tree_focus, Some(Action::Group(_)))
                    && frame.widget.selected == Some(index),
            }));
        }
        if fresh || self.selected != frame.widget.selected || self.painted_focus != self.tree_focus
        {
            if let Some(index) = rows.iter().position(|row| row.is_selected) {
                let top = index as f32 * ROW_HEIGHT;
                if top < self.scroll {
                    self.scroll = top;
                }
                if top + ROW_HEIGHT > self.scroll + tree_rect.height() {
                    self.scroll = (top + ROW_HEIGHT - tree_rect.height()).max(0.0);
                }
            }
            self.selected = frame.widget.selected;
            self.painted_focus = self.tree_focus.clone();
        }
        if ui.input(|input| {
            input
                .pointer
                .hover_pos()
                .is_some_and(|pointer| tree_rect.contains(pointer))
        }) {
            self.scroll = (self.scroll - ui.input(|input| input.smooth_scroll_delta.y)).clamp(
                0.0,
                (rows.len() as f32 * ROW_HEIGHT - tree_rect.height()).max(0.0),
            );
        }
        let is_focused = ui.memory(|memory| memory.has_focus(tree));
        for (
            index,
            TreeRow {
                action,
                is_selected,
            },
        ) in rows.into_iter().enumerate()
        {
            let row = Rect::from_min_size(
                pos2(
                    tree_rect.left(),
                    tree_rect.top() + index as f32 * ROW_HEIGHT - self.scroll,
                ),
                vec2(tree_rect.width(), ROW_HEIGHT),
            );
            let shown = row.intersect(tree_rect).intersect(ui.clip_rect());
            if !shown.is_positive() {
                continue;
            }
            let id = frame.id.with(("location-row", index));
            let response = ui
                .interact(row.intersect(tree_rect), id, Sense::click())
                .on_hover_cursor(egui::CursorIcon::PointingHand);
            ui.ctx().register_pointer_preserves_keyboard_focus(id);
            let painter = ui.painter().with_clip_rect(shown);
            let background = match (is_selected, is_focused) {
                (true, true) => Some(colors.selection_background),
                (true, false) => Some(colors.hover_background),
                _ => response.hovered().then_some(colors.hover_background),
            };
            if let Some(background) = background {
                painter.rect_filled(row, 0.0, background);
            }
            if is_selected && is_focused {
                painter.rect_stroke(
                    row,
                    0.0,
                    Stroke::new(BORDER_WIDTH, colors.focus),
                    StrokeKind::Inside,
                );
            }
            let foreground = if background.is_some() {
                colors.selection_foreground
            } else {
                colors.detail
            };
            let mut right = row.right();
            let (job, left) = match &action {
                Action::Group(group) => {
                    let references = &frame.widget.model.groups()[*group].references;
                    painter.text(
                        pos2(row.left() + TWISTIE_CENTER, row.center().y),
                        Align2::CENTER_CENTER,
                        if self.collapsed.contains(group) {
                            TWISTIE_CLOSED
                        } else {
                            TWISTIE_OPEN
                        },
                        icon_font.clone(),
                        foreground,
                    );
                    right = paint_badge(&painter, row, references.len(), colors);
                    let name = if is_selected && is_focused {
                        colors.selection_foreground
                    } else {
                        colors.heading
                    };
                    let opacity = if is_selected {
                        SELECTED_DESCRIPTION_OPACITY
                    } else if ui.visuals().dark_mode {
                        DARK_DESCRIPTION_OPACITY
                    } else {
                        LIGHT_DESCRIPTION_OPACITY
                    };
                    let mut job = LayoutJob::default();
                    append_file(
                        &mut job,
                        &painter,
                        provider,
                        &frame.widget.model.targets()[references.start],
                        name,
                        name.gamma_multiply(opacity),
                    );
                    (job, ROW_TEXT_LEFT)
                }
                Action::Command(command) => {
                    let target = match command {
                        Command::Select { index, .. } => &frame.widget.model.targets()[*index],
                        _ => continue,
                    };
                    let left = if is_grouped {
                        NESTED_TEXT_LEFT
                    } else {
                        ROW_TEXT_LEFT
                    };
                    let job = reference_job(store, provider, target, foreground, colors);
                    (job, left)
                }
            };
            let left = row.left() + left;
            let job = LayoutJob {
                wrap: TextWrapping::truncate_at_width((right - left).max(0.0)),
                ..job
            };
            let galley = painter.layout_job(job);
            painter.galley(
                pos2(left, row.center().y - galley.size().y / 2.0),
                galley,
                foreground,
            );
            hits.push(Hit {
                id,
                rect: shown,
                action,
            });
            response.widget_info(|| {
                egui::WidgetInfo::labeled(
                    egui::WidgetType::SelectableLabel,
                    ui.is_enabled(),
                    "Reference",
                )
            });
        }
        #[cfg(any(test, feature = "inspection"))]
        crate::error_boundary::paint_point_at(ui.ctx(), PAINT_POINT);
        Ok(Some(PreviewArea {
            rect: preview_rect,
            split,
            tree,
            hits,
        }))
    }

    fn paint_tail(
        &mut self,
        ui: &mut Ui,
        store: &EditorStore,
        view: ViewId,
        frame: &Frame<'_>,
        area: PreviewArea,
        preview: Vec<Id>,
    ) -> Result<(), EditorError> {
        let split = area.split.map(|Split { id, rect }| {
            let options = InteractOptions { move_to_top: true };
            ui.interact_opt(rect, id, Sense::drag(), options)
        });
        let resize = ui
            .interact(
                height_sash(frame.rect),
                frame.id.with("location-height"),
                Sense::drag(),
            )
            .on_hover_and_drag_cursor(if ui.ctx().os().is_mac() {
                egui::CursorIcon::ResizeRow
            } else {
                egui::CursorIcon::ResizeVertical
            });
        if resize.drag_started() {
            self.resized_from = frame.rect.height() / frame.line_height;
        }
        if let Some(delta) = resize.total_drag_delta() {
            let lines = self.resized_from + (delta.y / frame.line_height).trunc();
            let is_changed = !self.is_resized || lines != self.lines;
            if is_changed && lines > MINIMUM_LINES && lines < MAXIMUM_LINES {
                self.lines = lines;
                self.is_resized = true;
                ui.ctx().request_repaint();
            }
        }
        if let Some(color) = frame.sash_color {
            for sash in split.iter().chain([&resize]) {
                sash::paint(ui.painter(), sash.rect, color, sash::opacity(sash));
            }
        }
        let current = store.views().get(view).ok_or(EditorError::NotFound)?;
        let document = store.documents().snapshot(current.document)?;
        self.scene = Some(Scene {
            document: document.id,
            revision: document.revision,
            token: frame.widget.token.clone(),
            rect: frame.owner_rect,
            scroll: vec2(current.scroll.x, current.scroll.y),
            word_wrap: frame.word_wrap,
            folds: current.folds.clone(),
            tree: area.tree,
            preview,
            hits: area.hits,
        });
        Ok(())
    }
}

fn height_sash(rect: Rect) -> Rect {
    Rect::from_min_max(pos2(rect.left(), rect.bottom() - sash::SIZE), rect.max)
}

struct TreeRow {
    action: Action,
    is_selected: bool,
}

fn text_format(size: f32, color: Color32) -> TextFormat {
    TextFormat {
        font_id: FontId::proportional(size),
        color,
        ..Default::default()
    }
}

fn description_line_height(painter: &egui::Painter) -> Option<f32> {
    let font_box = |size: f32| {
        let galley = painter.layout_no_wrap(
            BASELINE_SAMPLE.into(),
            FontId::proportional(size),
            Color32::PLACEHOLDER,
        );
        let glyph = galley.rows.first()?.glyphs.first()?;
        Some((glyph.font_ascent, glyph.font_height))
    };
    let (ascent, height) = font_box(TEXT_SIZE)?;
    let (description_ascent, _) = font_box(DESCRIPTION_SIZE)?;
    Some(height - ascent + description_ascent)
}

fn append_file(
    job: &mut LayoutJob,
    painter: &egui::Painter,
    provider: &dyn Provider,
    target: &Target,
    name: Color32,
    description: Color32,
) {
    job.append(
        &provider.file_label(target),
        0.0,
        text_format(TEXT_SIZE, name),
    );
    let folder = provider.file_description(target);
    if !folder.is_empty() {
        job.append(
            &folder,
            DESCRIPTION_LEFT,
            TextFormat {
                line_height: description_line_height(painter),
                ..text_format(DESCRIPTION_SIZE, description)
            },
        );
    }
}

fn paint_badge(painter: &egui::Painter, row: Rect, count: usize, colors: Colors) -> f32 {
    let text = painter.layout_no_wrap(
        count.to_string(),
        FontId::proportional(BADGE_TEXT_SIZE),
        colors.badge_foreground,
    );
    let width = (text.size().x + BADGE_PADDING * 2.0).max(BADGE_SIZE);
    let badge = Rect::from_min_size(
        pos2(row.right() - BADGE_RIGHT - width, row.top() + BADGE_TOP),
        vec2(width, BADGE_SIZE),
    );
    painter.rect_filled(badge, BADGE_RADIUS, colors.badge);
    painter.galley(
        badge.center() - text.size() / 2.0,
        text,
        colors.badge_foreground,
    );
    badge.left()
}

fn reference_job(
    store: &EditorStore,
    provider: &dyn Provider,
    target: &Target,
    foreground: Color32,
    colors: Colors,
) -> LayoutJob {
    let format = text_format(TEXT_SIZE, foreground);
    let preview = provider
        .preview_document(store, target)
        .and_then(|document| {
            let snapshot = store.documents().snapshot(document).ok()?;
            taide_native_editor::symbol_locations::preview(
                &snapshot,
                target.selection,
                CONTEXT_UNITS,
                |byte| provider.word_start(store, document, byte),
            )
            .ok()
        })
        .map(|preview| collapse_white_space(&preview.text, preview.highlight))
        .filter(|(text, _)| !text.is_empty());
    let mut job = LayoutJob::default();
    let Some((text, highlight)) = preview else {
        let text = format!(
            "{}:{}:{}",
            provider.file_label(target),
            u64::from(target.selection.start.line) + 1,
            u64::from(target.selection.start.character) + 1
        );
        job.append(&text, 0.0, format);
        return job;
    };
    job.append(&text[..highlight.start], 0.0, format.clone());
    job.append(
        &text[highlight.clone()],
        0.0,
        TextFormat {
            color: colors.heading,
            background: colors.highlight,
            ..format.clone()
        },
    );
    job.append(&text[highlight.end..], 0.0, format);
    job
}

fn collapse_white_space(
    text: &str,
    highlight: std::ops::Range<usize>,
) -> (String, std::ops::Range<usize>) {
    let mut collapsed = String::with_capacity(text.len());
    let mut start = 0;
    let mut end = 0;
    for (index, character) in text.char_indices() {
        if index <= highlight.start {
            start = collapsed.len();
        }
        if index <= highlight.end {
            end = collapsed.len();
        }
        if !matches!(character, ' ' | '\t' | '\n' | '\r') {
            collapsed.push(character);
        } else if !collapsed.is_empty() && !collapsed.ends_with(' ') {
            collapsed.push(' ');
        }
    }
    if highlight.start >= text.len() {
        start = collapsed.len();
    }
    if highlight.end >= text.len() {
        end = collapsed.len();
    }
    collapsed.truncate(collapsed.trim_end_matches(' ').len());
    let start = start.min(collapsed.len());
    let end = end.clamp(start, collapsed.len());
    (collapsed, start..end)
}

#[derive(Clone, Copy)]
struct Split {
    id: Id,
    rect: Rect,
}

struct PreviewArea {
    rect: Rect,
    split: Option<Split>,
    tree: Id,
    hits: Vec<Hit>,
}

pub(crate) struct Frame<'a> {
    pub(crate) id: Id,
    pub(crate) widget: &'a Widget,
    pub(crate) rect: Rect,
    pub(crate) owner_rect: Rect,
    pub(crate) anchor_x: f32,
    pub(crate) word_wrap: bool,
    pub(crate) clip: Rect,
    pub(crate) line_height: f32,
    pub(crate) colors: Colors,
    pub(crate) sash_color: Option<Color32>,
}
