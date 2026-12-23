use std::collections::BTreeSet;

use super::dialogs::{self, Alert, Choice, Size};
use super::*;
use crate::settings_code_controls::{TextDraft, trim_text};
use crate::settings_controls::HostedChange;
use crate::settings_sections_data::{
    Action, Busy, Data, HookChange, HookTarget, OwnerEvent, PickPurpose, Progress, Query, Secret,
    Status, VsixEvent, VsixExtraction,
};
use taide_model::agent::HookInstallScope;
use taide_model::ai::AiProviderId;
use taide_model::app::{AppFileTarget, PromptTemplateId};
use taide_model::ids::ProjectId;
use taide_model::lsp::{LspInstallPhase, LspInstallStrategy, LspServerDetection};
use taide_model::plugin::{LoadedPlugin, PluginErrorCode};
use taide_model::project::ProjectRef;
use taide_model::vsix::VsixThemeImportFailure;

const HOOK_AGENTS: [(&str, &str, HookInstallScope); 5] = [
    (
        "claude",
        "settings.agentHooksAgentClaude",
        HookInstallScope::Project,
    ),
    (
        "codex",
        "settings.agentHooksAgentCodex",
        HookInstallScope::User,
    ),
    (
        "gemini",
        "settings.agentHooksAgentGemini",
        HookInstallScope::User,
    ),
    (
        "opencode",
        "settings.agentHooksAgentOpencode",
        HookInstallScope::User,
    ),
    ("pi", "settings.agentHooksAgentPi", HookInstallScope::User),
];
const HOOKS_TOGGLE_GAP: f32 = 8.0;
const HOOKS_LIST_GAP: f32 = 12.0;
const HOOK_ROW_PADDING_Y: i8 = 6;
const HOOK_ROW_RADIUS: u8 = 4;
const PERF_HEADING_GAP: f32 = 4.0;
const ROW_PADDING_X: i8 = 12;
const ROW_PADDING_Y: i8 = 8;
const LIST_GAP: f32 = 6.0;
const LSP_ROW_GAP: f32 = 4.0;
const TOKEN_ROW_GAP: f32 = 6.0;
const HEADER_GAP: f32 = 8.0;
const INLINE_GAP: f32 = 6.0;
const INDENT: i8 = 22;
const BADGE_TEXT_SIZE: f32 = 10.0;
const BADGE_LINE_HEIGHT: f32 = BADGE_TEXT_SIZE * LINE_HEIGHT / TEXT_SIZE;
const BADGE_PADDING_X: f32 = 4.0;
const BADGE_RADIUS: u8 = 4;
const BADGE_BORDER_OPACITY: f32 = 0.4;
const XS_BUTTON_HEIGHT: f32 = 24.0;
const COPY_ICON_SIZE: f32 = 12.0;
const PROGRESS_HEIGHT: f32 = 4.0;
const PROGRESS_GAP: f32 = 4.0;
const SPIN_SECONDS: f64 = 1.0;
const ROTATION_ORIGIN: f32 = 0.5;
const BYTES_PER_KIB: f64 = 1024.0;
const BYTES_PER_MIB: f64 = BYTES_PER_KIB * 1024.0;
const ONE_DECIMAL_SCALE: f64 = 10.0;
const EXPERIMENTAL_SERVERS: [&str; 1] = ["expert"];
const DEFAULT_AI_PROVIDER: AiProviderId = AiProviderId::OllamaCloud;
const AI_PROVIDERS: [(AiProviderId, &str); 5] = [
    (AiProviderId::OllamaCloud, "settings.aiProviderOllamaCloud"),
    (AiProviderId::Codex, "settings.aiProviderCodex"),
    (AiProviderId::Anthropic, "settings.aiProviderAnthropic"),
    (AiProviderId::Gemini, "settings.aiProviderGemini"),
    (AiProviderId::Omlx, "settings.aiProviderOmlx"),
];
const PROMPTS: [(PromptTemplateId, &str); 3] = [
    (PromptTemplateId::AutoTabDefault, "prompts.autoTabTitle"),
    (
        PromptTemplateId::InlineEditDefault,
        "prompts.inlineEditTitle",
    ),
    (
        PromptTemplateId::CommitMessageDefault,
        "prompts.commitMessageTitle",
    ),
];
const PROMPT_LIST_TOP: i8 = 12;
const BORDER_TOP_INSET: i8 = BORDER_WIDTH as i8 + PROMPT_LIST_TOP;
const ACTION_ICON_SIZE: f32 = 14.0;
const PLUGIN_ROW_GAP: f32 = 2.0;
const PLUGIN_INLINE_GAP: f32 = 8.0;
const PLUGIN_SECTION_GAP: f32 = 12.0;
const EMPTY_PADDING_Y: i8 = 16;
const EMPTY_LINE_GAP: f32 = 4.0;
const DASH_LENGTH: f32 = 3.0;
const VSIX_LIST_HEIGHT: f32 = 256.0;
const VSIX_ROW_PADDING_X: i8 = 8;
const VSIX_ROW_PADDING_Y: i8 = 6;
const VSIX_ROW_RADIUS: u8 = 4;
const VSIX_SECTION_GAP: f32 = 8.0;
const VSIX_DETAIL_GAP: f32 = 6.0;
const VSIX_WARNING_GAP: f32 = 2.0;
const VSIX_WARNING_ICON: f32 = 12.0;
const VSIX_ROW_CONTENT_HEIGHT: f32 = LINE_HEIGHT * 2.0;
const FAILED_ROW_OPACITY: f32 = 0.5;
const DUPLICATE_SEPARATOR: &str = " / ";
const GITHUB_TOKEN_CREATE_URL: &str =
    "https://github.com/settings/tokens/new?scopes=gist&description=TAIDE%20Sync";
const SECTION_GAP: f32 = 8.0;
const HINT_GAP: f32 = 2.0;
const NEWER_BADGE_OPACITY: f32 = 0.15;
const NEWER_BADGE_PADDING_X: i8 = 6;
const NEWER_BADGE_PADDING_Y: i8 = 2;

pub(super) struct Appearance {
    agent_running: Color32,
    badge: Color32,
    warning: Color32,
    pub(super) error: Color32,
    success: Color32,
    separator: Color32,
}

impl Appearance {
    pub(super) fn new(theme: &ResolvedTheme) -> AppResult<Self> {
        Ok(Self {
            agent_running: color(theme, "appSidebar.iconAgentRunning")?,
            badge: color(theme, "appSidebar.badge")?,
            warning: color(theme, "statusIndicator.warning")?,
            error: color(theme, "statusIndicator.error")?,
            success: color(theme, "statusIndicator.success")?,
            separator: color(theme, "modal.separator")?,
        })
    }
}

/// Marks a Settings frame drawn inside the native application, which adds the host-backed sections.
#[derive(Clone, Copy, Debug)]
pub struct Host<'a> {
    /// Formats an RFC 3339 sync time for display; `None` keeps the stored text.
    pub format_time: fn(&str) -> Option<String>,
    /// Open projects whose agent hooks Settings lists.
    pub projects: &'a [ProjectRef],
    /// Shows the macOS-only `taide` shell command row.
    pub is_macos: bool,
    /// Shows the development build notification hint.
    pub is_dev_build: bool,
    /// Adds the Performance section while instrumentation is on.
    pub is_perf_enabled: bool,
}

/// Settings owner state that outlives a theme or snippet editor replacing the sections.
#[derive(Default)]
struct Container {
    owner: Option<u64>,
    is_sync_conflict_open: bool,
}

/// Section-level state of one Settings owner; it is dropped while a theme or snippet editor replaces
/// the sections.
#[derive(Default)]
pub struct OwnerState {
    mounted: bool,
    ollama_cloud_token: String,
    codex_token: String,
    anthropic_token: String,
    gemini_token: String,
    omlx_key: String,
    omlx_url: Option<TextDraft>,
    is_omlx_url_committed: bool,
    provider: code_view::Picker,
    model: code_view::Picker,
    uninstall: Option<(String, String, dialogs::Focus)>,
    vsix_ticket: Option<u64>,
    vsix: Option<VsixDialog>,
    returning_focus: Option<dialogs::Returning>,
    sync_token: String,
    sync_download: Option<Id>,
    sync_conflict: Option<dialogs::Focus>,
    hooks_consent: Option<(ProjectId, dialogs::Focus)>,
    is_hooks_list_shown: bool,
    perf_ticket: Option<u64>,
    perf_snapshot: Option<String>,
    is_perf_busy: bool,
    container: Container,
}

enum Grammars {
    Idle,
    Importing,
    Imported,
    Failed(AppError),
}

struct VsixDialog {
    ticket: u64,
    extraction: VsixExtraction,
    selected: BTreeSet<String>,
    focus: dialogs::Focus,
    confirm: Option<dialogs::Focus>,
    returning_focus: Option<dialogs::Returning>,
    is_saving: bool,
    grammars: Grammars,
}

impl VsixDialog {
    fn new(ticket: u64, extraction: VsixExtraction, origin: Id) -> Self {
        let selected = extraction
            .candidates
            .iter()
            .filter(|candidate| candidate.failure.is_none())
            .map(|candidate| candidate.key.clone())
            .collect();
        Self {
            ticket,
            extraction,
            selected,
            focus: dialogs::Focus::open(origin),
            confirm: None,
            returning_focus: None,
            is_saving: false,
            grammars: Grammars::Idle,
        }
    }

    fn selected(&self) -> impl Iterator<Item = &taide_model::vsix::VsixThemeCandidate> {
        self.extraction
            .candidates
            .iter()
            .filter(|candidate| self.selected.contains(&candidate.key) && candidate.theme.is_some())
    }

    fn duplicates(&self, locale: &ResolvedLocale) -> Vec<String> {
        self.selected()
            .filter(|candidate| candidate.id_collides)
            .map(|candidate| {
                message(
                    locale,
                    "settings.themeImportDuplicate",
                    &[("name", &candidate.id)],
                )
            })
            .collect()
    }

    fn persist(&mut self, data: &mut Data, locale: &ResolvedLocale) {
        let mut used = self
            .extraction
            .existing_ids
            .iter()
            .cloned()
            .collect::<std::collections::HashSet<_>>();
        let themes = self
            .selected()
            .filter_map(|candidate| {
                let theme = candidate.theme.as_ref()?;
                let (id, name) = if candidate.id_collides {
                    (
                        crate::theme_draft::unique_theme_id(&theme.name, &used),
                        message(
                            locale,
                            "themeEditor.duplicateNameTemplate",
                            &[("name", &theme.name)],
                        ),
                    )
                } else {
                    (theme.id.clone(), theme.name.clone())
                };
                used.insert(id.clone());
                Some(taide_model::theme::Theme {
                    id,
                    name,
                    ..theme.clone()
                })
            })
            .collect();
        self.is_saving = true;
        data.act(Action::VsixSaveThemes {
            themes,
            extension: self.extraction.extension.clone(),
            ticket: self.ticket,
        });
    }
}

impl OwnerState {
    pub(super) fn mount(&mut self) -> bool {
        !std::mem::replace(&mut self.mounted, true)
    }

