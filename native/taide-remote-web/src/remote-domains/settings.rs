use std::collections::BTreeMap;

use egui::Ui;
use serde_json::{Value, json};
use taide_model::agent::{AgentHooksStatus, CliInstallStatus};
use taide_model::ai::{AiModelInfo, AiProviderId, AiTokenStatus};
use taide_model::app::AppFileTarget;
use taide_model::error::AppError;
use taide_model::ids::{PaneId, ProjectId};
use taide_model::layout::TabKind;
use taide_model::locale::ResolvedLocale;
use taide_model::lsp::LspServerDetection;
use taide_model::notification::NotificationDelivery;
use taide_model::plugin::LoadedPlugin;
use taide_model::project::ProjectRef;
use taide_model::remote::{RemoteLinkInfo, RemoteStatus};
use taide_model::settings::Settings;
use taide_model::sync::{SyncDownloadResult, SyncStatus};
use taide_native_ui::intents::settings::Intent;
use taide_native_ui::presentation::message;
use taide_native_ui::settings_sections_data as sections;
use taide_native_ui::settings_view::{Appearance, Output, Owner, Views, sections_view};
use taide_native_ui::snapshot::ShellSnapshot;

use crate::remote_surfaces::{RemoteActions, Strings};
use crate::settings_catalog::{decode, invocation_error, json_payload};
use crate::{InvokeError, ResponsePayload, shell::Call};

const APP_SETTINGS_TITLE: &str = "settings.json";

#[derive(Default)]
pub struct State {}

pub fn apply_intent(
    _state: &mut State,
    actions: &mut dyn RemoteActions,
    strings: &Strings,
    snapshot: &ShellSnapshot,
    _context: &egui::Context,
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

pub fn show_settings(
    views: &mut Views,
    ui: &mut Ui,
    owner: Owner,
    settings: &Settings,
    locale: &ResolvedLocale,
    appearance: &Appearance,
    projects: &[ProjectRef],
) -> Output {
    let data = views.sections_data_mut();
    data.observe_settings(settings);
    data.observe_window_focus(true);
    data.observe_perf_gate(false);
    views.show_with_host(ui, owner, settings, locale, appearance, host(projects))
}

pub fn host<'a>(projects: &'a [ProjectRef]) -> sections_view::Host<'a> {
    sections_view::Host {
        format_time: keep_sync_time,
        projects,
        is_macos: false,
        is_dev_build: false,
        is_perf_enabled: false,
    }
}

fn keep_sync_time(_: &str) -> Option<String> {
    None
}

pub fn show_notice(
    notice: sections::Notice,
    locale: &ResolvedLocale,
    toasts: &mut taide_native_ui::toast::Toasts,
    now: taide_native_ui::toast::Instant,
) {
    match notice {
        sections::Notice::Success(key) => toasts.success(message(locale, key, &[]), now),
        sections::Notice::SuccessWith { key, arguments } => {
            let arguments = arguments
                .iter()
                .map(|(name, value)| (*name, value.as_str()))
                .collect::<Vec<_>>();
            toasts.success(message(locale, key, &arguments), now);
        }
        sections::Notice::Warning(key) => toasts.warning(message(locale, key, &[]), now),
        sections::Notice::Failure(key) => toasts.error(message(locale, key, &[]), now),
        sections::Notice::Error { error, fallback } => {
            let described = taide_native_ui::toast::describe_error(locale, &error);
            let title = match fallback {
                Some(key) if described.is_empty() => message(locale, key, &[]),
                _ => described,
            };
            toasts.error(title, now);
        }
        sections::Notice::SettingsFailed(error) => {
            toasts.settings_failed(locale, &error, now);
        }
    }
}

#[derive(Default)]
pub struct Sections {
    pending: BTreeMap<u32, Pending>,
    finished: Vec<sections::Reply>,
}

enum Pending {
    Request(sections::Request),
    AiTokenSaved {
        provider: AiProviderId,
        sequence: u64,
    },
    SyncConnected,
    RemotePasswordSet,
}

enum Plan {
    Call { call: Call, pending: Pending },
    Finished(sections::Reply),
}

