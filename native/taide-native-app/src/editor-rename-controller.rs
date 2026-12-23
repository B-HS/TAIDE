use std::cell::RefCell;
use std::collections::HashSet;
use std::rc::Rc;

use taide_lsp::native::Failure;
use taide_lsp::native::protocol::lsp_types;
use taide_model::error::{AppError, AppErrorKind, AppResult};
use taide_model::ids::ProjectId;
use taide_native_editor::document::{DocumentId, DocumentKey, DocumentSnapshot, EditorError};
use taide_native_editor::lsp::{LspRange, apply_text_edits, byte_to_position};
use taide_native_editor::store::EditorStore;
use taide_native_editor::view::ViewId;
use tokio::sync::oneshot;

use crate::editor_rename::{Outcome, Prepared, Request, Response, Stage, State};
use crate::editor_symbols::ProviderIdentity;
use crate::lsp::LspBridge;

fn builtin_provider(lsp: &LspBridge, snapshot: &DocumentSnapshot) -> Option<ProviderIdentity> {
    if crate::editor_css::dialect(snapshot).is_some() {
        return Some(crate::editor_css::provider());
    }
    if crate::editor_html::is_html(snapshot) {
        return Some(crate::editor_html::provider());
    }
    lsp.typescript_provider(snapshot)
}

fn is_builtin(lsp: &LspBridge, request: &Request, provider: &ProviderIdentity) -> bool {
    builtin_provider(lsp, &request.snapshot) == Some(*provider)
}

/// The rename providers of a document: the language server sessions and, for CSS/SCSS, HTML or
/// TypeScript/JavaScript, the built-in language service that Monaco registers next to them.
pub(crate) fn providers(
    lsp: &LspBridge,
    project: &ProjectId,
    snapshot: &DocumentSnapshot,
) -> HashSet<ProviderIdentity> {
    let mut providers = lsp.rename_providers(project, snapshot);
    providers.extend(builtin_provider(lsp, snapshot));
    providers
}

fn builtin_edits(request: &Request, name: &str) -> Result<Vec<lsp_types::TextEdit>, EditorError> {
    let head = request.selection.selections[request.selection.primary].head;
    let edits = if crate::editor_html::is_html(&request.snapshot) {
        crate::editor_html::rename_edits(&request.snapshot, head, name)?
    } else {
        crate::editor_css::rename_edits(&request.snapshot, head, name)?
    };
    edits
        .into_iter()
        .map(|edit| {
            Ok(lsp_types::TextEdit::new(
                LspRange::new(
                    byte_to_position(&request.snapshot, edit.bytes.start)?,
                    byte_to_position(&request.snapshot, edit.bytes.end)?,
                ),
                edit.text,
            ))
        })
        .collect()
}

struct Pending {
    request: Request,
    receive: oneshot::Receiver<Result<Response, Failure>>,
}

struct Applying {
    request: Request,
    receive: oneshot::Receiver<AppResult<()>>,
}

struct Computing {
    request: Request,
    receive: oneshot::Receiver<Result<Outcome, EditorError>>,
}

fn apply_documents(
    store: &mut EditorStore,
    request: &Request,
    groups: Vec<(DocumentSnapshot, Vec<lsp_types::TextEdit>)>,
    edited: &mut Vec<(DocumentId, Option<ViewId>)>,
) -> Result<(), EditorError> {
    let groups = groups
        .into_iter()
        .filter(|(snapshot, _)| !matches!(snapshot.key, DocumentKey::Virtual(_)))
        .collect::<Vec<_>>();
    for (snapshot, _) in &groups {
        let current = store.documents().snapshot(snapshot.id)?;
        if current.key != snapshot.key || current.revision != snapshot.revision {
            return Err(EditorError::StaleRevision);
        }
        if current.metadata.read_only {
            return Err(EditorError::ReadOnly);
        }
    }
    for (snapshot, edits) in groups {
        let view = (snapshot.id == request.snapshot.id).then_some(request.source);
        if apply_text_edits(store, &snapshot, view, edits)? {
            edited.push((snapshot.id, view));
        }
    }
    Ok(())
}