    pub fn reset_section_state(&mut self) {
        let container = std::mem::take(&mut self.container);
        *self = Self {
            container,
            ..Self::default()
        };
    }

    /// Delivers the host results addressed to this owner.
    pub(super) fn receive(&mut self, data: &mut Data) {
        if self.container.owner.is_none() {
            self.container.owner = data.next_owner();
        }
        let Some(owner) = self.container.owner else {
            return;
        };
        let perf = self
            .perf_ticket
            .map(|ticket| data.take_owner_events(ticket));
        for event in data
            .take_owner_events(owner)
            .into_iter()
            .chain(perf.into_iter().flatten())
        {
            match event {
                OwnerEvent::SyncConflict => self.container.is_sync_conflict_open = true,
                OwnerEvent::PerfRead(snapshot) => {
                    self.perf_snapshot = Some(snapshot);
                    self.is_perf_busy = false;
                }
                OwnerEvent::PerfReset => {
                    self.perf_snapshot = None;
                    self.is_perf_busy = false;
                }
                OwnerEvent::PerfFailed => self.is_perf_busy = false,
            }
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Variant {
    Outline,
    Ghost,
}

fn to_fixed_one(value: f64) -> String {
    format!(
        "{:.1}",
        (value * ONE_DECIMAL_SCALE).round() / ONE_DECIMAL_SCALE
    )
}

fn format_bytes(bytes: f64) -> String {
    if bytes < BYTES_PER_KIB {
        return format!("{bytes}B");
    }
    if bytes < BYTES_PER_MIB {
        return format!("{}KB", to_fixed_one(bytes / BYTES_PER_KIB));
    }
    format!("{}MB", to_fixed_one(bytes / BYTES_PER_MIB))
}

fn row_frame(appearance: &super::Appearance) -> egui::Frame {
    egui::Frame::NONE
        .stroke(Stroke::new(BORDER_WIDTH, appearance.border))
        .corner_radius(ROW_RADIUS)
        .inner_margin(egui::Margin::symmetric(ROW_PADDING_X, ROW_PADDING_Y))
}

fn indented<R>(ui: &mut Ui, add: impl FnOnce(&mut Ui) -> R) -> R {
    egui::Frame::NONE
        .inner_margin(egui::Margin {
            left: INDENT,
            ..egui::Margin::ZERO
        })
        .show(ui, add)
        .inner
}

impl Variant {
    fn button(self) -> ui_button::Variant {
        match self {
            Self::Outline => ui_button::Variant::Outline,
            Self::Ghost => ui_button::Variant::Ghost,
        }
    }
}

fn xs_button(
    ui: &mut Ui,
    label: &str,
    variant: Variant,
    enabled: bool,
    appearance: &super::Appearance,
) -> egui::Response {
    let spec = rows::fitted(ui, xs_spec(label, variant, enabled));
    ui_button::show(ui, spec, &appearance.tokens)
}

fn xs_spec(label: &str, variant: Variant, enabled: bool) -> Spec<'_> {
    Spec::new(label, variant.button(), ui_button::Size::Xs).enabled(enabled)
}

struct HeaderStatus<'a> {
    is_ok: bool,
    name: &'a str,
    badge: Option<String>,
    status: &'a str,
    action: Option<Spec<'a>>,
}

fn header(
    ui: &mut Ui,
    icons: &Icons,
    HeaderStatus {
        is_ok,
        name,
        badge,
        status,
        action,
    }: HeaderStatus<'_>,
    appearance: &super::Appearance,
) -> Option<egui::Response> {
    let tone = if is_ok {
        appearance.sections.agent_running
    } else {
        appearance.sections.badge
    };
    let height = if action.is_some() {
        XS_BUTTON_HEIGHT
    } else {
        LINE_HEIGHT
    };
    let title = |ui: &mut Ui| {
        let icon = if is_ok {
            Icon::CircleCheck
        } else {
            Icon::CircleX
        };
        if let Some(image) = icons.image(icon, tone) {
            ui.add(image);
        }
        let family = crate::font_families::medium(ui);
        let name = xs_text(name, appearance.foreground).family(family);
        ui.add(truncated_line(name));
    };
    let show_action = |ui: &mut Ui, action: Option<Spec<'_>>| {
        action.map(|action| {
            let action = rows::fitted(ui, action);
            ui_button::show(ui, action, &appearance.tokens)
        })
    };
    let fixed = [
        Some(Icon::CircleCheck.size()),
        badge.as_deref().map(|badge| badge_size(ui, badge).x),
        Some(rows::text_width(ui, status)),
        action.as_ref().map(|action| action.natural_width(ui)),
    ]
    .into_iter()
    .flatten()
    .map(|width| width + HEADER_GAP)
    .sum::<f32>();
    let row = egui::vec2(ui.available_width(), height);
    if !rows::has_name_room(ui, name, fixed) {
        let line = egui::vec2(row.x, LINE_HEIGHT);
        let layout = egui::Layout::left_to_right(Align::Center);
        ui.allocate_ui_with_layout(line, layout, title);
        return indented(ui, |ui| {
            rows::wrapped(ui, HEADER_GAP, height, |ui| {
                if let Some(badge) = badge {
                    experimental_badge(ui, badge, appearance.sections.warning);
                }
                ui.add(rows::unbroken(ui, xs_text(status, tone)));
                show_action(ui, action)
            })
        });
    }
    let layout = egui::Layout::right_to_left(Align::Center);
    ui.allocate_ui_with_layout(row, layout, |ui| {
        ui.spacing_mut().item_spacing.x = HEADER_GAP;
        let response = show_action(ui, action);
        ui.add(line_text::Label::new(xs_text(status, tone)).extend());
        ui.with_layout(egui::Layout::left_to_right(Align::Center), |ui| {
            title(ui);
            if let Some(badge) = badge {
                experimental_badge(ui, badge, appearance.sections.warning);
            }
        });
        response
    })
    .inner
}

const BADGE_INSET: egui::Vec2 = egui::vec2(BADGE_PADDING_X + BORDER_WIDTH, BORDER_WIDTH);

fn badge_galley(ui: &Ui, label: &str, color: Color32) -> Arc<egui::Galley> {
    let mut job = egui::text::LayoutJob::simple_singleline(
        label.to_owned(),
        FontId::proportional(BADGE_TEXT_SIZE),
        color,
    );
    for section in &mut job.sections {
        section.format.line_height = Some(BADGE_LINE_HEIGHT);
    }
    ui.fonts_mut(|fonts| fonts.layout_job(job))
}

fn badge_size(ui: &Ui, label: &str) -> egui::Vec2 {
    let text = badge_galley(ui, label, Color32::PLACEHOLDER).size().x;
    egui::vec2(text, BADGE_LINE_HEIGHT) + BADGE_INSET / HALF
}

fn experimental_badge(ui: &mut Ui, label: String, color: Color32) {
    let galley = badge_galley(ui, &label, color);
    let (rect, response) = ui.allocate_exact_size(badge_size(ui, &label), Sense::hover());
    response.widget_info(|| {
        egui::WidgetInfo::labeled(egui::WidgetType::Label, ui.is_enabled(), galley.text())
    });
    ui.painter().rect_stroke(
        rect,
        BADGE_RADIUS,
        Stroke::new(BORDER_WIDTH, color.gamma_multiply(BADGE_BORDER_OPACITY)),
        egui::StrokeKind::Inside,
    );
    line_text::paint(ui.painter(), rect.min + BADGE_INSET, galley, color);
}

fn traced(output: &mut Output, _field: &'static str, response: egui::Response) -> egui::Response {
    #[cfg(any(test, feature = "inspection"))]
    output.traces.push(Trace::capture(_field, &response));
    #[cfg(not(any(test, feature = "inspection")))]
    let _ = output;
    response
}

/// Draws the `taide` shell command row, the agent hooks block and the IDE integration switch that
/// follow the agent status badge switch.
pub(super) fn interface(
    ui: &mut Ui,
    data: &mut Data,
    state: &mut OwnerState,
    mounting: bool,
    host: Host<'_>,
    settings: &Settings,
    ViewContext {
        locale,
        appearance,
        output,
    }: ViewContext<'_>,
) {
    let now = web_time::Instant::now();
    data.observe(Query::CliStatus, mounting, now);
    dialogs::settle(ui, &mut state.returning_focus);
    if host.is_macos {
        cli_row(ui, data, locale, appearance, output);
    }
    let enabled = settings.agent_hooks_enabled;
    let is_hooks_list_mounting = mounting || !state.is_hooks_list_shown;
    state.is_hooks_list_shown = enabled;
    ui.scope(|ui| {
        ui.spacing_mut().item_spacing.y = HOOKS_TOGGLE_GAP;
        if switch_control(
            ui,
            "settings.agentHooks",
            Some("settings.agentHooksHint"),
            enabled,
            locale,
            appearance,
            output,
        ) {
            output
                .changes
                .push(Change::Hosted(HostedChange::AgentHooks(!enabled)));
        }
        if enabled {
            hooks_list(
                ui,
                data,
                state,
                is_hooks_list_mounting,
                host,
                ViewContext {
                    locale,
                    appearance,
                    output,
                },
            );
        }
    });
    if switch_control(
        ui,
        "settings.ideIntegration",
        Some("settings.ideIntegrationHint"),
        settings.ide_integration_enabled,
        locale,
        appearance,
        output,
    ) {
        output
            .changes
            .push(Change::Hosted(HostedChange::IdeIntegration(
                !settings.ide_integration_enabled,
            )));
    }
    if state.hooks_consent.as_ref().is_some_and(|(project, _)| {
        !settings.agent_hooks_enabled || !host.projects.iter().any(|open| open.id == *project)
    }) {
        state.hooks_consent = None;
    }
    let consent = state.hooks_consent.as_mut().and_then(|(project, focus)| {
        let alert = Alert {
            title: message(locale, "agent.hooksConsentTitle", &[]),
            description: message(locale, "agent.hooksConsentDescription", &[]),
            action: message(locale, "agent.hooksInstall", &[]),
            is_destructive: false,
            size: Size::Default,
            alternative: None,
        };
        dialogs::alert(
            ui,
            ui.id().with("agent-hooks-consent"),
            focus,
            &alert,
            locale,
            appearance,
            output,
        )
        .map(|choice| (choice, project.clone()))
    });
    if let Some((choice, project)) = consent {
        if choice == Choice::Confirm {
            data.change_hooks(
                HookTarget {
                    project,
                    agent: HOOK_AGENTS[0].0,
                },
                HookChange::Install,
            );
        }
        if let Some((_, focus)) = state.hooks_consent.take() {
            state.returning_focus = focus.close();
        }
    }
}

