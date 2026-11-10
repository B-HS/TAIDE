use std::collections::{HashMap, HashSet};
use std::sync::Arc;
use std::time::{Duration, Instant};

use taide_lsp::native::Failure;
use taide_lsp::native::feature::SemanticTokensEdit;
use taide_model::file::FileSizeTier;
use taide_model::ids::ProjectId;
use taide_native_editor::document::{DocumentId, DocumentKey, DocumentSnapshot};
use taide_native_editor::line_tokens::TokenStyle;
use taide_native_editor::semantic_tokens::{
    DeltaEdit, Layer, Limits, Overlay, TARGET_COUNT, Target, apply_delta, decode,
};
use taide_native_editor::store::EditorStore;
use tokio::sync::watch;

use crate::editor_symbols::ProviderIdentity;

const REQUEST_DELAY: Duration = Duration::from_millis(300);
const LIMITS: Limits = Limits {
    max_tokens: 1_000_000,
};

pub(crate) type Styles = (u64, Arc<[TokenStyle; TARGET_COUNT]>);

#[derive(Clone)]
pub struct Request {
    pub(crate) project: ProjectId,
    pub(crate) snapshot: DocumentSnapshot,
    pub(crate) previous: Option<(ProviderIdentity, String)>,
    pub(crate) serial: u64,
    pub(crate) cancelled: watch::Receiver<bool>,
}

impl Request {
    pub(crate) fn is_cancelled(&self) -> bool {
        *self.cancelled.borrow() || self.cancelled.has_changed().is_err()
    }
}

pub enum Data {
    Full(Vec<u32>),
    Delta(Vec<SemanticTokensEdit>),
}

pub struct Payload {
    pub(crate) legend: Vec<Option<Target>>,
    pub(crate) data: Data,
    pub(crate) result_id: Option<String>,
}

pub struct Response {
    pub(crate) results: Vec<(ProviderIdentity, Result<Option<Payload>, Failure>)>,
}

struct InFlight {
    serial: u64,
    revision: u64,
    cancel: watch::Sender<bool>,
}

impl Drop for InFlight {
    fn drop(&mut self) {
        self.cancel.send_replace(true);
    }
}

struct Cache {
    provider: ProviderIdentity,
    result_id: String,
    data: Vec<u32>,
}

struct Entry {
    project: ProjectId,
    language: String,
    providers: HashSet<ProviderIdentity>,
    layer: Option<Arc<Layer>>,
    cache: Option<Cache>,
    in_flight: Option<InFlight>,
    refreshed_during_request: bool,
    observed_revision: u64,
    due: Option<Instant>,
}

impl Entry {
    fn clear(&mut self) {
        self.layer = None;
        self.cache = None;
    }
}

#[derive(Default)]
pub(crate) struct State {
    entries: HashMap<DocumentId, Entry>,
    attached: HashMap<DocumentId, ProjectId>,
    styles: Option<Styles>,
    serial: u64,
}

pub(crate) struct Providers {
    pub(crate) all: HashSet<ProviderIdentity>,
    pub(crate) ready: HashSet<ProviderIdentity>,
}

fn is_eligible(snapshot: &DocumentSnapshot) -> bool {
    matches!(snapshot.key, DocumentKey::File(_)) && snapshot.metadata.tier == FileSizeTier::Normal
}

fn tracked(layer: &Layer, store: &EditorStore, current: &DocumentSnapshot) -> Option<Arc<Layer>> {
    let changes = store.changes_since(current.id, layer.revision()).ok()?;
    layer
        .tracking(changes, &current.rope)
        .filter(|layer| layer.revision() == current.revision)
        .map(|layer| Arc::new(layer.into_owned()))
}

impl State {
    pub(crate) fn attach(&mut self, document: DocumentId, project: &ProjectId) {
        self.attached.insert(document, project.clone());
    }

    pub(crate) fn overlay(&self, document: DocumentId) -> Option<Overlay> {
        let (style_generation, styles) = self.styles.clone()?;
        let layer = self.entries.get(&document)?.layer.clone()?;
        Some(Overlay {
            layer,
            styles,
            style_generation,
        })
    }

    #[cfg(test)]
    pub(crate) fn layer(&self, document: DocumentId) -> Option<Arc<Layer>> {
        self.entries.get(&document)?.layer.clone()
    }

    #[cfg(test)]
    pub(crate) fn is_requesting(&self, document: DocumentId) -> bool {
        self.entries
            .get(&document)
            .is_some_and(|entry| entry.in_flight.is_some())
    }

