use std::collections::HashMap;

use taide_model::ids::ProjectId;
use taide_native_editor::document::DocumentId;

#[derive(Clone, Debug, PartialEq, Eq)]
enum Draft {
    Kept { home: Option<ProjectId> },
    Held { is_retried_when_clean: bool },
}

#[derive(Default)]
pub(crate) struct DraftHomes {
    documents: HashMap<DocumentId, HashMap<ProjectId, Draft>>,
}

impl DraftHomes {
    pub(crate) fn keep(
        &mut self,
        document: DocumentId,
        project: &ProjectId,
        home: Option<ProjectId>,
    ) {
        self.set(document, project, Draft::Kept { home });
    }

    pub(crate) fn hold(&mut self, document: DocumentId, project: &ProjectId) {
        self.set(
            document,
            project,
            Draft::Held {
                is_retried_when_clean: true,
            },
        );
    }

    pub(crate) fn give_up(&mut self, document: DocumentId, project: &ProjectId) {
        self.set(
            document,
            project,
            Draft::Held {
                is_retried_when_clean: false,
            },
        );
    }

    fn set(&mut self, document: DocumentId, project: &ProjectId, draft: Draft) {
        self.documents
            .entry(document)
            .or_default()
            .insert(project.clone(), draft);
    }

    pub(crate) fn is_due(
        &self,
        document: DocumentId,
        project: &ProjectId,
        is_dirty: impl FnOnce() -> bool,
    ) -> bool {
        match self.draft(document, project) {
            None => true,
            Some(Draft::Kept { .. }) => false,
            Some(Draft::Held {
                is_retried_when_clean,
            }) => *is_retried_when_clean && !is_dirty(),
        }
    }

    pub(crate) fn has_project(&self, document: DocumentId, project: &ProjectId) -> bool {
        self.draft(document, project).is_some()
    }

    pub(crate) fn is_held(&self, document: DocumentId, project: &ProjectId) -> bool {
        matches!(self.draft(document, project), Some(Draft::Held { .. }))
    }

    fn draft(&self, document: DocumentId, project: &ProjectId) -> Option<&Draft> {
        self.documents.get(&document)?.get(project)
    }

    pub(crate) fn of(&self, document: DocumentId) -> Vec<ProjectId> {
        let mut homes = self
            .documents
            .get(&document)
            .into_iter()
            .flat_map(HashMap::values)
            .filter_map(|draft| match draft {
                Draft::Kept { home } => home.clone(),
                Draft::Held { .. } => None,
            })
            .collect::<Vec<_>>();
        homes.sort_unstable();
        homes.dedup();
        homes
    }

    pub(crate) fn forget_document(&mut self, document: DocumentId) {
        self.documents.remove(&document);
    }

    pub(crate) fn forget_tabs(&mut self, document: DocumentId, project: &ProjectId) {
        if let Some(drafts) = self.documents.get_mut(&document) {
            drafts.remove(project);
        }
    }

    pub(crate) fn forget_project(&mut self, project: &ProjectId) {
        for drafts in self.documents.values_mut() {
            drafts.retain(|owner, draft| {
                owner != project
                    && !matches!(draft, Draft::Kept { home } if home.as_ref() == Some(project))
            });
        }
    }
}
