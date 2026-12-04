use std::sync::Arc;

use taide_model::error::AppResult;
use taide_model::ids::ProjectId;
use taide_model::locale::ResolvedLocale;
use taide_model::project::{Project, ProjectRef};

use crate::keymap::catalog::{Overrides, welcome_shortcuts};
use crate::presentation;
use crate::shell::{WelcomeContent, WelcomeRecent, WelcomeShortcutRow};

pub const RECENT_DISPLAY_LIMIT: usize = 8;
pub const RECENT_MENU_LIMIT: usize = 10;
const LABEL_MAX_CODEPOINTS: usize = 4;

/// Original `resolveProjectDisplay(...).label`: a trimmed non-empty label capped in codepoints.
pub fn display_label(label: Option<&str>) -> Option<String> {
    let trimmed = label?.trim();
    (!trimmed.is_empty()).then(|| trimmed.chars().take(LABEL_MAX_CODEPOINTS).collect())
}

pub enum Recent<'a> {
    Loading,
    Failed,
    Loaded(&'a [Project]),
}

#[derive(Default)]
pub struct Shortcuts {
    cached: Option<(Option<String>, Arc<Vec<WelcomeShortcutRow>>)>,
}

impl Shortcuts {
    pub fn rows(
        &mut self,
        overrides: Option<&str>,
        locale: &ResolvedLocale,
        is_mac: bool,
    ) -> AppResult<Arc<Vec<WelcomeShortcutRow>>> {
        if let Some((source, rows)) = &self.cached
            && source.as_deref() == overrides
        {
            return Ok(rows.clone());
        }
        let rows: Arc<Vec<WelcomeShortcutRow>> = Arc::new(
            welcome_shortcuts(&Overrides::parse(overrides), is_mac)?
                .into_iter()
                .map(|shortcut| WelcomeShortcutRow {
                    description: presentation::message(locale, &shortcut.description_key, &[]),
                    label: shortcut.label,
                })
                .collect(),
        );
        self.cached = Some((overrides.map(str::to_owned), rows.clone()));
        Ok(rows)
    }
}

pub fn content(
    project: Option<&ProjectId>,
    recent: Recent<'_>,
    shortcuts: &[WelcomeShortcutRow],
) -> WelcomeContent {
    let recent = match recent {
        Recent::Loading => Some(Vec::new()),
        Recent::Failed => None,
        Recent::Loaded(projects) => Some(
            projects
                .iter()
                .filter(|candidate| Some(&candidate.id) != project)
                .take(RECENT_DISPLAY_LIMIT)
                .map(|candidate| WelcomeRecent {
                    id: candidate.id.clone(),
                    name: candidate.name.clone(),
                    root: candidate.root.clone(),
                    root_missing: candidate.root_missing,
                })
                .collect(),
        ),
    };
    WelcomeContent {
        recent,
        shortcuts: shortcuts.to_vec(),
    }
}

pub fn rail(open: &[ProjectRef], recent: Option<&[Project]>) -> Vec<WelcomeRecent> {
    let Some(projects) = recent else {
        return Vec::new();
    };
    projects
        .iter()
        .filter(|candidate| open.iter().all(|project| project.id != candidate.id))
        .take(RECENT_MENU_LIMIT)
        .map(|candidate| WelcomeRecent {
            id: candidate.id.clone(),
            name: display_label(candidate.display.label.as_deref())
                .unwrap_or_else(|| candidate.name.clone()),
            root: candidate.root.clone(),
            root_missing: candidate.root_missing,
        })
        .collect()
}
