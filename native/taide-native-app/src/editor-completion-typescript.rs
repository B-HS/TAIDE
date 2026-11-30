use std::collections::HashMap;

use taide_native_editor::document::EditorError;
use taide_native_editor::store::EditorStore;
use taide_native_editor::view::ViewId;
use tokio::sync::oneshot;
use uuid::Uuid;

use super::json::Pending;
use super::{Request, State};
use crate::editor_typescript::{Client, CompletionDetail, RESOLVE_OFFSET};

type Key = (u64, String);

/// The `resolveCompletionItem` results of one completion session, keyed by the offset and label
/// a built-in TypeScript item carries, like the resolve cache Monaco keeps on each item.
#[derive(Default)]
pub(super) struct Resolution {
    pending: HashMap<Key, oneshot::Receiver<Result<Option<CompletionDetail>, EditorError>>>,
    resolved: HashMap<Key, Option<CompletionDetail>>,
}

/// Starts the built-in TypeScript completion (`SuggestAdapter.provideCompletionItems`) for the
/// request when the service answers its document.
pub(super) fn spawn(request: &Request, client: &Client) -> Option<Pending> {
    let watched = request.clone();
    Some(Pending {
        token: request.token,
        provider: crate::editor_typescript::provider(),
        receiver: client.completions(
            &request.snapshot,
            request.position,
            request.word,
            move || watched.is_cancelled(),
        )?,
    })
}

pub(super) fn poll(resolution: &mut Resolution) -> bool {
    let mut changed = false;
    resolution
        .pending
        .retain(|key, receiver| match receiver.try_recv() {
            Ok(result) => {
                resolution
                    .resolved
                    .insert(key.clone(), result.ok().flatten());
                changed = true;
                false
            }
            Err(oneshot::error::TryRecvError::Empty) => true,
            Err(oneshot::error::TryRecvError::Closed) => false,
        });
    changed
}

#[cfg(test)]
impl State {
    pub(crate) fn typescript_detail(&self, view: ViewId, label: &str) -> Option<CompletionDetail> {
        self.entries
            .get(&view)?
            .resolution
            .resolved
            .iter()
            .find(|((_, name), _)| name == label)
            .and_then(|(_, detail)| detail.clone())
    }
}

impl State {
    /// The resolved detail and documentation of a built-in TypeScript candidate, asking the
    /// service once (`SuggestAdapter.resolveCompletionItem`) while the candidate is focused.
    pub(super) fn resolve_typescript(
        &mut self,
        store: &EditorStore,
        view: ViewId,
        token: Uuid,
        candidate: usize,
        client: Option<&Client>,
    ) -> Option<CompletionDetail> {
        self.request(store, view)?;
        let entry = self.entries.get_mut(&view)?;
        if entry.widget_token != token {
            return None;
        }
        let key = {
            let model = entry.model.as_ref()?.borrow();
            let item = &model.candidate(candidate)?.item;
            let offset = item.data.as_ref()?.get(RESOLVE_OFFSET)?.as_u64()?;
            (offset, item.label.clone())
        };
        if let Some(resolved) = entry.resolution.resolved.get(&key) {
            return resolved.clone();
        }
        if !entry.resolution.pending.contains_key(&key)
            && let Some(client) = client
        {
            let watched = entry.request.clone();
            if let Some(receiver) = client.completion_details(
                &entry.request.snapshot,
                usize::try_from(key.0).ok()?,
                key.1.clone(),
                move || watched.is_cancelled(),
            ) {
                entry.resolution.pending.insert(key, receiver);
            }
        }
        None
    }
}
