use std::sync::Arc;

use taide_lsp::native::protocol::lsp_types::{
    CompletionItem, CompletionList, CompletionResponse, CompletionTextEdit, Documentation,
    InsertTextFormat, MarkupContent, MarkupKind, TextEdit,
};
use taide_native_editor::completion::Candidates;
use taide_native_editor::document::{DocumentSnapshot, EditorError};
use taide_native_editor::html_completion;
use taide_native_editor::lsp::{LspRange, byte_to_position, position_to_byte};
use taide_runtime::TaskSupervisor;

use super::Request;
use super::json::{Pending, spawn_worker};

const WORKER_NAME: &str = "native-html-completion";
const TRIGGER_CHARACTERS: [&str; 6] = [".", ":", "<", "\"", "=", "/"];

pub(crate) fn applies(snapshot: &DocumentSnapshot) -> bool {
    crate::editor_html::is_html(snapshot)
}

/// The trigger characters `htmlMode.js` registers the built-in HTML completion provider with.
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
        crate::editor_html::provider(),
        complete,
    )
}

fn complete(request: &Request) -> Result<Candidates, EditorError> {
    let snapshot = &request.snapshot;
    let items =
        crate::editor_html::completion(snapshot, position_to_byte(snapshot, request.position)?)?
            .into_iter()
            .map(|item| {
                let range = LspRange::new(
                    byte_to_position(snapshot, item.range.start)?,
                    byte_to_position(snapshot, item.range.end)?,
                );
                let documentation = item.documentation.map(|documentation| match documentation {
                    html_completion::Documentation::Plain(text) => Documentation::String(text),
                    html_completion::Documentation::Markdown(text) => {
                        Documentation::MarkupContent(MarkupContent {
                            kind: MarkupKind::Markdown,
                            value: text.to_owned(),
                        })
                    }
                });
                Ok(CompletionItem {
                    label: item.label,
                    kind: Some(item.kind),
                    documentation,
                    filter_text: item.filter_text,
                    insert_text_format: Some(if item.snippet {
                        InsertTextFormat::SNIPPET
                    } else {
                        InsertTextFormat::PLAIN_TEXT
                    }),
                    text_edit: Some(CompletionTextEdit::Edit(TextEdit {
                        range,
                        new_text: item.insert_text,
                    })),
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
            is_incomplete: false,
            items,
        })),
    ))
}
