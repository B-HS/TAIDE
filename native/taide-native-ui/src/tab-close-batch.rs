use std::collections::{HashMap, VecDeque};

use taide_model::{
    ids::TabId,
    layout::{Tab, TabKind},
};
use taide_native_editor::document::DocumentId;

use crate::close_dialog::CloseChoice;

pub struct Prepared {
    pub tab: Tab,
    pub discard: bool,
    pub approved: Option<(DocumentId, u64)>,
}

pub enum Task {
    Confirm(Tab),
    Prepare(Tab, CloseChoice),
    Close(Prepared),
}

enum Stage {
    Confirm,
    Prepare(CloseChoice),
    Close,
}

pub struct Batch {
    tabs: VecDeque<Tab>,
    dirty: VecDeque<Tab>,
    titles: Vec<String>,
    prepared: HashMap<TabId, Prepared>,
    preparing: Option<TabId>,
    stage: Stage,
    pub failure: Option<String>,
}

impl Batch {
    pub fn new(tabs: Vec<Tab>) -> Option<Self> {
        let tabs = tabs
            .into_iter()
            .filter(|tab| !tab.pinned)
            .collect::<VecDeque<_>>();
        if tabs.is_empty() {
            return None;
        }
        let dirty = tabs
            .iter()
            .filter(|tab| {
                tab.dirty && matches!(tab.kind, TabKind::File { .. } | TabKind::Untitled { .. })
            })
            .cloned()
            .collect::<VecDeque<_>>();
        let titles = dirty.iter().map(|tab| tab.title.clone()).collect();
        let stage = if dirty.is_empty() {
            Stage::Close
        } else {
            Stage::Confirm
        };
        Some(Self {
            tabs,
            dirty,
            titles,
            prepared: HashMap::new(),
            preparing: None,
            stage,
            failure: None,
        })
    }

    pub fn titles(&self) -> &[String] {
        &self.titles
    }

    pub fn is_preparing(&self) -> bool {
        matches!(self.stage, Stage::Prepare(_))
    }

    pub fn choose(&mut self, choice: CloseChoice) {
        self.stage = Stage::Prepare(choice);
    }

    pub fn prepared(&mut self, result: Prepared) {
        if let Some(original) = self.preparing.take() {
            self.prepared.insert(original, result);
        }
    }

    pub fn next_task(&mut self) -> Option<Task> {
        match self.stage {
            Stage::Confirm => return self.dirty.front().cloned().map(Task::Confirm),
            Stage::Prepare(choice) => {
                if self.preparing.is_some() {
                    return None;
                }
                if let Some(tab) = self.dirty.pop_front() {
                    self.preparing = Some(tab.id.clone());
                    return Some(Task::Prepare(tab, choice));
                }
                self.stage = Stage::Close;
            }
            Stage::Close => (),
        }
        let tab = self.tabs.pop_front()?;
        Some(Task::Close(self.prepared.remove(&tab.id).unwrap_or(
            Prepared {
                tab,
                discard: false,
                approved: None,
            },
        )))
    }
}
