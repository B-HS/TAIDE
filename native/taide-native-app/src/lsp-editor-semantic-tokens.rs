use std::collections::HashMap;

use taide_lsp::native::feature::SemanticTokensDeltaResult;
use taide_native_editor::semantic_tokens::target;

use super::{Failure, Phase, Session, SessionKey, lsp_types};
use crate::editor_semantic_tokens::{Data, Payload, Request, Response};
use crate::editor_symbols::ProviderIdentity;

const FULL_METHOD: &str = "textDocument/semanticTokens/full";
const DELTA_METHOD: &str = "textDocument/semanticTokens/full/delta";

fn identity(session: &Session) -> ProviderIdentity {
    let state = session.client.snapshot();
    ProviderIdentity {
        owner: session.owner,
        generation: state.generation,
        capability_revision: state.capability_revision,
    }
}

fn document<'a>(session: &'a Session, request: &Request) -> Option<&'a super::Document> {
    session
        .documents
        .get(&request.snapshot.id)
        .filter(|document| {
            document.snapshot.key == request.snapshot.key
                && document.snapshot.revision == request.snapshot.revision
                && document.snapshot.metadata.language_id == request.snapshot.metadata.language_id
        })
}

fn flattened(tokens: Vec<lsp_types::SemanticToken>) -> Vec<u32> {
    tokens
        .into_iter()
        .flat_map(|token| {
            [
                token.delta_line,
                token.delta_start,
                token.length,
                token.token_type,
                token.token_modifiers_bitset,
            ]
        })
        .collect()
}

async fn provide(
    session: &Session,
    document: &super::Document,
    request: &Request,
) -> Option<(ProviderIdentity, Result<Option<Payload>, Failure>)> {
    let before = identity(session);
    let state = session.client.snapshot();
    if !state.supports_document(&document.uri, FULL_METHOD) {
        return None;
    }
    let legend = state
        .document_semantic_token_options
        .get(&document.uri)
        .and_then(|options| options.first())?
        .legend
        .token_types
        .iter()
        .map(|kind| target(kind.as_str()))
        .collect::<Vec<_>>();
    let text_document = lsp_types::TextDocumentIdentifier {
        uri: document.uri.parse().ok()?,
    };
    let revision = Some((document.uri.clone(), document.protocol_revision));
    let previous = request
        .previous
        .as_ref()
        .filter(|(provider, _)| *provider == before)
        .filter(|_| state.supports_document(&document.uri, DELTA_METHOD))
        .map(|(_, result_id)| result_id.clone());
    let result = match previous {
        Some(previous_result_id) => session
            .client
            .request_typed::<lsp_types::request::SemanticTokensFullDeltaRequest>(
                lsp_types::SemanticTokensDeltaParams {
                    work_done_progress_params: Default::default(),
                    partial_result_params: Default::default(),
                    text_document,
                    previous_result_id,
                },
                revision,
            )
            .await
            .map(|reply| {
                reply.value.map(|value| match value {
                    SemanticTokensDeltaResult::Tokens(tokens) => {
                        (Data::Full(flattened(tokens.data)), tokens.result_id)
                    }
                    SemanticTokensDeltaResult::Delta(delta) => {
                        (Data::Delta(delta.edits), delta.result_id)
                    }
                })
            }),
        None => session
            .client
            .request_typed::<lsp_types::request::SemanticTokensFullRequest>(
                lsp_types::SemanticTokensParams {
                    work_done_progress_params: Default::default(),
                    partial_result_params: Default::default(),
                    text_document,
                },
                revision,
            )
            .await
            .map(|reply| {
                reply.value.map(|value| match value {
                    lsp_types::SemanticTokensResult::Tokens(tokens) => {
                        (Data::Full(flattened(tokens.data)), tokens.result_id)
                    }
                    lsp_types::SemanticTokensResult::Partial(partial) => {
                        (Data::Full(flattened(partial.data)), None)
                    }
                })
            }),
    };
    if request.is_cancelled()
        || identity(session) != before
        || session.client.snapshot().phase != Phase::Running
    {
        return None;
    }
    Some((
        before,
        result.map(|value| {
            value.map(|(data, result_id)| Payload {
                legend,
                data,
                result_id,
            })
        }),
    ))
}

pub(super) async fn request(
    sessions: &HashMap<SessionKey, Session>,
    request: &Request,
) -> Result<Response, Failure> {
    if request.is_cancelled() {
        return Err(Failure::Cancelled);
    }
    let mut candidates = sessions
        .iter()
        .filter(|(key, _)| key.project == request.project)
        .filter_map(|(_, session)| document(session, request).map(|document| (session, document)))
        .collect::<Vec<_>>();
    candidates.sort_by_key(|(session, _)| std::cmp::Reverse(session.order));
    let results = futures_util::future::join_all(
        candidates
            .into_iter()
            .map(|(session, document)| provide(session, document, request)),
    )
    .await;
    if request.is_cancelled() {
        return Err(Failure::Cancelled);
    }
    Ok(Response {
        results: results.into_iter().flatten().collect(),
    })
}
