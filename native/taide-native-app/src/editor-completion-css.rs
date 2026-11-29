use std::sync::Arc;

use taide_lsp::native::protocol::lsp_types::{
    CompletionItem, CompletionList, CompletionResponse, CompletionTextEdit, Documentation,
    InsertTextFormat, MarkupContent, MarkupKind, TextEdit,
};
use taide_native_editor::completion::Candidates;
use taide_native_editor::css_completion;
use taide_native_editor::document::{DocumentSnapshot, EditorError};
use taide_native_editor::lsp::{LspRange, byte_to_position, position_to_byte};
use taide_runtime::TaskSupervisor;

use super::Request;
use super::json::{Pending, spawn_worker};

const WORKER_NAME: &str = "native-css-completion";
const TRIGGER_CHARACTERS: [&str; 3] = ["/", "-", ":"];

pub(crate) fn applies(snapshot: &DocumentSnapshot) -> bool {
    crate::editor_css::dialect(snapshot).is_some()
}

/// The trigger characters `cssMode.js` registers the built-in CSS completion provider with.
pub(crate) fn triggers(snapshot: &DocumentSnapshot) -> &'static [&'static str] {
    if applies(snapshot) {
        &TRIGGER_CHARACTERS
    } else {
        &[]
    }
}

pub(super) fn spawn(
    request: &Request,
    tasks: &TaskSupervisor,
    repaint: Arc<dyn Fn() + Send + Sync>,
) -> Option<Pending> {
    if !applies(&request.snapshot) {
        return None;
    }
    spawn_worker(
        request,
        tasks,
        repaint,
        WORKER_NAME,
        crate::editor_css::provider(),
        complete,
    )
}

fn complete(request: &Request) -> Result<Candidates, EditorError> {
    let snapshot = &request.snapshot;
    let result =
        crate::editor_css::completion(snapshot, position_to_byte(snapshot, request.position)?)?;
    let items = result
        .items
        .into_iter()
        .map(|item| {
            let text_edit = item
                .range
                .map(|range| {
                    Ok::<_, EditorError>(CompletionTextEdit::Edit(TextEdit {
                        range: LspRange::new(
                            byte_to_position(snapshot, range.start)?,
                            byte_to_position(snapshot, range.end)?,
                        ),
                        new_text: item.insert_text.clone(),
                    }))
                })
                .transpose()?;
            let documentation = item.documentation.map(|documentation| match documentation {
                css_completion::Documentation::Plain(text) => {
                    Documentation::String(text.into_owned())
                }
                css_completion::Documentation::Markdown(text) => {
                    Documentation::MarkupContent(MarkupContent {
                        kind: MarkupKind::Markdown,
                        value: text.into_owned(),
                    })
                }
            });
            Ok(CompletionItem {
                label: item.label,
                kind: Some(item.kind),
                detail: item.detail,
                documentation,
                sort_text: item.sort_text,
                insert_text: text_edit.is_none().then_some(item.insert_text),
                insert_text_format: Some(if item.snippet {
                    InsertTextFormat::SNIPPET
                } else {
                    InsertTextFormat::PLAIN_TEXT
                }),
                text_edit,
                command: item.command,
                ..Default::default()
            })
        })
        .collect::<Result<Vec<_>, EditorError>>()?;
    Ok(Candidates::new(
        snapshot,
        request.position,
        request.word,
        Some(CompletionResponse::List(CompletionList {
            is_incomplete: result.is_incomplete,
            items,
        })),
    ))
}
