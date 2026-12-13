use std::path::Path;

use taide_model::error::{AppError, AppResult};
use taide_model::ids::ProjectId;
use taide_model::tree::TreeEntryKind;

pub use taide_native_ui::explorer::*;

pub async fn create_entry(
    services: &std::sync::Arc<taide_runtime::AppServices>,
    project: &ProjectId,
    request: &CreateRequest,
) -> AppResult<CreatedEntry> {
    let _operation = services
        .tasks
        .begin_operation("native-explorer-create")
        .ok_or_else(|| AppError::Forbidden("native explorer creation is stopping".into()))?;
    let guard = services.state.begin_owned_mutation().await;
    let state = services.state.clone();
    let project_for_check = project.clone();
    let entry = request.clone();
    services
        .tasks
        .run_blocking_result("native-explorer-create-file", move || {
            let _guard = guard;
            if state.is_shutting_down() {
                return Err(AppError::Forbidden(
                    "native explorer creation is stopping".into(),
                ));
            }
            let projects = state.projects.read();
            let root = taide_infra::root_guard::project_root(&projects, &project_for_check)?;
            if !Path::new(&entry.path).is_absolute() || !Path::new(&entry.parent).is_absolute() {
                return Err(AppError::InvalidArgument(
                    "native explorer creation path is invalid".into(),
                ));
            }
            let canonical =
                taide_infra::root_guard::ensure_within_root(&root, Path::new(&entry.path))?;
            taide_infra::root_guard::ensure_within_root(&root, Path::new(&entry.parent))?;
            taide_file::service::create_entry(&canonical, entry.kind == TreeEntryKind::Directory)?;
            state.self_writes.mark(&canonical);
            Ok(())
        })
        .await?;
    taide_runtime::tree_actions::tree_refresh(
        &services.state,
        &services.tree,
        &services.tasks,
        project.clone(),
        request.parent.clone(),
    )
    .await?;
    let page = {
        let _span = taide_infra::perf::span(taide_infra::perf::SpanSlot::TreeReveal);
        taide_runtime::tree_actions::tree_reveal(
            &services.state,
            &services.tree,
            &services.tasks,
            project.clone(),
            request.path.clone(),
        )
        .await?
    };
    let layout = if request.kind == TreeEntryKind::File {
        let title = Path::new(&request.path)
            .file_name()
            .and_then(|name| name.to_str())
            .ok_or_else(|| {
                AppError::InvalidArgument("native explorer creation filename is invalid".into())
            })?;
        Some(
            taide_runtime::layout_actions::layout_open_tab(
                services.events.as_ref(),
                &services.state,
                project.clone(),
                taide_model::layout::TabKind::File {
                    path: request.path.clone(),
                },
                title.into(),
                None,
                false,
            )
            .await?,
        )
    } else {
        None
    };
    Ok(CreatedEntry { page, layout })
}

pub async fn rename_entry(
    services: &std::sync::Arc<taide_runtime::AppServices>,
    project: &ProjectId,
    request: &RenameRequest,
    replies: &tokio::sync::mpsc::Sender<crate::lsp::Reply>,
    repaint: &std::sync::Arc<dyn Fn() + Send + Sync>,
) -> AppResult<taide_model::tree::TreeRowPage> {
    move_entry(services, project, request, replies, repaint).await?;
    let parent = Path::new(&request.from)
        .parent()
        .and_then(Path::to_str)
        .ok_or_else(|| {
            AppError::InvalidArgument("native explorer rename parent is unavailable".into())
        })?;
    taide_runtime::tree_actions::tree_refresh(
        &services.state,
        &services.tree,
        &services.tasks,
        project.clone(),
        parent.into(),
    )
    .await?;
    let _span = taide_infra::perf::span(taide_infra::perf::SpanSlot::TreeReveal);
    taide_runtime::tree_actions::tree_reveal(
        &services.state,
        &services.tree,
        &services.tasks,
        project.clone(),
        request.to.clone(),
    )
    .await
}

pub async fn move_entry(
    services: &std::sync::Arc<taide_runtime::AppServices>,
    project: &ProjectId,
    request: &RenameRequest,
    replies: &tokio::sync::mpsc::Sender<crate::lsp::Reply>,
    repaint: &std::sync::Arc<dyn Fn() + Send + Sync>,
) -> AppResult<()> {
    crate::explorer_move::move_selected(services, project, request, replies, repaint).await
}