    pub(crate) fn tick(
        &mut self,
        store: &EditorStore,
        enabled: bool,
        styles: Option<Styles>,
        providers: impl Fn(&ProjectId, &DocumentSnapshot) -> Providers,
        now: Instant,
    ) -> (Vec<Request>, Option<Duration>) {
        let attached = std::mem::take(&mut self.attached);
        if !enabled {
            self.entries.clear();
            return (Vec::new(), None);
        }
        let theme_changed = self.styles.as_ref().map(|(generation, _)| *generation)
            != styles.as_ref().map(|(generation, _)| *generation);
        self.styles = styles;
        self.entries.retain(|document, entry| {
            let Ok(snapshot) = store.documents().snapshot(*document) else {
                return false;
            };
            if !is_eligible(&snapshot) {
                return false;
            }
            if theme_changed {
                entry.clear();
                entry.due = Some(now + REQUEST_DELAY);
            }
            if snapshot.revision != entry.observed_revision {
                entry.observed_revision = snapshot.revision;
                entry.layer = entry
                    .layer
                    .as_deref()
                    .and_then(|layer| tracked(layer, store, &snapshot));
                if entry.layer.is_none() {
                    entry.cache = None;
                }
                if entry.in_flight.is_none() && entry.due.is_none() {
                    entry.due = Some(now + REQUEST_DELAY);
                }
            }
            true
        });
        let mut requests = Vec::new();
        let mut wake = None;
        for (document, project) in attached {
            let Ok(snapshot) = store.documents().snapshot(document) else {
                continue;
            };
            if !is_eligible(&snapshot) {
                continue;
            }
            let Providers { all, ready } = providers(&project, &snapshot);
            let entry = self.entries.entry(document).or_insert_with(|| Entry {
                project: project.clone(),
                language: snapshot.metadata.language_id.clone(),
                providers: HashSet::new(),
                layer: None,
                cache: None,
                in_flight: None,
                refreshed_during_request: false,
                observed_revision: snapshot.revision,
                due: Some(now),
            });
            if entry.project != project || entry.language != snapshot.metadata.language_id {
                entry.project = project.clone();
                entry.language = snapshot.metadata.language_id.clone();
                entry.clear();
                entry.in_flight = None;
                entry.due = Some(now);
            }
            if all != entry.providers {
                if entry.providers.is_empty() {
                    entry.due.get_or_insert(now + REQUEST_DELAY);
                } else {
                    entry.due = Some(now + REQUEST_DELAY);
                }
                entry.providers = all;
            }
            if let Some(due) = entry.due.filter(|due| *due > now) {
                wake = Some(wake.map_or(due - now, |wake: Duration| wake.min(due - now)));
                continue;
            }
            if entry.due.is_none() {
                continue;
            }
            if entry.providers.is_empty() {
                entry.clear();
                entry.in_flight = None;
                entry.due = None;
                continue;
            }
            if entry.in_flight.is_some() {
                entry.due = None;
                continue;
            }
            if ready.is_empty() {
                continue;
            }
            self.serial += 1;
            let (cancel, cancelled) = watch::channel(false);
            entry.due = None;
            entry.refreshed_during_request = false;
            entry.in_flight = Some(InFlight {
                serial: self.serial,
                revision: snapshot.revision,
                cancel,
            });
            requests.push(Request {
                project,
                previous: entry
                    .cache
                    .as_ref()
                    .filter(|_| entry.layer.is_some())
                    .map(|cache| (cache.provider, cache.result_id.clone())),
                snapshot,
                serial: self.serial,
                cancelled,
            });
        }
        (requests, wake)
    }

    pub(crate) fn refresh(
        &mut self,
        project: &ProjectId,
        provider: ProviderIdentity,
        now: Instant,
    ) {
        for entry in self.entries.values_mut() {
            if entry.project != *project || !entry.providers.contains(&provider) {
                continue;
            }
            if entry.in_flight.is_some() {
                entry.refreshed_during_request = true;
            } else {
                entry.due = Some(now);
            }
        }
    }

    pub(crate) fn accept(
        &mut self,
        store: &EditorStore,
        request: &Request,
        response: Result<Response, Failure>,
        now: Instant,
    ) -> bool {
        let Some(entry) = self.entries.get_mut(&request.snapshot.id) else {
            return false;
        };
        if entry
            .in_flight
            .as_ref()
            .is_none_or(|in_flight| in_flight.serial != request.serial)
        {
            return false;
        }
        let revision = entry.in_flight.take().map(|in_flight| in_flight.revision);
        let refreshed = std::mem::take(&mut entry.refreshed_during_request);
        let Ok(current) = store.documents().snapshot(request.snapshot.id) else {
            return false;
        };
        let mut reschedule = refreshed || revision != Some(current.revision);
        let first = response
            .ok()
            .and_then(|response| response.results.into_iter().next());
        match first {
            Some((_, Ok(None))) => {
                entry.layer = Some(Arc::new(Layer::new(
                    current.id,
                    current.revision,
                    Vec::new(),
                )));
                entry.cache = None;
            }
            Some((provider, Ok(Some(payload)))) => {
                let data = match payload.data {
                    Data::Full(data) => Ok(data),
                    Data::Delta(edits) => entry
                        .cache
                        .as_ref()
                        .filter(|cache| cache.provider == provider)
                        .ok_or(taide_native_editor::semantic_tokens::Failure::InvalidEdit)
                        .and_then(|cache| {
                            apply_delta(
                                &cache.data,
                                &edits
                                    .iter()
                                    .map(|edit| DeltaEdit {
                                        start: edit.start,
                                        delete_count: edit.delete_count,
                                        data: edit.data.as_deref().unwrap_or_default(),
                                    })
                                    .collect::<Vec<_>>(),
                            )
                        }),
                };
                match data.and_then(|data| {
                    decode(&data, &payload.legend, &request.snapshot, LIMITS)
                        .map(|layer| (data, layer))
                }) {
                    Ok((data, layer)) => {
                        entry.layer = tracked(&layer, store, &current);
                        entry.cache =
                            payload
                                .result_id
                                .filter(|_| entry.layer.is_some())
                                .map(|result_id| Cache {
                                    provider,
                                    result_id,
                                    data,
                                });
                        reschedule |= entry.layer.is_none();
                    }
                    Err(_) => {
                        entry.cache = None;
                        reschedule = true;
                    }
                }
            }
            Some((_, Err(_))) | None => {}
        }
        if reschedule && entry.due.is_none() {
            entry.due = Some(now + REQUEST_DELAY);
        }
        true
    }
}
