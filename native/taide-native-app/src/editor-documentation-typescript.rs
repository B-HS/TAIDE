use std::sync::Arc;

use taide_lsp::native::protocol::lsp_types;
use taide_native_editor::document::EditorError;
use taide_native_editor::documentation::SignatureTriggers;
use taide_native_editor::store::EditorStore;
use taide_native_editor::view::ViewId;
use tokio::sync::oneshot;
use uuid::Uuid;

use super::json::Pending;
use super::{Entry, Kind, Payload, PreparedSignature, Request, State};
use crate::editor_typescript::{Client, SIGNATURE_TRIGGERS, SignatureTrigger};

/// A built-in TypeScript signature help result on its way (`SignatureHelpAdapter`).
pub(super) struct SignaturePending {
    token: Uuid,
    receiver: oneshot::Receiver<Result<Option<lsp_types::SignatureHelp>, EditorError>>,
}

/// The signature help trigger characters of the view when the built-in TypeScript service
/// answers its document; no attached session owns the language then, so there are no others.
pub(super) fn triggers(
    lsp: Option<&crate::lsp::LspBridge>,
    store: &EditorStore,
    view: ViewId,
) -> Option<SignatureTriggers> {
    let snapshot = store
        .documents()
        .snapshot(store.views().get(view)?.document)
        .ok()?;
    lsp?.typescript(&snapshot)?;
    let options = lsp_types::SignatureHelpOptions {
        trigger_characters: Some(
            SIGNATURE_TRIGGERS
                .iter()
                .map(|trigger| (*trigger).to_owned())
                .collect(),
        ),
        retrigger_characters: None,
        work_done_progress_options: Default::default(),
    };
    Some(SignatureTriggers::from_options([&options]))
}

fn trigger(request: &Request, active: bool) -> SignatureTrigger {
    if request.keyboard {
        return SignatureTrigger::Invoked;
    }
    let rope = &request.snapshot.rope;
    let character = rope
        .byte_to_char(request.byte.min(rope.len_bytes()))
        .checked_sub(1)
        .map(|index| rope.char(index))
        .filter(|character| {
            SIGNATURE_TRIGGERS
                .iter()
                .any(|trigger| trigger.starts_with(*character))
        });
    match (character, active) {
        (character, true) => SignatureTrigger::Retrigger(character),
        (Some(character), false) => SignatureTrigger::CharacterTyped(character),
        (None, false) => SignatureTrigger::Invoked,
    }
}

impl State {
    /// Starts the built-in TypeScript hover (`QuickInfoAdapter`) or signature help of a request
    /// `begin` just recorded.
    pub(super) fn supply_typescript(&mut self, request: &Request, client: &Client) {
        let Some(entry) = self
            .entries
            .get_mut(&(request.source, request.kind))
            .filter(|entry| entry.request.token == request.token)
        else {
            return;
        };
        let watched = request.clone();
        let cancelled = move || watched.is_cancelled();
        match request.kind {
            Kind::Hover => {
                entry.builtin = client
                    .quick_info(&request.snapshot, request.byte, cancelled)
                    .map(|receiver| Pending {
                        token: request.token,
                        receiver,
                    });
            }
            Kind::Signature => {
                let trigger = trigger(request, entry.payload.is_some());
                entry.signature = client
                    .signature_help(&request.snapshot, request.byte, trigger, cancelled)
                    .map(|receiver| SignaturePending {
                        token: request.token,
                        receiver,
                    });
            }
        }
    }
}

pub(super) fn poll_signature(entry: &mut Entry, store: &EditorStore) -> bool {
    let Some(pending) = &mut entry.signature else {
        return false;
    };
    let result = match pending.receiver.try_recv() {
        Ok(result) => result,
        Err(oneshot::error::TryRecvError::Empty) => return false,
        Err(oneshot::error::TryRecvError::Closed) => Err(EditorError::StaleRevision),
    };
    let token = pending.token;
    entry.signature = None;
    if token == entry.request.token && entry.request.describes(store) {
        entry.complete = true;
        entry.payload = result
            .ok()
            .flatten()
            .and_then(PreparedSignature::new)
            .map(|signature| Payload::Signature(Arc::new(signature)));
    }
    true
}