fn operation_error(stage: &Stage, detail: impl Into<String>) -> AppError {
    let key = match stage {
        Stage::Prepare => "editor.renameUnavailable",
        Stage::Rename { .. } => "editor.workspaceEditApplyFailed",
    };
    AppError::localized(AppErrorKind::Internal, key, detail)
}

#[derive(Default)]
pub(crate) struct Controller {
    pub(crate) state: State,
    pending: Option<Pending>,
    applying: Option<Applying>,
    builtin: Option<Request>,
    computing: Option<Computing>,
    edited: Vec<(DocumentId, Option<ViewId>)>,
    error: Option<AppError>,
}

impl Controller {
    pub(crate) fn is_applying(&self) -> bool {
        self.applying.is_some()
    }
    #[cfg(test)]
    pub(crate) fn is_computing_builtin(&self) -> bool {
        self.builtin.is_some() || self.computing.is_some()
    }
    /// The documents the built-in renames changed since the last call, each with the view that
    /// asked for the rename.
    pub(crate) fn take_edited(&mut self) -> Vec<(DocumentId, Option<ViewId>)> {
        std::mem::take(&mut self.edited)
    }

    pub(crate) fn clear(&mut self) {
        self.state.clear();
        self.pending = None;
        self.applying = None;
        self.builtin = None;
        self.computing = None;
        self.error = None;
    }

    pub(crate) fn reconcile(
        &mut self,
        store: &EditorStore,
        lsp: &LspBridge,
        active: impl Fn(&Request) -> bool,
    ) {
        self.state.reconcile(store, |request| {
            if active(request) {
                providers(lsp, &request.project, &request.snapshot)
            } else {
                Default::default()
            }
        });
        if self
            .pending
            .as_ref()
            .is_some_and(|pending| pending.request.is_cancelled())
        {
            self.pending = None;
        }
    }

    pub(crate) fn begin(
        &mut self,
        store: &EditorStore,
        project: ProjectId,
        source: ViewId,
        owner: ViewId,
        lsp: &LspBridge,
    ) -> Result<bool, EditorError> {
        if self.is_applying() {
            return Ok(false);
        }
        self.clear();
        let document = store
            .views()
            .get(source)
            .ok_or(EditorError::NotFound)?
            .document;
        let snapshot = store.documents().snapshot(document)?;
        let providers = providers(lsp, &project, &snapshot);
        let Some(request) = self.state.begin(store, project, source, owner, providers)? else {
            return Ok(false);
        };
        self.submit(lsp, request);
        Ok(true)
    }

    fn submit(&mut self, lsp: &LspBridge, request: Request) {
        if let (Stage::Prepare, Some(provider)) =
            (&request.stage, builtin_provider(lsp, &request.snapshot))
            && lsp
                .rename_providers(&request.project, &request.snapshot)
                .is_empty()
        {
            let (sender, receive) = oneshot::channel();
            drop(sender.send(Ok(Response::Prepared(Prepared {
                provider,
                range: request.fallback.clone(),
                name: request.fallback_name(),
            }))));
            self.pending = Some(Pending { request, receive });
            return;
        }
        if let Stage::Rename { provider, .. } = &request.stage
            && is_builtin(lsp, &request, provider)
        {
            self.builtin = Some(request);
            return;
        }
        match lsp.rename_editor(request.clone()) {
            Ok(receive) => self.pending = Some(Pending { request, receive }),
            Err(error) => {
                self.state.finish(&request);
                self.error = Some(operation_error(&request.stage, error.to_string()));
            }
        }
    }

