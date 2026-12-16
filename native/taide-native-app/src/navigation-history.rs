use std::collections::{HashMap, HashSet, VecDeque};
use std::time::{Duration, Instant};

use eframe::egui::ViewportId;
use taide_model::ids::{ProjectId, TabId};
use taide_native_editor::document::DocumentId;

pub(crate) const HISTORY_LIMIT: usize = 50;
pub(crate) const SAME_FILE_LINE_DISTANCE: u32 = 10;
pub(crate) const MOVE_TTL: Duration = crate::editor_reveal::REVEAL_TTL;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Location {
    pub(crate) project: ProjectId,
    pub(crate) path: String,
    pub(crate) line: u32,
    pub(crate) column: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Cause {
    Jump,
    User,
    Edit,
    Settle,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Direction {
    Back,
    Forward,
}

#[derive(Clone, Debug)]
struct Move {
    target: Location,
    direction: Direction,
    deadline: Instant,
}

#[derive(Default)]
pub(crate) struct History {
    entries: VecDeque<Location>,
    current: usize,
    is_provisional: bool,
    moving: Option<Move>,
}

impl History {
    #[cfg(test)]
    pub(crate) fn entries(&self) -> impl Iterator<Item = &Location> {
        self.entries.iter()
    }

    #[cfg(test)]
    pub(crate) fn current(&self) -> Option<&Location> {
        self.entries.get(self.current)
    }

    pub(crate) fn is_moving_to(&self, target: &Location) -> bool {
        self.moving
            .as_ref()
            .is_some_and(|moving| &moving.target == target)
    }

    pub(crate) fn record(&mut self, location: Location, cause: Cause, now: Instant) {
        if let Some(moving) = &self.moving {
            if moving.deadline > now {
                if moving.target.is_same_file(&location)
                    && (cause == Cause::Jump || moving.target.line == location.line)
                {
                    self.moving = None;
                    self.entries[self.current] = location;
                }
                return;
            }
            self.moving = None;
        }
        let Some(current) = self.entries.get(self.current) else {
            return self.push(location, cause == Cause::Settle);
        };
        if !current.is_same_file(&location) {
            return self.push(location, cause == Cause::Settle);
        }
        let distance = current.line.abs_diff(location.line);
        let is_new = match cause {
            Cause::Jump => distance > 0 && !self.is_provisional,
            Cause::User => distance > SAME_FILE_LINE_DISTANCE,
            Cause::Edit | Cause::Settle => false,
        };
        if is_new {
            return self.push(location, false);
        }
        self.entries[self.current] = location;
        if cause != Cause::Settle {
            self.is_provisional = false;
        }
    }

    pub(crate) fn go(&mut self, direction: Direction, now: Instant) -> Option<Location> {
        let next = match direction {
            Direction::Back => self.current.checked_sub(1)?,
            Direction::Forward => self.current + 1,
        };
        let target = self.entries.get(next)?.clone();
        self.current = next;
        self.is_provisional = false;
        self.moving = Some(Move {
            target: target.clone(),
            direction,
            deadline: now + MOVE_TTL,
        });
        Some(target)
    }

    pub(crate) fn skip(&mut self, target: &Location, now: Instant) -> Option<Location> {
        if !self.is_moving_to(target) {
            return None;
        }
        let direction = self.moving.take()?.direction;
        self.entries.remove(self.current);
        if direction == Direction::Forward {
            self.current = self.current.saturating_sub(1);
        }
        self.go(direction, now)
    }

    pub(crate) fn cancel(&mut self, target: &Location) {
        if !self.is_moving_to(target) {
            return;
        }
        let Some(moving) = self.moving.take() else {
            return;
        };
        self.current = match moving.direction {
            Direction::Back => self.current + 1,
            Direction::Forward => self.current.saturating_sub(1),
        };
    }

    fn push(&mut self, location: Location, is_provisional: bool) {
        if let Some(current) = self.entries.get_mut(self.current)
            && current.is_same_line(&location)
        {
            *current = location;
            return;
        }
        self.entries.truncate(self.current + 1);
        self.entries.push_back(location);
        if self.entries.len() > HISTORY_LIMIT {
            self.entries.pop_front();
        }
        self.current = self.entries.len() - 1;
        self.is_provisional = is_provisional;
    }
}

impl Location {
    fn is_same_file(&self, other: &Self) -> bool {
        self.project == other.project && self.path == other.path
    }

    fn is_same_line(&self, other: &Self) -> bool {
        self.is_same_file(other) && self.line == other.line
    }
}

#[derive(Default)]
pub(crate) struct TabMarks(HashSet<TabId>);

impl TabMarks {
    pub(crate) fn note(&mut self, tab: &TabId) {
        self.0.insert(tab.clone());
    }

    pub(crate) fn take(&mut self, tab: &TabId) -> bool {
        self.0.remove(tab)
    }
}

pub(crate) struct Sample {
    pub(crate) location: Location,
    pub(crate) document: DocumentId,
    pub(crate) revision: u64,
    pub(crate) is_jump: bool,
    pub(crate) is_user: bool,
}

#[derive(Default)]
struct Window {
    history: History,
    document: Option<(DocumentId, u64)>,
}

#[derive(Default)]
pub(crate) struct Windows {
    windows: HashMap<ViewportId, Window>,
    pub(crate) jumps: TabMarks,
    pub(crate) commands: TabMarks,
}

impl Windows {
    pub(crate) fn observe(&mut self, viewport: ViewportId, sample: Sample, now: Instant) {
        let window = self.windows.entry(viewport).or_default();
        let cause = if sample.is_jump {
            Cause::Jump
        } else if window.document.is_some_and(|(document, revision)| {
            document == sample.document && revision != sample.revision
        }) {
            Cause::Edit
        } else if sample.is_user {
            Cause::User
        } else {
            Cause::Settle
        };
        window.document = Some((sample.document, sample.revision));
        window.history.record(sample.location, cause, now);
    }

    pub(crate) fn history(&mut self, viewport: ViewportId) -> &mut History {
        &mut self.windows.entry(viewport).or_default().history
    }

    #[cfg(test)]
    pub(crate) fn get(&self, viewport: ViewportId) -> Option<&History> {
        self.windows.get(&viewport).map(|window| &window.history)
    }

    pub(crate) fn get_mut(&mut self, viewport: ViewportId) -> Option<&mut History> {
        self.windows
            .get_mut(&viewport)
            .map(|window| &mut window.history)
    }

    pub(crate) fn forget(&mut self, viewport: ViewportId) {
        self.windows.remove(&viewport);
    }
}

#[cfg(test)]
#[path = "navigation-history-tests.rs"]
mod tests;
