use egui::Context;
use serde_json::json;
use taide_model::app::AppFileTarget;
use taide_model::ids::{PaneId, ProjectId};
use taide_model::layout::TabKind;
use taide_native_ui::intents::settings::Intent;
use taide_native_ui::snapshot::ShellSnapshot;

use crate::remote_surfaces::{RemoteActions, Strings};

const APP_SETTINGS_TITLE: &str = "settings.json";

#[derive(Default)]
pub struct State {}

pub fn apply_intent(
    _state: &mut State,
    actions: &mut dyn RemoteActions,
    strings: &Strings,
    snapshot: &ShellSnapshot,
    _context: &Context,
    intent: Intent,
) {
    match intent {
        Intent::OpenSettings => {
            open_tab(
                actions,
                strings,
                snapshot,
                TabKind::Settings,
                strings.text("settings.title"),
            );
        }
        Intent::OpenSettingsFile => {
            open_tab(
                actions,
                strings,
                snapshot,
                TabKind::AppFile {
                    target: AppFileTarget::Settings,
                },
                APP_SETTINGS_TITLE.into(),
            );
        }
        Intent::ChangeEditorFontSize { .. } => {}
    }
}

fn open_tab(
    actions: &mut dyn RemoteActions,
    strings: &Strings,
    snapshot: &ShellSnapshot,
    kind: TabKind,
    title: String,
) {
    let Some((project, pane)) = focused_slot(snapshot) else {
        actions.toast_info(strings.text("app.openProjectFirst"));
        return;
    };
    let args = json!({
        "projectId": project,
        "kind": kind,
        "title": title,
        "target": pane,
        "preview": false,
    });
    if actions.invoke("layout_open_tab", args).is_err() {
        actions.notify_error(taide_model::error::AppError::Internal(
            "layout_open_tab failed".into(),
        ));
    }
}

fn focused_slot(snapshot: &ShellSnapshot) -> Option<(ProjectId, PaneId)> {
    let project = snapshot.focused_project()?.clone();
    let layout = snapshot.layouts.get(&project)?;
    Some((project, layout.focused_pane.clone()))
}
