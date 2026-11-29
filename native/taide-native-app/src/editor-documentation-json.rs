use std::sync::Arc;

use taide_native_editor::document::EditorError;
use taide_native_editor::documentation::{Content, HoverPart};
use taide_native_editor::json_completion::Environment;
use taide_native_editor::json_hover;
use taide_native_editor::lsp::{LspRange, byte_to_position};
use taide_native_syntax::{JsonSchemaPatternCompiler, JsonSchemaValidationPatternCompiler};
use taide_runtime::TaskSupervisor;
use tokio::sync::oneshot;
use uuid::Uuid;

use super::{Kind, Request};
use crate::editor_json_validation::{SCHEMA_LIMITS, contributions, resource_uri};

const WORKER_NAME: &str = "native-json-hover";
const MAX_TEXT_BYTES: usize = 16 * 1024 * 1024;
const MAX_WORK: usize = 64 * 1024 * 1024;
const MAX_DEPTH: usize = 8192;
pub(super) const ORDINAL: usize = usize::MAX;
const LIMITS: json_hover::Limits = json_hover::Limits {
    document: SCHEMA_LIMITS,
    max_text_bytes: MAX_TEXT_BYTES,
    max_work: MAX_WORK,
    max_depth: MAX_DEPTH,
};

pub(super) use crate::editor_completion::json::{applies, provider};

pub(super) struct Pending {
    pub token: Uuid,
    pub receiver: oneshot::Receiver<Result<Option<HoverPart>, EditorError>>,
}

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

/// Runs one built-in hover provider for the request on a transient worker.
pub(super) fn spawn_worker(
    request: &Request,
    tasks: &TaskSupervisor,
    repaint: Arc<dyn Fn() + Send + Sync>,
    name: &'static str,
    hover: fn(&Request) -> Result<Option<HoverPart>, EditorError>,
) -> Option<Pending> {
    let (sender, receiver) = oneshot::channel();
    let worker = request.clone();
    tasks.spawn_blocking_transient_handle(name, move || {
        if worker.is_cancelled() {
            return;
        }
        let result = hover(&worker);
        if !worker.is_cancelled() && !sender.is_closed() {
            drop(sender.send(result));
            repaint();
        }
    })?;
    Some(Pending {
        token: request.token,
        receiver,
    })
}

fn hover(request: &Request) -> Result<Option<HoverPart>, EditorError> {
    let snapshot = &request.snapshot;
    let text = snapshot.rope.to_string();
    let resource = resource_uri(&snapshot.key)?;
    let Some(hover) = json_hover::hover(
        &text,
        request.byte,
        Environment {
            resource: &resource,
            contributions: contributions()?,
            associations: &JsonSchemaPatternCompiler,
            patterns: &JsonSchemaValidationPatternCompiler,
            cancelled: &|| request.is_cancelled(),
        },
        LIMITS,
    )?
    else {
        return Ok(None);
    };
    Ok(Some(HoverPart {
        range: LspRange::new(
            byte_to_position(snapshot, hover.range.start)?,
            byte_to_position(snapshot, hover.range.end)?,
        ),
        contents: vec![Content::Markdown(hover.contents)],
    }))
}
