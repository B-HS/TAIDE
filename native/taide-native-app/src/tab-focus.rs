use eframe::egui;
use taide_model::ids::{PaneId, TabId};

type ShownTab = (PaneId, TabId);

/// When the tab a window's focused pane shows takes the keyboard. A text editor or a terminal takes
/// it once each time it mounts there: after the pane showed another tab, or another pane was
/// focused, and after the same tab showed something else, such as a preview, a failed load or an
/// ended shell.
#[derive(Default)]
pub(crate) struct TabFocus {
    shown: Option<ShownTab>,
    is_awaited: bool,
    is_mounted: bool,
    is_late: bool,
}

impl TabFocus {
    /// Starts a pass with `shown` in the focused pane. The tab it replaced no longer holds the
    /// keyboard, so coming back to it mounts it anew. A tab whose own input the user pressed
    /// already holds the keyboard and keeps it.
    pub(crate) fn follow(&mut self, shown: Option<ShownTab>, holder: &mut Option<ShownTab>) {
        if self.shown == shown {
            return;
        }
        self.is_awaited = *holder != shown;
        if self.is_awaited {
            *holder = None;
        }
        self.shown = shown;
        self.is_late = false;
    }

    /// Records that the focused pane shows `tab`'s text editor or terminal and returns whether it
    /// takes the keyboard. It waits while something covers the window, which a closed dialog does
    /// until its exit transition ends. The first one to mount
    /// takes it from the pane that was focused before, whose terminal or find input still holds it,
    /// but one that mounts after its tab was shown leaves a text input outside the panes alone.
    pub(crate) fn mount(
        &mut self,
        ui: &egui::Ui,
        tab: ShownTab,
        holder: &mut Option<ShownTab>,
    ) -> bool {
        self.is_mounted = true;
        let is_held = holder
            .as_ref()
            .is_some_and(|held| !self.is_awaited || *held == tab);
        let is_covered =
            !ui.is_enabled() || !ui.memory(|memory| memory.allows_interaction(ui.layer_id()));
        if is_covered || is_held {
            return false;
        }
        if self.is_late && holder.is_none() && ui.ctx().text_edit_focused() {
            *holder = Some(tab);
            return false;
        }
        true
    }

    /// Ends the focused pane's tab content. One without a text editor or a terminal leaves the
    /// keyboard to the next that mounts.
    pub(crate) fn finish(&mut self, holder: &mut Option<ShownTab>) {
        let is_held = *holder == self.shown;
        if std::mem::take(&mut self.is_mounted) {
            self.is_awaited &= !is_held;
            return;
        }
        if is_held {
            *holder = None;
        }
        self.is_late = true;
    }
}
