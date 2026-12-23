use std::collections::HashMap;

use crate::shell::WindowScope;
use egui::{self, Id, Rect, Response, Sense, Ui, vec2};
use taide_model::{
    error::AppResult,
    ids::{ProjectId, ShellSlotId},
    layout::{PaneNode, ProjectLayout},
    locale::ResolvedLocale,
    project::ShellSlotTree,
};

use crate::navigation_icons::{Icon, PaintIcon};
use crate::symbol_outline::{Appearance, Panel};

pub trait SearchState {
    type Session;
    fn running(&self) -> Option<Self::Session>;
}

impl SearchState for () {
    type Session = ();

    fn running(&self) -> Option<Self::Session> {
        None
    }
}

const HEADER_HEIGHT: f32 = 36.0;
const BUTTON_SIZE: f32 = 24.0;
const ICON_SIZE: f32 = 16.0;
const PADDING: f32 = 8.0;
const GAP: f32 = 4.0;
const BUTTON_RADIUS: u8 = 4;
const BORDER_WIDTH: f32 = 1.0;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum View {
    #[default]
    Files,
    Search,
    Git,
    Outline,
}

const VIEWS: [View; 4] = [View::Files, View::Search, View::Git, View::Outline];
const SWITCH_LABEL: &str = "explorer.sidebarSwitchLabel";

impl View {
    pub fn label(self) -> &'static str {
        match self {
            Self::Files => "explorer.title",
            Self::Search => "search.title",
            Self::Git => "git.title",
            Self::Outline => "outline.title",
        }
    }

    fn icon(self) -> Icon {
        match self {
            Self::Files => Icon::FolderTree,
            Self::Search => Icon::Search,
            Self::Git => Icon::GitBranch,
            Self::Outline => Icon::ListTree,
        }
    }
}

pub struct Sidebar<S = (), R = ()> {
    project: ProjectId,
    pub view: View,
    pub outline: Panel,
    pub search: Option<S>,
    pub search_request: Option<R>,
    pub open_nonce: u64,
    composing: bool,
}

pub struct Views<S: SearchState = (), R = ()> {
    entries: HashMap<ShellSlotId, Sidebar<S, R>>,
    cancelled: Vec<S::Session>,
}

impl<S: SearchState, R> Default for Views<S, R> {
    fn default() -> Self {
        Self {
            entries: HashMap::new(),
            cancelled: Vec::new(),
        }
    }
}

impl<S, R> Default for Sidebar<S, R> {
    fn default() -> Self {
        Self::new(&ProjectId::new())
    }
}

impl<S: SearchState, R> Views<S, R> {
    pub fn reconcile(
        &mut self,
        tree: Option<&ShellSlotTree>,
        auxiliary: &HashMap<ShellSlotId, ProjectId>,
    ) {
        let cancelled = &mut self.cancelled;
        self.entries.retain(|slot, entry| {
            let project = tree
                .and_then(|tree| crate::snapshot::slot_project(tree, slot))
                .or_else(|| auxiliary.get(slot));
            cancelled.extend(match project {
                Some(project) => entry.follow(project),
                None => entry.running_search(),
            });
            project.is_some()
        });
    }

    pub fn entry(&mut self, project: &ProjectId, slot: &ShellSlotId) -> &mut Sidebar<S, R> {
        let entry = self
            .entries
            .entry(slot.clone())
            .or_insert_with(|| Sidebar::new(project));
        self.cancelled.extend(entry.follow(project));
        entry
    }

    pub fn get_mut(&mut self, slot: &ShellSlotId) -> Option<&mut Sidebar<S, R>> {
        self.entries.get_mut(slot)
    }

    pub fn search(&self, slot: &ShellSlotId) -> Option<&S> {
        self.entries.get(slot)?.search.as_ref()
    }

    pub fn search_request(&self, slot: &ShellSlotId) -> Option<&R> {
        self.entries.get(slot)?.search_request.as_ref()
    }

    /// Search runs of panels dropped with their sidebar, which the host should stop.
    pub fn take_cancelled(&mut self) -> Vec<S::Session> {
        std::mem::take(&mut self.cancelled)
    }

    /// The view the slot's sidebar shows; a slot that has not drawn one yet starts on Files.
    pub fn view(&self, slot: &ShellSlotId) -> View {
        self.entries
            .get(slot)
            .map_or_else(View::default, |entry| entry.view)
    }

    /// Takes the slot's sidebar out for a render inside the sidebar panel's error boundary;
    /// [`Views::put`] returns it. A sidebar that is never put back starts over as a new mount.
    pub fn take(&mut self, project: &ProjectId, slot: &ShellSlotId) -> Sidebar<S, R> {
        let mut sidebar = self
            .entries
            .remove(slot)
            .unwrap_or_else(|| Sidebar::new(project));
        self.cancelled.extend(sidebar.follow(project));
        sidebar
    }

    pub fn put(&mut self, slot: ShellSlotId, sidebar: Sidebar<S, R>) {
        self.entries.insert(slot, sidebar);
    }
}

pub fn window_tree<'a>(
    project: &ProjectId,
    layout: &'a ProjectLayout,
    scope: &WindowScope,
) -> Option<(&'a PaneNode, &'a taide_model::ids::PaneId)> {
    match scope {
        WindowScope::Main => Some((&layout.root, &layout.focused_pane)),
        WindowScope::Auxiliary {
            project: owner,
            slot,
        } if owner == project => layout
            .auxiliary_windows
            .iter()
            .find(|window| window.slot == *slot)
            .map(|window| (&window.root, &window.focused_pane)),
        WindowScope::Auxiliary { .. } => None,
    }
}