impl Sections {
    pub fn submit(
        &mut self,
        request: sections::Request,
        invoke: &mut dyn FnMut(&str, Value) -> Result<u32, InvokeError>,
    ) {
        match plan(request) {
            Plan::Finished(reply) => self.finished.push(reply),
            Plan::Call { call, pending } => match invoke(call.command, call.args) {
                Ok(seq) => {
                    self.pending.insert(seq, pending);
                }
                Err(error) => self.finished.push(failed(pending, invocation_error(error))),
            },
        }
    }

    pub fn response(&mut self, seq: u32, result: &Result<ResponsePayload, Value>) -> bool {
        let Some(pending) = self.pending.remove(&seq) else {
            return false;
        };
        self.finished.push(reply(pending, result));
        true
    }

    pub fn disconnected(&mut self) {
        let error = invocation_error(InvokeError::Closed);
        for (_, pending) in std::mem::take(&mut self.pending) {
            self.finished.push(failed(pending, error.clone()));
        }
    }

    pub fn take_finished(&mut self) -> Vec<sections::Reply> {
        std::mem::take(&mut self.finished)
    }
}

fn plan(request: sections::Request) -> Plan {
    match request {
        sections::Request::Act(sections::Action::SyncConnect(token)) => Plan::Call {
            call: Call {
                command: "sync_connect",
                args: json!({"pat": token.expose()}),
            },
            pending: Pending::SyncConnected,
        },
        sections::Request::Act(sections::Action::AiSetToken {
            provider,
            token,
            sequence,
        }) => Plan::Call {
            call: Call {
                command: "ai_set_token",
                args: json!({"provider": provider, "token": token.expose()}),
            },
            pending: Pending::AiTokenSaved { provider, sequence },
        },
        sections::Request::Act(sections::Action::RemoteSetPassword(password)) => Plan::Call {
            call: Call {
                command: "remote_set_password",
                args: json!({"password": password.expose()}),
            },
            pending: Pending::RemotePasswordSet,
        },
        sections::Request::Act(sections::Action::CopyInstallHint(_)) => {
            Plan::Finished(sections::Reply::HintCopied(Err(clipboard_unavailable())))
        }
        sections::Request::Act(sections::Action::VsixExtract { ticket, .. }) => {
            Plan::Finished(sections::Reply::VsixExtracted {
                ticket,
                result: Err(vsix_unavailable()),
            })
        }
        sections::Request::Act(sections::Action::VsixSaveThemes {
            themes,
            extension,
            ticket,
        }) => Plan::Finished(sections::Reply::VsixThemesSaved {
            ticket,
            count: themes.len(),
            extension,
            result: Err(vsix_unavailable()),
        }),
        sections::Request::Act(sections::Action::VsixImportGrammars { ticket, .. }) => {
            Plan::Finished(sections::Reply::VsixGrammarsImported {
                ticket,
                result: Err(vsix_unavailable()),
            })
        }
        request => match call(&request) {
            Some(call) => Plan::Call {
                call,
                pending: Pending::Request(request),
            },
            None => Plan::Finished(request.failed(vsix_unavailable())),
        },
    }
}

