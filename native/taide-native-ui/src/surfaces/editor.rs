use egui::{Color32, Rect, Ui};
use taide_model::ids::{PaneId, ProjectId, ShellSlotId};
use taide_model::layout::{PaneNode, Tab};

use crate::commands::ShellIntent;
use crate::error_boundary::FallbackColors;

/// The editor area error boundary of one pane (`project-shell.tsx` 155-159,
/// `auxiliary-window-shell.tsx` 137-141), in the main window and in auxiliary windows alike.
#[derive(Clone, Copy)]
pub struct EditorArea {
    /// The boundary's instance, one per pane.
    pub instance: egui::Id,
    pub colors: FallbackColors,
}

pub trait EditorSurfaces {
    fn problems_open(&self, slot: &ShellSlotId) -> bool;
    /// Paints the slot's problems panel inside the project's editor area boundary; what it asks
    /// for waits for [`Self::finish_editor_area`].
    fn problems_panel(&mut self, ui: &mut Ui, project: &ProjectId, slot: &ShellSlotId);
    /// The project's editor area (`project-shell.tsx` 156, `auxiliary-window-shell.tsx` 138: tab
    /// bars, pane tree, tab contents and problems panel) of a shell slot, or of an auxiliary window
    /// when `slot` is `None`, painted without a panic: applies what its problems panel asked for.
    fn finish_editor_area(&mut self, _project: &ProjectId, _slot: Option<&ShellSlotId>) {}
    /// The editor area's paint panicked: what its problems panel asked for is dropped, and the
    /// widgets under `root` (the problems panel's filters, every pane's editor widgets and tab
    /// content view state) start over like the remount after the original boundary's retry.
    fn discard_editor_area(
        &mut self,
        _context: &egui::Context,
        _project: &ProjectId,
        _slot: Option<&ShellSlotId>,
        _root: &PaneNode,
    ) {
    }
    /// Starts the pane's [`Self::tab_content`] for `area`. A text editor there applies its
    /// keyboard, IME and command edits before the boundary and only paints inside it.
    fn begin_editor_region(&mut self, project: &ProjectId, pane: &PaneId, area: EditorArea);
    fn tab_content(
        &mut self,
        ui: &mut Ui,
        project: &ProjectId,
        pane: &PaneId,
        tab: &Tab,
        intents: &mut Vec<ShellIntent>,
    );
    /// The pane's tab content finished without a panic inside its editor area boundary.
    fn finish_editor_region(&mut self, project: &ProjectId, pane: &PaneId);
    /// The pane's editor paint stage panicked: what it would apply after the boundary is gone,
    /// and the editor widgets the pane shows start over like the remount after the original
    /// boundary's retry, while documents keep the edits applied before the boundary.
    fn discard_editor_region(&mut self, project: &ProjectId, pane: &PaneId);
    /// Paints the tab's kind icon; `agent_color` is the activity color of the agent detected in a
    /// terminal tab, which then shows the agent glyph instead (`pane-tab-bar.tsx` `getTabIcon`).
    fn tab_icon(
        &mut self,
        ui: &Ui,
        rect: Rect,
        tab: &Tab,
        agent_color: Option<Color32>,
        title_color: Color32,
    );
}
