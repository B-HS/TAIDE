use std::collections::{HashMap, HashSet};
use std::time::{Duration, Instant};

use eframe::egui::{self, Color32, Rect, Stroke, Ui};
use taide_model::error::AppResult;
use taide_model::ids::{ProjectId, TabId};
use taide_model::theme::ResolvedTheme;
use taide_native_editor::diff_refine::RangeMapping;
use taide_native_ui::diff_view::Hunk;
use taide_native_ui::ui_button::{self, Size, Spec, Variant};
use taide_native_ui::ui_tokens::Tokens;

use crate::presentation;

pub(crate) const RECOMPUTE_DELAY: Duration = Duration::from_millis(200);
pub(crate) const FALLBACK_LANGUAGE_ID: &str = "plaintext";
pub(crate) const BAR_HEIGHT: f32 = 32.0;
const BAR_PADDING: f32 = 8.0;
const BUTTON_GAP: f32 = 8.0;

/// An IDE diff request or close-tab notice the shell's provider inbox recorded off the UI thread
/// (`ide-sync-provider.tsx` `ideDiffRequested`/`ideCloseTabRequested`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Event {
    Requested {
        request_id: String,
        project: ProjectId,
        path: String,
        contents: String,
        title: String,
    },
    Closed(String),
}

/// The revisions of a Claude diff's original and modified documents.
pub(crate) type Revisions = (u64, u64);

#[derive(Default)]
struct Lines {
    hunks: Vec<Hunk>,
    inner: Vec<RangeMapping>,
    answered: Option<Revisions>,
    computed: Option<Revisions>,
    wanted: Option<(Revisions, Instant)>,
    in_flight: Option<Revisions>,
}

struct Pending {
    contents: String,
    shown_in: Option<TabId>,
}

/// `claude-diff-registry.ts` plus the panes' resolving flags and line diffs: one registry for the
/// whole app, like the original's main-window provider.
#[derive(Default)]
pub(crate) struct State {
    pending: HashMap<String, Pending>,
    resolving: HashSet<String>,
    lines: HashMap<TabId, Lines>,
}

impl State {
    pub(crate) fn insert(&mut self, request_id: String, contents: String) {
        self.pending.insert(
            request_id,
            Pending {
                contents,
                shown_in: None,
            },
        );
    }

    pub(crate) fn remove(&mut self, request_id: &str) {
        self.pending.remove(request_id);
    }

    /// The requested text (`getPendingClaudeDiff(requestId)?.newContents ?? ''`).
    pub(crate) fn contents(&self, request_id: &str) -> &str {
        self.pending
            .get(request_id)
            .map_or("", |pending| pending.contents.as_str())
    }

    pub(crate) fn is_resolving(&self, request_id: &str) -> bool {
        self.resolving.contains(request_id)
    }

    /// Starts resolving; `false` when that request is already resolving (`if (isResolving) return`).
    pub(crate) fn begin_resolve(&mut self, request_id: &str) -> bool {
        self.resolving.insert(request_id.to_owned())
    }

    pub(crate) fn finish_resolve(&mut self, request_id: &str) {
        self.resolving.remove(request_id);
    }

    pub(crate) fn hunks(&self, tab: &TabId) -> &[Hunk] {
        self.lines
            .get(tab)
            .map_or(&[], |lines| lines.hunks.as_slice())
    }

    pub(crate) fn inner(&self, tab: &TabId) -> &[RangeMapping] {
        self.lines
            .get(tab)
            .map_or(&[], |lines| lines.inner.as_slice())
    }

    /// Records a drawn pane and schedules its line diff: the first one at once, later ones
    /// [`RECOMPUTE_DELAY`] after the last change (`diffEditorViewModel.js` `RunOnceScheduler`).
    pub(crate) fn shown(
        &mut self,
        request_id: &str,
        tab: TabId,
        revisions: Revisions,
        now: Instant,
    ) {
        if let Some(pending) = self.pending.get_mut(request_id) {
            pending.shown_in = Some(tab.clone());
        }
        let lines = self.lines.entry(tab).or_default();
        if lines.computed == Some(revisions)
            || lines.in_flight == Some(revisions)
            || lines.wanted.is_some_and(|(wanted, _)| wanted == revisions)
        {
            return;
        }
        let due = if lines.computed.is_none() && lines.in_flight.is_none() {
            now
        } else {
            now + RECOMPUTE_DELAY
        };
        lines.wanted = Some((revisions, due));
    }

    /// The line diffs due now, marked in flight.
    pub(crate) fn due(&mut self, now: Instant) -> Vec<(TabId, Revisions)> {
        let mut due = Vec::new();
        for (tab, lines) in &mut self.lines {
            if lines.in_flight.is_some() {
                continue;
            }
            if let Some((revisions, at)) = lines.wanted
                && at <= now
            {
                lines.wanted = None;
                lines.in_flight = Some(revisions);
                due.push((tab.clone(), revisions));
            }
        }
        due
    }