    pub(crate) fn poll(&mut self, store: &mut EditorStore, lsp: &LspBridge) -> Option<AppError> {
        if let Some(mut pending) = self.pending.take()
            && !pending.request.is_cancelled()
        {
            let response = match pending.receive.try_recv() {
                Ok(response) => Some(response),
                Err(oneshot::error::TryRecvError::Empty) => None,
                Err(oneshot::error::TryRecvError::Closed) => Some(Err(Failure::TransportClosed)),
            };
            if let Some(response) = response {
                let providers = providers(lsp, &pending.request.project, &pending.request.snapshot);
                match self
                    .state
                    .accept(store, &pending.request, providers, response)
                {
                    Ok(Some(edits)) => {
                        match lsp.apply_editor_rename(pending.request.clone(), edits) {
                            Ok(receive) => {
                                self.applying = Some(Applying {
                                    request: pending.request,
                                    receive,
                                })
                            }
                            Err(error) => {
                                self.state.finish(&pending.request);
                                self.error = Some(operation_error(
                                    &pending.request.stage,
                                    error.to_string(),
                                ));
                            }
                        }
                    }
                    Ok(None) => {
                        if let Some((request, prepared)) = self.state.prepared() {
                            let _ = store.request_selection_reveal(
                                request.source,
                                prepared.range.clone(),
                                true,
                            );
                        }
                    }
                    Err(
                        Failure::Cancelled
                        | Failure::StaleRevision
                        | Failure::StaleGeneration
                        | Failure::Restarted,
                    ) => {}
                    Err(error) => {
                        self.error = Some(operation_error(
                            &pending.request.stage,
                            format!("native rename: {error:?}"),
                        ))
                    }
                }
            } else {
                self.pending = Some(pending);
            }
        }
        if let Some(request) = self.builtin.take() {
            self.apply_builtin(store, lsp, request);
        }
        self.poll_computing(store);
        if let Some(mut applying) = self.applying.take() {
            match applying.receive.try_recv() {
                Ok(result) => {
                    self.state.finish(&applying.request);
                    if let Err(error) = result {
                        self.error =
                            Some(operation_error(&applying.request.stage, error.to_string()));
                    }
                }
                Err(oneshot::error::TryRecvError::Empty) => self.applying = Some(applying),
                Err(oneshot::error::TryRecvError::Closed) => {
                    self.state.finish(&applying.request);
                    self.error = Some(operation_error(
                        &applying.request.stage,
                        "native rename: transport closed",
                    ));
                }
            }
        }
        self.error.take()
    }

    fn apply_builtin(&mut self, store: &mut EditorStore, lsp: &LspBridge, request: Request) {
        let Stage::Rename { name, provider } = &request.stage else {
            return;
        };
        if request.describes(store) {
            if lsp.typescript_provider(&request.snapshot) == Some(*provider) {
                if let Some(receive) = lsp.typescript_rename(&request, name.clone()) {
                    self.computing = Some(Computing { request, receive });
                    return;
                }
            } else {
                let applied = builtin_edits(&request, name).and_then(|edits| {
                    apply_text_edits(store, &request.snapshot, Some(request.source), edits)
                });
                match applied {
                    Ok(true) => self
                        .edited
                        .push((request.snapshot.id, Some(request.source))),
                    Ok(false) => {}
                    Err(error) => {
                        self.error = Some(operation_error(
                            &request.stage,
                            format!("native rename: {error:?}"),
                        ));
                    }
                }
            }
        }
        self.state.finish(&request);
    }

    fn poll_computing(&mut self, store: &mut EditorStore) {
        let Some(mut computing) = self.computing.take() else {
            return;
        };
        let outcome = match computing.receive.try_recv() {
            Ok(outcome) => outcome,
            Err(oneshot::error::TryRecvError::Empty) => {
                self.computing = Some(computing);
                return;
            }
            Err(oneshot::error::TryRecvError::Closed) => {
                self.state.finish(&computing.request);
                return;
            }
        };
        let request = computing.request;
        if request.describes(store) {
            let applied = outcome.and_then(|outcome| match outcome {
                Outcome::Edits(groups) => {
                    apply_documents(store, &request, groups, &mut self.edited)
                }
                Outcome::Rejected(reason) => {
                    log::info!("native rename rejected: {reason}");
                    Ok(())
                }
            });
            if let Err(error) = applied {
                self.error = Some(operation_error(
                    &request.stage,
                    format!("native rename: {error:?}"),
                ));
            }
        }
        self.state.finish(&request);
    }