fn cli_row(
    ui: &mut Ui,
    data: &mut Data,
    locale: &ResolvedLocale,
    appearance: &super::Appearance,
    output: &mut Output,
) {
    let status = match data.cli_status() {
        Status::Ready(status) => Some(status.clone()),
        Status::Pending | Status::Failed(_) => None,
    };
    let detail = status
        .as_ref()
        .filter(|status| status.installed)
        .map(|status| {
            if status.dangling {
                ("settings.cliStatusDangling", appearance.sections.warning)
            } else {
                ("settings.cliStatusInstalled", appearance.muted)
            }
        });
    let installed = status.as_ref().is_some_and(|status| status.installed);
    let dangling = status.as_ref().is_some_and(|status| status.dangling);
    let install = message(locale, "settings.cliInstallButton", &[]);
    let uninstall = message(locale, "settings.cliUninstallButton", &[]);
    let mut buttons = Vec::new();
    let mut actions = Vec::new();
    if !installed || dangling {
        let is_enabled = !data.is_busy(Busy::CliInstall);
        buttons.push(xs_spec(&install, Variant::Outline, is_enabled));
        actions.push(("settings.cliInstallButton", Action::CliInstall));
    }
    if installed {
        let is_enabled = !data.is_busy(Busy::CliUninstall);
        buttons.push(xs_spec(&uninstall, Variant::Outline, is_enabled));
        actions.push(("settings.cliUninstallButton", Action::CliUninstall));
    }
    let name = message(locale, "keymap.category.shellCommand", &[]);
    let lines = std::iter::once((name, appearance.foreground))
        .chain(detail.map(|(key, color)| (message(locale, key, &[]), color)))
        .collect::<Vec<_>>();
    let responses = rows::text_and_buttons(ui, &lines, HINT_GAP, (buttons, INLINE_GAP), appearance);
    for (response, (field, action)) in responses.into_iter().zip(actions) {
        if traced(output, field, response).clicked() {
            data.act(action);
        }
    }
}

fn hooks_list(
    ui: &mut Ui,
    data: &mut Data,
    state: &mut OwnerState,
    mounting: bool,
    host: Host<'_>,
    ViewContext {
        locale,
        appearance,
        output,
    }: ViewContext<'_>,
) {
    let now = web_time::Instant::now();
    ui.scope(|ui| {
        ui.spacing_mut().item_spacing.y = HOOKS_LIST_GAP;
        for (agent, label, scope) in HOOK_AGENTS {
            if scope == HookInstallScope::Project {
                ui.scope(|ui| {
                    ui.spacing_mut().item_spacing.y = LIST_GAP;
                    small(ui, message(locale, label, &[]), appearance.muted);
                    if host.projects.is_empty() {
                        small(
                            ui,
                            message(locale, "app.noProjectOpen", &[]),
                            appearance.muted,
                        );
                    }
                    for project in host.projects {
                        let target = HookTarget {
                            project: project.id.clone(),
                            agent,
                        };
                        data.observe(Query::HooksStatus(target.clone()), mounting, now);
                        ui.push_id(project.id.as_str(), |ui| {
                            hook_project_row(
                                ui,
                                data,
                                state,
                                &target,
                                project,
                                ViewContext {
                                    locale,
                                    appearance,
                                    output,
                                },
                            );
                        });
                    }
                });
                continue;
            }
            let target = HookTarget {
                project: ProjectId(String::new()),
                agent,
            };
            data.observe(Query::HooksStatus(target.clone()), mounting, now);
            hook_user_row(ui, data, &target, label, locale, appearance, output);
        }
    });
}

fn hook_project_row(
    ui: &mut Ui,
    data: &mut Data,
    state: &mut OwnerState,
    target: &HookTarget,
    project: &ProjectRef,
    ViewContext {
        locale,
        appearance,
        output,
    }: ViewContext<'_>,
) {
    egui::Frame::NONE
        .stroke(Stroke::new(BORDER_WIDTH, appearance.border))
        .corner_radius(HOOK_ROW_RADIUS)
        .inner_margin(egui::Margin::symmetric(ROW_PADDING_X, HOOK_ROW_PADDING_Y))
        .show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            let installed = match data.hooks_status(target) {
                Status::Pending => None,
                Status::Ready(status) => Some(status.installed),
                Status::Failed(_) => Some(false),
            };
            let (status, action) = match installed {
                None => (Some(("settings.loading", appearance.muted)), None),
                Some(true) => (
                    Some(("agent.hooksInstalled", appearance.sections.agent_running)),
                    Some(("agent.hooksUninstall", HookChange::Uninstall)),
                ),
                Some(false) => (None, Some(("agent.hooksInstall", HookChange::Install))),
            };
            let status = status.map(|(key, color)| (message(locale, key, &[]), color));
            let label = action.map(|(key, _)| message(locale, key, &[]));
            let button = action.zip(label.as_deref()).map(|((_, change), label)| {
                let is_enabled = !data.is_changing_hooks(target, change);
                xs_spec(label, Variant::Outline, is_enabled)
            });
            let fixed = [
                status.as_ref().map(|(text, _)| rows::text_width(ui, text)),
                button.as_ref().map(|button| button.natural_width(ui)),
            ]
            .into_iter()
            .flatten()
            .map(|width| width + HEADER_GAP)
            .sum::<f32>();
            let show_status = |ui: &mut Ui| {
                if let Some((text, color)) = status {
                    small(ui, text, color);
                }
            };
            let show_button = |ui: &mut Ui| {
                button.map(|button| {
                    let button = rows::fitted(ui, button);
                    ui_button::show(ui, button, &appearance.tokens)
                })
            };
            let show_name = |ui: &mut Ui| {
                let layout = egui::Layout::left_to_right(Align::Center);
                ui.with_layout(layout, |ui| {
                    ui.add(truncated_line(xs_text(
                        &project.name,
                        appearance.foreground,
                    )));
                });
            };
            let response = if rows::has_name_room(ui, &project.name, fixed) {
                ui.allocate_ui_with_layout(
                    egui::vec2(ui.available_width(), XS_BUTTON_HEIGHT),
                    egui::Layout::right_to_left(Align::Center),
                    |ui| {
                        ui.spacing_mut().item_spacing.x = HEADER_GAP;
                        let response = show_button(ui);
                        show_status(ui);
                        show_name(ui);
                        response
                    },
                )
                .inner
            } else {
                ui.spacing_mut().item_spacing.y = HINT_GAP;
                let line = egui::vec2(ui.available_width(), LINE_HEIGHT);
                let layout = egui::Layout::left_to_right(Align::Center);
                ui.allocate_ui_with_layout(line, layout, show_name);
                rows::wrapped(ui, HEADER_GAP, XS_BUTTON_HEIGHT, |ui| {
                    show_status(ui);
                    show_button(ui)
                })
            };
            let Some(((field, change), response)) = action.zip(response) else {
                return;
            };
            if !traced(output, field, response.clone()).clicked() {
                return;
            }
            if change == HookChange::Uninstall {
                data.change_hooks(target.clone(), change);
            } else if state.hooks_consent.is_none() {
                state.hooks_consent =
                    Some((target.project.clone(), dialogs::Focus::open(response.id)));
            }
        });
}

fn hook_user_row(
    ui: &mut Ui,
    data: &mut Data,
    target: &HookTarget,
    label: &'static str,
    locale: &ResolvedLocale,
    appearance: &super::Appearance,
    output: &mut Output,
) {
    let status = match data.hooks_status(target) {
        Status::Ready(status) => Some(status.clone()),
        Status::Pending | Status::Failed(_) => None,
    };
    let is_cli_pending = matches!(data.cli_status(), Status::Pending);
    let is_cli_installed = matches!(data.cli_status(), Status::Ready(cli) if cli.installed);
    let requires_cli = status
        .as_ref()
        .is_some_and(|status| status.requires_taide_cli);
    let installed = status.as_ref().is_some_and(|status| status.installed);
    let is_cli_missing = requires_cli && !is_cli_pending && !is_cli_installed;
    let is_cli_blocking = requires_cli && (is_cli_pending || (is_cli_missing && !installed));
    let enabled = status.is_some()
        && !data.is_changing_hooks(target, HookChange::Install)
        && !data.is_changing_hooks(target, HookChange::Uninstall)
        && !is_cli_blocking;
    let mut hints = vec![
        (
            message(locale, "settings.agentHooksUserLevelDescription", &[]),
            appearance.muted,
        ),
        (
            message(locale, "settings.agentHooksUserLevelWarning", &[]),
            appearance.sections.warning,
        ),
    ];
    if is_cli_missing {
        hints.push((
            message(locale, "settings.agentHooksCliMissing", &[]),
            appearance.sections.warning,
        ));
    }
    if switch_lines(
        ui,
        label,
        &message(locale, label, &[]),
        &hints,
        SwitchState {
            checked: installed,
            enabled,
        },
        appearance,
        output,
    ) {
        data.change_hooks(
            target.clone(),
            if installed {
                HookChange::Uninstall
            } else {
                HookChange::Install
            },
        );
    }
}

/// Draws the notification settings and test notification buttons with the development hint.
pub(super) fn notifications(
    ui: &mut Ui,
    data: &mut Data,
    host: Host<'_>,
    locale: &ResolvedLocale,
    appearance: &super::Appearance,
    icons: &Icons,
    output: &mut Output,
) {
    rows::wrapped(ui, PLUGIN_INLINE_GAP, XS_BUTTON_HEIGHT, |ui| {
        let open = traced(
            output,
            "settings.notificationsOpenSystemSettings",
            xs_icon_button(
                ui,
                IconButton {
                    icon: Icon::ExternalLink,
                    label: &message(locale, "settings.notificationsOpenSystemSettings", &[]),
                    enabled: true,
                    rotation: 0.0,
                    variant: Variant::Outline,
                },
                appearance,
                icons,
            ),
        );
        let test = traced(
            output,
            "settings.notificationsSendTest",
            xs_icon_button(
                ui,
                IconButton {
                    icon: Icon::Bell,
                    label: &message(locale, "settings.notificationsSendTest", &[]),
                    enabled: true,
                    rotation: 0.0,
                    variant: Variant::Outline,
                },
                appearance,
                icons,
            ),
        );
        if open.clicked() {
            data.act(Action::OpenNotificationSettings);
        }
        if test.clicked() {
            data.send_test_notification(
                message(locale, "settings.notificationsSendTest", &[]),
                message(locale, "notification.enableHint", &[]),
            );
        }
    });
    if host.is_dev_build {
        small(
            ui,
            message(locale, "settings.notificationsDevHint", &[]),
            appearance.muted,
        );
    }
}

/// Draws the Performance section that reads and resets the native instrumentation registry.
pub(super) fn performance(
    ui: &mut Ui,
    data: &mut Data,
    state: &mut OwnerState,
    locale: &ResolvedLocale,
    appearance: &super::Appearance,
    output: &mut Output,
) {
    rows::wrapped(ui, PLUGIN_INLINE_GAP, XS_BUTTON_HEIGHT, |ui| {
        let read = traced(
            output,
            "settings.performanceRead",
            xs_button(
                ui,
                &message(locale, "settings.performanceRead", &[]),
                Variant::Outline,
                !state.is_perf_busy,
                appearance,
            ),
        );
        let reset = traced(
            output,
            "settings.performanceReset",
            xs_button(
                ui,
                &message(locale, "settings.performanceReset", &[]),
                Variant::Outline,
                !state.is_perf_busy,
                appearance,
            ),
        );
        if (read.clicked() || reset.clicked())
            && let Some(ticket) = state.perf_ticket.or_else(|| data.next_owner())
        {
            state.perf_ticket = Some(ticket);
            state.is_perf_busy = true;
            data.act(if read.clicked() {
                Action::PerfRead { ticket }
            } else {
                Action::PerfReset { ticket }
            });
        }
    });
    let Some(snapshot) = &state.perf_snapshot else {
        return;
    };
    ui.scope(|ui| {
        ui.spacing_mut().item_spacing.y = PERF_HEADING_GAP;
        let family = crate::font_families::medium(ui);
        ui.add(line_text::Label::new(
            xs_text(
                message(locale, "settings.performanceNative", &[]),
                appearance.foreground,
            )
            .family(family),
        ));
        crate::ui_scroll::show_default(
            ui,
            "performance-native",
            crate::ui_scroll::Orientation::Horizontal,
            egui::ScrollArea::horizontal().auto_shrink([false, true]),
            |ui| {
                let snapshot =
                    xs_text(snapshot, appearance.foreground).family(egui::FontFamily::Monospace);
                ui.add(line_text::Label::new(snapshot).extend());
            },
        );
    });
}

