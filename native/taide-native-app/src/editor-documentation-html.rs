use std::sync::Arc;

use taide_native_editor::document::EditorError;
use taide_native_editor::documentation::{Content, HoverPart};
use taide_native_editor::lsp::{LspRange, byte_to_position};
use taide_runtime::TaskSupervisor;

use super::json::{Pending, spawn_worker};
use super::{Kind, Request};

const WORKER_NAME: &str = "native-html-hover";

pub(super) use crate::editor_completion::html::applies;
pub(super) use crate::editor_html::provider;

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
    let Some(hover) = crate::editor_html::hover(snapshot, request.byte)? else {
        return Ok(None);
    };
    if hover.contents.is_empty() {
        return Ok(None);
    }
    Ok(Some(HoverPart {
        range: LspRange::new(
            byte_to_position(snapshot, hover.range.start)?,
            byte_to_position(snapshot, hover.range.end)?,
        ),
        contents: vec![Content::Markdown(hover.contents)],
    }))
}