    fn session(
        &self,
        store: &EditorStore,
        view: ViewId,
    ) -> Option<taide_native_ui::editor_rename::Session> {
        let (request, prepared) = self.state.prepared()?;
        if request.source != view || !request.describes(store) {
            return None;
        }
        let start = byte_to_position(&request.snapshot, prepared.range.start).ok()?;
        let end = byte_to_position(&request.snapshot, prepared.range.end).ok()?;
        let primary = request
            .selection
            .selections
            .get(request.selection.primary)?;
        let selected = primary.anchor.min(primary.head)..primary.anchor.max(primary.head);
        let selection_start = byte_to_position(&request.snapshot, selected.start).ok()?;
        let selection_end = byte_to_position(&request.snapshot, selected.end).ok()?;
        let selection = if !selected.is_empty()
            && selection_start.line == selection_end.line
            && prepared.range.start <= selected.start
            && selected.end <= prepared.range.end
        {
            char_offset(
                &prepared.name,
                selection_start.character.saturating_sub(start.character),
            )
                ..char_offset(
                    &prepared.name,
                    selection_end.character.saturating_sub(start.character),
                )
        } else {
            0..prepared.name.chars().count()
        };
        Some(taide_native_ui::editor_rename::Session {
            token: request.token.as_u128(),
            range: prepared.range.clone(),
            name: prepared.name.clone(),
            selection,
            columns: end.character.saturating_sub(start.character) as usize,
        })
    }

    pub(crate) fn local_key(&self, source: ViewId, event: &eframe::egui::Event) -> bool {
        self.state
            .prepared()
            .is_some_and(|(request, _)| request.source == source)
            && matches!(
                event,
                eframe::egui::Event::Key {
                    key: eframe::egui::Key::Enter | eframe::egui::Key::Escape,
                    ..
                }
            )
    }
}

fn char_offset(text: &str, position: u32) -> usize {
    let mut offset = 0;
    text.chars()
        .take_while(|character| {
            offset += character.len_utf16() as u32;
            offset <= position
        })
        .count()
}

#[derive(Clone)]
pub(crate) struct Consumer<'a>(pub(crate) Rc<RefCell<&'a mut Controller>>);

pub(crate) struct Provider<'a, 'state> {
    pub(crate) consumer: Consumer<'state>,
    pub(crate) lsp: Option<&'a LspBridge>,
}

impl taide_native_ui::editor_rename::Provider for Provider<'_, '_> {
    fn current(
        &self,
        store: &EditorStore,
        view: ViewId,
    ) -> Option<taide_native_ui::editor_rename::Session> {
        self.consumer.0.borrow().session(store, view)
    }

    fn accept(&mut self, store: &EditorStore, view: ViewId, token: u128, name: String) {
        let mut controller = self.consumer.0.borrow_mut();
        if !controller
            .session(store, view)
            .is_some_and(|session| session.token == token)
        {
            return;
        }
        if let Some(request) = controller.state.rename(store, name) {
            match self.lsp {
                Some(lsp) => controller.submit(lsp, request),
                None => controller.state.finish(&request),
            }
        }
    }

    fn cancel(&mut self, view: ViewId, token: u128) {
        let mut controller = self.consumer.0.borrow_mut();
        if controller
            .state
            .prepared()
            .is_some_and(|(request, _)| request.source == view && request.token.as_u128() == token)
        {
            controller.clear();
        }
    }
}