pub(super) fn lsp(
    ui: &mut Ui,
    data: &mut Data,
    mounting: bool,
    locale: &ResolvedLocale,
    appearance: &super::Appearance,
    icons: &Icons,
    output: &mut Output,
) {
    data.observe(Query::LspServers, mounting, web_time::Instant::now());
    let servers = match data.lsp_servers() {
        Status::Pending => {
            small(
                ui,
                message(locale, "settings.loading", &[]),
                appearance.muted,
            );
            return;
        }
        Status::Failed(_) => return,
        Status::Ready(servers) => servers.clone(),
    };
    let mut actions = Vec::new();
    ui.scope(|ui| {
        ui.spacing_mut().item_spacing.y = LIST_GAP;
        for server in &servers {
            ui.push_id(server.id.as_str(), |ui| {
                lsp_row(
                    ui,
                    server,
                    data.lsp_progress(&server.id),
                    ViewContext {
                        locale,
                        appearance,
                        output,
                    },
                    icons,
                    &mut actions,
                );
            });
        }
    });
    for action in actions {
        data.act(action);
    }
}

fn lsp_row(
    ui: &mut Ui,
    server: &LspServerDetection,
    progress: Option<&Progress>,
    ViewContext {
        locale,
        appearance,
        output,
    }: ViewContext<'_>,
    icons: &Icons,
    actions: &mut Vec<Action>,
) {
    let is_failed = progress.is_some_and(Progress::is_failed);
    let is_active = progress.is_some_and(Progress::is_active);
    let install = message(locale, "settings.lspInstall", &[]);
    let action = if server.available {
        None
    } else if is_active {
        Some((
            message(locale, "settings.lspCancel", &[]),
            Variant::Ghost,
            true,
            "settings.lspCancel",
        ))
    } else {
        match server.install_strategy {
            LspInstallStrategy::Download => Some((
                install,
                Variant::Outline,
                server.download_available == Some(true),
                "settings.lspInstall",
            )),
            LspInstallStrategy::Toolchain if server.toolchain_available == Some(true) => Some((
                format!(
                    "{} {install}",
                    server.toolchain_tool.as_deref().unwrap_or_default()
                ),
                Variant::Outline,
                true,
                "settings.lspInstall",
            )),
            _ => None,
        }
    };
    let status = if server.available {
        let installed = message(locale, "settings.lspInstalled", &[]);
        match server
            .installed_version
            .as_deref()
            .filter(|version| !version.is_empty())
        {
            Some(version) => format!("{installed} (v{version})"),
            None => installed,
        }
    } else {
        message(locale, "settings.lspNotInstalled", &[])
    };
    let hint = server
        .install_hint
        .as_deref()
        .filter(|hint| !hint.is_empty() && !server.available && !is_active);
    let status_hint = if server.available || is_active || is_failed {
        None
    } else {
        match server.install_strategy {
            LspInstallStrategy::Download if server.download_available != Some(true) => {
                Some("settings.lspChecksumPending")
            }
            LspInstallStrategy::Toolchain if server.toolchain_available != Some(true) => {
                Some("settings.lspToolchainMissing")
            }
            LspInstallStrategy::SdkDetect if server.sdk_available != Some(true) => {
                Some("settings.lspSdkMissing")
            }
            _ => None,
        }
    };
    row_frame(appearance).show(ui, |ui| {
        ui.set_min_width(ui.available_width());
        ui.spacing_mut().item_spacing = egui::vec2(HEADER_GAP, LSP_ROW_GAP);
        let response = header(
            ui,
            icons,
            HeaderStatus {
                is_ok: server.available,
                name: &server.name,
                badge: EXPERIMENTAL_SERVERS
                    .contains(&server.id.as_str())
                    .then(|| message(locale, "settings.lspExperimental", &[])),
                status: &status,
                action: action
                    .as_ref()
                    .map(|(label, variant, enabled, _)| xs_spec(label, *variant, *enabled)),
            },
            appearance,
        );
        if let Some(((_, variant, _, field), response)) = action.zip(response)
            && traced(output, field, response).clicked()
        {
            actions.push(match variant {
                Variant::Ghost => Action::LspCancel(server.id.clone()),
                Variant::Outline => Action::LspInstall(server.id.clone()),
            });
        }
        if let Some(path) = server
            .resolved_path
            .as_deref()
            .filter(|path| !path.is_empty())
        {
            indented(ui, |ui| {
                let path = xs_text(path, appearance.muted).family(egui::FontFamily::Monospace);
                ui.add(line_text::Label::new(path).wrap());
            });
        }
        if let Some(progress) = progress.filter(|_| is_active || is_failed) {
            indented(ui, |ui| {
                progress_line(ui, progress, locale, appearance, icons)
            });
        }
        if let Some(key) = status_hint {
            indented(ui, |ui| {
                small(ui, message(locale, key, &[]), appearance.sections.warning)
            });
        }
        if let Some(hint) = hint {
            if server.install_strategy == LspInstallStrategy::SdkDetect {
                indented(ui, |ui| small(ui, hint, appearance.muted));
            } else {
                indented(ui, |ui| {
                    let width = ui.available_width();
                    let hint_width = (width - INLINE_GAP - XS_BUTTON_HEIGHT).max(0.0);
                    let height = small_height(ui, hint, appearance.muted, hint_width);
                    let row = egui::vec2(width, height.max(XS_BUTTON_HEIGHT));
                    let layout = egui::Layout::left_to_right(Align::Center);
                    ui.allocate_ui_with_layout(row, layout, |ui| {
                        ui.spacing_mut().item_spacing.x = INLINE_GAP;
                        ui.scope(|ui| {
                            ui.set_max_width(hint_width);
                            small(ui, hint, appearance.muted);
                        });
                        let label = message(locale, "settings.lspCopyCommand", &[]);
                        let (response, trigger) =
                            crate::tooltip_trigger::wrap_button(ui, &label, false, |ui| {
                                let spec = ui_button::Spec {
                                    label: None,
                                    ..ui_button::Spec::new(
                                        "",
                                        ui_button::Variant::Ghost,
                                        ui_button::Size::IconXs,
                                    )
                                }
                                .icon(
                                    icons.image(Icon::Copy, appearance.foreground),
                                    Some(COPY_ICON_SIZE),
                                );
                                ui_button::show(ui, spec, &appearance.tokens)
                            });
                        response.widget_info(|| {
                            egui::WidgetInfo::labeled(
                                egui::WidgetType::Button,
                                response.enabled(),
                                &label,
                            )
                        });
                        #[cfg(any(test, feature = "inspection"))]
                        output
                            .traces
                            .push(Trace::capture("settings.lspCopyCommand", &response));
                        output.tooltips.push(trigger);
                        if response.clicked() {
                            actions.push(Action::CopyInstallHint(hint.into()));
                        }
                    });
                });
            }
        }
    });
}

fn progress_line(
    ui: &mut Ui,
    progress: &Progress,
    locale: &ResolvedLocale,
    appearance: &super::Appearance,
    icons: &Icons,
) {
    if progress.is_failed() {
        small(
            ui,
            progress
                .message
                .clone()
                .unwrap_or_else(|| message(locale, "settings.lspInstallFailed", &[])),
            appearance.sections.error,
        );
        return;
    }
    let total = progress
        .total_bytes
        .filter(|_| progress.phase == LspInstallPhase::Downloading);
    ui.scope(|ui| {
        ui.spacing_mut().item_spacing = egui::vec2(INLINE_GAP, PROGRESS_GAP);
        rows::wrapped(ui, INLINE_GAP, LINE_HEIGHT, |ui| {
            let (spinner, _) =
                ui.allocate_exact_size(egui::Vec2::splat(Icon::Loader.size()), Sense::hover());
            let turn = ui.input(|input| input.time).rem_euclid(SPIN_SECONDS) / SPIN_SECONDS;
            if let Some(image) = icons.image(Icon::Loader, appearance.muted) {
                image
                    .rotate(
                        turn as f32 * std::f32::consts::TAU,
                        egui::Vec2::splat(ROTATION_ORIGIN),
                    )
                    .paint_at(ui, spinner);
            }
            ui.ctx().request_repaint();
            small(
                ui,
                message(locale, "settings.lspInstalling", &[]),
                appearance.muted,
            );
            if let Some(total) = total {
                let received = format!(
                    "{} / {}",
                    format_bytes(progress.received_bytes),
                    format_bytes(total)
                );
                let received =
                    xs_text(received, appearance.muted).family(egui::FontFamily::Monospace);
                ui.add(rows::unbroken(ui, received));
            }
        });
        if let Some(total) = total {
            crate::ui_progress::show(
                ui,
                (progress.received_bytes / total) as f32 * crate::ui_progress::MAX,
                PROGRESS_HEIGHT,
            );
        }
    });
}