fn call(request: &sections::Request) -> Option<Call> {
    match request {
        sections::Request::Fetch { query, .. } => Some(match query {
            sections::Query::LspServers => Call {
                command: "lsp_detect_servers",
                args: Value::Null,
            },
            sections::Query::AiTokens => Call {
                command: "ai_token_status",
                args: Value::Null,
            },
            sections::Query::AiModels(provider) => Call {
                command: "ai_list_models",
                args: json!({"provider": provider}),
            },
            sections::Query::Plugins => Call {
                command: "plugin_list",
                args: Value::Null,
            },
            sections::Query::SyncStatus => Call {
                command: "sync_status",
                args: Value::Null,
            },
            sections::Query::RemoteStatus => Call {
                command: "remote_status",
                args: Value::Null,
            },
            sections::Query::CliStatus => Call {
                command: "agent_cli_status",
                args: Value::Null,
            },
            sections::Query::HooksStatus(target) => Call {
                command: "agent_hooks_status",
                args: json!({"projectId": target.project, "agentName": target.agent}),
            },
        }),
        sections::Request::Act(action) => match action {
            sections::Action::LspInstall(server) => Some(Call {
                command: "lsp_install",
                args: json!({"serverId": server}),
            }),
            sections::Action::LspCancel(server) => Some(Call {
                command: "lsp_install_cancel",
                args: json!({"serverId": server}),
            }),
            sections::Action::AiClearToken(provider) => Some(Call {
                command: "ai_clear_token",
                args: json!({"provider": provider}),
            }),
            sections::Action::PluginReload => Some(Call {
                command: "plugin_reload",
                args: Value::Null,
            }),
            sections::Action::PluginUninstall { id } => Some(Call {
                command: "plugin_uninstall",
                args: json!({"pluginId": id}),
            }),
            sections::Action::PluginInstall(path) => Some(Call {
                command: "plugin_install",
                args: json!({"sourcePath": path}),
            }),
            sections::Action::SyncDisconnect => Some(Call {
                command: "sync_disconnect",
                args: Value::Null,
            }),
            sections::Action::SyncUpload => Some(Call {
                command: "sync_upload",
                args: Value::Null,
            }),
            sections::Action::SyncDownload { force, .. } => Some(Call {
                command: "sync_download",
                args: json!({"force": force}),
            }),
            sections::Action::RemoteIssueLink { .. } => Some(Call {
                command: "remote_issue_link",
                args: Value::Null,
            }),
            sections::Action::RemoteRevoke => Some(Call {
                command: "remote_revoke_sessions",
                args: Value::Null,
            }),
            sections::Action::RemoteClearPassword => Some(Call {
                command: "remote_clear_password",
                args: Value::Null,
            }),
            sections::Action::UpdateSettings(change) => Some(Call {
                command: "settings_update",
                args: json!({"patch": change.patch()}),
            }),
            sections::Action::CliInstall => Some(Call {
                command: "agent_cli_install",
                args: Value::Null,
            }),
            sections::Action::CliUninstall => Some(Call {
                command: "agent_cli_uninstall",
                args: Value::Null,
            }),
            sections::Action::Hooks { target, change } => Some(Call {
                command: match change {
                    sections::HookChange::Install => "agent_hooks_install",
                    sections::HookChange::Uninstall => "agent_hooks_uninstall",
                },
                args: json!({"projectId": target.project, "agentName": target.agent}),
            }),
            sections::Action::OpenNotificationSettings => Some(Call {
                command: "notification_open_system_settings",
                args: Value::Null,
            }),
            sections::Action::SendTestNotification { title, body, .. } => Some(Call {
                command: "notification_notify",
                args: json!({
                    "category": taide_model::notification::NotificationCategory::Error,
                    "title": title,
                    "body": body,
                }),
            }),
            sections::Action::PerfRead { .. } => Some(Call {
                command: "perf_snapshot",
                args: Value::Null,
            }),
            sections::Action::PerfReset { .. } => Some(Call {
                command: "perf_reset",
                args: Value::Null,
            }),
            sections::Action::SyncConnect(_)
            | sections::Action::AiSetToken { .. }
            | sections::Action::RemoteSetPassword(_)
            | sections::Action::CopyInstallHint(_)
            | sections::Action::VsixExtract { .. }
            | sections::Action::VsixSaveThemes { .. }
            | sections::Action::VsixImportGrammars { .. } => None,
        },
    }
}

