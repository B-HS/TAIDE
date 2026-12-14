use std::collections::{HashMap, HashSet, VecDeque};

use taide_model::ids::{ProjectId, TabId};
use taide_model::layout::{ProjectLayout, TabKind};
use taide_native_ui::command_palette_file_match::file_name;

pub const MAX_OVERRIDES: usize = 200;

pub use taide_native_ui::explorer::{
    OpenMode as Mode, PreviewKind, default_open_mode, preview_kind,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Surface {
    Editor,
    Preview(PreviewKind),
}

#[derive(Default)]
pub struct Registry {
    overrides: VecDeque<(String, Mode)>,
    observed: HashMap<ProjectId, (u32, HashMap<TabId, String>)>,
}

impl Registry {
    pub fn set(&mut self, path: String, mode: Mode) {
        self.forget(&path);
        if mode == default_open_mode(file_name(&path)) {
            return;
        }
        self.overrides.push_back((path, mode));
        if self.overrides.len() > MAX_OVERRIDES {
            self.overrides.pop_front();
        }
    }

    fn forget(&mut self, path: &str) {
        self.overrides.retain(|(existing, _)| existing != path);
    }

    fn chosen(&self, path: &str) -> Option<Mode> {
        self.overrides
            .iter()
            .find(|(existing, _)| existing == path)
            .map(|(_, mode)| *mode)
    }

    pub fn surface(&self, path: &str) -> Surface {
        let name = file_name(path);
        let Some(kind) = preview_kind(name) else {
            return Surface::Editor;
        };
        match self.chosen(path).unwrap_or_else(|| default_open_mode(name)) {
            Mode::Editor => Surface::Editor,
            Mode::Preview => Surface::Preview(kind),
        }
    }

    pub fn prune(&mut self, keep: &HashSet<String>) {
        self.overrides.retain(|(path, _)| keep.contains(path));
    }

    pub fn close_path(&mut self, path: &str, layout: &ProjectLayout) {
        let remains = taide_layout::service::all_roots(layout)
            .flat_map(crate::tabs::tabs_in)
            .any(|tab| matches!(&tab.kind, TabKind::File { path: file } if file == path));
        if !remains {
            self.forget(path);
        }
    }

    pub fn reconcile(&mut self, layouts: &HashMap<ProjectId, ProjectLayout>) {
        let project_closed = self
            .observed
            .keys()
            .any(|project| !layouts.contains_key(project));
        self.observed
            .retain(|project, _| layouts.contains_key(project));
        for (project, next) in layouts {
            if self
                .observed
                .get(project)
                .is_some_and(|(revision, _)| *revision >= next.revision)
            {
                continue;
            }
            let tabs = taide_layout::service::all_roots(next)
                .flat_map(crate::tabs::tabs_in)
                .filter_map(|tab| match &tab.kind {
                    TabKind::File { path } => Some((tab.id.clone(), path.clone())),
                    _ => None,
                })
                .collect::<HashMap<_, _>>();
            if let Some((_, previous)) = self.observed.get(project) {
                let moves = tabs
                    .iter()
                    .filter_map(|(id, to)| {
                        let from = previous.get(id).filter(|from| *from != to)?;
                        let mode = self.chosen(from)?;
                        Some((from.clone(), to.clone(), mode))
                    })
                    .collect::<Vec<_>>();
                for (from, to, mode) in moves {
                    self.forget(&from);
                    self.set(to, mode);
                }
            }
            if let Some((_, previous)) = self.observed.get(project) {
                let closed = previous
                    .iter()
                    .filter(|(id, path)| {
                        !tabs.contains_key(*id) && !tabs.values().any(|current| current == *path)
                    })
                    .map(|(_, path)| path.clone())
                    .collect::<HashSet<_>>();
                for path in closed {
                    self.forget(&path);
                }
            }
            self.observed.insert(project.clone(), (next.revision, tabs));
        }
        if project_closed {
            let keep = self
                .observed
                .values()
                .flat_map(|(_, tabs)| tabs.values().cloned())
                .collect();
            self.prune(&keep);
        }
    }
}