pub(super) fn ai(
    ui: &mut Ui,
    data: &mut Data,
    state: &mut OwnerState,
    mounting: bool,
    settings: &Settings,
    ViewContext {
        locale,
        appearance,
        output,
    }: ViewContext<'_>,
    icons: &Icons,
) {
    let now = web_time::Instant::now();
    data.observe_settings(settings);
    data.observe(Query::AiTokens, mounting, now);
    let tokens = match data.ai_tokens() {
        Status::Ready(tokens) => Some(tokens.clone()),
        Status::Pending | Status::Failed(_) => None,
    };
    let is_configured = |provider: AiProviderId| {
        tokens.as_ref().is_some_and(|tokens| match provider {
            AiProviderId::OllamaCloud => tokens.ollama_cloud,
            AiProviderId::Codex => tokens.codex,
            AiProviderId::Omlx => tokens.omlx,
            AiProviderId::Anthropic => tokens.anthropic,
            AiProviderId::Gemini => tokens.gemini,
        })
    };
    let selected = settings.ai_provider.unwrap_or(DEFAULT_AI_PROVIDER);
    let is_selected_configured = is_configured(selected);
    if is_selected_configured {
        data.observe(Query::AiModels(selected), mounting, now);
    }
    ui.scope(|ui| {
        ui.spacing_mut().item_spacing.y = LIST_GAP;
        for (provider, label, warning, draft) in [
            (
                AiProviderId::OllamaCloud,
                "settings.aiProviderOllamaCloud",
                None,
                &mut state.ollama_cloud_token,
            ),
            (
                AiProviderId::Codex,
                "settings.aiProviderCodex",
                Some("settings.aiCodexUnofficialWarning"),
                &mut state.codex_token,
            ),
            (
                AiProviderId::Anthropic,
                "settings.aiProviderAnthropic",
                None,
                &mut state.anthropic_token,
            ),
            (
                AiProviderId::Gemini,
                "settings.aiProviderGemini",
                None,
                &mut state.gemini_token,
            ),
        ] {
            ui.push_id(label, |ui| {
                let is_provider_configured = is_configured(provider);
                row_frame(appearance).show(ui, |ui| {
                    ui.set_min_width(ui.available_width());
                    ui.spacing_mut().item_spacing = egui::vec2(HEADER_GAP, TOKEN_ROW_GAP);
                    header(
                        ui,
                        icons,
                        HeaderStatus {
                            is_ok: is_provider_configured,
                            name: &message(locale, label, &[]),
                            badge: None,
                            status: &message(
                                locale,
                                if is_provider_configured {
                                    "settings.aiTokenSaved"
                                } else {
                                    "settings.aiTokenNotSet"
                                },
                                &[],
                            ),
                            action: None,
                        },
                        appearance,
                    );
                    if let Some(warning) = warning {
                        indented(ui, |ui| {
                            small(
                                ui,
                                message(locale, warning, &[]),
                                appearance.sections.warning,
                            )
                        });
                    }
                    indented(ui, |ui| {
                        token_input(
                            ui,
                            provider,
                            draft,
                            "settings.aiTokenPlaceholder",
                            is_provider_configured,
                            data,
                            ViewContext {
                                locale,
                                appearance,
                                output,
                            },
                        )
                    });
                });
            });
        }
        row_frame(appearance).show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            ui.spacing_mut().item_spacing = egui::vec2(INLINE_GAP, TOKEN_ROW_GAP);
            let stored = settings.ai_omlx_base_url.clone().unwrap_or_default();
            let draft = state
                .omlx_url
                .get_or_insert_with(|| TextDraft::new(stored.clone()));
            let response = code_view::labeled_text(
                ui,
                "settings.aiOmlxBaseUrlLabel",
                message(locale, "settings.aiOmlxBaseUrlPlaceholder", &[]),
                stored,
                draft,
                ViewContext {
                    locale,
                    appearance,
                    output,
                },
            );
            if response.has_focus() {
                state.is_omlx_url_committed = false;
            } else if response.lost_focus() && !state.is_omlx_url_committed {
                state.is_omlx_url_committed = true;
                output
                    .changes
                    .push(Change::Hosted(HostedChange::AiOmlxBaseUrl(
                        trim_text(&draft.text).into(),
                    )));
            }
            token_input(
                ui,
                AiProviderId::Omlx,
                &mut state.omlx_key,
                "settings.aiOmlxApiKeyOptional",
                true,
                data,
                ViewContext {
                    locale,
                    appearance,
                    output,
                },
            );
        });
    });
    let providers = AI_PROVIDERS
        .iter()
        .map(|(provider, label)| code_view::Choice {
            identity: (*label).into(),
            value: *provider,
            label: message(locale, label, &[]),
            search: String::new(),
            font: None,
        })
        .collect::<Vec<_>>();
    let selected_label = providers
        .iter()
        .find(|choice| choice.value == selected)
        .map(|choice| choice.label.clone())
        .unwrap_or_default();
    if let Some(provider) = code_view::option_row(
        ui,
        "settings.aiProviderLabel",
        &selected_label,
        &selected,
        &providers,
        &mut state.provider,
        ViewContext {
            locale,
            appearance,
            output,
        },
    ) {
        output
            .changes
            .push(Change::Hosted(HostedChange::AiProvider(provider)));
    }
    if is_selected_configured {
        match data.ai_models(selected) {
            Status::Failed(_) => {
                small(
                    ui,
                    message(
                        locale,
                        if selected == AiProviderId::Omlx {
                            "settings.aiOmlxConnectFailed"
                        } else {
                            "settings.aiModelLoadFailed"
                        },
                        &[],
                    ),
                    appearance.sections.error,
                );
            }
            Status::Ready(models) if models.is_empty() => {
                small(
                    ui,
                    message(locale, "settings.aiModelSelectPlaceholder", &[]),
                    appearance.muted,
                );
            }
            Status::Ready(models) => {
                let choices = models
                    .iter()
                    .map(|model| {
                        let label = model
                            .display_name
                            .clone()
                            .unwrap_or_else(|| model.model_id.clone());
                        code_view::Choice {
                            identity: model.model_id.clone(),
                            value: model.model_id.clone(),
                            label,
                            search: String::new(),
                            font: None,
                        }
                    })
                    .collect::<Vec<_>>();
                let active = settings.ai_model.clone().unwrap_or_default();
                let active_label = choices
                    .iter()
                    .find(|choice| choice.value == active)
                    .map(|choice| choice.label.clone());
                state.model.is_placeholder = active_label.is_none();
                if let Some(model) = code_view::option_row(
                    ui,
                    "settings.aiModelLabel",
                    &active_label.unwrap_or_else(|| {
                        message(locale, "settings.aiModelSelectPlaceholder", &[])
                    }),
                    &active,
                    &choices,
                    &mut state.model,
                    ViewContext {
                        locale,
                        appearance,
                        output,
                    },
                ) {
                    output.changes.push(Change::Hosted(HostedChange::AiModel {
                        provider: selected,
                        model,
                    }));
                }
            }
            Status::Pending => ui.skip_ahead_auto_ids(SCOPE_AUTO_IDS),
        }
    } else {
        ui.skip_ahead_auto_ids(SCOPE_AUTO_IDS);
    }
    let auto_tab_hint = if is_selected_configured {
        "settings.aiAutoTabToggleHint"
    } else {
        "settings.aiAutoTabProviderRequired"
    };
    if switch_lines(
        ui,
        "settings.aiAutoTabToggle",
        &message(locale, "settings.aiAutoTabToggle", &[]),
        &[(message(locale, auto_tab_hint, &[]), appearance.muted)],
        SwitchState {
            checked: settings.ai_auto_tab_enabled,
            enabled: is_selected_configured,
        },
        appearance,
        output,
    ) {
        output.changes.push(Change::Hosted(HostedChange::AiAutoTab {
            provider: selected,
            enabled: !settings.ai_auto_tab_enabled,
        }));
    }
    let prompts = egui::Frame::NONE
        .inner_margin(egui::Margin {
            top: BORDER_TOP_INSET,
            ..egui::Margin::ZERO
        })
        .show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            ui.spacing_mut().item_spacing.y = LIST_GAP;
            for (id, label) in PROMPTS {
                let name = message(locale, label, &[]);
                let width = ui.available_width();
                let room = (width - CONTROL_GAP - ACTION_ICON_SIZE).max(0.0);
                let height = small_height(ui, &name, appearance.foreground, room);
                ui.allocate_ui_with_layout(
                    egui::vec2(width, height),
                    egui::Layout::right_to_left(Align::Center),
                    |ui| {
                        let edit = tooltip_icon_button(
                            ui,
                            Icon::Pencil,
                            &message(locale, "prompts.editEntry", &[]),
                            label,
                            appearance,
                            icons,
                            output,
                        );
                        if edit.clicked() {
                            output.open_app_file =
                                Some((AppFileTarget::Prompt { id }, message(locale, label, &[])));
                        }
                        ui.with_layout(egui::Layout::left_to_right(Align::Center), |ui| {
                            small(ui, name, appearance.foreground);
                        });
                    },
                );
            }
        });
    let top = prompts.response.rect.top();
    ui.painter().hline(
        prompts.response.rect.x_range(),
        top + BORDER_WIDTH / 2.0,
        Stroke::new(BORDER_WIDTH, appearance.border),
    );
}

fn tooltip_icon_button(
    ui: &mut Ui,
    icon: Icon,
    label: &str,
    _field: &'static str,
    appearance: &super::Appearance,
    icons: &Icons,
    output: &mut Output,
) -> egui::Response {
    let (response, trigger) = crate::tooltip_trigger::wrap_button(ui, label, false, |ui| {
        ui.add(
            egui::Button::opt_image_and_text(
                icons
                    .image(icon, appearance.foreground)
                    .map(|image| image.fit_to_exact_size(egui::Vec2::splat(ACTION_ICON_SIZE))),
                None,
            )
            .frame(false)
            .small(),
        )
    });
    response.widget_info(|| {
        egui::WidgetInfo::labeled(egui::WidgetType::Button, response.enabled(), label)
    });
    #[cfg(any(test, feature = "inspection"))]
    output.traces.push(Trace::capture(_field, &response));
    output.tooltips.push(trigger);
    response
}

struct IconButton<'a> {
    icon: Icon,
    label: &'a str,
    enabled: bool,
    rotation: f32,
    variant: Variant,
}

fn xs_icon_button(
    ui: &mut Ui,
    IconButton {
        icon,
        label,
        enabled,
        rotation,
        variant,
    }: IconButton<'_>,
    appearance: &super::Appearance,
    icons: &Icons,
) -> egui::Response {
    let image = icons
        .image(icon, appearance.foreground)
        .map(|image| image.rotate(rotation, egui::Vec2::splat(ROTATION_ORIGIN)));
    let spec = xs_spec(label, variant, enabled).icon(image, Some(ACTION_ICON_SIZE));
    let spec = rows::fitted(ui, spec);
    ui_button::show(ui, spec, &appearance.tokens)
}

fn plugin_error_key(code: PluginErrorCode) -> &'static str {
    match code {
        PluginErrorCode::ParseFailed => "settings.pluginError.parseFailed",
        PluginErrorCode::IdMismatch => "settings.pluginError.idMismatch",
        PluginErrorCode::VersionMismatch => "settings.pluginError.versionMismatch",
        PluginErrorCode::PathEscape => "settings.pluginError.pathEscape",
        PluginErrorCode::GrammarMissing => "settings.pluginError.grammarMissing",
        PluginErrorCode::GrammarInvalid => "settings.pluginError.grammarInvalid",
        PluginErrorCode::GrammarConflict => "settings.pluginError.grammarConflict",
    }
}

fn failure_key(failure: VsixThemeImportFailure) -> &'static str {
    match failure {
        VsixThemeImportFailure::Parse => "settings.themeImportThemeParseFailure",
        VsixThemeImportFailure::Incomplete => "settings.themeImportThemeIncomplete",
        VsixThemeImportFailure::Contrast => "settings.themeImportThemeContrastFailure",
    }
}