fn request_reply(
    request: &sections::Request,
    result: &Result<ResponsePayload, Value>,
) -> sections::Reply {
    let value = json_payload(result);
    match request {
        sections::Request::Fetch { query, generation } => match query {
            sections::Query::LspServers => sections::Reply::LspServers {
                generation: *generation,
                result: value.and_then(decode::<Vec<LspServerDetection>>),
            },
            sections::Query::AiTokens => sections::Reply::AiTokens {
                generation: *generation,
                result: value.and_then(decode::<AiTokenStatus>),
            },
            sections::Query::AiModels(provider) => sections::Reply::AiModels {
                provider: *provider,
                generation: *generation,
                result: value.and_then(decode::<Vec<AiModelInfo>>),
            },
            sections::Query::Plugins => sections::Reply::Plugins {
                generation: *generation,
                result: value.and_then(decode::<Vec<LoadedPlugin>>),
            },
            sections::Query::SyncStatus => sections::Reply::SyncStatus {
                generation: *generation,
                result: value.and_then(decode::<SyncStatus>),
            },
            sections::Query::RemoteStatus => sections::Reply::RemoteStatus {
                generation: *generation,
                result: value.and_then(decode::<RemoteStatus>),
            },
            sections::Query::CliStatus => sections::Reply::CliStatus {
                generation: *generation,
                result: value.and_then(decode::<CliInstallStatus>),
            },
            sections::Query::HooksStatus(target) => sections::Reply::HooksStatus {
                target: target.clone(),
                generation: *generation,
                result: value.and_then(decode::<AgentHooksStatus>),
            },
        },
        sections::Request::Act(action) => match action {
            sections::Action::LspInstall(server) => sections::Reply::LspInstalled {
                server: server.clone(),
                result: value.map(|_| ()),
            },
            sections::Action::LspCancel(_) => sections::Reply::LspCancelled(value.map(|_| ())),
            sections::Action::CopyInstallHint(_) => {
                sections::Reply::HintCopied(Err(clipboard_unavailable()))
            }
            sections::Action::AiSetToken {
                provider, sequence, ..
            } => sections::Reply::AiTokenSaved {
                provider: *provider,
                sequence: *sequence,
                result: value.map(|_| ()),
            },
            sections::Action::AiClearToken(provider) => sections::Reply::AiTokenCleared {
                provider: *provider,
                result: value.map(|_| ()),
            },
            sections::Action::PluginReload => {
                sections::Reply::PluginsReloaded(value.and_then(decode::<Vec<LoadedPlugin>>))
            }
            sections::Action::PluginUninstall { .. } => {
                sections::Reply::PluginUninstalled(value.and_then(decode::<Vec<LoadedPlugin>>))
            }
            sections::Action::PluginInstall(_) => {
                sections::Reply::PluginInstalled(value.map(|_| ()))
            }
            sections::Action::VsixExtract { ticket, .. } => sections::Reply::VsixExtracted {
                ticket: *ticket,
                result: Err(vsix_unavailable()),
            },
            sections::Action::VsixSaveThemes {
                themes,
                extension,
                ticket,
            } => sections::Reply::VsixThemesSaved {
                ticket: *ticket,
                count: themes.len(),
                extension: extension.clone(),
                result: Err(vsix_unavailable()),
            },
            sections::Action::VsixImportGrammars { ticket, .. } => {
                sections::Reply::VsixGrammarsImported {
                    ticket: *ticket,
                    result: Err(vsix_unavailable()),
                }
            }
            sections::Action::SyncConnect(_) => {
                sections::Reply::SyncConnected(value.and_then(decode::<SyncStatus>))
            }
            sections::Action::SyncDisconnect => {
                sections::Reply::SyncDisconnected(value.and_then(decode::<SyncStatus>))
            }
            sections::Action::SyncUpload => {
                sections::Reply::SyncUploaded(value.and_then(decode::<SyncStatus>))
            }
            sections::Action::SyncDownload { force, owner } => sections::Reply::SyncDownloaded {
                force: *force,
                owner: *owner,
                result: value.and_then(decode::<SyncDownloadResult>),
            },
            sections::Action::RemoteIssueLink { owner } => sections::Reply::RemoteLinkIssued {
                owner: *owner,
                result: value
                    .and_then(decode::<RemoteLinkInfo>)
                    .map(|link| (link, Err(clipboard_unavailable()))),
            },
            sections::Action::RemoteRevoke => sections::Reply::RemoteRevoked(value.map(|_| ())),
            sections::Action::RemoteSetPassword(_) => {
                sections::Reply::RemotePasswordSet(value.map(|_| ()))
            }
            sections::Action::RemoteClearPassword => {
                sections::Reply::RemotePasswordCleared(value.map(|_| ()))
            }
            sections::Action::UpdateSettings(_) => {
                sections::Reply::SettingsUpdated(value.map(|_| ()))
            }
            sections::Action::CliInstall => {
                sections::Reply::CliInstalled(value.and_then(decode::<CliInstallStatus>).map(
                    |status| sections::CliOutcome {
                        status,
                        is_cancelled: false,
                    },
                ))
            }
            sections::Action::CliUninstall => {
                sections::Reply::CliUninstalled(value.and_then(decode::<CliInstallStatus>).map(
                    |status| sections::CliOutcome {
                        status,
                        is_cancelled: false,
                    },
                ))
            }
            sections::Action::Hooks { target, change } => sections::Reply::HooksChanged {
                target: target.clone(),
                change: *change,
                result: value.and_then(decode::<AgentHooksStatus>),
            },
            sections::Action::OpenNotificationSettings => {
                sections::Reply::NotificationSettingsOpened(value.map(|_| ()))
            }
            sections::Action::SendTestNotification { .. } => {
                sections::Reply::TestNotification(value.and_then(decode::<NotificationDelivery>))
            }
            sections::Action::PerfRead { ticket } => sections::Reply::PerfRead {
                ticket: *ticket,
                result: value.and_then(decode),
            },
            sections::Action::PerfReset { ticket } => sections::Reply::PerfReset {
                ticket: *ticket,
                result: value.map(|_| ()),
            },
        },
    }
}