impl<S, R> Sidebar<S, R> {
    pub fn new(project: &ProjectId) -> Self {
        Self {
            project: project.clone(),
            view: View::Files,
            outline: Panel::default(),
            search: None,
            search_request: None,
            open_nonce: 0,
            composing: false,
        }
    }

    /// Shows the Search view with `request` replacing the previous one; the new nonce makes the
    /// panel apply its seed and replace flag and focus its query (`explorer-panel.tsx` 131-140).
    pub fn request_search(&mut self, request: R) {
        self.view = View::Search;
        self.search_request = Some(request);
        self.open_nonce += 1;
    }

    pub fn switch(
        &mut self,
        ui: &mut Ui,
        id: Id,
        locale: &ResolvedLocale,
        appearance: &Appearance,
        icons: &mut impl PaintIcon<Icon>,
    ) -> AppResult<Vec<(View, Response)>> {
        let ime_frame = ui.input(|input| {
            let mut ime_frame = false;
            for event in &input.events {
                if let egui::Event::Ime(event) = event {
                    ime_frame = true;
                    match event {
                        egui::ImeEvent::Preedit { text, .. } => self.composing = !text.is_empty(),
                        egui::ImeEvent::Commit(_) => self.composing = false,
                        _ => {}
                    }
                }
            }
            ime_frame
        });
        let width = ui.available_width();
        let item_spacing = std::mem::replace(&mut ui.spacing_mut().item_spacing.y, 0.0);
        let (rect, header) = ui.allocate_exact_size(vec2(width, HEADER_HEIGHT), Sense::hover());
        ui.spacing_mut().item_spacing.y = item_spacing;
        ui.ctx().accesskit_node_builder(header.id, |node| {
            node.set_role(egui::accesskit::Role::TabList);
            node.set_label(crate::presentation::message(locale, SWITCH_LABEL, &[]));
            node.set_bounds(egui::accesskit::Rect {
                x0: rect.left().into(),
                y0: rect.top().into(),
                x1: rect.right().into(),
                y1: rect.bottom().into(),
            });
        });
        ui.painter().rect_filled(rect, 0.0, appearance.sidebar);
        ui.painter().hline(
            rect.x_range(),
            rect.bottom() - BORDER_WIDTH / 2.0,
            egui::Stroke::new(BORDER_WIDTH, appearance.sidebar_border),
        );
        let responses = VIEWS
            .into_iter()
            .enumerate()
            .map(|(index, view)| {
                let button = Rect::from_center_size(
                    egui::pos2(
                        rect.left()
                            + PADDING
                            + BUTTON_SIZE / 2.0
                            + index as f32 * (BUTTON_SIZE + GAP),
                        rect.center().y,
                    ),
                    vec2(BUTTON_SIZE, BUTTON_SIZE),
                );
                let response = ui.interact(button, id.with(view.label()), Sense::click());
                if response.is_pointer_button_down_on() {
                    response.request_focus();
                }
                let activated = ui.is_enabled()
                    && !ime_frame
                    && !self.composing
                    && response.has_focus()
                    && ui.input_mut(|input| {
                        input.consume_key(egui::Modifiers::NONE, egui::Key::Enter)
                            || input.consume_key(egui::Modifiers::NONE, egui::Key::Space)
                    });
                if response.clicked_by(egui::PointerButton::Primary)
                    || (!ime_frame && !self.composing && response.clicked())
                    || activated
                {
                    self.view = view;
                    response.request_focus();
                }
                (view, response)
            })
            .collect::<Vec<_>>();
        for (view, response) in &responses {
            let button = response.rect;
            let active = self.view == *view;
            if active || response.hovered() {
                ui.painter().rect_filled(
                    button,
                    BUTTON_RADIUS,
                    if active {
                        appearance.selected
                    } else {
                        appearance.hover
                    },
                );
            }
            icons.paint(
                ui,
                Rect::from_center_size(button.center(), vec2(ICON_SIZE, ICON_SIZE)),
                view.icon(),
                if active {
                    appearance.foreground
                } else {
                    appearance.muted
                },
                0.0,
            )?;
            response.widget_info(|| {
                egui::WidgetInfo::labeled(
                    egui::WidgetType::Button,
                    ui.is_enabled(),
                    crate::presentation::message(locale, view.label(), &[]),
                )
            });
            ui.ctx().accesskit_node_builder(response.id, |node| {
                node.set_role(egui::accesskit::Role::Tab);
                node.set_selected(self.view == *view);
            });
        }
        Ok(responses)
    }
}

impl<S: SearchState, R> Sidebar<S, R> {
    /// The backend session of this sidebar's search panel while its run is still going.
    pub fn running_search(&self) -> Option<S::Session> {
        self.search.as_ref().and_then(SearchState::running)
    }

    /// Points the sidebar at the project its slot shows now. The view stays, as nothing above the
    /// original switcher remounts on a project change (`explorer-panel.tsx` 74-80); the search and
    /// the outline belong to the previous project and start over, returning the search still running.
    fn follow(&mut self, project: &ProjectId) -> Option<S::Session> {
        if self.project == *project {
            return None;
        }
        let running = self.running_search();
        *self = Self {
            view: self.view,
            open_nonce: self.open_nonce,
            composing: self.composing,
            ..Self::new(project)
        };
        running
    }
}

#[cfg(test)]
#[path = "symbol-sidebar-tests.rs"]
mod tests;