pub(super) fn plugins(
    ui: &mut Ui,
    data: &mut Data,
    state: &mut OwnerState,
    mounting: bool,
    ViewContext {
        locale,
        appearance,
        output,
    }: ViewContext<'_>,
    icons: &Icons,
) {
    data.observe(Query::Plugins, mounting, web_time::Instant::now());
    dialogs::settle(ui, &mut state.returning_focus);
    ui.spacing_mut().item_spacing.y = PLUGIN_SECTION_GAP;
    ui.scope(|ui| match data.plugins() {
        Status::Pending => {
            small(
                ui,
                message(locale, "settings.loading", &[]),
                appearance.muted,
            );
        }
        Status::Ready(plugins) if !plugins.is_empty() => {
            let plugins = plugins.clone();
            plugin_list(ui, &plugins, state, locale, appearance, icons, output);
        }
        Status::Ready(_) | Status::Failed(_) => {
            let empty = egui::Frame::NONE
                .stroke(Stroke::new(BORDER_WIDTH, Color32::TRANSPARENT))
                .inner_margin(egui::Margin::symmetric(ROW_PADDING_X, EMPTY_PADDING_Y))
                .show(ui, |ui| {
                    ui.set_min_width(ui.available_width());
                    ui.spacing_mut().item_spacing.y = EMPTY_LINE_GAP;
                    small(
                        ui,
                        message(locale, "settings.pluginsEmpty", &[]),
                        appearance.muted,
                    );
                    small(
                        ui,
                        message(locale, "settings.pluginsManifestHint", &[]),
                        appearance.muted,
                    );
                });
            let mut outline = Vec::new();
            egui::epaint::tessellator::path::rounded_rectangle(
                &mut outline,
                empty.response.rect.shrink(BORDER_WIDTH * HALF),
                (f32::from(ROW_RADIUS) - BORDER_WIDTH * HALF).into(),
            );
            outline.extend(outline.first().copied());
            ui.painter().extend(egui::Shape::dashed_line(
                &outline,
                Stroke::new(BORDER_WIDTH, appearance.border),
                DASH_LENGTH,
                DASH_LENGTH,
            ));
        }
    });
    let mut vsix_origin = None;
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = egui::Vec2::splat(PLUGIN_INLINE_GAP);
        let install = xs_icon_button(
            ui,
            IconButton {
                icon: Icon::Import,
                label: &message(locale, "settings.pluginInstallButton", &[]),
                enabled: !data.is_installing_plugin(),
                rotation: 0.0,
                variant: Variant::Outline,
            },
            appearance,
            icons,
        );
        let import = xs_icon_button(
            ui,
            IconButton {
                icon: Icon::Import,
                label: &message(locale, "settings.pluginImportVsixButton", &[]),
                enabled: !data.is_extracting_vsix(),
                rotation: 0.0,
                variant: Variant::Outline,
            },
            appearance,
            icons,
        );
        let is_reloading = data.is_reloading_plugins();
        let rotation = if is_reloading {
            ui.ctx().request_repaint();
            (ui.input(|input| input.time).rem_euclid(SPIN_SECONDS) / SPIN_SECONDS) as f32
                * std::f32::consts::TAU
        } else {
            0.0
        };
        let reload = xs_icon_button(
            ui,
            IconButton {
                icon: Icon::RefreshCw,
                label: &message(locale, "settings.pluginsReload", &[]),
                enabled: !is_reloading,
                rotation,
                variant: Variant::Outline,
            },
            appearance,
            icons,
        );
        let folder = xs_icon_button(
            ui,
            IconButton {
                icon: Icon::FolderOpen,
                label: &message(locale, "settings.pluginsOpenFolder", &[]),
                enabled: true,
                rotation: 0.0,
                variant: Variant::Outline,
            },
            appearance,
            icons,
        );
        #[cfg(any(test, feature = "inspection"))]
        for (field, response) in [
            ("settings.pluginInstallButton", &install),
            ("settings.pluginImportVsixButton", &import),
            ("settings.pluginsReload", &reload),
            ("settings.pluginsOpenFolder", &folder),
        ] {
            output.traces.push(Trace::capture(field, response));
        }
        if install.clicked() {
            data.request_pick(PickPurpose::PluginArchive);
        }
        if import.clicked()
            && let Some(ticket) = data.next_vsix_ticket()
        {
            state.vsix_ticket = Some(ticket);
            data.request_pick(PickPurpose::Vsix(ticket));
        }
        if reload.clicked() {
            data.reload_plugins();
        }
        if folder.clicked() {
            output
                .folders
                .push(taide_model::system::AppDataPathKind::Plugins);
        }
        vsix_origin = Some(import.id);
    });
    if let Some(ticket) = state.vsix_ticket {
        for event in data.take_vsix_events(ticket) {
            match event {
                VsixEvent::Extracted(extraction) => {
                    state.vsix =
                        vsix_origin.map(|origin| VsixDialog::new(ticket, extraction, origin));
                }
                VsixEvent::Saved => {
                    if let Some(dialog) = &mut state.vsix {
                        dialog.is_saving = false;
                    }
                }
                VsixEvent::GrammarsImported(result) => {
                    if let Some(dialog) = &mut state.vsix {
                        dialog.grammars = match result {
                            Ok(()) => Grammars::Imported,
                            Err(error) => Grammars::Failed(error),
                        };
                    }
                }
            }
        }
    }
    let uninstall = state.uninstall.as_mut().and_then(|(id, name, focus)| {
        let alert = Alert {
            title: message(
                locale,
                "settings.pluginUninstallConfirmTitle",
                &[("name", name)],
            ),
            description: message(locale, "settings.pluginUninstallConfirmDescription", &[]),
            action: message(locale, "settings.pluginUninstallButton", &[]),
            is_destructive: true,
            size: Size::Small,
            alternative: None,
        };
        dialogs::alert(
            ui,
            ui.id().with("plugin-uninstall"),
            focus,
            &alert,
            locale,
            appearance,
            output,
        )
        .map(|choice| (choice, id.clone()))
    });
    if let Some((choice, id)) = uninstall {
        if choice == Choice::Confirm {
            data.act(Action::PluginUninstall { id });
        }
        if let Some((_, _, focus)) = state.uninstall.take() {
            state.returning_focus = focus.close();
        }
    }
    if state.vsix.is_some()
        && vsix_dialog(ui, data, state, locale, appearance, icons, output)
        && let Some(dialog) = state.vsix.take()
    {
        state.returning_focus = dialog.focus.close();
    }
}

fn plugin_list(
    ui: &mut Ui,
    plugins: &[LoadedPlugin],
    state: &mut OwnerState,
    locale: &ResolvedLocale,
    appearance: &super::Appearance,
    icons: &Icons,
    output: &mut Output,
) {
    let uninstall = message(locale, "settings.pluginUninstallButton", &[]);
    ui.scope(|ui| {
        ui.spacing_mut().item_spacing.y = LIST_GAP;
        for plugin in plugins {
            ui.push_id(plugin.manifest.id.as_str(), |ui| {
                row_frame(appearance).show(ui, |ui| {
                    ui.set_min_width(ui.available_width());
                    ui.spacing_mut().item_spacing = egui::vec2(PLUGIN_INLINE_GAP, PLUGIN_ROW_GAP);
                    let (status, status_color) = if plugin.enabled {
                        ("settings.pluginEnabled", appearance.sections.agent_running)
                    } else {
                        ("settings.pluginDisabled", appearance.muted)
                    };
                    let shown = |ui: &Ui, text: RichText, wrap, width| {
                        egui::WidgetText::from(text).into_galley(
                            ui,
                            Some(wrap),
                            width,
                            egui::TextStyle::Body,
                        )
                    };
                    let details = [
                        xs_text(&plugin.manifest.version, appearance.muted)
                            .family(egui::FontFamily::Monospace),
                        xs_text(message(locale, status, &[]), status_color),
                    ]
                    .map(|text| shown(ui, text, egui::TextWrapMode::Extend, f32::INFINITY));
                    let details_width = details
                        .iter()
                        .map(|detail| detail.size().x + PLUGIN_INLINE_GAP)
                        .sum::<f32>();
                    let trash_width = ACTION_ICON_SIZE + PLUGIN_INLINE_GAP;
                    let is_beside =
                        rows::has_name_room(ui, &plugin.manifest.name, details_width + trash_width);
                    ui.allocate_ui_with_layout(
                        egui::vec2(ui.available_width(), LINE_HEIGHT),
                        egui::Layout::right_to_left(Align::Center),
                        |ui| {
                            let trash = tooltip_icon_button(
                                ui,
                                Icon::Trash,
                                &uninstall,
                                "settings.pluginUninstallButton",
                                appearance,
                                icons,
                                output,
                            );
                            if trash.clicked() && state.uninstall.is_none() {
                                state.uninstall = Some((
                                    plugin.manifest.id.clone(),
                                    plugin.manifest.name.clone(),
                                    dialogs::Focus::open(trash.id),
                                ));
                            }
                            ui.with_layout(egui::Layout::left_to_right(Align::Center), |ui| {
                                let name = xs_text(&plugin.manifest.name, appearance.foreground)
                                    .family(crate::font_families::medium(ui));
                                let beside = if is_beside { details_width } else { 0.0 };
                                let name_width = (ui.available_width() - beside).max(0.0);
                                let name =
                                    shown(ui, name, egui::TextWrapMode::Truncate, name_width);
                                let name_box = if name.elided {
                                    name_width
                                } else {
                                    name.size().x
                                };
                                ui.allocate_ui(egui::vec2(name_box, LINE_HEIGHT), |ui| {
                                    ui.set_min_width(name_box);
                                    ui.add(line_text::Label::new(name));
                                });
                                if is_beside {
                                    for detail in &details {
                                        ui.add(line_text::Label::new(detail.clone()));
                                    }
                                }
                            });
                        },
                    );
                    if !is_beside {
                        rows::wrapped(ui, PLUGIN_INLINE_GAP, LINE_HEIGHT, |ui| {
                            for detail in &details {
                                ui.add(line_text::Label::new(detail.clone()));
                            }
                        });
                    }
                    if let Some(code) = plugin.error {
                        small(
                            ui,
                            message(locale, plugin_error_key(code), &[]),
                            appearance.sections.error,
                        );
                    }
                });
            });
        }
    });
}

