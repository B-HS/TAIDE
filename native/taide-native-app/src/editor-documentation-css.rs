use std::sync::Arc;

use taide_native_editor::css_hover;
use taide_native_editor::document::EditorError;
use taide_native_editor::documentation::{Content, HoverPart};
use taide_native_editor::lsp::{LspRange, byte_to_position};
use taide_runtime::TaskSupervisor;

use super::json::{Pending, spawn_worker};
use super::{Kind, Request};

const WORKER_NAME: &str = "native-css-hover";
const HTML_LANGUAGE: &str = "html";

pub(super) use crate::editor_completion::css::applies;
pub(super) use crate::editor_css::provider;

pub(super) fn wanted(request: &Request) -> bool {
    request.kind == Kind::Hover && applies(&request.snapshot)
}

pub(super) fn spawn(
    request: &Request,
    tasks: &TaskSupervisor,
    repaint: Arc<dyn Fn() + Send + Sync>,
) -> Option<Pending> {
    spawn_worker(request, tasks, repaint, WORKER_NAME, hover)
}

fn hover(request: &Request) -> Result<Option<HoverPart>, EditorError> {
    let snapshot = &request.snapshot;
    let Some(hover) = crate::editor_css::hover(snapshot, request.byte)? else {
        return Ok(None);
    };
    if hover.contents.is_empty() {
        return Ok(None);
    }
    Ok(Some(HoverPart {
        range: LspRange::new(
            byte_to_position(snapshot, hover.bytes.start)?,
            byte_to_position(snapshot, hover.bytes.end)?,
        ),
        contents: hover
            .contents
            .into_iter()
            .map(|content| match content {
                css_hover::Content::Html(text) => Content::Code {
                    language: HTML_LANGUAGE.to_owned(),
                    text,
                },
                css_hover::Content::Markdown(text) => Content::Markdown(text),
            })
            .collect(),
    }))
}