    pub(crate) fn next_due(&self, now: Instant) -> Option<Duration> {
        self.lines
            .values()
            .filter(|lines| lines.in_flight.is_none())
            .filter_map(|lines| {
                lines
                    .wanted
                    .map(|(_, at)| at.saturating_duration_since(now))
            })
            .min()
    }

    /// Drops a request that could not be sent so the next frame asks again.
    pub(crate) fn cancel(&mut self, tab: &TabId) {
        if let Some(lines) = self.lines.get_mut(tab) {
            lines.in_flight = None;
        }
    }

    /// Keeps an answer only while the documents still hold the texts it was computed for.
    pub(crate) fn finish(
        &mut self,
        tab: &TabId,
        revisions: Revisions,
        result: AppResult<crate::application::domains::git::LineDiff>,
        current: Option<Revisions>,
    ) {
        let Some(lines) = self.lines.get_mut(tab) else {
            return;
        };
        if lines.in_flight == Some(revisions) {
            lines.in_flight = None;
        }
        if current != Some(revisions) {
            return;
        }
        lines.computed = Some(revisions);
        if let Ok((hunks, inner)) = result {
            lines.hunks = hunks;
            lines.inner = inner;
            lines.answered = Some(revisions);
        }
    }

    /// Whether the tab's hunks were computed for exactly these document revisions (monaco
    /// `isDiffUpToDate`), so a revert press built on them may apply.
    pub(crate) fn is_current(&self, tab: &TabId, revisions: Revisions) -> bool {
        self.lines
            .get(tab)
            .is_some_and(|lines| lines.answered == Some(revisions))
    }

    pub(crate) fn reconnect(&mut self) {
        self.resolving.clear();
        for lines in self.lines.values_mut() {
            lines.in_flight = None;
        }
    }

    /// Ends a frame: forgets panes that did not draw, and requests whose drawn tab is gone from
    /// every window (`takePendingClaudeDiffIfUnresolved` on unmount).
    pub(crate) fn retain(&mut self, shown: &HashSet<TabId>, open: &HashSet<TabId>) {
        self.lines.retain(|tab, _| shown.contains(tab));
        self.pending.retain(|_, pending| {
            pending
                .shown_in
                .as_ref()
                .is_none_or(|tab| open.contains(tab))
        });
    }
}

/// The accept/reject bar's colors (`claude-diff-pane.tsx` bar): its background and bottom border,
/// and the `currentColor` its `xs` outline button inherits.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Appearance {
    background: Color32,
    border: Color32,
    foreground: Color32,
}

impl Appearance {
    pub(crate) fn new(theme: &ResolvedTheme) -> AppResult<Self> {
        let color = |key| presentation::color(theme, key);
        Ok(Self {
            background: color("editor.background")?,
            border: color("app.border")?,
            foreground: color("app.foreground")?,
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Choice {
    Reject,
    Accept,
}

/// Draws the 32px bar above the diff with Reject (outline) then Accept (default) at its right end,
/// both disabled while resolving; returns the clicked one.
pub(crate) fn bar(
    ui: &mut Ui,
    rect: Rect,
    appearance: Appearance,
    labels: [&str; 2],
    is_resolving: bool,
) -> Option<Choice> {
    let painter = ui.painter_at(rect);
    painter.rect_filled(rect, 0.0, appearance.background);
    painter.hline(
        rect.x_range(),
        rect.bottom() - 0.5,
        Stroke::new(1.0, appearance.border),
    );
    let base = ui.id();
    let tokens = Tokens::resolve(ui.ctx());
    let mut row = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(rect.shrink2(egui::vec2(BAR_PADDING, 0.0)))
            .layout(egui::Layout::right_to_left(egui::Align::Center)),
    );
    row.spacing_mut().item_spacing.x = BUTTON_GAP;
    let mut clicked = None;
    for (choice, label, variant) in [
        (Choice::Accept, labels[1], Variant::Default),
        (Choice::Reject, labels[0], Variant::Outline),
    ] {
        let id = base.with(("taide-claude-diff-choice", label));
        let spec = Spec::new(label, variant, Size::Xs)
            .enabled(!is_resolving)
            .color(Some(appearance.foreground));
        let response = ui_button::show_with_id(&mut row, id, label, spec, &tokens)
            .on_hover_cursor(egui::CursorIcon::Default);
        if response.clicked() {
            clicked = Some(choice);
        }
    }
    clicked
}

#[cfg(test)]
#[path = "git-claude-diff-tests.rs"]
mod tests;