fn vsix_dialog(
    ui: &mut Ui,
    data: &mut Data,
    state: &mut OwnerState,
    locale: &ResolvedLocale,
    appearance: &super::Appearance,
    icons: &Icons,
    output: &mut Output,
) -> bool {
    let Some(dialog) = state.vsix.as_mut() else {
        return false;
    };
    dialogs::settle(ui, &mut dialog.returning_focus);
    let id = ui.id().with("vsix-import");
    let title = message(locale, "settings.pluginImportVsixButton", &[]);
    let description = dialog.extraction.extension.clone();
    let candidates = dialog.extraction.candidates.clone();
    let mut toggled = Vec::new();
    let mut save = None;
    let mut import_grammars = false;
    let selected_count = dialog.selected().count();
    let is_saving = dialog.is_saving;
    let selected = dialog.selected.clone();
    let grammars = match &dialog.grammars {
        Grammars::Idle => None,
        Grammars::Importing => Some(None),
        Grammars::Imported => Some(Some(Ok(()))),
        Grammars::Failed(error) => Some(Some(Err(crate::toast::describe_error(locale, error)))),
    };
    let (_, close) = dialogs::dialog(
        ui,
        id,
        &mut dialog.focus,
        &title,
        &description,
        ViewContext {
            locale,
            appearance,
            output,
        },
        |ui, order, _output| {
            ui.scope(|ui| {
                ui.spacing_mut().item_spacing.y = VSIX_SECTION_GAP;
                section_heading(
                    ui,
                    "settings.pluginImportVsixThemesSection",
                    locale,
                    appearance,
                );
                if candidates.is_empty() {
                    small(
                        ui,
                        message(locale, "settings.pluginImportVsixNoThemes", &[]),
                        appearance.muted,
                    );
                    return;
                }
                crate::ui_scroll::show_default(
                    ui,
                    "vsix-candidates",
                    crate::ui_scroll::Orientation::Vertical,
                    egui::ScrollArea::vertical()
                        .max_height(VSIX_LIST_HEIGHT)
                        .auto_shrink([false, true]),
                    |ui| {
                        ui.spacing_mut().item_spacing.y = LIST_GAP;
                        for candidate in &candidates {
                            ui.push_id(candidate.key.as_str(), |ui| {
                                ui.scope(|ui| {
                                    if candidate.failure.is_some() {
                                        ui.set_opacity(FAILED_ROW_OPACITY);
                                    }
                                    egui::Frame::NONE
                                        .stroke(Stroke::new(BORDER_WIDTH, appearance.border))
                                        .corner_radius(VSIX_ROW_RADIUS)
                                        .inner_margin(egui::Margin::symmetric(
                                            VSIX_ROW_PADDING_X,
                                            VSIX_ROW_PADDING_Y,
                                        ))
                                        .show(ui, |ui| {
                                            ui.set_min_width(ui.available_width());
                                            ui.allocate_ui_with_layout(
                                                egui::vec2(
                                                    ui.available_width(),
                                                    VSIX_ROW_CONTENT_HEIGHT,
                                                ),
                                                egui::Layout::left_to_right(Align::Center),
                                                |ui| {
                                                    ui.spacing_mut().item_spacing.x =
                                                        PLUGIN_INLINE_GAP;
                                                    let check = crate::ui_checkbox::show(
                                                        ui,
                                                        selected.contains(&candidate.key),
                                                        candidate.failure.is_none(),
                                                        "",
                                                    );
                                                    if check.enabled() {
                                                        order.push(check.id);
                                                    }
                                                    if check.clicked() {
                                                        toggled.push(candidate.key.clone());
                                                    }
                                                    ui.with_layout(
                                                        egui::Layout::right_to_left(Align::Center),
                                                        |ui| {
                                                            if let Some(failure) = candidate.failure
                                                            {
                                                                small(
                                                                    ui,
                                                                    message(
                                                                        locale,
                                                                        failure_key(failure),
                                                                        &[],
                                                                    ),
                                                                    appearance.sections.error,
                                                                );
                                                            }
                                                            ui.with_layout(
                                                                egui::Layout::top_down(Align::Min),
                                                                |ui| {
                                                                    ui.spacing_mut()
                                                                        .item_spacing
                                                                        .y = 0.0;
                                                                    candidate_detail(
                                                                        ui, candidate, locale,
                                                                        appearance, icons,
                                                                    );
                                                                },
                                                            );
                                                        },
                                                    );
                                                },
                                            );
                                        });
                                });
                            });
                        }
                    },
                );
                ui.allocate_ui_with_layout(
                    egui::vec2(ui.available_width(), XS_BUTTON_HEIGHT),
                    egui::Layout::right_to_left(Align::Center),
                    |ui| {
                        let label = message(locale, "common.save", &[]);
                        let spec = ui_button::Spec::new(
                            &label,
                            ui_button::Variant::Default,
                            ui_button::Size::Xs,
                        )
                        .enabled(selected_count > 0 && !is_saving);
                        let response = ui_button::show(ui, spec, &appearance.tokens);
                        #[cfg(any(test, feature = "inspection"))]
                        _output
                            .traces
                            .push(Trace::capture("common.save", &response));
                        if response.enabled() {
                            order.push(response.id);
                        }
                        if response.clicked() {
                            save = Some(response.id);
                        }
                    },
                );
            });
            let grammars_section = egui::Frame::NONE
                .inner_margin(egui::Margin {
                    top: BORDER_TOP_INSET,
                    ..egui::Margin::ZERO
                })
                .show(ui, |ui| {
                    ui.set_min_width(ui.available_width());
                    ui.spacing_mut().item_spacing.y = VSIX_SECTION_GAP;
                    section_heading(
                        ui,
                        "settings.pluginImportVsixGrammarsSection",
                        locale,
                        appearance,
                    );
                    match &grammars {
                        Some(Some(Ok(()))) => {
                            ui.horizontal(|ui| {
                                ui.spacing_mut().item_spacing.x = VSIX_DETAIL_GAP;
                                if let Some(image) =
                                    icons.image(Icon::CircleCheck, appearance.sections.success)
                                {
                                    ui.add(
                                        image
                                            .fit_to_exact_size(egui::Vec2::splat(ACTION_ICON_SIZE)),
                                    );
                                }
                                small(
                                    ui,
                                    message(locale, "settings.pluginImportVsixSuccess", &[]),
                                    appearance.sections.success,
                                );
                            });
                        }
                        Some(Some(Err(text))) => {
                            small(ui, text.clone(), appearance.sections.error);
                        }
                        _ => {
                            ui.allocate_ui_with_layout(
                                egui::vec2(ui.available_width(), XS_BUTTON_HEIGHT),
                                egui::Layout::right_to_left(Align::Center),
                                |ui| {
                                    let response = xs_button(
                                        ui,
                                        &message(locale, "settings.pluginImportVsixButton", &[]),
                                        Variant::Outline,
                                        grammars.is_none(),
                                        appearance,
                                    );
                                    #[cfg(any(test, feature = "inspection"))]
                                    _output.traces.push(Trace::capture(
                                        "settings.pluginImportVsixGrammars",
                                        &response,
                                    ));
                                    if response.enabled() {
                                        order.push(response.id);
                                    }
                                    import_grammars = response.clicked();
                                },
                            );
                        }
                    }
                });
            let rect = grammars_section.response.rect;
            ui.painter().hline(
                rect.x_range(),
                rect.top() + BORDER_WIDTH / 2.0,
                Stroke::new(BORDER_WIDTH, appearance.sections.separator),
            );
        },
    );
    for key in toggled {
        if !dialog.selected.remove(&key) {
            dialog.selected.insert(key);
        }
    }
    if import_grammars {
        dialog.grammars = Grammars::Importing;
        data.act(Action::VsixImportGrammars {
            path: dialog.extraction.path.clone(),
            ticket: dialog.ticket,
        });
    }
    if let Some(origin) = save {
        if dialog.duplicates(locale).is_empty() {
            dialog.persist(data, locale);
        } else {
            dialog.confirm = Some(dialogs::Focus::open(origin));
        }
    }
    if dialog.confirm.is_some() {
        let description = dialog.duplicates(locale).join(DUPLICATE_SEPARATOR);
        let choice = dialog.confirm.as_mut().and_then(|focus| {
            dialogs::alert(
                ui,
                id.with("overwrite"),
                focus,
                &Alert {
                    title: message(locale, "common.confirm", &[]),
                    description,
                    action: message(locale, "common.confirm", &[]),
                    is_destructive: false,
                    size: Size::Small,
                    alternative: None,
                },
                locale,
                appearance,
                output,
            )
        });
        if let Some(choice) = choice {
            if let Some(focus) = dialog.confirm.take() {
                dialog.returning_focus = focus.close();
            }
            if choice == Choice::Confirm {
                dialog.persist(data, locale);
            }
        }
        return false;
    }
    close
}

fn section_heading(
    ui: &mut Ui,
    key: &str,
    locale: &ResolvedLocale,
    appearance: &super::Appearance,
) {
    let family = crate::font_families::medium(ui);
    ui.add(line_text::Label::new(
        xs_text(message(locale, key, &[]), appearance.muted).family(family),
    ));
}

fn candidate_detail(
    ui: &mut Ui,
    candidate: &taide_model::vsix::VsixThemeCandidate,
    locale: &ResolvedLocale,
    appearance: &super::Appearance,
    icons: &Icons,
) {
    ui.add(truncated_line(xs_text(
        &candidate.label,
        appearance.foreground,
    )));
    ui.allocate_ui_with_layout(
        egui::vec2(ui.available_width(), LINE_HEIGHT),
        egui::Layout::left_to_right(Align::Center),
        |ui| {
            ui.spacing_mut().item_spacing.x = VSIX_DETAIL_GAP;
            small(
                ui,
                message(
                    locale,
                    match candidate.theme_type {
                        ThemeType::Dark => "settings.themeDark",
                        ThemeType::Light => "settings.themeLight",
                    },
                    &[],
                ),
                appearance.muted,
            );
            if candidate.failure.is_some() {
                return;
            }
            if candidate.warning_count > 0 {
                ui.scope(|ui| {
                    ui.spacing_mut().item_spacing.x = VSIX_WARNING_GAP;
                    if let Some(image) = icons.image(Icon::Warning, appearance.sections.warning) {
                        ui.add(image.fit_to_exact_size(egui::Vec2::splat(VSIX_WARNING_ICON)));
                    }
                    small(
                        ui,
                        candidate.warning_count.to_string(),
                        appearance.sections.warning,
                    );
                });
            }
            if candidate.id_collides {
                small(
                    ui,
                    message(
                        locale,
                        "settings.themeImportDuplicate",
                        &[("name", &candidate.id)],
                    ),
                    appearance.sections.warning,
                );
            }
        },
    );
}

fn token_input(
    ui: &mut Ui,
    provider: AiProviderId,
    draft: &mut String,
    placeholder: &'static str,
    has_clear: bool,
    data: &mut Data,
    ViewContext {
        locale,
        appearance,
        output: _output,
    }: ViewContext<'_>,
) {
    let is_saving = data.is_saving_ai_token(provider);
    let save = message(locale, "settings.aiTokenSave", &[]);
    let clear = message(locale, "settings.aiTokenClear", &[]);
    let can_save = !trim_text(draft).is_empty() && !is_saving;
    let buttons = std::iter::once(xs_spec(&save, Variant::Outline, can_save))
        .chain(has_clear.then(|| xs_spec(&clear, Variant::Ghost, true)))
        .collect();
    let id = ui.make_persistent_id(placeholder);
    let (_input, responses) =
        rows::input_and_buttons(ui, (buttons, INLINE_GAP), appearance, |ui| {
            password_input(ui, id, placeholder, draft, locale, appearance)
        });
    #[cfg(any(test, feature = "inspection"))]
    {
        for (field, response) in ["settings.aiTokenSave", "settings.aiTokenClear"]
            .into_iter()
            .zip(&responses)
        {
            _output.traces.push(Trace::capture(field, response));
        }
        _output.traces.push(Trace::capture(placeholder, &_input));
    }
    let is_clicked = |index: usize| {
        responses
            .get(index)
            .is_some_and(|response| response.clicked())
    };
    if is_clicked(1) {
        data.act(Action::AiClearToken(provider));
    }
    let token = trim_text(draft).to_owned();
    if is_clicked(0) && !token.is_empty() {
        draft.clear();
        data.save_ai_token(provider, Secret::new(token));
    }
}

fn password_input(
    ui: &mut Ui,
    id: Id,
    placeholder: &'static str,
    draft: &mut String,
    locale: &ResolvedLocale,
    appearance: &super::Appearance,
) -> egui::Response {
    panel_input(
        ui,
        ui.available_width(),
        PanelInput {
            placeholder: &message(locale, placeholder, &[]),
            is_password: true,
            ..PanelInput::new(id, draft)
        },
        appearance,
    )
}