fn failed(pending: Pending, error: AppError) -> sections::Reply {
    match pending {
        Pending::Request(request) => request.failed(error),
        Pending::AiTokenSaved { provider, sequence } => sections::Reply::AiTokenSaved {
            provider,
            sequence,
            result: Err(error),
        },
        Pending::SyncConnected => sections::Reply::SyncConnected(Err(error)),
        Pending::RemotePasswordSet => sections::Reply::RemotePasswordSet(Err(error)),
    }
}

fn reply(pending: Pending, result: &Result<ResponsePayload, Value>) -> sections::Reply {
    match pending {
        Pending::Request(request) => request_reply(&request, result),
        Pending::AiTokenSaved { provider, sequence } => sections::Reply::AiTokenSaved {
            provider,
            sequence,
            result: json_payload(result).map(|_| ()),
        },
        Pending::SyncConnected => {
            sections::Reply::SyncConnected(json_payload(result).and_then(decode::<SyncStatus>))
        }
        Pending::RemotePasswordSet => {
            sections::Reply::RemotePasswordSet(json_payload(result).map(|_| ()))
        }
    }
}

fn clipboard_unavailable() -> AppError {
    AppError::Forbidden("remote clipboard is unavailable".into())
}

fn vsix_unavailable() -> AppError {
    AppError::Forbidden("remote VSIX dialog is unavailable".into())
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

#[cfg(all(test, feature = "inspection"))]
mod settings_tests {
    use std::collections::BTreeMap;

    use egui::Rect;
    use taide_model::error::AppError;
    use taide_model::ids::{PaneId, ProjectId, TabId};
    use taide_model::locale::ResolvedLocale;
    use taide_model::settings::Settings;
    use taide_model::theme::{ResolvedTheme, ThemeType};
    use taide_native_ui::settings_owner::Owner;
    use taide_native_ui::settings_sections_data as sections;
    use taide_native_ui::settings_view::{Appearance, Views};
    use taide_native_ui::theme_editor_tokens::COLORS;
    use taide_native_ui::toast::{Instant, Toasts};

    use serde_json::{Value, json};

    use super::sections::Reply;
    use super::{Sections, show_notice, show_settings};

    const SCREEN: [f32; 2] = [1200.0, 900.0];

    fn theme() -> ResolvedTheme {
        ResolvedTheme {
            id: "taide-dark".into(),
            name: "Synthetic theme".into(),
            theme_type: ThemeType::Dark,
            colors: COLORS
                .iter()
                .flat_map(|(namespace, keys)| {
                    keys.iter()
                        .map(move |key| (format!("{namespace}.{key}"), "#123456".into()))
                })
                .collect(),
            syntax: BTreeMap::new(),
            terminal: BTreeMap::new(),
            token_colors: None,
            syntax_overrides: Vec::new(),
            warnings: Vec::new(),
            author: None,
            license: None,
            source: None,
        }
    }

    fn locale() -> ResolvedLocale {
        ResolvedLocale {
            id: "en".into(),
            name: "English".into(),
            messages: BTreeMap::new(),
            warnings: Vec::new(),
        }
    }

    fn owner() -> Owner {
        Owner {
            project: ProjectId::new(),
            pane: PaneId::new(),
            tab: TabId::new(),
        }
    }

    #[test]
    fn 원격_설정은_hosted_다섯_section을_보이고_performance는_숨긴다() {
        let mut views = Views::default();
        let context = egui::Context::default();
        let settings = Settings::default();
        let appearance = Appearance::new(&theme()).unwrap();
        let locale = locale();
        views.begin_frame();
        let mut output = None;
        let mut drawing = context.run_ui(
            egui::RawInput {
                screen_rect: Some(Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(SCREEN[0], SCREEN[1]),
                )),
                ..Default::default()
            },
            |ui| {
                output = Some(show_settings(
                    &mut views,
                    ui,
                    owner(),
                    &settings,
                    &locale,
                    &appearance,
                    &[],
                ));
            },
        );
        drawing.textures_delta.clear();
        views.finish_frame();
        let output = output.unwrap();
        for title in [
            "settings.lspStatus",
            "settings.aiSectionTitle",
            "settings.plugins",
            "settings.syncSectionTitle",
            "remote.title",
        ] {
            assert!(
                output.traces.iter().any(|trace| trace.field == title),
                "missing {title}"
            );
        }
        assert!(
            !output
                .traces
                .iter()
                .any(|trace| trace.field == "settings.performance"),
            "Performance must stay hidden remotely"
        );
    }

    #[test]
    fn 원격_설정의_거부된_동작은_원본_오류_toast를_보인다() {
        let mut port = Sections::default();
        let mut calls = Vec::new();
        let mut record = |command: &str, args: Value| {
            calls.push((command.to_string(), args));
            Ok(1)
        };
        port.submit(
            sections::Request::Act(sections::Action::LspInstall("typescript".into())),
            &mut record,
        );
        assert_eq!(calls[0].0, "lsp_install");
        assert_eq!(calls[0].1, serde_json::json!({"serverId": "typescript"}));
        let error = AppError::Forbidden("remote command rejected".into());
        assert!(port.response(1, &Err(serde_json::to_value(&error).unwrap())));
        let reply = port.take_finished().pop().unwrap();
        let mut data = sections::Data::default();
        let notice = data.accept(reply, Instant::now()).unwrap();
        let mut toasts = Toasts::new().unwrap();
        show_notice(notice, &locale(), &mut toasts, Instant::now());
        assert_eq!(toasts.inspection()[0].title, "remote command rejected");
    }

    #[test]
    fn 원격_설정의_다섯_section_조회는_원격_명령으로_나간다() {
        let expected = [
            ("lsp_detect_servers", sections::Query::LspServers),
            ("ai_token_status", sections::Query::AiTokens),
            ("plugin_list", sections::Query::Plugins),
            ("sync_status", sections::Query::SyncStatus),
            ("remote_status", sections::Query::RemoteStatus),
        ];
        for (command, query) in expected {
            let mut port = Sections::default();
            let mut calls = Vec::new();
            let mut record = |command: &str, args: Value| {
                calls.push((command.to_string(), args));
                Ok(1)
            };
            port.submit(
                sections::Request::Fetch {
                    query,
                    generation: 1,
                },
                &mut record,
            );
            assert_eq!(calls[0].0, command);
            assert!(calls[0].1.is_null());
            assert!(port.response(1, &Ok(crate::ResponsePayload::Json(json!({})))));
            let reply = port.take_finished().pop().unwrap();
            assert!(matches!(
                reply,
                Reply::LspServers { .. }
                    | Reply::AiTokens { .. }
                    | Reply::Plugins { .. }
                    | Reply::SyncStatus { .. }
                    | Reply::RemoteStatus { .. }
            ));
        }
    }
}