fn status_icon(ui: &mut Ui, icons: &Icons, is_ok: bool, tone: Color32) {
    let icon = if is_ok {
        Icon::CircleCheck
    } else {
        Icon::CircleX
    };
    if let Some(image) = icons.image(icon, tone) {
        ui.add(image.fit_to_exact_size(egui::Vec2::splat(ACTION_ICON_SIZE)));
    }
}

fn detail_row(ui: &mut Ui, label: String, value: String, appearance: &super::Appearance) {
    ui.allocate_ui_with_layout(
        egui::vec2(ui.available_width(), LINE_HEIGHT),
        egui::Layout::left_to_right(Align::Center),
        |ui| {
            ui.spacing_mut().item_spacing.x = CONTROL_GAP;
            small(ui, label, appearance.muted);
            ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                ui.add(truncated_line(xs_text(value, appearance.foreground)));
            });
        },
    );
}

fn selectable_line(ui: &mut Ui, text: &str, appearance: &super::Appearance) -> egui::Response {
    ui.add(
        line_text::Label::new(xs_text(text, appearance.foreground))
            .wrap()
            .selectable(true),
    )
}

pub(super) struct SectionOwner<'a> {
    pub(super) data: &'a mut Data,
    pub(super) state: &'a mut OwnerState,
}

pub(super) fn sync(
    ui: &mut Ui,
    SectionOwner { data, state }: SectionOwner<'_>,
    mounting: bool,
    host: Host,
    settings: &Settings,
    ViewContext {
        locale,
        appearance,
        output,
    }: ViewContext<'_>,
    icons: &Icons,
) {
    data.observe(Query::SyncStatus, mounting, web_time::Instant::now());
    dialogs::settle(ui, &mut state.returning_focus);
    let status = match data.sync_status() {
        Status::Ready(status) if status.connected => Some(status.clone()),
        Status::Ready(_) | Status::Pending | Status::Failed(_) => None,
    };
    ui.spacing_mut().item_spacing.y = SECTION_GAP;
    match status {
        None => sync_disconnected(ui, data, state, locale, appearance, output),
        Some(status) => {
            sync_connected(
                ui,
                SectionOwner { data, state },
                &status,
                host,
                settings,
                ViewContext {
                    locale,
                    appearance,
                    output,
                },
                icons,
            );
        }
    }
    if !state.container.is_sync_conflict_open {
        return;
    }
    let origin = state.sync_download.unwrap_or_else(|| ui.id());
    let focus = state
        .sync_conflict
        .get_or_insert_with(|| dialogs::Focus::open(origin));
    let alert = Alert {
        title: message(locale, "settings.syncConflictTitle", &[]),
        description: message(locale, "settings.syncConflictDescription", &[]),
        action: message(locale, "settings.syncConflictPullRemote", &[]),
        is_destructive: false,
        size: Size::Small,
        alternative: Some(message(locale, "settings.syncConflictKeepLocal", &[])),
    };
    let Some(choice) = dialogs::alert(
        ui,
        ui.id().with("sync-conflict"),
        focus,
        &alert,
        locale,
        appearance,
        output,
    ) else {
        return;
    };
    state.container.is_sync_conflict_open = false;
    if let Some(focus) = state.sync_conflict.take() {
        state.returning_focus = focus.close();
    }
    match choice {
        Choice::Alternative => data.act(Action::SyncUpload),
        Choice::Confirm => {
            if let Some(owner) = state.container.owner {
                data.act(Action::SyncDownload { force: true, owner });
            }
        }
        Choice::Cancel => {}
    }
}

fn sync_disconnected(
    ui: &mut Ui,
    data: &mut Data,
    state: &mut OwnerState,
    locale: &ResolvedLocale,
    appearance: &super::Appearance,
    _output: &mut Output,
) {
    small(
        ui,
        message(locale, "settings.syncDescription", &[]),
        appearance.muted,
    );
    ui.scope(|ui| {
        ui.spacing_mut().item_spacing.y = HINT_GAP;
        small(
            ui,
            message(locale, "settings.syncTokenScopeHint", &[]),
            appearance.muted,
        );
        let _url = selectable_line(ui, GITHUB_TOKEN_CREATE_URL, appearance);
        #[cfg(any(test, feature = "inspection"))]
        _output
            .traces
            .push(Trace::capture("settings.syncTokenUrl", &_url));
    });
    let connect = message(locale, "settings.syncConnect", &[]);
    let can_connect = !trim_text(&state.sync_token).is_empty() && !data.is_busy(Busy::SyncConnect);
    let buttons = vec![xs_spec(&connect, Variant::Outline, can_connect)];
    let placeholder = "settings.syncTokenPlaceholder";
    let id = ui.make_persistent_id(placeholder);
    let draft = &mut state.sync_token;
    let (_input, responses) =
        rows::input_and_buttons(ui, (buttons, INLINE_GAP), appearance, |ui| {
            password_input(ui, id, placeholder, draft, locale, appearance)
        });
    let connect = &responses[0];
    #[cfg(any(test, feature = "inspection"))]
    {
        _output
            .traces
            .push(Trace::capture("settings.syncConnect", connect));
        _output.traces.push(Trace::capture(placeholder, &_input));
    }
    let token = trim_text(&state.sync_token).to_owned();
    if connect.clicked() && !token.is_empty() {
        state.sync_token.clear();
        data.act(Action::SyncConnect(Secret::new(token)));
    }
}

fn sync_connected(
    ui: &mut Ui,
    SectionOwner { data, state }: SectionOwner<'_>,
    status: &taide_model::sync::SyncStatus,
    host: Host,
    settings: &Settings,
    ViewContext {
        locale,
        appearance,
        output: _output,
    }: ViewContext<'_>,
    icons: &Icons,
) {
    let title = message(locale, "settings.syncSectionTitle", &[]);
    let newer = (status.remote_newer == Some(true))
        .then(|| message(locale, "settings.syncRemoteNewerBadge", &[]));
    let badge_width = newer.as_deref().map_or(0.0, |newer| {
        rows::text_width(ui, newer) + f32::from(NEWER_BADGE_PADDING_X) / HALF + HEADER_GAP
    });
    let is_beside = rows::has_name_room(ui, &title, badge_width + ACTION_ICON_SIZE + HEADER_GAP);
    let show_title = |ui: &mut Ui| {
        status_icon(ui, icons, true, appearance.sections.agent_running);
        let family = crate::font_families::medium(ui);
        let title = xs_text(&title, appearance.foreground).family(family);
        ui.add(truncated_line(title));
    };
    let show_badge = |ui: &mut Ui| {
        let Some(newer) = &newer else {
            return;
        };
        egui::Frame::NONE
            .fill(
                appearance
                    .sections
                    .warning
                    .gamma_multiply(NEWER_BADGE_OPACITY),
            )
            .corner_radius(BADGE_RADIUS)
            .inner_margin(egui::Margin::symmetric(
                NEWER_BADGE_PADDING_X,
                NEWER_BADGE_PADDING_Y,
            ))
            .show(ui, |ui| {
                small(ui, newer, appearance.sections.warning);
            });
    };
    let line = egui::vec2(ui.available_width(), LINE_HEIGHT);
    let layout = egui::Layout::right_to_left(Align::Center);
    ui.allocate_ui_with_layout(line, layout, |ui| {
        ui.spacing_mut().item_spacing.x = HEADER_GAP;
        if is_beside {
            show_badge(ui);
        }
        ui.with_layout(egui::Layout::left_to_right(Align::Center), show_title);
    });
    if !is_beside {
        indented(ui, show_badge);
    }
    let gist = settings
        .sync_gist_id
        .clone()
        .unwrap_or_else(|| message(locale, "settings.syncGistIdNone", &[]));
    let synced = status.last_synced_at.as_deref().map_or_else(
        || message(locale, "settings.syncLastSyncedNever", &[]),
        |at| (host.format_time)(at).unwrap_or_else(|| at.to_owned()),
    );
    indented(ui, |ui| {
        ui.spacing_mut().item_spacing.y = SECTION_GAP;
        detail_row(
            ui,
            message(locale, "settings.syncGistIdLabel", &[]),
            gist,
            appearance,
        );
        detail_row(
            ui,
            message(locale, "settings.syncLastSyncedLabel", &[]),
            synced,
            appearance,
        );
        small(
            ui,
            message(locale, "settings.syncSecretGistWarning", &[]),
            appearance.sections.warning,
        );
        let labels = [
            "settings.syncUploadNow",
            "settings.syncDownloadNow",
            "settings.syncDisconnect",
        ]
        .map(|key| message(locale, key, &[]));
        let icon = icons.image(Icon::CircleX, appearance.foreground);
        let specs = [
            xs_spec(&labels[0], Variant::Outline, true),
            xs_spec(&labels[1], Variant::Outline, true),
            xs_spec(&labels[2], Variant::Ghost, true).icon(icon, Some(ACTION_ICON_SIZE)),
        ];
        let is_one_line = rows::buttons_width(ui, &specs, INLINE_GAP) <= ui.available_width();
        let line = egui::vec2(ui.available_width(), XS_BUTTON_HEIGHT);
        let layout = egui::Layout::left_to_right(Align::Center).with_main_wrap(!is_one_line);
        ui.allocate_ui_with_layout(line, layout, |ui| {
            ui.spacing_mut().item_spacing = egui::Vec2::splat(INLINE_GAP);
            let is_free = |busy| !data.is_busy(busy);
            let upload = xs_button(
                ui,
                &labels[0],
                Variant::Outline,
                is_free(Busy::SyncUpload),
                appearance,
            );
            let download = xs_button(
                ui,
                &labels[1],
                Variant::Outline,
                is_free(Busy::SyncDownload),
                appearance,
            );
            let show_disconnect = |ui: &mut Ui| {
                xs_icon_button(
                    ui,
                    IconButton {
                        icon: Icon::CircleX,
                        label: &labels[2],
                        enabled: is_free(Busy::SyncDisconnect),
                        rotation: 0.0,
                        variant: Variant::Ghost,
                    },
                    appearance,
                    icons,
                )
            };
            let disconnect = if is_one_line {
                let layout = egui::Layout::right_to_left(Align::Center);
                ui.with_layout(layout, show_disconnect).inner
            } else {
                show_disconnect(ui)
            };
            #[cfg(any(test, feature = "inspection"))]
            for (field, response) in [
                ("settings.syncUploadNow", &upload),
                ("settings.syncDownloadNow", &download),
                ("settings.syncDisconnect", &disconnect),
            ] {
                _output.traces.push(Trace::capture(field, response));
            }
            state.sync_download = Some(download.id);
            if upload.clicked() {
                data.act(Action::SyncUpload);
            }
            if download.clicked()
                && let Some(owner) = state.container.owner
            {
                data.act(Action::SyncDownload {
                    force: false,
                    owner,
                });
            }
            if disconnect.clicked() {
                data.act(Action::SyncDisconnect);
            }
        });
    });
}

#[cfg(test)]
#[path = "settings-sections-view-tests.rs"]
mod tests;
