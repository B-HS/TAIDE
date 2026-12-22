use super::super::{Appearance as SettingsAppearance, Output, Owner, Trace, Views};
use super::*;
use crate::settings_sections_data::{Reply, Request};
use taide_model::ai::{AiModelInfo, AiTokenStatus};
use taide_model::ids::{PaneId, ProjectId, TabId};
use taide_model::lsp::LspServerId;
use taide_model::paths::AppPaths;
use taide_model::sync::{SyncDownloadResult, SyncStatus};
use taide_runtime::AppState;

const SCREEN: [f32; 2] = [1280.0, 8000.0];
const FRAME_TIME: f64 = 0.1;
const DIALOG_EXIT_FRAMES: usize = 3;
const OUTSIDE: egui::Pos2 = egui::pos2(2.0, 2.0);
const RATIO_TOLERANCE: f32 = 0.01;
const DOWNLOAD_RATIO: f32 = 0.25;
const UNFORMATTED_TIME: &str = "unformatted";
const AI_PROVIDER_ORDER: [AiProviderId; 5] = [
    AiProviderId::OllamaCloud,
    AiProviderId::Codex,
    AiProviderId::Anthropic,
    AiProviderId::Gemini,
    AiProviderId::Omlx,
];
const ANTHROPIC_ROW: usize = 2;
const GEMINI_ROW: usize = 3;
const OMLX_ROW: usize = 4;

fn formatted_time(at: &str) -> Option<String> {
    (at != UNFORMATTED_TIME).then(|| format!("local {at}"))
}

struct Scene {
    directory: std::path::PathBuf,
    context: egui::Context,
    views: Views,
    owner: Owner,
    settings: Settings,
    locale: ResolvedLocale,
    appearance: SettingsAppearance,
    time: f64,
    projects: Vec<ProjectRef>,
    is_macos: bool,
    is_dev_build: bool,
    is_perf_enabled: bool,
    screen: egui::Vec2,
}

impl Scene {
    fn new() -> Self {
        let directory =
            std::env::temp_dir().join(format!("taide-settings-sections-{}", ProjectId::new()));
        std::fs::create_dir_all(&directory).unwrap();
        let state = AppState::new(AppPaths::new(directory.clone()));
        let theme = taide_runtime::theme_actions::theme_get(&state, "taide-dark".into()).unwrap();
        let locale =
            taide_runtime::locale_actions::locale_get_for_language(&state, "en", "en").unwrap();
        Self {
            directory,
            context: egui::Context::default(),
            views: Views::default(),
            owner: Owner {
                project: ProjectId::new(),
                pane: PaneId::new(),
                tab: TabId::new(),
            },
            settings: Settings::default(),
            locale,
            appearance: SettingsAppearance::new(&theme).unwrap(),
            time: 0.0,
            projects: Vec::new(),
            is_macos: false,
            is_dev_build: false,
            is_perf_enabled: false,
            screen: egui::vec2(SCREEN[0], SCREEN[1]),
        }
    }

    fn draw(&mut self, events: Vec<egui::Event>, hosted: bool) -> (Output, egui::FullOutput) {
        self.time += FRAME_TIME;
        let input = egui::RawInput {
            screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, self.screen)),
            events,
            time: Some(self.time),
            ..Default::default()
        };
        let mut output = Output::default();
        self.views.begin_frame();
        let mut drawing = self.context.run_ui(input, |ui| {
            output = if hosted {
                self.views.show_with_host(
                    ui,
                    self.owner.clone(),
                    &self.settings,
                    &self.locale,
                    &self.appearance,
                    Host {
                        format_time: formatted_time,
                        projects: &self.projects,
                        is_macos: self.is_macos,
                        is_dev_build: self.is_dev_build,
                        is_perf_enabled: self.is_perf_enabled,
                    },
                )
            } else {
                self.views.show(
                    ui,
                    self.owner.clone(),
                    &self.settings,
                    &self.locale,
                    &self.appearance,
                )
            };
        });
        self.views.finish_frame();
        drawing.textures_delta.clear();
        (output, drawing)
    }

    fn frame(&mut self, events: Vec<egui::Event>) -> (Output, egui::FullOutput) {
        self.draw(events, true)
    }

    /// Paints past the 200ms fade-out a closed dialog replays (`zoom-out-95`).
    fn exited(&mut self) -> egui::FullOutput {
        (0..DIALOG_EXIT_FRAMES).fold(self.frame(Vec::new()).1, |_, _| self.frame(Vec::new()).1)
    }

    fn data(&mut self) -> &mut Data {
        self.views.sections_data_mut()
    }

    fn text(&self, key: &str) -> String {
        message(&self.locale, key, &[])
    }

    fn state(&self) -> &OwnerState {
        &self.views.entries[&self.owner].host
    }

    fn answer(&mut self, mut reply: impl FnMut(Query, u64) -> Option<Reply>) -> Vec<Action> {
        let mut actions = Vec::new();
        for request in self.data().take_requests() {
            match request {
                Request::Fetch { query, generation } => {
                    if let Some(reply) = reply(query, generation) {
                        self.data().accept(reply, web_time::Instant::now());
                    }
                }
                Request::Act(action) => actions.push(action),
            }
        }
        actions
    }

    fn servers(&mut self, servers: Vec<LspServerDetection>) {
        self.frame(Vec::new());
        self.answer(|query, generation| {
            (query == Query::LspServers).then(|| Reply::LspServers {
                generation,
                result: Ok(servers.clone()),
            })
        });
    }

    fn tokens(&mut self, status: AiTokenStatus) {
        self.frame(Vec::new());
        self.answer(|query, generation| {
            (query == Query::AiTokens).then(|| Reply::AiTokens {
                generation,
                result: Ok(status.clone()),
            })
        });
    }
}

impl Drop for Scene {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.directory);
    }
}

fn painted(drawing: &egui::FullOutput) -> Vec<(String, Color32)> {
    let mut pending = drawing
        .shapes
        .iter()
        .map(|shape| &shape.shape)
        .collect::<Vec<_>>();
    let mut texts = Vec::new();
    while let Some(shape) = pending.pop() {
        match shape {
            egui::Shape::Vec(shapes) => pending.extend(shapes),
            egui::Shape::Text(text) => texts.push((
                text.galley.job.text.clone(),
                text.galley
                    .job
                    .sections
                    .first()
                    .map(|section| section.format.color)
                    .unwrap_or(text.fallback_color),
            )),
            _ => (),
        }
    }
    texts
}

fn count(drawing: &egui::FullOutput, value: &str) -> usize {
    painted(drawing)
        .iter()
        .filter(|(text, _)| text == value)
        .count()
}

fn color_of(drawing: &egui::FullOutput, value: &str) -> Color32 {
    painted(drawing)
        .into_iter()
        .find(|(text, _)| text == value)
        .unwrap_or_else(|| panic!("text not painted: {value}"))
        .1
}

fn traces<'a>(output: &'a Output, field: &str) -> Vec<&'a Trace> {
    output
        .traces
        .iter()
        .filter(|trace| trace.field == field)
        .collect()
}

fn click(position: egui::Pos2) -> Vec<egui::Event> {
    vec![
        egui::Event::PointerMoved(position),
        egui::Event::PointerButton {
            pos: position,
            button: egui::PointerButton::Primary,
            pressed: true,
            modifiers: egui::Modifiers::NONE,
        },
        egui::Event::PointerButton {
            pos: position,
            button: egui::PointerButton::Primary,
            pressed: false,
            modifiers: egui::Modifiers::NONE,
        },
    ]
}

fn key(key: egui::Key) -> Vec<egui::Event> {
    vec![egui::Event::Key {
        key,
        physical_key: Some(key),
        pressed: true,
        repeat: false,
        modifiers: egui::Modifiers::NONE,
    }]
}

fn server(id: &str, strategy: LspInstallStrategy) -> LspServerDetection {
    LspServerDetection {
        id: id.into(),
        name: format!("{id} server"),
        language_ids: Vec::new(),
        resolved_path: None,
        available: false,
        install_hint: None,
        install_strategy: strategy,
        installed_version: None,
        toolchain_available: None,
        sdk_available: None,
        toolchain_tool: None,
        download_available: None,
        initialization_options: None,
    }
}

fn expert() -> LspServerDetection {
    LspServerDetection {
        download_available: Some(true),
        install_hint: Some("mix archive.install expert".into()),
        ..server("expert", LspInstallStrategy::Download)
    }
}

fn gopls() -> LspServerDetection {
    LspServerDetection {
        toolchain_available: Some(true),
        toolchain_tool: Some("go".into()),
        ..server("gopls", LspInstallStrategy::Toolchain)
    }
}

fn progress(phase: LspInstallPhase, received: f64, total: Option<f64>) -> Progress {
    Progress {
        phase,
        received_bytes: received,
        total_bytes: total,
        message: None,
    }
}

fn tokens(ollama_cloud: bool, codex: bool, omlx: bool) -> AiTokenStatus {
    AiTokenStatus {
        ollama_cloud,
        codex,
        omlx,
        anthropic: false,
        gemini: false,
    }
}

fn keyed(anthropic: bool, gemini: bool) -> AiTokenStatus {
    AiTokenStatus {
        anthropic,
        gemini,
        ..tokens(true, true, true)
    }
}

fn row_top(drawing: &egui::FullOutput, value: &str) -> f32 {
    flat_shapes(drawing)
        .into_iter()
        .filter_map(|shape| match shape {
            egui::Shape::Text(text) if text.galley.job.text == value => Some(text.pos.y),
            _ => None,
        })
        .min_by(f32::total_cmp)
        .unwrap_or_else(|| panic!("text not painted: {value}"))
}

#[test]
fn 바이트_형식은_원본_경계를_따른다() {
    assert_eq!(format_bytes(0.0), "0B");
    assert_eq!(format_bytes(1023.0), "1023B");
    assert_eq!(format_bytes(1024.0), "1.0KB");
    assert_eq!(format_bytes(1_048_575.0), "1024.0KB");
    assert_eq!(format_bytes(1_048_576.0), "1.0MB");
    assert_eq!(format_bytes(1280.0), "1.3KB");
    assert_eq!(format_bytes(1152.0), "1.1KB");
    assert_eq!(format_bytes(1_310_720.0), "1.3MB");
}

#[test]
fn 미러는_기본_8개_section만_그리고_호스트는_lsp_ai_plugins를_목차와_카드_끝에_붙인다() {
    let mut scene = Scene::new();
    let (mirror, mirror_drawing) = scene.draw(Vec::new(), false);
    assert!(traces(&mirror, Section::Lsp.title()).is_empty());
    assert!(traces(&mirror, Section::Ai.title()).is_empty());
    assert!(traces(&mirror, Section::Plugins.title()).is_empty());
    assert!(traces(&mirror, Section::Sync.title()).is_empty());
    assert_eq!(
        count(&mirror_drawing, &scene.text("settings.lspDescription")),
        0
    );
    assert!(scene.data().take_requests().is_empty());
    let (hosted, drawing) = scene.frame(Vec::new());
    let keymap = traces(&hosted, Section::Keymap.title())[0].rect;
    let lsp = traces(&hosted, Section::Lsp.title())[0].rect;
    let ai = traces(&hosted, Section::Ai.title())[0].rect;
    let plugins = traces(&hosted, Section::Plugins.title())[0].rect;
    let sync = traces(&hosted, Section::Sync.title())[0].rect;
    assert!(keymap.top() < lsp.top() && lsp.top() < ai.top() && ai.top() < plugins.top());
    assert!(plugins.top() < sync.top());
    assert!(traces(&hosted, "remote.title").is_empty());
    assert_eq!(count(&drawing, &scene.text("settings.lspDescription")), 1);
    assert_eq!(count(&drawing, &scene.text("remote.description")), 0);
    assert_eq!(
        count(&drawing, &scene.text("settings.loading")),
        count(&mirror_drawing, &scene.text("settings.loading")) + 2
    );
    let fetched = scene
        .data()
        .take_requests()
        .into_iter()
        .filter_map(|request| match request {
            Request::Fetch { query, .. } => Some(query),
            Request::Act(_) => None,
        })
        .collect::<Vec<_>>();
    assert_eq!(
        fetched,
        vec![
            Query::CliStatus,
            Query::LspServers,
            Query::AiTokens,
            Query::Plugins,
            Query::SyncStatus
        ]
    );
}

#[test]
fn lsp_목록은_설치상태_버전_경로_배지와_힌트_3종을_원본_분기대로_그린다() {
    let mut scene = Scene::new();
    scene.servers(vec![
        LspServerDetection {
            available: true,
            installed_version: Some("1.2.3".into()),
            resolved_path: Some("/opt/bin/rust-analyzer".into()),
            install_hint: Some("hidden when installed".into()),
            ..server("rust-analyzer", LspInstallStrategy::Download)
        },
        expert(),
        server("zls", LspInstallStrategy::Download),
        gopls(),
        LspServerDetection {
            toolchain_available: Some(false),
            ..server("ruby-lsp", LspInstallStrategy::Toolchain)
        },
        LspServerDetection {
            install_hint: Some("xcode-select --install".into()),
            ..server("sourcekit-lsp", LspInstallStrategy::SdkDetect)
        },
    ]);
    let (output, drawing) = scene.frame(Vec::new());
    let installed = format!("{} (v1.2.3)", scene.text("settings.lspInstalled"));
    assert_eq!(
        color_of(&drawing, &installed),
        scene.appearance.sections.agent_running
    );
    assert_eq!(
        color_of(&drawing, "/opt/bin/rust-analyzer"),
        scene.appearance.muted
    );
    assert_eq!(count(&drawing, "hidden when installed"), 0);
    assert_eq!(count(&drawing, &scene.text("settings.lspExperimental")), 1);
    assert_eq!(count(&drawing, &scene.text("settings.lspNotInstalled")), 5);
    assert_eq!(
        color_of(&drawing, &scene.text("settings.lspNotInstalled")),
        scene.appearance.sections.badge
    );
    for key in [
        "settings.lspChecksumPending",
        "settings.lspToolchainMissing",
        "settings.lspSdkMissing",
    ] {
        assert_eq!(
            color_of(&drawing, &scene.text(key)),
            scene.appearance.sections.warning,
            "{key}"
        );
    }
    assert_eq!(count(&drawing, "xcode-select --install"), 1);
    assert_eq!(count(&drawing, "mix archive.install expert"), 1);
    assert_eq!(
        count(
            &drawing,
            &format!("go {}", scene.text("settings.lspInstall"))
        ),
        1
    );
    let installs = traces(&output, "settings.lspInstall");
    assert_eq!(
        installs
            .iter()
            .map(|trace| trace.enabled)
            .collect::<Vec<_>>(),
        vec![true, false, true]
    );
    assert_eq!(traces(&output, "settings.lspCopyCommand").len(), 1);
    assert!(traces(&output, "settings.lspCancel").is_empty());
}

#[test]
fn lsp_진행은_다운로드_막대와_검증_실패_완료를_나누고_취소와_재설치를_요청한다() {
    let mut scene = Scene::new();
    scene.servers(vec![expert(), gopls()]);
    let expert_id = LspServerId::from("expert");
    scene.data().record_progress(
        expert_id.clone(),
        progress(LspInstallPhase::Downloading, 512.0, Some(2048.0)),
    );
    let (output, drawing) = scene.frame(Vec::new());
    assert_eq!(count(&drawing, &scene.text("settings.lspInstalling")), 1);
    assert_eq!(count(&drawing, "512B / 2.0KB"), 1);
    assert_eq!(count(&drawing, "mix archive.install expert"), 0);
    assert_eq!(traces(&output, "settings.lspCancel").len(), 1);
    assert_eq!(traces(&output, "settings.lspInstall").len(), 1);
    let bars = drawing
        .shapes
        .iter()
        .filter_map(|shape| match &shape.shape {
            egui::Shape::Rect(rect) if rect.rect.height() == PROGRESS_HEIGHT => Some(rect.rect),
            _ => None,
        })
        .collect::<Vec<_>>();
    assert_eq!(bars.len(), 2);
    assert!((bars[1].width() / bars[0].width() - DOWNLOAD_RATIO).abs() < RATIO_TOLERANCE);
    let cancel = traces(&output, "settings.lspCancel")[0].rect;
    scene.frame(click(cancel.center()));
    let actions = scene.answer(|_, _| None);
    assert!(matches!(&actions[..], [Action::LspCancel(server)] if *server == expert_id));

    scene.data().record_progress(
        expert_id.clone(),
        progress(LspInstallPhase::Verifying, 2048.0, Some(2048.0)),
    );
    let (_, drawing) = scene.frame(Vec::new());
    assert_eq!(count(&drawing, &scene.text("settings.lspInstalling")), 1);
    assert_eq!(count(&drawing, "2.0KB / 2.0KB"), 0);

    scene.data().record_progress(
        expert_id.clone(),
        Progress {
            message: Some("boom".into()),
            ..progress(LspInstallPhase::Failed, 0.0, None)
        },
    );
    let (output, drawing) = scene.frame(Vec::new());
    assert_eq!(color_of(&drawing, "boom"), scene.appearance.sections.error);
    assert_eq!(count(&drawing, "mix archive.install expert"), 1);
    let installs = traces(&output, "settings.lspInstall");
    assert_eq!(installs.len(), 2);
    scene.frame(click(installs[0].rect.center()));
    let actions = scene.answer(|_, _| None);
    assert!(matches!(&actions[..], [Action::LspInstall(server)] if *server == expert_id));

    scene.data().record_progress(
        expert_id.clone(),
        progress(LspInstallPhase::Failed, 0.0, None),
    );
    let (_, drawing) = scene.frame(Vec::new());
    assert_eq!(count(&drawing, &scene.text("settings.lspInstallFailed")), 1);

    scene.data().record_progress(
        expert_id,
        progress(LspInstallPhase::Done, 2048.0, Some(2048.0)),
    );
    let (output, drawing) = scene.frame(Vec::new());
    assert_eq!(count(&drawing, &scene.text("settings.lspInstalling")), 0);
    assert_eq!(count(&drawing, &scene.text("settings.lspInstallFailed")), 0);
    assert_eq!(traces(&output, "settings.lspInstall").len(), 2);
}

#[test]
fn lsp_설치명령_복사는_미설치_비활성_sdk아님에서만_보이고_아래쪽_tooltip과_복사를_요청한다() {
    let mut scene = Scene::new();
    scene.servers(vec![expert()]);
    let (mut output, _) = scene.frame(Vec::new());
    let copy = traces(&output, "settings.lspCopyCommand")[0].rect;
    let tooltips = output.take_tooltips();
    let label = scene.text("settings.lspCopyCommand");
    let tooltip = tooltips
        .iter()
        .find(|trigger| trigger.label == label)
        .unwrap();
    assert_eq!(tooltip.align, egui::RectAlign::BOTTOM);
    scene.frame(click(copy.center()));
    let actions = scene.answer(|_, _| None);
    assert!(
        matches!(&actions[..], [Action::CopyInstallHint(text)] if text == "mix archive.install expert")
    );
    scene.data().record_progress(
        "expert".into(),
        progress(LspInstallPhase::Extracting, 0.0, None),
    );
    let (output, _) = scene.frame(Vec::new());
    assert!(traces(&output, "settings.lspCopyCommand").is_empty());
}

#[test]
fn ai_토큰_행은_상태_경고_저장중_비활성과_입력비움_해제를_원본대로_처리한다() {
    let mut scene = Scene::new();
    scene.tokens(tokens(true, false, false));
    let (output, drawing) = scene.frame(Vec::new());
    assert_eq!(
        color_of(&drawing, &scene.text("settings.aiTokenSaved")),
        scene.appearance.sections.agent_running
    );
    assert_eq!(
        color_of(&drawing, &scene.text("settings.aiTokenNotSet")),
        scene.appearance.sections.badge
    );
    assert_eq!(
        color_of(&drawing, &scene.text("settings.aiCodexUnofficialWarning")),
        scene.appearance.sections.warning
    );
    assert_eq!(traces(&output, "settings.aiTokenClear").len(), 2);
    assert_eq!(
        traces(&output, "settings.aiTokenSave")
            .iter()
            .map(|trace| trace.enabled)
            .collect::<Vec<_>>(),
        vec![false; AI_PROVIDER_ORDER.len()]
    );
    let input = traces(&output, "settings.aiTokenPlaceholder")[0].rect;
    scene.frame(click(input.center()));
    scene.frame(vec![egui::Event::Text("  secret-token  ".into())]);
    let (output, _) = scene.frame(Vec::new());
    let save = traces(&output, "settings.aiTokenSave")[0];
    assert!(save.enabled);
    scene.frame(click(save.rect.center()));
    assert!(scene.state().ollama_cloud_token.is_empty());
    let actions = scene.answer(|_, _| None);
    assert!(matches!(
        &actions[..],
        [Action::AiSetToken {
            provider: AiProviderId::OllamaCloud,
            sequence: 1,
            ..
        }]
    ));
    assert!(!format!("{actions:?}").contains("secret-token"));
    scene.frame(click(input.center()));
    scene.frame(vec![egui::Event::Text("again".into())]);
    let (output, _) = scene.frame(Vec::new());
    assert!(!traces(&output, "settings.aiTokenSave")[0].enabled);
    scene.data().accept(
        Reply::AiTokenSaved {
            provider: AiProviderId::OllamaCloud,
            sequence: 1,
            result: Ok(()),
        },
        web_time::Instant::now(),
    );
    let (output, _) = scene.frame(Vec::new());
    assert!(traces(&output, "settings.aiTokenSave")[0].enabled);
    let clear = traces(&output, "settings.aiTokenClear")[0].rect;
    scene.frame(click(clear.center()));
    let actions = scene.answer(|_, _| None);
    assert!(matches!(
        &actions[..],
        [Action::AiClearToken(AiProviderId::OllamaCloud)]
    ));
}

#[test]
fn ai_omlx_행은_base_url을_blur에서_trim해_패치하고_키를_저장한다() {
    let mut scene = Scene::new();
    scene.tokens(tokens(false, false, false));
    let (output, drawing) = scene.frame(Vec::new());
    assert_eq!(
        count(&drawing, &scene.text("settings.aiOmlxBaseUrlLabel")),
        1
    );
    let url = traces(&output, "settings.aiOmlxBaseUrlLabel")[0].rect;
    let key_input = traces(&output, "settings.aiOmlxApiKeyOptional")[0].rect;
    scene.frame(click(url.center()));
    scene.frame(vec![egui::Event::Text(" http://127.0.0.1:9 ".into())]);
    let (blurred, _) = scene.frame(click(OUTSIDE));
    let (settled, _) = scene.frame(Vec::new());
    assert_eq!(
        blurred
            .changes
            .into_iter()
            .chain(settled.changes)
            .collect::<Vec<_>>(),
        vec![Change::Hosted(HostedChange::AiOmlxBaseUrl(
            "http://127.0.0.1:9".into()
        ))]
    );
    scene.frame(click(key_input.center()));
    scene.frame(vec![egui::Event::Text("omlx-key".into())]);
    let (output, _) = scene.frame(Vec::new());
    let save = traces(&output, "settings.aiTokenSave")[OMLX_ROW];
    assert!(save.enabled);
    scene.frame(click(save.rect.center()));
    assert!(scene.state().omlx_key.is_empty());
    let actions = scene.answer(|_, _| None);
    assert!(matches!(
        &actions[..],
        [Action::AiSetToken {
            provider: AiProviderId::Omlx,
            ..
        }]
    ));
}

#[test]
fn ai_모델_영역은_미설정_조회중_오류_빈목록_목록과_placeholder를_나눠_그린다() {
    let mut scene = Scene::new();
    scene.settings.ai_provider = Some(AiProviderId::Omlx);
    scene.tokens(tokens(false, false, false));
    let (output, _) = scene.frame(Vec::new());
    assert!(traces(&output, "settings.aiModelLabel").is_empty());
    assert!(
        scene
            .answer(|query, _| matches!(query, Query::AiModels(_)).then(|| unreachable!()))
            .is_empty()
    );

    let mut scene = Scene::new();
    scene.settings.ai_provider = Some(AiProviderId::Omlx);
    scene.tokens(tokens(false, false, true));
    let (output, drawing) = scene.frame(Vec::new());
    assert!(traces(&output, "settings.aiModelLabel").is_empty());
    assert_eq!(
        count(&drawing, &scene.text("settings.aiOmlxConnectFailed")),
        0
    );
    scene.answer(|query, generation| {
        (query == Query::AiModels(AiProviderId::Omlx)).then(|| Reply::AiModels {
            provider: AiProviderId::Omlx,
            generation,
            result: Err(AppError::Internal("refused".into())),
        })
    });
    let (_, drawing) = scene.frame(Vec::new());
    assert_eq!(
        color_of(&drawing, &scene.text("settings.aiOmlxConnectFailed")),
        scene.appearance.sections.error
    );

    let mut scene = Scene::new();
    scene.settings.ai_provider = Some(AiProviderId::Codex);
    scene.tokens(tokens(false, true, false));
    scene.frame(Vec::new());
    scene.answer(|query, generation| {
        (query == Query::AiModels(AiProviderId::Codex)).then(|| Reply::AiModels {
            provider: AiProviderId::Codex,
            generation,
            result: Err(AppError::Internal("offline".into())),
        })
    });
    let (_, drawing) = scene.frame(Vec::new());
    assert_eq!(
        count(&drawing, &scene.text("settings.aiModelLoadFailed")),
        1
    );

    let mut scene = Scene::new();
    scene.tokens(tokens(true, false, false));
    scene.frame(Vec::new());
    scene.answer(|query, generation| {
        (query == Query::AiModels(AiProviderId::OllamaCloud)).then(|| Reply::AiModels {
            provider: AiProviderId::OllamaCloud,
            generation,
            result: Ok(Vec::new()),
        })
    });
    let (output, drawing) = scene.frame(Vec::new());
    assert!(traces(&output, "settings.aiModelLabel").is_empty());
    assert_eq!(
        color_of(&drawing, &scene.text("settings.aiModelSelectPlaceholder")),
        scene.appearance.muted
    );
}

#[test]
fn ai_provider와_모델_선택은_키보드로_패치를_만들고_빈_모델은_muted_placeholder다() {
    let mut scene = Scene::new();
    scene.tokens(tokens(true, false, false));
    scene.frame(Vec::new());
    scene.answer(|query, generation| {
        (query == Query::AiModels(AiProviderId::OllamaCloud)).then(|| Reply::AiModels {
            provider: AiProviderId::OllamaCloud,
            generation,
            result: Ok(vec![
                AiModelInfo {
                    model_id: "m1".into(),
                    display_name: None,
                },
                AiModelInfo {
                    model_id: "m2".into(),
                    display_name: Some("Model Two".into()),
                },
            ]),
        })
    });
    let (output, drawing) = scene.frame(Vec::new());
    assert_eq!(
        color_of(&drawing, &scene.text("settings.aiModelSelectPlaceholder")),
        scene.appearance.muted
    );
    let model = traces(&output, "settings.aiModelLabel")[0].rect;
    scene.frame(click(model.center()));
    scene.frame(Vec::new());
    scene.frame(key(egui::Key::ArrowDown));
    let (output, _) = scene.frame(key(egui::Key::Enter));
    assert_eq!(
        output.changes,
        vec![Change::Hosted(HostedChange::AiModel {
            provider: AiProviderId::OllamaCloud,
            model: "m2".into(),
        })]
    );
    scene.settings.ai_model = Some("m2".into());
    for _ in 0..3 {
        scene.frame(Vec::new());
    }
    let (output, drawing) = scene.frame(Vec::new());
    assert_eq!(color_of(&drawing, "Model Two"), scene.appearance.foreground);
    let provider = traces(&output, "settings.aiProviderLabel")[0].rect;
    scene.frame(click(provider.center()));
    scene.frame(Vec::new());
    scene.frame(key(egui::Key::ArrowDown));
    scene.frame(key(egui::Key::ArrowDown));
    let (output, _) = scene.frame(key(egui::Key::Enter));
    assert_eq!(
        output.changes,
        vec![Change::Hosted(HostedChange::AiProvider(
            AiProviderId::Anthropic
        ))]
    );
}

#[test]
fn ai_provider_선택은_cmdk_목록처럼_ctrl_n과_cmd_화살표로도_움직인다() {
    let with = |key: egui::Key, modifiers: egui::Modifiers| {
        vec![egui::Event::Key {
            key,
            physical_key: Some(key),
            pressed: true,
            repeat: false,
            modifiers,
        }]
    };
    let command = egui::Modifiers {
        mac_cmd: true,
        command: true,
        ..egui::Modifiers::NONE
    };
    let mut scene = Scene::new();
    scene.tokens(tokens(true, false, false));
    let (output, _) = scene.frame(Vec::new());
    let provider = traces(&output, "settings.aiProviderLabel")[0].rect;
    scene.frame(click(provider.center()));
    scene.frame(Vec::new());
    scene.frame(with(egui::Key::N, egui::Modifiers::CTRL));
    scene.frame(with(egui::Key::J, egui::Modifiers::CTRL));
    let (output, _) = scene.frame(key(egui::Key::Enter));
    assert_eq!(
        output.changes,
        vec![Change::Hosted(HostedChange::AiProvider(
            AiProviderId::Anthropic
        ))]
    );
    for _ in 0..3 {
        scene.frame(Vec::new());
    }
    let provider = traces(&scene.frame(Vec::new()).0, "settings.aiProviderLabel")[0].rect;
    scene.frame(click(provider.center()));
    scene.frame(Vec::new());
    scene.frame(with(egui::Key::ArrowDown, command));
    scene.frame(with(egui::Key::K, egui::Modifiers::CTRL));
    let (output, _) = scene.frame(key(egui::Key::Enter));
    assert_eq!(
        output.changes,
        vec![Change::Hosted(HostedChange::AiProvider(
            AiProviderId::Gemini
        ))]
    );
}

#[test]
fn ai_auto_tab은_선택_provider가_미설정이면_비활성_힌트이고_설정되면_패치한다() {
    let mut scene = Scene::new();
    scene.tokens(tokens(false, true, false));
    let (output, drawing) = scene.frame(Vec::new());
    let toggle = traces(&output, "settings.aiAutoTabToggle")[0];
    assert!(!toggle.enabled);
    assert_eq!(
        count(&drawing, &scene.text("settings.aiAutoTabProviderRequired")),
        1
    );
    let (output, _) = scene.frame(click(toggle.rect.center()));
    assert!(output.changes.is_empty());

    let mut scene = Scene::new();
    scene.tokens(tokens(true, false, false));
    let (output, drawing) = scene.frame(Vec::new());
    let toggle = traces(&output, "settings.aiAutoTabToggle")[0];
    assert!(toggle.enabled);
    assert_eq!(
        count(&drawing, &scene.text("settings.aiAutoTabToggleHint")),
        1
    );
    let (output, _) = scene.frame(click(toggle.rect.center()));
    assert_eq!(
        output.changes,
        vec![Change::Hosted(HostedChange::AiAutoTab {
            provider: AiProviderId::OllamaCloud,
            enabled: true,
        })]
    );
}

#[test]
fn section_상태_초기화는_입력을_비우고_다음_그리기를_새_mount로_만든다() {
    let mut scene = Scene::new();
    scene.tokens(tokens(false, false, false));
    let (output, _) = scene.frame(Vec::new());
    let input = traces(&output, "settings.aiTokenPlaceholder")[1].rect;
    scene.frame(click(input.center()));
    scene.frame(vec![egui::Event::Text("draft".into())]);
    assert_eq!(scene.state().codex_token, "draft");
    let view = scene.views.entries.get_mut(&scene.owner).unwrap();
    view.host.reset_section_state();
    assert!(view.host.codex_token.is_empty());
    assert!(view.host.mount());
    assert!(!view.host.mount());
}

#[test]
fn ai_토큰_행은_ollama_cloud_codex_anthropic_gemini_omlx_순서이고_입력_id는_행마다_다르며_상태_도착에도_그대로다()
 {
    let mut scene = Scene::new();
    let input_ids = |output: &Output| {
        traces(output, "settings.aiTokenPlaceholder")
            .into_iter()
            .chain(traces(output, "settings.aiOmlxApiKeyOptional"))
            .map(|trace| trace.id)
            .collect::<Vec<_>>()
    };
    let (pending, _) = scene.frame(Vec::new());
    let pending_ids = input_ids(&pending);
    assert_eq!(pending_ids.len(), AI_PROVIDER_ORDER.len());
    assert_eq!(
        pending_ids
            .iter()
            .collect::<std::collections::HashSet<_>>()
            .len(),
        AI_PROVIDER_ORDER.len()
    );
    scene.answer(|query, generation| {
        (query == Query::AiTokens).then(|| Reply::AiTokens {
            generation,
            result: Ok(keyed(true, false)),
        })
    });
    let (output, drawing) = scene.frame(Vec::new());
    assert_eq!(input_ids(&output), pending_ids);
    let tops = [
        "settings.aiProviderOllamaCloud",
        "settings.aiProviderCodex",
        "settings.aiProviderAnthropic",
        "settings.aiProviderGemini",
        "settings.aiOmlxBaseUrlLabel",
    ]
    .map(|key| row_top(&drawing, &scene.text(key)));
    assert!(tops.windows(2).all(|pair| pair[0] < pair[1]), "{tops:?}");
    let not_set = row_top(&drawing, &scene.text("settings.aiTokenNotSet"));
    let gemini_row = (tops[ANTHROPIC_ROW] + tops[GEMINI_ROW]) * HALF
        ..(tops[GEMINI_ROW] + tops[GEMINI_ROW + 1]) * HALF;
    assert!(gemini_row.contains(&not_set), "{not_set} {tops:?}");
    assert_eq!(count(&drawing, &scene.text("settings.aiTokenSaved")), 3);
    assert_eq!(count(&drawing, &scene.text("settings.aiTokenNotSet")), 1);
    assert_eq!(
        count(&drawing, &scene.text("settings.aiCodexUnofficialWarning")),
        1
    );
    assert_eq!(
        traces(&output, "settings.aiTokenSave").len(),
        AI_PROVIDER_ORDER.len()
    );
    assert_eq!(traces(&output, "settings.aiTokenClear").len(), 4);
}

#[test]
fn ai_anthropic과_gemini_행은_자기_provider로_저장과_해제를_요청하고_저장중은_그_행에만_붙는다() {
    let mut scene = Scene::new();
    scene.tokens(keyed(true, true));
    let (output, _) = scene.frame(Vec::new());
    let inputs = traces(&output, "settings.aiTokenPlaceholder")
        .iter()
        .map(|trace| trace.rect)
        .collect::<Vec<_>>();
    let saves = traces(&output, "settings.aiTokenSave")
        .iter()
        .map(|trace| trace.rect)
        .collect::<Vec<_>>();
    let enabled = |output: &Output| {
        traces(output, "settings.aiTokenSave")
            .iter()
            .map(|trace| trace.enabled)
            .collect::<Vec<_>>()
    };
    for (row, text) in [
        (ANTHROPIC_ROW, "anthropic-draft"),
        (GEMINI_ROW, "gemini-draft"),
    ] {
        scene.frame(click(inputs[row].center()));
        scene.frame(vec![egui::Event::Text(text.into())]);
    }
    let (output, _) = scene.frame(Vec::new());
    assert_eq!(enabled(&output), vec![false, false, true, true, false]);

    scene.frame(click(saves[ANTHROPIC_ROW].center()));
    assert!(scene.state().anthropic_token.is_empty());
    assert_eq!(scene.state().gemini_token, "gemini-draft");
    let actions = scene.answer(|_, _| None);
    assert!(matches!(
        &actions[..],
        [Action::AiSetToken {
            provider: AiProviderId::Anthropic,
            sequence: 1,
            ..
        }]
    ));
    assert!(!format!("{actions:?}").contains("anthropic-draft"));
    scene.frame(click(inputs[ANTHROPIC_ROW].center()));
    scene.frame(vec![egui::Event::Text("again".into())]);
    let (output, _) = scene.frame(Vec::new());
    assert!(scene.data().is_saving_ai_token(AiProviderId::Anthropic));
    assert_eq!(enabled(&output), vec![false, false, false, true, false]);

    scene.frame(click(saves[GEMINI_ROW].center()));
    let actions = scene.answer(|_, _| None);
    assert!(matches!(
        &actions[..],
        [Action::AiSetToken {
            provider: AiProviderId::Gemini,
            sequence: 2,
            ..
        }]
    ));
    assert!(!format!("{actions:?}").contains("gemini-draft"));
    let (output, _) = scene.frame(Vec::new());
    assert!(scene.data().is_saving_ai_token(AiProviderId::Gemini));
    assert!(!scene.data().is_saving_ai_token(AiProviderId::Anthropic));
    assert_eq!(enabled(&output), vec![false, false, true, false, false]);
    scene.data().accept(
        Reply::AiTokenSaved {
            provider: AiProviderId::Gemini,
            sequence: 2,
            result: Ok(()),
        },
        web_time::Instant::now(),
    );
    let (output, _) = scene.frame(Vec::new());
    assert!(!scene.data().is_saving_ai_token(AiProviderId::Gemini));
    assert_eq!(enabled(&output), vec![false, false, true, false, false]);

    let clears = traces(&output, "settings.aiTokenClear")
        .iter()
        .map(|trace| trace.rect)
        .collect::<Vec<_>>();
    assert_eq!(clears.len(), AI_PROVIDER_ORDER.len());
    for (row, provider) in [
        (ANTHROPIC_ROW, AiProviderId::Anthropic),
        (GEMINI_ROW, AiProviderId::Gemini),
    ] {
        scene.frame(click(clears[row].center()));
        let actions = scene.answer(|_, _| None);
        assert!(
            matches!(&actions[..], [Action::AiClearToken(cleared)] if *cleared == provider),
            "{actions:?}"
        );
    }
}

#[test]
fn ai_provider_선택_상자는_ollama_cloud_codex_anthropic_gemini_omlx_순서로_고른다() {
    let mut scene = Scene::new();
    scene.tokens(tokens(false, false, false));
    let choose = |scene: &mut Scene, downs: usize| {
        let provider = traces(&scene.frame(Vec::new()).0, "settings.aiProviderLabel")[0].rect;
        scene.frame(click(provider.center()));
        scene.frame(Vec::new());
        for _ in 0..downs {
            scene.frame(key(egui::Key::ArrowDown));
        }
        let (output, _) = scene.frame(key(egui::Key::Enter));
        for _ in 0..DIALOG_EXIT_FRAMES {
            scene.frame(Vec::new());
        }
        output.changes
    };
    for (downs, expected) in AI_PROVIDER_ORDER.into_iter().enumerate().skip(1) {
        assert_eq!(
            choose(&mut scene, downs),
            vec![Change::Hosted(HostedChange::AiProvider(expected))],
            "{downs}"
        );
    }
    scene.settings.ai_provider = Some(AiProviderId::Omlx);
    assert_eq!(
        choose(&mut scene, 0),
        vec![Change::Hosted(HostedChange::AiProvider(
            AiProviderId::OllamaCloud
        ))]
    );
}

#[test]
fn ai_anthropic과_gemini는_키가_없으면_모델을_요청하지_않고_있으면_자기_모델을_요청해_오류_빈목록_선택을_그린다()
 {
    let model_queries =
        |scene: &mut Scene, result: &dyn Fn() -> Result<Vec<AiModelInfo>, AppError>| {
            let mut queried = Vec::new();
            scene.answer(|query, generation| {
                let Query::AiModels(provider) = query else {
                    return None;
                };
                queried.push(provider);
                Some(Reply::AiModels {
                    provider,
                    generation,
                    result: result(),
                })
            });
            queried
        };
    let listed = || {
        Ok(vec![AiModelInfo {
            model_id: "fixture-model".into(),
            display_name: Some("Fixture Model".into()),
        }])
    };
    for provider in [AiProviderId::Anthropic, AiProviderId::Gemini] {
        let is_anthropic = provider == AiProviderId::Anthropic;
        let launch = |status: AiTokenStatus| {
            let mut scene = Scene::new();
            scene.settings.ai_provider = Some(provider);
            scene.tokens(status);
            scene
        };

        let mut scene = launch(keyed(!is_anthropic, is_anthropic));
        let (output, _) = scene.frame(Vec::new());
        assert!(
            model_queries(&mut scene, &listed).is_empty(),
            "{provider:?}"
        );
        assert!(traces(&output, "settings.aiModelLabel").is_empty());
        assert!(!traces(&output, "settings.aiAutoTabToggle")[0].enabled);

        let mut scene = launch(keyed(is_anthropic, !is_anthropic));
        scene.frame(Vec::new());
        assert_eq!(model_queries(&mut scene, &listed), vec![provider]);
        let (output, drawing) = scene.frame(Vec::new());
        assert!(traces(&output, "settings.aiAutoTabToggle")[0].enabled);
        assert_eq!(
            color_of(&drawing, &scene.text("settings.aiModelSelectPlaceholder")),
            scene.appearance.muted
        );
        let model = traces(&output, "settings.aiModelLabel")[0].rect;
        scene.frame(click(model.center()));
        scene.frame(Vec::new());
        let (output, _) = scene.frame(key(egui::Key::Enter));
        assert_eq!(
            output.changes,
            vec![Change::Hosted(HostedChange::AiModel {
                provider,
                model: "fixture-model".into(),
            })]
        );

        let mut scene = launch(keyed(is_anthropic, !is_anthropic));
        scene.frame(Vec::new());
        assert_eq!(
            model_queries(&mut scene, &|| Err(AppError::Internal("refused".into()))),
            vec![provider]
        );
        let (output, drawing) = scene.frame(Vec::new());
        assert!(traces(&output, "settings.aiModelLabel").is_empty());
        assert_eq!(
            color_of(&drawing, &scene.text("settings.aiModelLoadFailed")),
            scene.appearance.sections.error
        );
        assert_eq!(
            count(&drawing, &scene.text("settings.aiOmlxConnectFailed")),
            0
        );

        let mut scene = launch(keyed(is_anthropic, !is_anthropic));
        scene.frame(Vec::new());
        assert_eq!(
            model_queries(&mut scene, &|| Ok(Vec::new())),
            vec![provider]
        );
        let (output, drawing) = scene.frame(Vec::new());
        assert!(traces(&output, "settings.aiModelLabel").is_empty());
        assert_eq!(
            color_of(&drawing, &scene.text("settings.aiModelSelectPlaceholder")),
            scene.appearance.muted
        );
    }
}

fn plugin(id: &str, enabled: bool, error: Option<PluginErrorCode>) -> LoadedPlugin {
    LoadedPlugin {
        manifest: taide_model::plugin::PluginManifest {
            manifest_version: 1,
            id: id.into(),
            name: format!("{id} plugin"),
            version: "1.2.3".into(),
            contributes: Default::default(),
        },
        root: format!("/plugins/{id}"),
        enabled,
        error,
    }
}

impl Scene {
    fn plugins(&mut self, plugins: Vec<LoadedPlugin>) {
        self.frame(Vec::new());
        self.answer(|query, generation| {
            (query == Query::Plugins).then(|| Reply::Plugins {
                generation,
                result: Ok(plugins.clone()),
            })
        });
    }

    fn click_trace(&mut self, field: &str) -> (Output, egui::FullOutput) {
        let (output, _) = self.frame(Vec::new());
        let rect = traces(&output, field)
            .last()
            .unwrap_or_else(|| panic!("trace exists: {field}"))
            .rect;
        self.frame(click(rect.center()));
        self.frame(Vec::new())
    }
}

fn theme(id: &str, name: &str) -> taide_model::theme::Theme {
    taide_model::theme::Theme {
        version: 1,
        id: id.into(),
        name: name.into(),
        theme_type: ThemeType::Dark,
        extends: None,
        palette: Default::default(),
        colors: Default::default(),
        syntax: Default::default(),
        terminal: Default::default(),
        token_colors: Some(Vec::new()),
        author: None,
        license: None,
        source: None,
    }
}

fn candidate(
    index: usize,
    label: &str,
    id: &str,
    collides: bool,
    warnings: usize,
    failure: Option<VsixThemeImportFailure>,
) -> taide_model::vsix::VsixThemeCandidate {
    taide_model::vsix::VsixThemeCandidate {
        key: format!("{index}-{label}"),
        label: label.into(),
        id: id.into(),
        theme_type: ThemeType::Dark,
        id_collides: collides,
        warning_count: warnings,
        theme: failure.is_none().then(|| theme(id, label)),
        failure,
    }
}

const VSIX_WARNINGS: usize = 37;
const PLUGIN_ERROR_CODES: [PluginErrorCode; 7] = [
    PluginErrorCode::ParseFailed,
    PluginErrorCode::IdMismatch,
    PluginErrorCode::VersionMismatch,
    PluginErrorCode::PathEscape,
    PluginErrorCode::GrammarMissing,
    PluginErrorCode::GrammarInvalid,
    PluginErrorCode::GrammarConflict,
];

#[test]
fn plugins_목록은_조회중_빈상태_행과_오류코드_7종을_원본대로_그린다() {
    let mut scene = Scene::new();
    let (_, drawing) = scene.frame(Vec::new());
    let loading = count(&drawing, &scene.text("settings.loading"));
    scene.plugins(Vec::new());
    let (_, drawing) = scene.frame(Vec::new());
    assert_eq!(
        count(&drawing, &scene.text("settings.loading")) + 1,
        loading
    );
    assert_eq!(count(&drawing, &scene.text("settings.pluginsEmpty")), 1);
    assert_eq!(
        count(&drawing, &scene.text("settings.pluginsManifestHint")),
        1
    );
    let mut plugins = vec![plugin("alpha", true, None)];
    plugins.extend(
        PLUGIN_ERROR_CODES
            .iter()
            .enumerate()
            .map(|(index, code)| plugin(&format!("broken{index}"), false, Some(*code))),
    );
    let mut scene = Scene::new();
    scene.plugins(plugins.clone());
    let (output, drawing) = scene.frame(Vec::new());
    assert_eq!(count(&drawing, "alpha plugin"), 1);
    assert_eq!(count(&drawing, "1.2.3"), plugins.len());
    assert_eq!(
        color_of(&drawing, &scene.text("settings.pluginEnabled")),
        scene.appearance.sections.agent_running
    );
    assert_eq!(
        count(&drawing, &scene.text("settings.pluginDisabled")),
        PLUGIN_ERROR_CODES.len()
    );
    for code in PLUGIN_ERROR_CODES {
        let text = scene.text(plugin_error_key(code));
        assert_eq!(count(&drawing, &text), 1, "{code:?}");
        assert_eq!(color_of(&drawing, &text), scene.appearance.sections.error);
    }
    assert_eq!(
        traces(&output, "settings.pluginUninstallButton").len(),
        plugins.len()
    );
    assert_eq!(count(&drawing, &scene.text("settings.pluginsEmpty")), 0);
}

#[test]
fn plugins_버튼은_파일선택_새로고침_회전_폴더를_요청하고_진행중_비활성이다() {
    let mut scene = Scene::new();
    scene.plugins(Vec::new());
    scene.click_trace("settings.pluginInstallButton");
    assert_eq!(scene.data().take_pick(), Some(PickPurpose::PluginArchive));
    scene.data().picked(PickPurpose::PluginArchive, None);
    assert!(scene.data().take_requests().is_empty());
    scene
        .data()
        .picked(PickPurpose::PluginArchive, Some("/tmp/plugin.zip".into()));
    assert!(matches!(
        scene.data().take_requests().as_slice(),
        [Request::Act(Action::PluginInstall(path))] if path == std::path::Path::new("/tmp/plugin.zip")
    ));
    let (output, _) = scene.frame(Vec::new());
    assert!(!traces(&output, "settings.pluginInstallButton")[0].enabled);
    scene
        .data()
        .accept(Reply::PluginInstalled(Ok(())), web_time::Instant::now());
    scene.click_trace("settings.pluginImportVsixButton");
    assert!(matches!(
        scene.data().take_pick(),
        Some(PickPurpose::Vsix(_))
    ));
    let (output, _) = scene.click_trace("settings.pluginsReload");
    assert!(!traces(&output, "settings.pluginsReload")[0].enabled);
    assert!(
        scene
            .data()
            .take_requests()
            .iter()
            .any(|request| matches!(request, Request::Act(Action::PluginReload)))
    );
    scene.data().accept(
        Reply::PluginsReloaded(Ok(vec![plugin("fresh", true, None)])),
        web_time::Instant::now(),
    );
    let (output, drawing) = scene.frame(Vec::new());
    assert!(traces(&output, "settings.pluginsReload")[0].enabled);
    assert_eq!(count(&drawing, "fresh plugin"), 1);
    let (output, _) = scene.frame(Vec::new());
    let folder = traces(&output, "settings.pluginsOpenFolder")[0].rect;
    let (output, _) = scene.frame(click(folder.center()));
    assert_eq!(
        output.folders,
        vec![taide_model::system::AppDataPathKind::Plugins]
    );
}

#[test]
fn plugins_버튼은_목록이_도착한_프레임의_누름도_받는다() {
    for plugins in [Vec::new(), vec![plugin("alpha", true, None)]] {
        let mut scene = Scene::new();
        let (output, _) = scene.frame(Vec::new());
        assert!(matches!(scene.data().plugins(), Status::Pending));
        let import = traces(&output, "settings.pluginImportVsixButton")
            .last()
            .unwrap()
            .rect;
        scene.answer(|query, generation| {
            (query == Query::Plugins).then(|| Reply::Plugins {
                generation,
                result: Ok(plugins.clone()),
            })
        });
        scene.frame(click(import.center()));
        assert!(
            matches!(scene.data().take_pick(), Some(PickPurpose::Vsix(_))),
            "plugins={}",
            plugins.len()
        );
    }
}

fn flat_shapes(drawing: &egui::FullOutput) -> Vec<egui::Shape> {
    let mut pending = drawing
        .shapes
        .iter()
        .map(|shape| shape.shape.clone())
        .collect::<Vec<_>>();
    let mut shapes = Vec::new();
    while let Some(shape) = pending.pop() {
        match shape {
            egui::Shape::Vec(nested) => pending.extend(nested),
            shape => shapes.push(shape),
        }
    }
    shapes
}

struct Painted {
    fills: Vec<Color32>,
    strokes: Vec<Stroke>,
    icon: Option<Rect>,
    font: Option<f32>,
}

fn painted_button(drawing: &egui::FullOutput, rect: Rect, label: &str) -> Painted {
    let shapes = flat_shapes(drawing);
    let frames = shapes.iter().filter_map(|shape| match shape {
        egui::Shape::Rect(shape) if shape.rect == rect && shape.brush.is_none() => Some(shape),
        _ => None,
    });
    Painted {
        fills: frames
            .clone()
            .map(|shape| shape.fill)
            .filter(|fill| *fill != Color32::TRANSPARENT)
            .collect(),
        strokes: frames
            .map(|shape| shape.stroke)
            .filter(|stroke| stroke.color != Color32::TRANSPARENT)
            .collect(),
        icon: shapes.iter().find_map(|shape| match shape {
            egui::Shape::Rect(shape) if shape.brush.is_some() && rect.contains_rect(shape.rect) => {
                Some(shape.rect)
            }
            egui::Shape::Mesh(mesh)
                if mesh.texture_id != egui::TextureId::default()
                    && rect.contains_rect(mesh.calc_bounds()) =>
            {
                Some(mesh.calc_bounds())
            }
            _ => None,
        }),
        font: shapes.iter().find_map(|shape| match shape {
            egui::Shape::Text(text) if text.galley.text() == label && rect.contains(text.pos) => {
                text.galley
                    .job
                    .sections
                    .first()
                    .map(|section| section.format.font_id.size)
            }
            _ => None,
        }),
    }
}

#[test]
fn 설정_버튼은_원본_shadcn_outline_xs_sm과_size_3_5_아이콘으로_그린다() {
    const TEXT_XS: f32 = 12.0;
    const TEXT_SM: f32 = 14.0;
    const ICON_3_5: f32 = 14.0;
    const XS_ICON_PADDING: f32 = 6.0;
    const PIXEL_SNAP: f32 = 0.5;
    let mut scene = Scene::new();
    scene.plugins(Vec::new());
    let (output, drawing) = scene.frame(Vec::new());
    let tokens = scene.appearance.tokens;
    let outline = Stroke::new(BORDER_WIDTH, tokens.border);
    for (field, key, size, has_icon) in [
        (
            "open-settings-file",
            "app.openSettingsFile",
            ui_button::Size::Xs,
            true,
        ),
        (
            "settings.pluginInstallButton",
            "settings.pluginInstallButton",
            ui_button::Size::Xs,
            true,
        ),
        (
            "settings.pluginsReload",
            "settings.pluginsReload",
            ui_button::Size::Xs,
            true,
        ),
        (
            "settings.pluginsOpenFolder",
            "settings.pluginsOpenFolder",
            ui_button::Size::Xs,
            true,
        ),
        (
            "settings.snippetsManage",
            "settings.snippetsManage",
            ui_button::Size::Sm,
            false,
        ),
        (
            "settings.snippetsOpenFolder",
            "settings.snippetsOpenFolder",
            ui_button::Size::Xs,
            true,
        ),
        (
            "settings.keymapOpenEditor",
            "settings.keymapOpenEditor",
            ui_button::Size::Sm,
            false,
        ),
    ] {
        let rect = traces(&output, field)
            .first()
            .unwrap_or_else(|| panic!("button not traced: {field}"))
            .rect;
        let painted = painted_button(&drawing, rect, &scene.text(key));
        assert_eq!(rect.height(), size.height(), "{field}");
        assert_eq!(painted.fills, vec![tokens.background], "{field}");
        assert_eq!(painted.strokes, vec![outline], "{field}");
        let font = if size == ui_button::Size::Sm {
            TEXT_SM
        } else {
            TEXT_XS
        };
        assert_eq!(painted.font, Some(font), "{field}");
        match (painted.icon, has_icon) {
            (Some(icon), true) => {
                assert_eq!(icon.width(), ICON_3_5, "{field}");
                let padding = XS_ICON_PADDING + BORDER_WIDTH;
                assert!(
                    (icon.left() - rect.left() - padding).abs() < PIXEL_SNAP,
                    "{field} {icon:?} {rect:?}"
                );
            }
            (None, false) => {}
            (icon, _) => panic!("{field} icon {icon:?}"),
        }
    }
}

#[test]
fn plugin_제거_대화상자는_escape와_바깥클릭을_구분하고_확인즉시_닫혀_제거를_요청한다() {
    let mut scene = Scene::new();
    scene.plugins(vec![plugin("alpha", true, None)]);
    let (output, drawing) = scene.click_trace("settings.pluginUninstallButton");
    let title = message(
        &scene.locale,
        "settings.pluginUninstallConfirmTitle",
        &[("name", "alpha plugin")],
    );
    assert_eq!(count(&drawing, &title), 1);
    assert_eq!(
        count(
            &drawing,
            &scene.text("settings.pluginUninstallConfirmDescription")
        ),
        1
    );
    assert!(!traces(&output, "settings.dialog.cancel").is_empty());
    let (output, _) = scene.frame(Vec::new());
    assert!(traces(&output, "settings.dialog.cancel")[0].has_focus);
    let confirm = traces(&output, "settings.dialog.confirm")[0].rect;
    let cancel = traces(&output, "settings.dialog.cancel")[0].rect;
    assert!((confirm.width() - cancel.width()).abs() < RATIO_TOLERANCE);
    let (output, _) = scene.frame(key(egui::Key::Tab));
    assert!(traces(&output, "settings.dialog.cancel")[0].has_focus);
    let (output, _) = scene.frame(key(egui::Key::Tab));
    assert!(traces(&output, "settings.dialog.confirm")[0].has_focus);
    let (output, _) = scene.frame(Vec::new());
    assert!(traces(&output, "settings.dialog.cancel")[0].has_focus);
    scene.frame(click(OUTSIDE));
    let (_, drawing) = scene.frame(Vec::new());
    assert_eq!(count(&drawing, &title), 1);
    scene.frame(key(egui::Key::Escape));
    let drawing = scene.exited();
    assert_eq!(count(&drawing, &title), 0);
    assert!(scene.data().take_requests().is_empty());
    let (output, _) = scene.frame(Vec::new());
    let trash = traces(&output, "settings.pluginUninstallButton")[0].id;
    assert_eq!(
        scene.context.memory(|memory| memory.focused()),
        Some(trash),
        "focus returns to the trash button that opened the dialog"
    );
    let (_, _) = scene.click_trace("settings.pluginUninstallButton");
    scene.click_trace("settings.dialog.confirm");
    let drawing = scene.exited();
    assert_eq!(count(&drawing, &title), 0);
    assert!(matches!(
        scene.data().take_requests().as_slice(),
        [Request::Act(Action::PluginUninstall { id })] if id == "alpha"
    ));
}

#[test]
fn ai_프롬프트_3행은_tooltip_연필로_지역화된_제목의_app_file을_연다() {
    let mut scene = Scene::new();
    let (output, drawing) = scene.frame(Vec::new());
    for key in [
        "prompts.autoTabTitle",
        "prompts.inlineEditTitle",
        "prompts.commitMessageTitle",
    ] {
        assert_eq!(count(&drawing, &scene.text(key)), 1, "{key}");
        assert_eq!(traces(&output, key).len(), 1, "{key}");
    }
    let edit = scene.text("prompts.editEntry");
    assert_eq!(
        output
            .tooltips
            .iter()
            .filter(|trigger| trigger.label == edit)
            .count(),
        PROMPTS.len()
    );
    let rect = traces(&output, "prompts.inlineEditTitle")[0].rect;
    let (output, _) = scene.frame(click(rect.center()));
    assert_eq!(
        output.open_app_file,
        Some((
            AppFileTarget::Prompt {
                id: PromptTemplateId::InlineEditDefault
            },
            scene.text("prompts.inlineEditTitle")
        ))
    );
}

#[test]
fn ai_프롬프트_연필은_모델_목록이_도착한_프레임의_누름도_받는다() {
    let arrivals = [
        Ok(vec![AiModelInfo {
            model_id: "m1".into(),
            display_name: None,
        }]),
        Ok(Vec::new()),
        Err(AppError::Internal("offline".into())),
    ];
    for result in arrivals {
        let mut scene = Scene::new();
        scene.tokens(tokens(true, false, false));
        let (output, _) = scene.frame(Vec::new());
        assert!(matches!(
            scene.data().ai_models(AiProviderId::OllamaCloud),
            Status::Pending
        ));
        let edit = traces(&output, "prompts.inlineEditTitle")[0].rect;
        scene.answer(|query, generation| {
            (query == Query::AiModels(AiProviderId::OllamaCloud)).then(|| Reply::AiModels {
                provider: AiProviderId::OllamaCloud,
                generation,
                result: result.clone(),
            })
        });
        let (output, _) = scene.frame(click(edit.center()));
        assert_eq!(
            output.open_app_file,
            Some((
                AppFileTarget::Prompt {
                    id: PromptTemplateId::InlineEditDefault
                },
                scene.text("prompts.inlineEditTitle")
            )),
            "models={result:?}"
        );
    }
}

#[test]
fn ai_토큰_입력은_저장_상태가_도착한_프레임의_누름도_받는다() {
    const TEXT_INSET: f32 = 8.0;
    const TYPED: &str = "typed";
    let mut scene = Scene::new();
    let (output, _) = scene.frame(Vec::new());
    assert!(matches!(scene.data().ai_tokens(), Status::Pending));
    let input = traces(&output, "settings.aiTokenPlaceholder")[0].rect;
    scene.answer(|query, generation| {
        (query == Query::AiTokens).then(|| Reply::AiTokens {
            generation,
            result: Ok(tokens(true, false, false)),
        })
    });
    let (output, _) = scene.frame(click(input.left_center() + egui::vec2(TEXT_INSET, 0.0)));
    assert_eq!(traces(&output, "settings.aiTokenClear").len(), 2);
    scene.frame(vec![egui::Event::Text(TYPED.into())]);
    assert_eq!(scene.state().ollama_cloud_token, TYPED);
}

#[test]
fn 테마_만들기_버튼은_테마_목록이_도착한_프레임의_누름도_받는다() {
    for is_listed in [true, false] {
        let mut scene = Scene::new();
        let state = AppState::new(AppPaths::new(scene.directory.clone()));
        let themes = if is_listed {
            taide_runtime::theme_actions::theme_list(&state)
        } else {
            Err(AppError::Internal("refused".into()))
        };
        let (output, _) = scene.frame(Vec::new());
        let (create, pending_id) = {
            let trace = traces(&output, "create-theme")[0];
            (trace.rect, trace.id)
        };
        let request = output.load.expect("the first frame asks for the catalog");
        assert!(scene.views.accept(
            &request,
            Ok(super::super::Catalog {
                themes,
                locales: taide_runtime::locale_actions::locale_list(&state),
            })
        ));
        let (output, _) = scene.frame(click(create.center()));
        assert_eq!(
            traces(&output, "create-theme")[0].id,
            pending_id,
            "is_listed={is_listed}"
        );
        assert!(output.theme_error.is_none(), "{:?}", output.theme_error);
        assert!(
            scene.views.entries[&scene.owner].editor.is_some(),
            "is_listed={is_listed}"
        );
    }
}

fn open_vsix(
    scene: &mut Scene,
    candidates: Vec<taide_model::vsix::VsixThemeCandidate>,
    existing: &[&str],
) {
    scene.plugins(Vec::new());
    scene.click_trace("settings.pluginImportVsixButton");
    let purpose = scene.data().take_pick().unwrap();
    scene.data().picked(purpose, Some("/tmp/theme.vsix".into()));
    let ticket = match scene.data().take_requests().pop() {
        Some(Request::Act(Action::VsixExtract { ticket, .. })) => ticket,
        other => panic!("vsix extraction requested: {other:?}"),
    };
    scene.data().accept(
        Reply::VsixExtracted {
            ticket,
            result: Ok(VsixExtraction {
                path: "/tmp/theme.vsix".into(),
                extension: "Fixture Themes".into(),
                existing_ids: existing.iter().map(|id| (*id).to_owned()).collect(),
                candidates,
            }),
        },
        web_time::Instant::now(),
    );
    scene.frame(Vec::new());
}

#[test]
fn vsix_대화상자는_후보_실패_경고_중복과_빈_목록을_원본대로_그린다() {
    let mut scene = Scene::new();
    open_vsix(&mut scene, Vec::new(), &[]);
    let (_, drawing) = scene.frame(Vec::new());
    assert_eq!(count(&drawing, "Fixture Themes"), 1);
    assert_eq!(
        count(&drawing, &scene.text("settings.pluginImportVsixNoThemes")),
        1
    );
    let mut scene = Scene::new();
    open_vsix(
        &mut scene,
        vec![
            candidate(0, "Night", "fixture-night", false, VSIX_WARNINGS, None),
            candidate(1, "Day", "fixture-day", true, 0, None),
            candidate(
                2,
                "Broken",
                "fixture-broken",
                false,
                VSIX_WARNINGS,
                Some(VsixThemeImportFailure::Contrast),
            ),
        ],
        &["fixture-day"],
    );
    let (output, drawing) = scene.frame(Vec::new());
    let warnings = VSIX_WARNINGS.to_string();
    assert_eq!(count(&drawing, &warnings), 1);
    assert_eq!(
        color_of(&drawing, &warnings),
        scene.appearance.sections.warning
    );
    let duplicate = message(
        &scene.locale,
        "settings.themeImportDuplicate",
        &[("name", "fixture-day")],
    );
    assert_eq!(count(&drawing, &duplicate), 1);
    assert_eq!(
        color_of(
            &drawing,
            &scene.text("settings.themeImportThemeContrastFailure")
        ),
        scene.appearance.sections.error
    );
    assert!(traces(&output, "common.save")[0].enabled);
    assert!(
        traces(&output, "settings.dialog.close")[0].rect.top()
            > traces(&output, "common.save")[0].rect.top()
    );
    let selected = &scene.views.entries[&scene.owner]
        .host
        .vsix
        .as_ref()
        .unwrap()
        .selected;
    assert_eq!(
        selected.iter().cloned().collect::<Vec<_>>(),
        vec!["0-Night".to_owned(), "1-Day".to_owned()]
    );
}

#[test]
fn vsix_저장은_중복이면_확인_뒤_복사본_id와_이름으로_요청하고_문법은_3상태를_보인다() {
    let mut scene = Scene::new();
    open_vsix(
        &mut scene,
        vec![
            candidate(0, "Night", "fixture-night", false, 0, None),
            candidate(1, "Day", "fixture-day", true, 0, None),
        ],
        &["fixture-day"],
    );
    let (_, drawing) = scene.click_trace("common.save");
    let duplicate = message(
        &scene.locale,
        "settings.themeImportDuplicate",
        &[("name", "fixture-day")],
    );
    assert_eq!(count(&drawing, &duplicate), 2);
    assert!(scene.data().take_requests().is_empty());
    scene.click_trace("settings.dialog.confirm");
    let themes = match scene.data().take_requests().pop() {
        Some(Request::Act(Action::VsixSaveThemes {
            themes, extension, ..
        })) => {
            assert_eq!(extension, "Fixture Themes");
            themes
        }
        other => panic!("theme save requested: {other:?}"),
    };
    assert_eq!(themes[0].id, "fixture-night");
    assert_eq!(themes[0].name, "Night");
    assert_ne!(themes[1].id, "fixture-day");
    assert!(themes[1].id.starts_with("day"));
    assert_eq!(
        themes[1].name,
        message(
            &scene.locale,
            "themeEditor.duplicateNameTemplate",
            &[("name", "Day")]
        )
    );
    let (output, _) = scene.frame(Vec::new());
    assert!(!traces(&output, "common.save")[0].enabled);
    let grammars = traces(&output, "settings.pluginImportVsixGrammars")[0].rect;
    scene.frame(click(grammars.center()));
    let (output, _) = scene.frame(Vec::new());
    assert!(!traces(&output, "settings.pluginImportVsixGrammars")[0].enabled);
    let ticket = match scene.data().take_requests().pop() {
        Some(Request::Act(Action::VsixImportGrammars { ticket, path })) => {
            assert_eq!(path, std::path::Path::new("/tmp/theme.vsix"));
            ticket
        }
        other => panic!("grammar import requested: {other:?}"),
    };
    let failure = AppError::Internal("already installed".into());
    assert!(
        scene
            .data()
            .accept(
                Reply::VsixGrammarsImported {
                    ticket,
                    result: Err(failure.clone()),
                },
                web_time::Instant::now(),
            )
            .is_none()
    );
    let (_, drawing) = scene.frame(Vec::new());
    let described = crate::toast::describe_error(&scene.locale, &failure);
    assert_eq!(
        color_of(&drawing, &described),
        scene.appearance.sections.error
    );
    scene
        .views
        .entries
        .get_mut(&scene.owner)
        .unwrap()
        .host
        .vsix
        .as_mut()
        .unwrap()
        .grammars = Grammars::Idle;
    scene.data().accept(
        Reply::VsixGrammarsImported {
            ticket,
            result: Ok(()),
        },
        web_time::Instant::now(),
    );
    let (_, drawing) = scene.frame(Vec::new());
    assert_eq!(
        color_of(&drawing, &scene.text("settings.pluginImportVsixSuccess")),
        scene.appearance.sections.success
    );
}

#[test]
fn vsix_대화상자는_모서리_x_바깥클릭_escape로_닫힌다() {
    for close in ["corner", "outside", "escape"] {
        let mut scene = Scene::new();
        open_vsix(
            &mut scene,
            vec![candidate(0, "Night", "fixture-night", false, 0, None)],
            &[],
        );
        let (output, _) = scene.frame(Vec::new());
        let events = match close {
            "corner" => click(traces(&output, "settings.dialog.corner")[0].rect.center()),
            "outside" => click(OUTSIDE),
            _ => key(egui::Key::Escape),
        };
        scene.frame(events);
        let drawing = scene.exited();
        assert_eq!(count(&drawing, "Fixture Themes"), 0, "{close}");
        assert!(
            scene.views.entries[&scene.owner].host.vsix.is_none(),
            "{close}"
        );
    }
}

#[test]
fn reset_viewport는_그_창의_settings_view만_새로_mount해_열린_vsix_대화상자를_닫는다() {
    let mut scene = Scene::new();
    open_vsix(
        &mut scene,
        vec![candidate(0, "Night", "fixture-night", false, 0, None)],
        &[],
    );
    let (_, drawing) = scene.frame(Vec::new());
    assert!(count(&drawing, "Fixture Themes") > 0);
    let mount = scene.views.entries[&scene.owner].mount;

    scene
        .views
        .reset_viewport(egui::ViewportId::from_hash_of("another window"));
    let (_, drawing) = scene.frame(Vec::new());
    assert!(
        count(&drawing, "Fixture Themes") > 0,
        "another window's reload"
    );
    assert_eq!(scene.views.entries[&scene.owner].mount, mount);

    scene.views.reset_viewport(egui::ViewportId::ROOT);
    let drawing = scene.exited();
    assert_eq!(count(&drawing, "Fixture Themes"), 0);
    let view = &scene.views.entries[&scene.owner];
    assert!(view.host.vsix.is_none());
    assert_ne!(view.mount, mount, "the view mounts afresh");
}

const SYNCED_AT: &str = "2026-10-28T05:05:09Z";

fn synced(remote_newer: Option<bool>, last_synced_at: Option<&str>) -> SyncStatus {
    SyncStatus {
        connected: true,
        has_gist: true,
        last_synced_at: last_synced_at.map(Into::into),
        remote_newer,
    }
}

impl Scene {
    fn statuses(&mut self, sync: Option<SyncStatus>) {
        self.frame(Vec::new());
        self.answer(|_, _| None);
        let now = web_time::Instant::now();
        if let Some(sync) = sync {
            self.data().record_sync_status(sync, now);
        }
    }

    fn acts(&mut self) -> Vec<Action> {
        self.answer(|_, _| None)
    }

    fn host_state(&mut self) -> &mut OwnerState {
        &mut self.views.entries.get_mut(&self.owner).unwrap().host
    }

    fn type_trace(&mut self, field: &str, text: &str) {
        let (output, _) = self.frame(Vec::new());
        let rect = traces(&output, field)
            .last()
            .unwrap_or_else(|| panic!("trace exists: {field}"))
            .rect;
        self.frame(click(rect.center()));
        self.frame(vec![egui::Event::Text(text.into())]);
    }

    fn trace(&mut self, field: &str) -> Seen {
        let (output, _) = self.frame(Vec::new());
        traces(&output, field)
            .last()
            .map(|trace| Seen {
                rect: trace.rect,
                enabled: trace.enabled,
            })
            .unwrap_or_else(|| panic!("trace exists: {field}"))
    }
}

struct Seen {
    rect: Rect,
    enabled: bool,
}

fn drag(from: egui::Pos2, to: egui::Pos2) -> [Vec<egui::Event>; 3] {
    [
        vec![
            egui::Event::PointerMoved(from),
            egui::Event::PointerButton {
                pos: from,
                button: egui::PointerButton::Primary,
                pressed: true,
                modifiers: egui::Modifiers::NONE,
            },
        ],
        vec![egui::Event::PointerMoved(to)],
        vec![egui::Event::PointerButton {
            pos: to,
            button: egui::PointerButton::Primary,
            pressed: false,
            modifiers: egui::Modifiers::NONE,
        }],
    ]
}

fn copied(drawing: &egui::FullOutput) -> Vec<String> {
    drawing
        .platform_output
        .commands
        .iter()
        .filter_map(|command| match command {
            egui::OutputCommand::CopyText(text) => Some(text.clone()),
            _ => None,
        })
        .collect()
}

#[test]
fn sync_미연결_화면은_설명_선택가능_url과_빈값_연결중_비활성을_원본대로_따른다() {
    let mut scene = Scene::new();
    scene.statuses(None);
    let (output, drawing) = scene.frame(Vec::new());
    assert_eq!(count(&drawing, &scene.text("settings.syncDescription")), 1);
    assert_eq!(
        count(&drawing, &scene.text("settings.syncTokenScopeHint")),
        1
    );
    assert_eq!(
        color_of(&drawing, GITHUB_TOKEN_CREATE_URL),
        scene.appearance.foreground
    );
    assert!(!traces(&output, "settings.syncConnect")[0].enabled);
    assert!(traces(&output, "settings.syncUploadNow").is_empty());

    let url = traces(&output, "settings.syncTokenUrl")[0].rect;
    for events in drag(
        egui::pos2(url.left() + 1.0, url.center().y),
        egui::pos2(url.right() - 1.0, url.center().y),
    ) {
        scene.frame(events);
    }
    let (_, drawing) = scene.frame(vec![egui::Event::Copy]);
    assert_eq!(copied(&drawing), vec![GITHUB_TOKEN_CREATE_URL.to_string()]);

    scene.type_trace("settings.syncTokenPlaceholder", "   ");
    assert!(!scene.trace("settings.syncConnect").enabled);
    scene.host_state().sync_token = "  ghp_fixture  ".into();
    let connect = scene.trace("settings.syncConnect");
    assert!(connect.enabled);
    scene.frame(click(connect.rect.center()));
    scene.frame(Vec::new());
    assert!(scene.host_state().sync_token.is_empty());
    let actions = scene.acts();
    assert!(matches!(actions.as_slice(), [Action::SyncConnect(_)]));
    let [Action::SyncConnect(token)] = <[Action; 1]>::try_from(actions).unwrap() else {
        unreachable!()
    };
    assert_eq!(token.expose(), "ghp_fixture");
    scene.host_state().sync_token = "second".into();
    assert!(!scene.trace("settings.syncConnect").enabled, "connecting");
    scene.data().accept(
        Reply::SyncConnected(Ok(synced(None, None))),
        web_time::Instant::now(),
    );
    let (output, drawing) = scene.frame(Vec::new());
    assert!(traces(&output, "settings.syncConnect").is_empty());
    assert_eq!(count(&drawing, &scene.text("settings.syncDescription")), 0);
    assert_eq!(count(&drawing, GITHUB_TOKEN_CREATE_URL), 0);
}

#[test]
fn sync_연결_화면은_배지_없음_문구_시간_경고와_업로드_다운로드_해제를_원본대로_그린다() {
    let mut scene = Scene::new();
    scene.statuses(Some(synced(Some(true), None)));
    let (output, drawing) = scene.frame(Vec::new());
    assert_eq!(count(&drawing, &scene.text("settings.syncSectionTitle")), 3);
    assert_eq!(
        color_of(&drawing, &scene.text("settings.syncRemoteNewerBadge")),
        scene.appearance.sections.warning
    );
    assert_eq!(count(&drawing, &scene.text("settings.syncGistIdNone")), 1);
    assert_eq!(
        count(&drawing, &scene.text("settings.syncLastSyncedNever")),
        1
    );
    assert_eq!(
        color_of(&drawing, &scene.text("settings.syncSecretGistWarning")),
        scene.appearance.sections.warning
    );
    let upload = traces(&output, "settings.syncUploadNow")[0];
    let download = traces(&output, "settings.syncDownloadNow")[0];
    let disconnect = traces(&output, "settings.syncDisconnect")[0];
    assert!(upload.rect.right() < download.rect.left());
    assert!(download.rect.right() < disconnect.rect.left());
    assert!(upload.enabled && download.enabled && disconnect.enabled);

    scene.settings.sync_gist_id = Some("gist-fixture".into());
    scene.data().record_sync_status(
        synced(Some(false), Some(SYNCED_AT)),
        web_time::Instant::now(),
    );
    let (_, drawing) = scene.frame(Vec::new());
    assert_eq!(
        count(&drawing, &scene.text("settings.syncRemoteNewerBadge")),
        0
    );
    assert_eq!(count(&drawing, "gist-fixture"), 1);
    assert_eq!(count(&drawing, &format!("local {SYNCED_AT}")), 1);
    scene.data().record_sync_status(
        synced(None, Some(UNFORMATTED_TIME)),
        web_time::Instant::now(),
    );
    let (_, drawing) = scene.frame(Vec::new());
    assert_eq!(count(&drawing, UNFORMATTED_TIME), 1);

    scene.click_trace("settings.syncUploadNow");
    assert!(!scene.trace("settings.syncUploadNow").enabled);
    scene.click_trace("settings.syncDownloadNow");
    assert!(!scene.trace("settings.syncDownloadNow").enabled);
    scene.click_trace("settings.syncDisconnect");
    assert!(!scene.trace("settings.syncDisconnect").enabled);
    let owner = scene.state().container.owner.unwrap();
    assert!(matches!(
        scene.acts().as_slice(),
        [
            Action::SyncUpload,
            Action::SyncDownload { force: false, owner: target },
            Action::SyncDisconnect
        ] if *target == owner
    ));
}

#[test]
fn sync_충돌_대화상자는_버튼_순서_escape_트랩과_편집기_전환_뒤에도_열린_상태를_원본대로_따른다() {
    let mut scene = Scene::new();
    scene.statuses(Some(synced(None, Some(SYNCED_AT))));
    scene.click_trace("settings.syncDownloadNow");
    let owner = scene.state().container.owner.unwrap();
    assert!(matches!(
        scene.acts().as_slice(),
        [Action::SyncDownload { force: false, owner: target }] if *target == owner
    ));
    let answer = |data: &mut Data| {
        data.accept(
            Reply::SyncDownloaded {
                force: false,
                owner,
                result: Ok(SyncDownloadResult::Conflict {
                    remote_updated_at: "2026-10-29T00:00:00Z".into(),
                }),
            },
            web_time::Instant::now(),
        )
    };
    let conflict = |data: &mut Data| {
        data.act(Action::SyncDownload {
            force: false,
            owner,
        });
        answer(data)
    };
    assert!(answer(scene.data()).is_none());
    assert!(!scene.data().is_busy(Busy::SyncDownload));
    let title = scene.text("settings.syncConflictTitle");
    scene.frame(Vec::new());
    let (output, drawing) = scene.frame(Vec::new());
    assert_eq!(count(&drawing, &title), 1);
    assert_eq!(
        count(&drawing, &scene.text("settings.syncConflictDescription")),
        1
    );
    assert_eq!(count(&drawing, &scene.text("common.cancel")), 0);
    let keep = traces(&output, "settings.dialog.cancel")[0].rect;
    let pull = traces(&output, "settings.dialog.confirm")[0].rect;
    assert!(keep.right() < pull.left());
    let keep_text = scene.text("settings.syncConflictKeepLocal");
    let pull_text = scene.text("settings.syncConflictPullRemote");
    assert_eq!(count(&drawing, &keep_text), 1);
    assert_eq!(count(&drawing, &pull_text), 1);
    let (output, _) = scene.frame(Vec::new());
    assert!(traces(&output, "settings.dialog.cancel")[0].has_focus);
    let (output, _) = scene.frame(key(egui::Key::Tab));
    assert!(traces(&output, "settings.dialog.cancel")[0].has_focus);
    let (output, _) = scene.frame(key(egui::Key::Tab));
    assert!(traces(&output, "settings.dialog.confirm")[0].has_focus);
    let (output, _) = scene.frame(Vec::new());
    assert!(traces(&output, "settings.dialog.cancel")[0].has_focus);
    scene.frame(click(OUTSIDE));
    let (_, drawing) = scene.frame(Vec::new());
    assert_eq!(count(&drawing, &title), 1, "outside click is ignored");

    scene.host_state().reset_section_state();
    let (_, drawing) = scene.frame(Vec::new());
    assert_eq!(
        count(&drawing, &title),
        1,
        "container state survives an editor round trip"
    );
    scene.frame(key(egui::Key::Escape));
    let drawing = scene.exited();
    assert_eq!(count(&drawing, &title), 0);
    assert!(scene.acts().is_empty());
    let (output, _) = scene.frame(Vec::new());
    assert_eq!(
        scene.context.memory(|memory| memory.focused()),
        Some(traces(&output, "settings.syncDownloadNow")[0].id),
        "focus returns to the download button"
    );

    conflict(scene.data());
    scene.data().take_requests();
    scene.click_trace("settings.dialog.cancel");
    assert_eq!(count(&scene.exited(), &title), 0);
    assert!(matches!(scene.acts().as_slice(), [Action::SyncUpload]));

    conflict(scene.data());
    scene.data().take_requests();
    scene.click_trace("settings.dialog.confirm");
    assert_eq!(count(&scene.exited(), &title), 0);
    assert!(matches!(
        scene.acts().as_slice(),
        [Action::SyncDownload { force: true, owner: target }] if *target == owner
    ));
}

fn cli(installed: bool, dangling: bool) -> taide_model::agent::CliInstallStatus {
    taide_model::agent::CliInstallStatus {
        installed,
        resolved_path: None,
        dangling,
        target_path: "/usr/local/bin/taide".into(),
        editor_env_hint: String::new(),
    }
}

fn hooks(agent: &str, installed: bool) -> taide_model::agent::AgentHooksStatus {
    taide_model::agent::AgentHooksStatus {
        agent_name: agent.into(),
        scope: if agent == "claude" {
            HookInstallScope::Project
        } else {
            HookInstallScope::User
        },
        installed,
        requires_taide_cli: agent == "codex",
    }
}

fn project_ref(name: &str) -> ProjectRef {
    ProjectRef {
        id: ProjectId::new(),
        root: format!("/tmp/{name}"),
        name: name.into(),
        display: Default::default(),
        root_missing: false,
    }
}

impl Scene {
    fn set_cli(&mut self, status: taide_model::agent::CliInstallStatus) {
        self.data().accept(
            Reply::CliInstalled(Ok(crate::settings_sections_data::CliOutcome {
                status,
                is_cancelled: false,
            })),
            web_time::Instant::now(),
        );
    }

    fn set_hooks(&mut self, target: HookTarget, status: taide_model::agent::AgentHooksStatus) {
        self.data().accept(
            Reply::HooksChanged {
                target,
                change: HookChange::Install,
                result: Ok(status),
            },
            web_time::Instant::now(),
        );
    }

    fn top(&mut self, field: &str) -> f32 {
        let (output, _) = self.frame(Vec::new());
        traces(&output, field)
            .first()
            .unwrap_or_else(|| panic!("trace exists: {field}"))
            .rect
            .top()
    }
}

fn user(agent: &'static str) -> HookTarget {
    HookTarget {
        project: ProjectId(String::new()),
        agent,
    }
}

#[test]
fn interface_행은_배지_다음에_cli_hooks_ide_순서이고_미러와_비_macos는_cli_행이_없다() {
    let mut scene = Scene::new();
    let (mirror, mirror_drawing) = scene.draw(Vec::new(), false);
    for field in [
        "settings.agentHooks",
        "settings.ideIntegration",
        "settings.cliInstallButton",
    ] {
        assert!(traces(&mirror, field).is_empty(), "{field}");
    }
    assert_eq!(
        count(&mirror_drawing, &scene.text("settings.ideIntegrationHint")),
        0
    );
    let (hosted, drawing) = scene.frame(Vec::new());
    assert!(traces(&hosted, "settings.cliInstallButton").is_empty());
    assert_eq!(
        count(&drawing, &scene.text("keymap.category.shellCommand")),
        0
    );
    assert_eq!(count(&drawing, &scene.text("settings.agentHooksHint")), 1);
    assert_eq!(
        count(&drawing, &scene.text("settings.ideIntegrationHint")),
        1
    );
    scene.is_macos = true;
    let badge = scene.top("settings.agentStatusBadge");
    let shell = scene.top("settings.cliInstallButton");
    let hooks = scene.top("settings.agentHooks");
    let ide = scene.top("settings.ideIntegration");
    let diff = scene.top("settings.ideAutoOpenDiff");
    assert!(badge < shell && shell < hooks && hooks < ide && ide < diff);
    let (output, _) = scene.frame(Vec::new());
    let ide = traces(&output, "settings.ideIntegration")[0].rect;
    let (clicked, _) = scene.frame(click(ide.center()));
    assert_eq!(
        clicked.changes,
        vec![Change::Hosted(HostedChange::IdeIntegration(
            !scene.settings.ide_integration_enabled
        ))]
    );
}

#[test]
fn cli_행은_조회중_미설치_설치됨_끊어진링크를_원본_문구와_색과_버튼으로_그린다() {
    let mut scene = Scene::new();
    scene.is_macos = true;
    let installed_text = scene.text("settings.cliStatusInstalled");
    let dangling_text = scene.text("settings.cliStatusDangling");
    let (output, drawing) = scene.frame(Vec::new());
    assert_eq!(traces(&output, "settings.cliInstallButton").len(), 1);
    assert!(traces(&output, "settings.cliUninstallButton").is_empty());
    assert_eq!(count(&drawing, &installed_text), 0);
    assert_eq!(
        color_of(&drawing, &scene.text("keymap.category.shellCommand")),
        scene.appearance.foreground
    );
    scene.answer(|query, generation| {
        (query == Query::CliStatus).then(|| Reply::CliStatus {
            generation,
            result: Ok(cli(false, false)),
        })
    });
    let (output, drawing) = scene.frame(Vec::new());
    assert_eq!(traces(&output, "settings.cliInstallButton").len(), 1);
    assert!(traces(&output, "settings.cliUninstallButton").is_empty());
    assert_eq!(count(&drawing, &installed_text), 0);
    scene.set_cli(cli(true, false));
    let (output, drawing) = scene.frame(Vec::new());
    assert!(traces(&output, "settings.cliInstallButton").is_empty());
    assert_eq!(traces(&output, "settings.cliUninstallButton").len(), 1);
    assert_eq!(color_of(&drawing, &installed_text), scene.appearance.muted);
    scene.set_cli(cli(true, true));
    let (output, drawing) = scene.frame(Vec::new());
    let install = traces(&output, "settings.cliInstallButton")[0].rect;
    let uninstall = traces(&output, "settings.cliUninstallButton")[0].rect;
    assert!(install.right() < uninstall.left());
    assert_eq!(
        color_of(&drawing, &dangling_text),
        scene.appearance.sections.warning
    );
    assert_eq!(count(&drawing, &installed_text), 0);
    scene.frame(click(install.center()));
    let (output, _) = scene.frame(Vec::new());
    assert!(!traces(&output, "settings.cliInstallButton")[0].enabled);
    assert!(traces(&output, "settings.cliUninstallButton")[0].enabled);
    assert!(matches!(scene.acts().as_slice(), [Action::CliInstall]));
    scene.frame(click(uninstall.center()));
    let (output, _) = scene.frame(Vec::new());
    assert!(!traces(&output, "settings.cliUninstallButton")[0].enabled);
    assert!(matches!(scene.acts().as_slice(), [Action::CliUninstall]));
}

#[test]
fn hooks_토글은_꺼지면_목록이_없고_켜면_에이전트_5종과_프로젝트_없음_문구를_원본_순서로_그린다() {
    let mut scene = Scene::new();
    let labels = [
        "settings.agentHooksAgentClaude",
        "settings.agentHooksAgentCodex",
        "settings.agentHooksAgentGemini",
        "settings.agentHooksAgentOpencode",
        "settings.agentHooksAgentPi",
    ];
    let (output, drawing) = scene.frame(Vec::new());
    assert_eq!(count(&drawing, &scene.text(labels[0])), 0);
    assert_eq!(count(&drawing, &scene.text("app.noProjectOpen")), 0);
    for label in &labels[1..] {
        assert!(traces(&output, label).is_empty(), "{label}");
    }
    let toggle = traces(&output, "settings.agentHooks")[0].rect;
    let (clicked, _) = scene.frame(click(toggle.center()));
    assert_eq!(
        clicked.changes,
        vec![Change::Hosted(HostedChange::AgentHooks(true))]
    );
    scene.settings.agent_hooks_enabled = true;
    let (output, drawing) = scene.frame(Vec::new());
    assert_eq!(
        color_of(&drawing, &scene.text(labels[0])),
        scene.appearance.muted
    );
    assert_eq!(
        color_of(&drawing, &scene.text("app.noProjectOpen")),
        scene.appearance.muted
    );
    let mut tops = vec![
        painted_top(&drawing, &scene.text(labels[0])),
        painted_top(&drawing, &scene.text("app.noProjectOpen")),
    ];
    tops.extend(
        labels[1..]
            .iter()
            .map(|label| traces(&output, label)[0].rect.top()),
    );
    assert!(tops.windows(2).all(|pair| pair[0] < pair[1]), "{tops:?}");
    let ide = traces(&output, "settings.ideIntegration")[0].rect.top();
    assert!(tops[tops.len() - 1] < ide);
    let fetched = scene
        .data()
        .take_requests()
        .into_iter()
        .filter_map(|request| match request {
            Request::Fetch {
                query: Query::HooksStatus(target),
                ..
            } => Some(target.agent),
            _ => None,
        })
        .collect::<Vec<_>>();
    assert_eq!(fetched, vec!["codex", "gemini", "opencode", "pi"]);
}

fn painted_top(drawing: &egui::FullOutput, value: &str) -> f32 {
    let mut pending = drawing
        .shapes
        .iter()
        .map(|shape| &shape.shape)
        .collect::<Vec<_>>();
    while let Some(shape) = pending.pop() {
        match shape {
            egui::Shape::Vec(shapes) => pending.extend(shapes),
            egui::Shape::Text(text) if text.galley.job.text == value => {
                return text.pos.y;
            }
            _ => (),
        }
    }
    panic!("text not painted: {value}")
}

#[test]
fn hooks_프로젝트_행은_조회중_설치됨_미설치와_동의_대화상자를_원본대로_처리한다() {
    let mut scene = Scene::new();
    scene.settings.agent_hooks_enabled = true;
    scene.projects = vec![project_ref("alpha"), project_ref("beta")];
    let alpha = HookTarget {
        project: scene.projects[0].id.clone(),
        agent: "claude",
    };
    let beta = HookTarget {
        project: scene.projects[1].id.clone(),
        agent: "claude",
    };
    let loading = scene.text("settings.loading");
    scene.settings.agent_hooks_enabled = false;
    let (_, closed) = scene.frame(Vec::new());
    scene.settings.agent_hooks_enabled = true;
    let (_, drawing) = scene.frame(Vec::new());
    assert_eq!(count(&drawing, "alpha"), 1);
    assert_eq!(count(&drawing, "beta"), 1);
    assert_eq!(count(&drawing, &loading), count(&closed, &loading) + 2);
    scene.set_hooks(alpha.clone(), hooks("claude", true));
    scene.set_hooks(beta.clone(), hooks("claude", false));
    let (output, drawing) = scene.frame(Vec::new());
    assert_eq!(count(&drawing, &loading), count(&closed, &loading));
    assert_eq!(
        color_of(&drawing, &scene.text("agent.hooksInstalled")),
        scene.appearance.sections.agent_running
    );
    assert_eq!(traces(&output, "agent.hooksUninstall").len(), 1);
    assert_eq!(traces(&output, "agent.hooksInstall").len(), 1);
    scene.data().take_requests();
    let uninstall = traces(&output, "agent.hooksUninstall")[0].rect;
    scene.frame(click(uninstall.center()));
    let (output, _) = scene.frame(Vec::new());
    assert!(!traces(&output, "agent.hooksUninstall")[0].enabled);
    assert!(matches!(
        scene.acts().as_slice(),
        [Action::Hooks { target, change: HookChange::Uninstall }] if *target == alpha
    ));
    let title = scene.text("agent.hooksConsentTitle");
    let (_, drawing) = scene.click_trace("agent.hooksInstall");
    assert_eq!(count(&drawing, &title), 1);
    assert_eq!(
        count(&drawing, &scene.text("agent.hooksConsentDescription")),
        1
    );
    assert!(scene.acts().is_empty());
    let (focused, _) = scene.frame(Vec::new());
    assert!(traces(&focused, "settings.dialog.cancel")[0].has_focus);
    let confirm = traces(&focused, "settings.dialog.confirm")[0].rect;
    let cancel = traces(&focused, "settings.dialog.cancel")[0].rect;
    assert!(cancel.right() <= confirm.left());
    scene.frame(click(OUTSIDE));
    let (_, drawing) = scene.frame(Vec::new());
    assert_eq!(count(&drawing, &title), 1);
    scene.frame(key(egui::Key::Escape));
    let drawing = scene.exited();
    assert_eq!(count(&drawing, &title), 0);
    assert!(scene.acts().is_empty());
    let (returned, _) = scene.frame(Vec::new());
    assert_eq!(
        scene.context.memory(|memory| memory.focused()),
        Some(traces(&returned, "agent.hooksInstall")[0].id),
        "focus returns to the install button that opened the dialog"
    );
    scene.click_trace("agent.hooksInstall");
    let (output, _) = scene.click_trace("settings.dialog.confirm");
    assert_eq!(count(&scene.exited(), &title), 0);
    assert!(!traces(&output, "agent.hooksInstall")[0].enabled);
    assert!(matches!(
        scene.acts().as_slice(),
        [Action::Hooks { target, change: HookChange::Install }] if *target == beta
    ));
    scene.click_trace("agent.hooksInstall");
    let (_, drawing) = scene.frame(Vec::new());
    assert_eq!(
        count(&drawing, &title),
        0,
        "install in flight keeps the button disabled"
    );
    scene.data().accept(
        Reply::HooksChanged {
            target: beta.clone(),
            change: HookChange::Install,
            result: Err(AppError::Internal("x".into())),
        },
        web_time::Instant::now(),
    );
    scene.click_trace("agent.hooksInstall");
    let (_, drawing) = scene.frame(Vec::new());
    assert_eq!(count(&drawing, &title), 1);
    scene.settings.agent_hooks_enabled = false;
    assert_eq!(
        count(&scene.exited(), &title),
        0,
        "the dialog leaves with its row"
    );
}

const HOOKS_STALE_AGE: std::time::Duration = std::time::Duration::from_secs(61);

fn hooks_fetches(scene: &mut Scene, target: &HookTarget) -> Vec<u64> {
    scene
        .data()
        .take_requests()
        .into_iter()
        .filter_map(|request| match request {
            Request::Fetch {
                query: Query::HooksStatus(fetched),
                generation,
            } if fetched == *target => Some(generation),
            _ => None,
        })
        .collect()
}

#[test]
fn hooks_목록은_껐다_켜면_다시_mount되어_오래된_상태를_다시_조회한다() {
    let mut scene = Scene::new();
    scene.settings.agent_hooks_enabled = true;
    scene.projects = vec![project_ref("alpha")];
    let alpha = HookTarget {
        project: scene.projects[0].id.clone(),
        agent: "claude",
    };
    scene.frame(Vec::new());
    let generation = hooks_fetches(&mut scene, &alpha)[0];
    let stale = web_time::Instant::now()
        .checked_sub(HOOKS_STALE_AGE)
        .unwrap();
    scene.data().accept(
        Reply::HooksStatus {
            target: alpha.clone(),
            generation,
            result: Ok(hooks("claude", true)),
        },
        stale,
    );
    scene.frame(Vec::new());
    assert!(hooks_fetches(&mut scene, &alpha).is_empty());
    scene.settings.agent_hooks_enabled = false;
    scene.frame(Vec::new());
    scene.settings.agent_hooks_enabled = true;
    scene.frame(Vec::new());
    assert_eq!(hooks_fetches(&mut scene, &alpha).len(), 1);
    scene.frame(Vec::new());
    assert!(hooks_fetches(&mut scene, &alpha).is_empty());
}

#[test]
fn hooks_사용자_행은_cli_요구와_조회상태로_비활성_4경우와_경고를_원본대로_정한다() {
    let mut scene = Scene::new();
    scene.settings.agent_hooks_enabled = true;
    let missing = scene.text("settings.agentHooksCliMissing");
    let warning = scene.text("settings.agentHooksUserLevelWarning");
    let (output, drawing) = scene.frame(Vec::new());
    assert!(!traces(&output, "settings.agentHooksAgentCodex")[0].enabled);
    assert!(!traces(&output, "settings.agentHooksAgentGemini")[0].enabled);
    assert_eq!(count(&drawing, &warning), 4);
    assert_eq!(
        color_of(&drawing, &warning),
        scene.appearance.sections.warning
    );
    assert_eq!(
        color_of(
            &drawing,
            &scene.text("settings.agentHooksUserLevelDescription")
        ),
        scene.appearance.muted
    );
    scene.set_hooks(user("codex"), hooks("codex", false));
    scene.set_hooks(user("gemini"), hooks("gemini", false));
    let (output, drawing) = scene.frame(Vec::new());
    assert!(
        !traces(&output, "settings.agentHooksAgentCodex")[0].enabled,
        "CLI status still loading"
    );
    assert!(traces(&output, "settings.agentHooksAgentGemini")[0].enabled);
    assert_eq!(count(&drawing, &missing), 0);
    scene.set_cli(cli(false, false));
    let (output, drawing) = scene.frame(Vec::new());
    assert!(
        !traces(&output, "settings.agentHooksAgentCodex")[0].enabled,
        "CLI missing blocks install"
    );
    assert_eq!(count(&drawing, &missing), 1);
    assert_eq!(
        color_of(&drawing, &missing),
        scene.appearance.sections.warning
    );
    scene.set_hooks(user("codex"), hooks("codex", true));
    let (output, drawing) = scene.frame(Vec::new());
    assert!(
        traces(&output, "settings.agentHooksAgentCodex")[0].enabled,
        "installed hooks stay removable"
    );
    assert_eq!(count(&drawing, &missing), 1);
    scene.data().take_requests();
    let codex = traces(&output, "settings.agentHooksAgentCodex")[0].rect;
    scene.frame(click(codex.center()));
    let (output, _) = scene.frame(Vec::new());
    assert!(!traces(&output, "settings.agentHooksAgentCodex")[0].enabled);
    let gemini = traces(&output, "settings.agentHooksAgentGemini")[0].rect;
    scene.frame(click(gemini.center()));
    scene.frame(Vec::new());
    assert!(matches!(
        scene.acts().as_slice(),
        [
            Action::Hooks { target: first, change: HookChange::Uninstall },
            Action::Hooks { target: second, change: HookChange::Install },
        ] if *first == user("codex") && *second == user("gemini")
    ));
    scene.set_cli(cli(true, false));
    let (_, drawing) = scene.frame(Vec::new());
    assert_eq!(count(&drawing, &missing), 0);
}

#[test]
fn 알림_버튼은_스위치_아래에서_시스템_설정과_시험_알림을_요청하고_dev_안내는_그_아래에만_있다() {
    let mut scene = Scene::new();
    let hint = scene.text("settings.notificationsDevHint");
    let (mirror, _) = scene.draw(Vec::new(), false);
    assert!(traces(&mirror, "settings.notificationsSendTest").is_empty());
    let (output, drawing) = scene.frame(Vec::new());
    assert_eq!(count(&drawing, &hint), 0);
    let last = traces(&output, "settings.notificationsError")[0].rect;
    let open = traces(&output, "settings.notificationsOpenSystemSettings")[0].rect;
    let test = traces(&output, "settings.notificationsSendTest")[0].rect;
    assert!(last.bottom() < open.top());
    assert!((open.top() - test.top()).abs() < RATIO_TOLERANCE);
    assert!(open.right() < test.left());
    scene.is_dev_build = true;
    let (output, drawing) = scene.frame(Vec::new());
    assert_eq!(color_of(&drawing, &hint), scene.appearance.muted);
    let hint_top = painted_top(&drawing, &hint);
    assert!(
        traces(&output, "settings.notificationsSendTest")[0]
            .rect
            .bottom()
            < hint_top
    );
    scene.data().take_requests();
    scene.data().observe_window_focus(false);
    scene.frame(click(open.center()));
    scene.frame(click(test.center()));
    scene.data().observe_window_focus(true);
    scene.frame(click(test.center()));
    scene.frame(Vec::new());
    let title = scene.text("settings.notificationsSendTest");
    let body = scene.text("notification.enableHint");
    let acts = scene.acts();
    assert!(matches!(
        acts.as_slice(),
        [
            Action::OpenNotificationSettings,
            Action::SendTestNotification { title: first_title, body: first_body, any_window_focused: false },
            Action::SendTestNotification { any_window_focused: true, .. },
        ] if *first_title == title && *first_body == body
    ));
}

#[test]
fn performance는_게이트가_켜질때만_목차와_카드_끝에_있고_읽기_초기화를_원본대로_보인다() {
    let mut scene = Scene::new();
    let (output, drawing) = scene.frame(Vec::new());
    assert!(traces(&output, Section::Performance.title()).is_empty());
    assert_eq!(
        count(&drawing, &scene.text("settings.performanceDescription")),
        0
    );
    scene.is_perf_enabled = true;
    let (output, drawing) = scene.frame(Vec::new());
    let toc = traces(&output, Section::Performance.title())[0].rect;
    let sync = traces(&output, Section::Sync.title())[0].rect;
    assert!(sync.top() < toc.top());
    assert_eq!(
        count(&drawing, &scene.text("settings.performanceDescription")),
        1
    );
    let read = traces(&output, "settings.performanceRead")[0].rect;
    let reset = traces(&output, "settings.performanceReset")[0].rect;
    assert!(read.right() < reset.left());
    assert!(
        card_title_top(&drawing, &scene.text(Section::Sync.title())).unwrap()
            < painted_top(&drawing, &scene.text("settings.performanceDescription"))
    );
    assert!(painted_top(&drawing, &scene.text("settings.performanceDescription")) < read.top());
    scene.data().take_requests();
    scene.frame(click(read.center()));
    let (output, _) = scene.frame(Vec::new());
    assert!(!traces(&output, "settings.performanceRead")[0].enabled);
    assert!(!traces(&output, "settings.performanceReset")[0].enabled);
    let ticket = match scene.acts().as_slice() {
        [Action::PerfRead { ticket }] => *ticket,
        acts => panic!("one perf read: {acts:?}"),
    };
    let snapshot = taide_model::app::PerfSnapshot {
        enabled: true,
        entries: Vec::new(),
        counters: vec![taide_model::app::PerfCounterEntry {
            name: "search.files".into(),
            total: 3.0,
        }],
    };
    scene.data().accept(
        Reply::PerfRead {
            ticket,
            result: Ok(snapshot.clone()),
        },
        web_time::Instant::now(),
    );
    let (output, drawing) = scene.frame(Vec::new());
    let json = crate::settings_sections_data::perf_json(&snapshot).unwrap();
    assert!(json.contains("\"total\": 3"));
    assert_eq!(count(&drawing, &json), 1);
    let heading = painted_top(&drawing, &scene.text("settings.performanceNative"));
    assert!(read.bottom() < heading && heading < painted_top(&drawing, &json));
    assert!(traces(&output, "settings.performanceRead")[0].enabled);
    scene.frame(click(reset.center()));
    let ticket_again = match scene.acts().as_slice() {
        [Action::PerfReset { ticket }] => *ticket,
        acts => panic!("one perf reset: {acts:?}"),
    };
    assert_eq!(ticket_again, ticket);
    scene.data().accept(
        Reply::PerfReset {
            ticket,
            result: Ok(()),
        },
        web_time::Instant::now(),
    );
    let (_, drawing) = scene.frame(Vec::new());
    assert_eq!(count(&drawing, &json), 0);
    assert_eq!(
        count(&drawing, &scene.text("settings.performanceNative")),
        0
    );
}

const TOC_SCREEN_HEIGHT: f32 = 900.0;
const SCROLL_FRAMES: usize = 12;
const WHEEL_DELTA: f32 = -400.0;
const ANCHOR_TOLERANCE: f32 = 1.0;
const ORIGINAL_TOC: [Section; 13] = [
    Section::Appearance,
    Section::Language,
    Section::Interface,
    Section::Notifications,
    Section::Editor,
    Section::Snippets,
    Section::Terminal,
    Section::Keymap,
    Section::Lsp,
    Section::Ai,
    Section::Plugins,
    Section::Sync,
    Section::Performance,
];

fn card_title_top(drawing: &egui::FullOutput, value: &str) -> Option<f32> {
    let mut pending = drawing
        .shapes
        .iter()
        .map(|shape| &shape.shape)
        .collect::<Vec<_>>();
    while let Some(shape) = pending.pop() {
        match shape {
            egui::Shape::Vec(shapes) => pending.extend(shapes),
            egui::Shape::Text(text)
                if text.galley.job.text == value && text.pos.x > super::super::TOC_WIDTH =>
            {
                return Some(text.pos.y);
            }
            _ => (),
        }
    }
    None
}

fn card_anchor(viewport: Rect, title_inset: f32) -> f32 {
    viewport.top() + f32::from(super::super::PAGE_Y) + title_inset
}

fn settle(scene: &mut Scene) -> (Output, egui::FullOutput) {
    for _ in 0..SCROLL_FRAMES {
        scene.frame(Vec::new());
    }
    scene.frame(Vec::new())
}

#[test]
fn 목차는_호스트에서_원본에서_원격을_뺀_13항목_순서이고_미러는_8항목이며_클릭한_카드를_viewport_위_32px로_옮긴다()
 {
    let mut scene = Scene::new();
    scene.screen = egui::vec2(SCREEN[0], TOC_SCREEN_HEIGHT);
    scene.is_perf_enabled = true;
    let (mirror, _) = scene.draw(Vec::new(), false);
    let basic = Section::BASIC.len();
    let mirror_tops = ORIGINAL_TOC
        .iter()
        .map(|section| {
            traces(&mirror, section.title())
                .first()
                .map(|trace| trace.rect.top())
        })
        .collect::<Vec<_>>();
    assert!(mirror_tops[..basic].iter().all(Option::is_some));
    assert!(mirror_tops[basic..].iter().all(Option::is_none));
    assert!(
        mirror_tops[..basic]
            .windows(2)
            .all(|pair| pair[0] < pair[1])
    );
    let (hosted, drawing) = scene.frame(Vec::new());
    let hosted_tops = ORIGINAL_TOC
        .iter()
        .map(|section| traces(&hosted, section.title())[0].rect.top())
        .collect::<Vec<_>>();
    assert!(hosted_tops.windows(2).all(|pair| pair[0] < pair[1]));
    assert!(traces(&hosted, "remote.title").is_empty());
    for section in ORIGINAL_TOC {
        assert!(
            count(&drawing, &scene.text(section.title())) >= 1,
            "{section:?}"
        );
    }
    assert_eq!(
        scene.views.entries[&scene.owner].active,
        Section::Appearance
    );
    let title_inset = card_title_top(&drawing, &scene.text(Section::Appearance.title())).unwrap()
        - traces(&hosted, Section::Appearance.title())[0].rect.top();

    let lsp = traces(&hosted, Section::Lsp.title())[0].rect;
    scene.frame(click(lsp.center()));
    let (output, drawing) = settle(&mut scene);
    assert_eq!(scene.views.entries[&scene.owner].active, Section::Lsp);
    let (_, offset, viewport) = output.scroll.unwrap();
    assert!(offset.y > 0.0);
    let title = card_title_top(&drawing, &scene.text(Section::Lsp.title())).unwrap();
    let anchor = card_anchor(viewport, title_inset);
    assert!(
        (title - anchor).abs() <= ANCHOR_TOLERANCE,
        "title={title}, anchor={anchor}"
    );
    assert!(
        (traces(&output, Section::Appearance.title())[0].rect.top()
            - viewport.top()
            - f32::from(super::super::PAGE_Y))
        .abs()
            <= ANCHOR_TOLERANCE,
        "the table of contents sticks 32px below the viewport top"
    );

    let performance = traces(&output, Section::Performance.title())[0].rect;
    scene.frame(click(performance.center()));
    let (output, drawing) = settle(&mut scene);
    assert_eq!(
        scene.views.entries[&scene.owner].active,
        Section::Performance
    );
    let (_, offset, viewport) = output.scroll.unwrap();
    let title = card_title_top(&drawing, &scene.text(Section::Performance.title())).unwrap();
    let anchor = card_anchor(viewport, title_inset);
    if (title - anchor).abs() > ANCHOR_TOLERANCE {
        assert!(title > anchor);
        scene.frame(vec![
            egui::Event::PointerMoved(viewport.center()),
            egui::Event::MouseWheel {
                unit: egui::MouseWheelUnit::Point,
                delta: egui::vec2(0.0, WHEEL_DELTA),
                phase: egui::TouchPhase::Move,
                modifiers: egui::Modifiers::NONE,
            },
        ]);
        let (after, _) = settle(&mut scene);
        assert_eq!(
            after.scroll.unwrap().1,
            offset,
            "a short last card leaves the page at its end, as the original scrollTo clamps"
        );
    }
}

const ORIGINAL_TOC_PADDING_X: f32 = 12.0;
const TOC_TEXT_TOLERANCE: f32 = 0.5;

fn toc_label_left(drawing: &egui::FullOutput, value: &str, row: Rect) -> Option<f32> {
    let mut pending = drawing
        .shapes
        .iter()
        .map(|shape| &shape.shape)
        .collect::<Vec<_>>();
    while let Some(shape) = pending.pop() {
        match shape {
            egui::Shape::Vec(shapes) => pending.extend(shapes),
            egui::Shape::Text(text) if text.galley.job.text == value => {
                let rect = text.galley.rect.translate(text.pos.to_vec2());
                if row.contains(rect.center()) {
                    return Some(rect.left());
                }
            }
            _ => (),
        }
    }
    None
}

fn misplaced_toc_labels(scene: &Scene, output: &Output, drawing: &egui::FullOutput) -> Vec<String> {
    ORIGINAL_TOC
        .iter()
        .filter_map(|section| {
            let row = traces(output, section.title())[0].rect;
            let left = toc_label_left(drawing, &scene.text(section.title()), row);
            let is_placed = (row.left() - f32::from(super::super::PAGE_X)).abs()
                <= TOC_TEXT_TOLERANCE
                && (row.width() - super::super::TOC_WIDTH).abs() <= TOC_TEXT_TOLERANCE
                && left.is_some_and(|left| {
                    (left - row.left() - ORIGINAL_TOC_PADDING_X).abs() <= TOC_TEXT_TOLERANCE
                });
            (!is_placed).then(|| format!("{section:?}: row {row:?}, label left {left:?}"))
        })
        .collect()
}

#[test]
fn 목차_항목은_원본_text_left_px_3처럼_전체폭_행_왼쪽_12px에서_글자를_시작하고_선택과_hover에도_그대로다()
 {
    let mut scene = Scene::new();
    scene.screen = egui::vec2(SCREEN[0], TOC_SCREEN_HEIGHT);
    scene.is_perf_enabled = true;
    scene.frame(Vec::new());
    let (output, drawing) = scene.frame(Vec::new());
    assert_eq!(
        scene.views.entries[&scene.owner].active,
        Section::Appearance
    );
    let misplaced = misplaced_toc_labels(&scene, &output, &drawing);
    assert!(misplaced.is_empty(), "{misplaced:#?}");

    let (lsp_row, lsp_id) = {
        let lsp = traces(&output, Section::Lsp.title())[0];
        (lsp.rect, lsp.id)
    };
    scene.frame(vec![egui::Event::PointerMoved(lsp_row.center())]);
    let (output, drawing) = scene.frame(Vec::new());
    assert!(
        scene
            .context
            .read_response(lsp_id)
            .is_some_and(|response| response.hovered())
    );
    let misplaced = misplaced_toc_labels(&scene, &output, &drawing);
    assert!(misplaced.is_empty(), "hovered: {misplaced:#?}");
}

fn row_fill(drawing: &egui::FullOutput, row: Rect) -> Option<Color32> {
    flat_shapes(drawing)
        .into_iter()
        .find_map(|shape| match shape {
            egui::Shape::Rect(rect)
                if rect.fill.a() > 0
                    && rect.brush.is_none()
                    && (rect.rect.min - row.min).length() <= TOC_TEXT_TOLERANCE
                    && (rect.rect.max - row.max).length() <= TOC_TEXT_TOLERANCE =>
            {
                Some(rect.fill)
            }
            _ => None,
        })
}

fn text_format_in(
    drawing: &egui::FullOutput,
    value: &str,
    area: Rect,
) -> Option<(Rect, Color32, egui::FontFamily)> {
    flat_shapes(drawing)
        .into_iter()
        .find_map(|shape| match shape {
            egui::Shape::Text(text) if text.galley.job.text == value => {
                let rect = text.galley.rect.translate(text.pos.to_vec2());
                let format = &text.galley.job.sections.first()?.format;
                area.contains(rect.center())
                    .then(|| (rect, format.color, format.font_id.family.clone()))
            }
            _ => None,
        })
}

fn register_medium_family(context: &egui::Context) -> egui::FontFamily {
    let medium = egui::FontFamily::Name(crate::font_families::MEDIUM_FAMILY.into());
    let mut fonts = egui::FontDefinitions::default();
    let proportional = fonts.families[&egui::FontFamily::Proportional].clone();
    fonts.families.insert(medium.clone(), proportional);
    context.set_fonts(fonts);
    medium
}

#[test]
fn 목차_항목은_원본_font_medium이고_hover에_item_hover_배경과_foreground_글자를_보이며_활성_항목도_hover_배경이_이긴다()
 {
    let mut scene = Scene::new();
    scene.screen = egui::vec2(SCREEN[0], TOC_SCREEN_HEIGHT);
    scene.is_perf_enabled = true;
    let medium = register_medium_family(&scene.context);
    scene.frame(Vec::new());
    let (output, drawing) = scene.frame(Vec::new());
    assert_eq!(
        scene.views.entries[&scene.owner].active,
        Section::Appearance
    );
    let rows = ORIGINAL_TOC
        .iter()
        .map(|section| (*section, traces(&output, section.title())[0].rect))
        .collect::<Vec<_>>();
    let look = |scene: &Scene, drawing: &egui::FullOutput, section: Section, row: Rect| {
        (
            row_fill(drawing, row),
            text_format_in(drawing, &scene.text(section.title()), row)
                .map(|(_, color, family)| (color, family)),
        )
    };
    let appearance = &scene.appearance;
    let resting = (
        appearance.foreground,
        appearance.muted,
        appearance.active,
        appearance.hover,
    );
    let mut failures = Vec::new();
    for (section, row) in &rows {
        let expected = if *section == Section::Appearance {
            (Some(resting.2), Some((resting.0, medium.clone())))
        } else {
            (None, Some((resting.1, medium.clone())))
        };
        let actual = look(&scene, &drawing, *section, *row);
        if actual != expected {
            failures.push(format!("resting {section:?}: {actual:?}"));
        }
    }
    for hovered in [Section::Lsp, Section::Appearance] {
        let row = rows
            .iter()
            .find(|(section, _)| *section == hovered)
            .unwrap()
            .1;
        scene.frame(vec![egui::Event::PointerMoved(row.center())]);
        let (_, drawing) = scene.frame(Vec::new());
        let actual = look(&scene, &drawing, hovered, row);
        if actual != (Some(resting.3), Some((resting.0, medium.clone()))) {
            failures.push(format!("hovered {hovered:?}: {actual:?}"));
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}

const ORIGINAL_COMMAND_ITEM_PADDING_X: f32 = 8.0;
const ORIGINAL_CUSTOM_ROW_INSET_X: f32 = 9.0;
const LONG_CUSTOM_THEME_NAME: &str = "A much longer synthetic custom theme name";

fn catalog_scene(themes: Vec<taide_model::theme::ThemeSummary>) -> (Scene, Vec<String>) {
    let mut scene = Scene::new();
    scene.context.enable_accesskit();
    let (output, _) = scene.frame(Vec::new());
    let request = output.load.expect("the first frame asks for the catalog");
    let state = AppState::new(AppPaths::new(scene.directory.clone()));
    let locales = taide_runtime::locale_actions::locale_list(&state).unwrap();
    let names = locales.iter().map(|locale| locale.name.clone()).collect();
    assert!(scene.views.accept(
        &request,
        Ok(super::super::Catalog {
            themes: Ok(themes),
            locales: Ok(locales),
        })
    ));
    (scene, names)
}

fn node_rects(drawing: &egui::FullOutput, label: &str) -> Vec<Rect> {
    drawing
        .platform_output
        .accesskit_update
        .as_ref()
        .map(|update| {
            update
                .nodes
                .iter()
                .filter(|(_, node)| node.label() == Some(label))
                .filter_map(|(_, node)| node.bounds())
                .map(|bounds| {
                    Rect::from_min_max(
                        egui::pos2(bounds.x0 as f32, bounds.y0 as f32),
                        egui::pos2(bounds.x1 as f32, bounds.y1 as f32),
                    )
                })
                .collect()
        })
        .unwrap_or_default()
}

#[test]
fn 언어_목록_항목은_원본_command_item_px_2처럼_행_왼쪽_8px에서_글자를_시작한다() {
    let (mut scene, locales) = catalog_scene(Vec::new());
    let (_, drawing) = scene.frame(Vec::new());
    let system = scene.text("settings.systemLanguage");
    let content = Rect::everything_right_of(super::super::TOC_WIDTH);
    let (trigger, ..) = text_format_in(&drawing, &system, content).expect("the language trigger");
    scene.frame(click(trigger.center()));
    let (_, drawing) = scene.frame(Vec::new());
    assert!(scene.views.inspection()[&scene.owner].language_open);
    let mut checked = 0;
    let mut misplaced = Vec::new();
    for name in std::iter::once(&system).chain(&locales) {
        for row in node_rects(&drawing, name) {
            let Some((text, ..)) = text_format_in(&drawing, name, row) else {
                continue;
            };
            checked += 1;
            if (text.left() - row.left() - ORIGINAL_COMMAND_ITEM_PADDING_X).abs()
                > TOC_TEXT_TOLERANCE
            {
                misplaced.push(format!("{name}: row {row:?}, text {text:?}"));
            }
        }
    }
    assert!(checked >= 2, "checked {checked} language items");
    assert!(misplaced.is_empty(), "{misplaced:#?}");
}

#[test]
fn 사용자_테마_이름은_원본_justify_between_truncate처럼_행_테두리_안_왼쪽_8px에서_시작한다() {
    let names = ["Short", LONG_CUSTOM_THEME_NAME];
    let themes = names
        .iter()
        .enumerate()
        .map(|(index, name)| taide_model::theme::ThemeSummary {
            id: format!("synthetic-custom-{index}"),
            name: (*name).into(),
            theme_type: taide_model::theme::ThemeType::Dark,
            builtin: false,
        })
        .collect();
    let (mut scene, _) = catalog_scene(themes);
    let (output, drawing) = scene.frame(Vec::new());
    let border = scene.appearance.border;
    let copies = traces(&output, "duplicate-custom-theme");
    assert_eq!(copies.len(), names.len(), "{copies:?}");
    let mut misplaced = Vec::new();
    for (name, copy) in names.iter().zip(copies) {
        let frame = flat_shapes(&drawing)
            .into_iter()
            .filter_map(|shape| match shape {
                egui::Shape::Rect(rect)
                    if rect.stroke.color == border && rect.rect.contains_rect(copy.rect) =>
                {
                    Some(rect.rect)
                }
                _ => None,
            })
            .min_by(|left, right| left.area().total_cmp(&right.area()))
            .unwrap_or_else(|| panic!("the bordered row of {name}"));
        let (text, ..) = text_format_in(&drawing, name, frame)
            .unwrap_or_else(|| panic!("the name of {name} inside its row"));
        if (text.left() - frame.left() - ORIGINAL_CUSTOM_ROW_INSET_X).abs() > TOC_TEXT_TOLERANCE {
            misplaced.push(format!("{name}: row {frame:?}, text {text:?}"));
        }
    }
    assert!(misplaced.is_empty(), "{misplaced:#?}");
}

const ORIGINAL_POPOVER_SIDE_OFFSET: f32 = 4.0;
const ORIGINAL_POPOVER_RADIUS: u8 = 6;
const ORIGINAL_COMMAND_GROUP_PADDING: f32 = 4.0;
const ORIGINAL_COMMAND_ITEM_HEIGHT: f32 = 28.0;
const ORIGINAL_COMMAND_ITEM_RADIUS: u8 = 4;
const ORIGINAL_CHECK_SIZE: f32 = 16.0;
const ORIGINAL_BORDER_WIDTH: f32 = 1.0;

fn rect_shapes(drawing: &egui::FullOutput) -> Vec<egui::epaint::RectShape> {
    flat_shapes(drawing)
        .into_iter()
        .filter_map(|shape| match shape {
            egui::Shape::Rect(rect) if rect.brush.is_none() => Some(rect),
            _ => None,
        })
        .collect()
}

fn check_marks(drawing: &egui::FullOutput, color: Color32) -> Vec<Rect> {
    flat_shapes(drawing)
        .into_iter()
        .filter_map(|shape| match shape {
            egui::Shape::Path(path)
                if path.points.len() == 3
                    && path.stroke.color == egui::epaint::ColorMode::Solid(color) =>
            {
                Some(Rect::from_points(&path.points))
            }
            _ => None,
        })
        .collect()
}

#[test]
fn 언어_팝업은_원본_popover_p_0_command_group_p_1처럼_트리거_폭_4px_아래의_popover_틀과_list_active_ring_선택과_px_2_체크를_그린다()
 {
    let (mut scene, locales) = catalog_scene(Vec::new());
    let (output, _) = scene.frame(Vec::new());
    let trigger = traces(&output, "language")[0].rect;
    let tokens = scene.appearance.tokens;
    scene.frame(click(trigger.center()));
    let drawing = scene.exited();
    assert!(scene.views.inspection()[&scene.owner].language_open);
    let system = scene.text("settings.systemLanguage");
    let names = std::iter::once(system.clone())
        .chain(locales)
        .collect::<Vec<_>>();
    let mut failures = Vec::new();
    let frames = rect_shapes(&drawing)
        .into_iter()
        .filter(|rect| rect.fill == tokens.popover && rect.stroke.color == tokens.popover_border)
        .collect::<Vec<_>>();
    let [frame] = frames.as_slice() else {
        panic!("one popover frame: {frames:?}")
    };
    let expected = Rect::from_min_size(
        egui::pos2(
            trigger.left(),
            trigger.bottom() + ORIGINAL_POPOVER_SIDE_OFFSET,
        ),
        egui::vec2(trigger.width(), frame.rect.height()),
    );
    if (frame.rect.min - expected.min).length() > TOC_TEXT_TOLERANCE
        || (frame.rect.width() - expected.width()).abs() > TOC_TEXT_TOLERANCE
        || frame.corner_radius != egui::CornerRadius::same(ORIGINAL_POPOVER_RADIUS)
        || frame.stroke.width != ORIGINAL_BORDER_WIDTH
    {
        failures.push(format!("popover {frame:?}, expected at {expected:?}"));
    }
    let content = frame
        .rect
        .shrink(ORIGINAL_BORDER_WIDTH + ORIGINAL_COMMAND_GROUP_PADDING);
    let rows = names
        .iter()
        .map(|name| {
            let nodes = node_rects(&drawing, name);
            nodes
                .iter()
                .copied()
                .find(|row| frame.rect.expand(TOC_TEXT_TOLERANCE).contains_rect(*row))
                .unwrap_or_else(|| panic!("the {name} item among {nodes:?} in {frame:?}"))
        })
        .collect::<Vec<_>>();
    for (index, (name, row)) in names.iter().zip(&rows).enumerate() {
        let expected = Rect::from_min_size(
            egui::pos2(
                content.left(),
                content.top() + ORIGINAL_COMMAND_ITEM_HEIGHT * index as f32,
            ),
            egui::vec2(content.width(), ORIGINAL_COMMAND_ITEM_HEIGHT),
        );
        if (row.min - expected.min).length() > TOC_TEXT_TOLERANCE
            || (row.max - expected.max).length() > TOC_TEXT_TOLERANCE
        {
            failures.push(format!("{name}: item {row:?}, expected {expected:?}"));
        }
    }
    let look = |drawing: &egui::FullOutput, index: usize| {
        let row = rows[index];
        let fills = rect_shapes(drawing)
            .into_iter()
            .filter(|rect| {
                (rect.rect.min - row.min).length() <= TOC_TEXT_TOLERANCE
                    && (rect.rect.max - row.max).length() <= TOC_TEXT_TOLERANCE
                    && (rect.fill.a() > 0 || rect.stroke.color.a() > 0)
            })
            .map(|rect| (rect.fill, rect.stroke, rect.corner_radius))
            .collect::<Vec<_>>();
        let text = text_format_in(drawing, &names[index], row).map(|(_, color, _)| color);
        (fills, text)
    };
    let selected = (
        vec![(
            tokens.list_active_background,
            Stroke::new(ORIGINAL_BORDER_WIDTH, tokens.accent_ring),
            egui::CornerRadius::same(ORIGINAL_COMMAND_ITEM_RADIUS),
        )],
        Some(tokens.accent_foreground),
    );
    let resting = (Vec::new(), Some(tokens.foreground));
    for (index, name) in names.iter().enumerate() {
        let actual = look(&drawing, index);
        let expected = if index == 0 { &selected } else { &resting };
        if &actual != expected {
            failures.push(format!("open {name}: {actual:?}"));
        }
    }
    let checks = check_marks(&drawing, scene.appearance.accent);
    let check = Rect::from_center_size(
        egui::pos2(
            rows[0].right() - ORIGINAL_COMMAND_ITEM_PADDING_X - ORIGINAL_CHECK_SIZE / 2.0,
            rows[0].center().y,
        ),
        egui::Vec2::splat(ORIGINAL_CHECK_SIZE),
    );
    if checks.len() != 1 || !check.contains_rect(checks[0]) {
        failures.push(format!("check marks {checks:?}, expected inside {check:?}"));
    }
    scene.frame(vec![egui::Event::PointerMoved(rows[1].center())]);
    let (_, hovered) = scene.frame(Vec::new());
    for (index, name) in names.iter().enumerate() {
        let actual = look(&hovered, index);
        let expected = if index == 1 { &selected } else { &resting };
        if &actual != expected {
            failures.push(format!("hovered {name}: {actual:?}"));
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}

const ORIGINAL_CUSTOM_ROW_RADIUS: u8 = 4;
const ORIGINAL_CUSTOM_LIST_GAP: f32 = 4.0;
const ORIGINAL_CUSTOM_ACTION_GAP: f32 = 4.0;
const ORIGINAL_CUSTOM_NAME_GAP: f32 = 8.0;
const ORIGINAL_CUSTOM_HEADER_GAP: f32 = 8.0;

#[test]
fn 사용자_테마_목록은_원본_rounded_sm_gap_1_gap_2처럼_4px_모서리와_행_4px_버튼_4px_머리_8px_간격이고_머리_글자는_버튼과_가운데를_맞춘다()
 {
    let names = ["Short", LONG_CUSTOM_THEME_NAME];
    let themes = names
        .iter()
        .enumerate()
        .map(|(index, name)| taide_model::theme::ThemeSummary {
            id: format!("synthetic-custom-{index}"),
            name: (*name).into(),
            theme_type: taide_model::theme::ThemeType::Dark,
            builtin: false,
        })
        .collect();
    let (mut scene, _) = catalog_scene(themes);
    let (output, drawing) = scene.frame(Vec::new());
    let border = scene.appearance.border;
    let copies = traces(&output, "duplicate-custom-theme");
    let edits = traces(&output, "edit-custom-theme");
    let create = traces(&output, "create-theme")[0].rect;
    let switch = traces(&output, super::super::Switch::FollowSystemTheme.label())[0].rect;
    let mut failures = Vec::new();
    let mut frames = Vec::new();
    for ((name, copy), edit) in names.iter().zip(&copies).zip(&edits) {
        let frame = rect_shapes(&drawing)
            .into_iter()
            .filter(|rect| rect.stroke.color == border && rect.rect.contains_rect(copy.rect))
            .min_by(|left, right| left.rect.area().total_cmp(&right.rect.area()))
            .unwrap_or_else(|| panic!("the bordered row of {name}"));
        if frame.corner_radius != egui::CornerRadius::same(ORIGINAL_CUSTOM_ROW_RADIUS) {
            failures.push(format!("{name}: radius {:?}", frame.corner_radius));
        }
        let gap = edit.rect.left() - copy.rect.right();
        if (gap - ORIGINAL_CUSTOM_ACTION_GAP).abs() > TOC_TEXT_TOLERANCE {
            failures.push(format!(
                "{name}: copy {:?}, edit {:?}",
                copy.rect, edit.rect
            ));
        }
        if let Some((text, ..)) = text_format_in(&drawing, name, frame.rect)
            && copy.rect.left() - text.right() < ORIGINAL_CUSTOM_NAME_GAP - TOC_TEXT_TOLERANCE
        {
            failures.push(format!(
                "{name}: name {text:?} closer than gap-2 to {:?}",
                copy.rect
            ));
        }
        frames.push(frame.rect);
    }
    let gap = frames[1].top() - frames[0].bottom();
    if (gap - ORIGINAL_CUSTOM_LIST_GAP).abs() > TOC_TEXT_TOLERANCE {
        failures.push(format!("rows {frames:?} are {gap} apart"));
    }
    let gap = frames[0].top() - create.bottom();
    if (gap - ORIGINAL_CUSTOM_HEADER_GAP).abs() > TOC_TEXT_TOLERANCE {
        failures.push(format!("header button {create:?} is {gap} above the list"));
    }
    let header = flat_shapes(&drawing)
        .into_iter()
        .filter_map(|shape| match shape {
            egui::Shape::Text(text)
                if text.galley.job.text == scene.text("themeEditor.customThemes") =>
            {
                Some(text.galley.rect.translate(text.pos.to_vec2()))
            }
            _ => None,
        })
        .find(|text| text.top() > switch.bottom())
        .expect("the custom themes header");
    if (header.center().y - create.center().y).abs() > TOC_TEXT_TOLERANCE {
        failures.push(format!("header {header:?} is not centered with {create:?}"));
    }
    assert!(failures.is_empty(), "{failures:#?}");
}

fn focused(scene: &Scene) -> Option<egui::Id> {
    scene.context.memory(|memory| memory.focused())
}

fn tab(is_backward: bool) -> Vec<egui::Event> {
    vec![egui::Event::Key {
        key: egui::Key::Tab,
        physical_key: Some(egui::Key::Tab),
        pressed: true,
        repeat: false,
        modifiers: if is_backward {
            egui::Modifiers::SHIFT
        } else {
            egui::Modifiers::NONE
        },
    }]
}

/// Checks the shared Settings dialog contract: focus starts on the first of `size` controls, Tab
/// and Shift+Tab cycle only through them, `dismiss` closes the dialog without a request, and focus
/// returns to the `opener` control.
fn assert_dialog_contract(
    scene: &mut Scene,
    marker: &str,
    size: usize,
    members: &[&str],
    opener: &str,
    dismiss: Vec<egui::Event>,
) {
    scene.frame(Vec::new());
    let (output, drawing) = scene.frame(Vec::new());
    assert!(count(&drawing, marker) > 0, "{marker} is open");
    let first = focused(scene).expect("an open dialog focuses its first control");
    let opener_id = traces(&output, opener).last().unwrap().id;
    let mut forward = vec![first];
    for _ in 0..size {
        scene.frame(tab(false));
        forward.push(focused(scene).expect("Tab keeps a focused control"));
    }
    assert_eq!(forward[size], first, "{marker}: Tab wraps after {size}");
    let cycle = forward[..size]
        .iter()
        .copied()
        .collect::<std::collections::HashSet<_>>();
    assert_eq!(cycle.len(), size, "{marker}: Tab visits {size} controls");
    assert!(!cycle.contains(&opener_id), "{marker}: focus stays inside");
    let mut backward = vec![first];
    for _ in 0..size {
        scene.frame(tab(true));
        backward.push(focused(scene).expect("Shift+Tab keeps a focused control"));
    }
    assert_eq!(
        backward,
        forward.iter().rev().copied().collect::<Vec<_>>(),
        "{marker}: Shift+Tab walks the same cycle backwards"
    );
    let (output, _) = scene.frame(Vec::new());
    for member in members {
        let id = traces(&output, member).last().unwrap().id;
        assert!(cycle.contains(&id), "{marker}: {member} is in the cycle");
    }
    scene.data().take_requests();
    scene.frame(dismiss);
    let drawing = scene.exited();
    assert_eq!(count(&drawing, marker), 0, "{marker} is closed");
    assert!(
        scene.acts().is_empty(),
        "{marker}: dismissal requests nothing"
    );
    let (output, _) = scene.frame(Vec::new());
    assert_eq!(
        focused(scene),
        Some(traces(&output, opener).last().unwrap().id),
        "{marker}: focus returns to {opener}"
    );
}

#[test]
fn 설정_대화상자_5종은_같은_tab_순환_escape_닫기와_여는_컨트롤로_포커스_복귀를_따른다() {
    let alert = ["settings.dialog.cancel", "settings.dialog.confirm"];

    let mut scene = Scene::new();
    scene.settings.agent_hooks_enabled = true;
    scene.projects = vec![project_ref("alpha")];
    let target = HookTarget {
        project: scene.projects[0].id.clone(),
        agent: "claude",
    };
    scene.frame(Vec::new());
    scene.set_hooks(target, hooks("claude", false));
    scene.click_trace("agent.hooksInstall");
    let marker = scene.text("agent.hooksConsentTitle");
    assert_dialog_contract(
        &mut scene,
        &marker,
        alert.len(),
        &alert,
        "agent.hooksInstall",
        key(egui::Key::Escape),
    );

    let mut scene = Scene::new();
    scene.plugins(vec![plugin("alpha", true, None)]);
    scene.click_trace("settings.pluginUninstallButton");
    let marker = message(
        &scene.locale,
        "settings.pluginUninstallConfirmTitle",
        &[("name", "alpha plugin")],
    );
    assert_dialog_contract(
        &mut scene,
        &marker,
        alert.len(),
        &alert,
        "settings.pluginUninstallButton",
        key(egui::Key::Escape),
    );

    let mut scene = Scene::new();
    open_vsix(
        &mut scene,
        vec![candidate(0, "Night", "fixture-night", false, 0, None)],
        &[],
    );
    let composing = |text: &str| {
        egui::Event::Ime(egui::ImeEvent::Preedit {
            text: text.into(),
            active_range_chars: None,
        })
    };
    scene.frame(vec![
        composing("가"),
        egui::Event::Key {
            key: egui::Key::Escape,
            physical_key: Some(egui::Key::Escape),
            pressed: true,
            repeat: false,
            modifiers: egui::Modifiers::NONE,
        },
    ]);
    scene.frame(vec![egui::Event::Ime(egui::ImeEvent::Commit("가".into()))]);
    let (_, drawing) = scene.frame(Vec::new());
    assert_eq!(
        count(&drawing, "Fixture Themes"),
        1,
        "Escape during an IME composition keeps the VSIX dialog"
    );
    let vsix_controls = 5;
    assert_dialog_contract(
        &mut scene,
        "Fixture Themes",
        vsix_controls,
        &[
            "common.save",
            "settings.pluginImportVsixGrammars",
            "settings.dialog.close",
            "settings.dialog.corner",
        ],
        "settings.pluginImportVsixButton",
        key(egui::Key::Escape),
    );

    let mut scene = Scene::new();
    open_vsix(
        &mut scene,
        vec![candidate(0, "Day", "fixture-day", true, 0, None)],
        &["fixture-day"],
    );
    scene.click_trace("common.save");
    let marker = scene.text("common.confirm");
    assert_dialog_contract(
        &mut scene,
        &marker,
        alert.len(),
        &alert,
        "common.save",
        key(egui::Key::Escape),
    );
    let (_, drawing) = scene.frame(Vec::new());
    assert_eq!(
        count(&drawing, "Fixture Themes"),
        1,
        "closing the overwrite check keeps the VSIX dialog"
    );

    let mut scene = Scene::new();
    scene.statuses(Some(synced(None, Some(SYNCED_AT))));
    scene.click_trace("settings.syncDownloadNow");
    let owner = scene.state().container.owner.unwrap();
    scene.acts();
    scene.data().accept(
        Reply::SyncDownloaded {
            force: false,
            owner,
            result: Ok(SyncDownloadResult::Conflict {
                remote_updated_at: SYNCED_AT.into(),
            }),
        },
        web_time::Instant::now(),
    );
    let marker = scene.text("settings.syncConflictTitle");
    assert_dialog_contract(
        &mut scene,
        &marker,
        alert.len(),
        &alert,
        "settings.syncDownloadNow",
        key(egui::Key::Escape),
    );
}

const ORIGINAL_CARD_CONTENT_GAP: f32 = 12.0;
const ORIGINAL_CARD_PADDING_Y: f32 = 20.0;
const ORIGINAL_CUSTOM_THEMES_TOP: f32 = 20.0;
const LAYOUT_TOLERANCE: f32 = 0.01;
const PROBE_HEIGHT: f32 = 10.0;

#[test]
fn 스위치_행은_원본_switch_field처럼_자기_높이만_차지해_다음_줄이_gap_3_아래에서_시작한다() {
    let scene = Scene::new();
    let context = egui::Context::default();
    let label_key = super::super::Switch::SearchOnType.label();
    let mut failures = Vec::new();
    for (description, enabled) in [
        (None, true),
        (Some("settings.searchOnTypeDescription"), true),
        (None, false),
    ] {
        let mut output = Output::default();
        let mut probe = Rect::NOTHING;
        let mut drawing = context.run_ui(
            egui::RawInput {
                screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, scene.screen)),
                ..Default::default()
            },
            |ui| {
                ui.spacing_mut().item_spacing.y = ORIGINAL_CARD_CONTENT_GAP;
                let hints = description
                    .map(|key| (scene.text(key), scene.appearance.muted))
                    .into_iter()
                    .collect::<Vec<_>>();
                super::super::switch_lines(
                    ui,
                    label_key,
                    &scene.text(label_key),
                    &hints,
                    super::super::SwitchState {
                        checked: false,
                        enabled,
                    },
                    &scene.appearance,
                    &mut output,
                );
                probe = ui
                    .allocate_exact_size(
                        egui::vec2(ui.available_width(), PROBE_HEIGHT),
                        egui::Sense::hover(),
                    )
                    .0;
            },
        );
        drawing.textures_delta.clear();
        let row = traces(&output, label_key)[0].rect;
        if (probe.top() - (row.bottom() + ORIGINAL_CARD_CONTENT_GAP)).abs() > LAYOUT_TOLERANCE {
            failures.push(format!(
                "description {description:?}, enabled {enabled}: row {row:?}, next line {probe:?}"
            ));
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}

#[test]
fn 설정_section마다_스위치_행_다음_줄은_원본_card_content_gap_3_위치이고_마지막_스위치_아래는_카드_py_5와_테두리다()
 {
    let (mut scene, _) = catalog_scene(Vec::new());
    scene.is_macos = true;
    scene.frame(Vec::new());
    let (_, drawing) = scene.frame(Vec::new());
    let card = crate::ui_tokens::Tokens::resolve(&scene.context).card;
    let cards = rect_shapes(&drawing)
        .into_iter()
        .filter(|rect| rect.fill == card)
        .map(|rect| rect.rect)
        .collect::<Vec<_>>();
    let content = Rect::everything_right_of(super::super::TOC_WIDTH);
    let nodes = drawing
        .platform_output
        .accesskit_update
        .as_ref()
        .map(|update| {
            update
                .nodes
                .iter()
                .filter_map(|(_, node)| {
                    let bounds = node.bounds()?;
                    let rect = Rect::from_min_max(
                        egui::pos2(bounds.x0 as f32, bounds.y0 as f32),
                        egui::pos2(bounds.x1 as f32, bounds.y1 as f32),
                    );
                    content.contains_rect(rect).then(|| {
                        (
                            node.role(),
                            node.label().unwrap_or_default().to_owned(),
                            rect,
                        )
                    })
                })
                .collect::<Vec<_>>()
        })
        .unwrap_or_default();
    let follow_system = scene.text(super::super::Switch::FollowSystemTheme.label());
    let rules = horizontal_rules(&drawing, scene.appearance.border);
    let mut checked = Vec::new();
    let mut failures = Vec::new();
    for (_, label, switch) in nodes
        .iter()
        .filter(|(role, ..)| *role == egui::accesskit::Role::Switch)
    {
        let Some(frame) = cards.iter().find(|frame| frame.contains_rect(*switch)) else {
            failures.push(format!("{label}: no card around {switch:?}"));
            continue;
        };
        let is_below = |rect: &Rect| {
            frame.contains_rect(*rect) && rect.top() >= switch.bottom() - LAYOUT_TOLERANCE
        };
        let Some(next) = nodes
            .iter()
            .map(|(_, _, rect)| rect)
            .chain(rules.iter())
            .filter(|rect| is_below(rect))
            .map(|rect| rect.top())
            .min_by(f32::total_cmp)
        else {
            let expected = switch.bottom() + ORIGINAL_CARD_PADDING_Y + ORIGINAL_BORDER_WIDTH;
            if (frame.bottom() - expected).abs() > LAYOUT_TOLERANCE {
                failures.push(format!(
                    "{label}: last row {switch:?}, card bottom {} instead of {expected}",
                    frame.bottom()
                ));
            }
            checked.push(label.clone());
            continue;
        };
        let gap = if *label == follow_system {
            ORIGINAL_CUSTOM_THEMES_TOP
        } else {
            ORIGINAL_CARD_CONTENT_GAP
        };
        if (next - switch.bottom() - gap).abs() > LAYOUT_TOLERANCE {
            failures.push(format!(
                "{label}: row {switch:?}, next line at {next} instead of {}",
                switch.bottom() + gap
            ));
        }
        checked.push(label.clone());
    }
    for key in [
        super::super::Switch::FollowSystemTheme.label(),
        super::super::Switch::ShowSystemUsage.label(),
        "settings.agentHooks",
        super::super::Switch::NotifyError.label(),
        "settings.editorDiffShowMoves",
        "settings.terminalCursorBlink",
        super::super::Switch::ZenHideStatusBar.label(),
        super::super::Switch::SearchOnType.label(),
        "settings.aiAutoTabToggle",
    ] {
        if !checked.contains(&scene.text(key)) {
            failures.push(format!("{key} was not measured among {checked:?}"));
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}

const ORIGINAL_BORDER_TOP_PADDING: f32 = 12.0;
const ORIGINAL_TEXT_XS_SIZE: f32 = 12.0;
const ORIGINAL_TEXT_XS_LINE_HEIGHT: f32 = 16.0;
const ORIGINAL_NUMERIC_DESCRIPTION_GAP: f32 = 4.0;
const ORIGINAL_NUMERIC_SIZE: egui::Vec2 = egui::vec2(80.0, 26.0);
const ORIGINAL_NUMERIC_INSET_X: f32 = 9.0;
const ORIGINAL_NUMERIC_RADIUS: u8 = 4;
const ORIGINAL_TEXT_FIELD_SIZE: egui::Vec2 = egui::vec2(224.0, 26.0);
const ORIGINAL_VSIX_SECTION_GAP: f32 = 8.0;
const TEXT_TOLERANCE: f32 = 0.25;

fn horizontal_rules(drawing: &egui::FullOutput, color: Color32) -> Vec<Rect> {
    flat_shapes(drawing)
        .into_iter()
        .filter_map(|shape| match shape {
            egui::Shape::LineSegment { points, stroke }
                if stroke.color == color
                    && (points[0].y - points[1].y).abs() <= LAYOUT_TOLERANCE =>
            {
                let half = stroke.width / 2.0;
                Some(Rect::from_x_y_ranges(
                    points[0].x.min(points[1].x)..=points[0].x.max(points[1].x),
                    points[0].y - half..=points[0].y + half,
                ))
            }
            egui::Shape::Rect(rect)
                if rect.fill == color
                    && rect.rect.height() <= ORIGINAL_BORDER_WIDTH + LAYOUT_TOLERANCE
                    && rect.rect.width() > ORIGINAL_BORDER_WIDTH =>
            {
                Some(rect.rect)
            }
            _ => None,
        })
        .collect()
}

fn role_rect(drawing: &egui::FullOutput, role: egui::accesskit::Role, label: &str) -> Option<Rect> {
    drawing
        .platform_output
        .accesskit_update
        .as_ref()?
        .nodes
        .iter()
        .find_map(|(_, node)| {
            let bounds = (node.role() == role && node.label() == Some(label))
                .then(|| node.bounds())
                .flatten()?;
            Some(Rect::from_min_max(
                egui::pos2(bounds.x0 as f32, bounds.y0 as f32),
                egui::pos2(bounds.x1 as f32, bounds.y1 as f32),
            ))
        })
}

fn text_with_format(drawing: &egui::FullOutput, value: &str) -> Option<(Rect, egui::TextFormat)> {
    flat_shapes(drawing)
        .into_iter()
        .find_map(|shape| match shape {
            egui::Shape::Text(text) if text.galley.job.text == value => Some((
                text.galley.rect.translate(text.pos.to_vec2()),
                text.galley.job.sections.first()?.format.clone(),
            )),
            _ => None,
        })
}

#[test]
fn interface_검색_묶음은_원본_border_t_pt_3처럼_위끝_1px_app_border_선과_13px_아래_text_xs_font_medium_제목이고_숫자_설명은_gap_1_아래다()
 {
    let (mut scene, _) = catalog_scene(Vec::new());
    let medium = register_medium_family(&scene.context);
    scene.frame(Vec::new());
    let (output, drawing) = scene.frame(Vec::new());
    let switch = egui::accesskit::Role::Switch;
    let zen = role_rect(
        &drawing,
        switch,
        &scene.text(super::super::Switch::ZenHideStatusBar.label()),
    )
    .expect("zen status bar switch");
    let search = role_rect(
        &drawing,
        switch,
        &scene.text(super::super::Switch::SearchOnType.label()),
    )
    .expect("search on type switch");
    let mut failures = Vec::new();
    let group_top = zen.bottom() + ORIGINAL_CARD_CONTENT_GAP;
    let expected_rule =
        Rect::from_x_y_ranges(zen.x_range(), group_top..=group_top + ORIGINAL_BORDER_WIDTH);
    let rules = horizontal_rules(&drawing, scene.appearance.border)
        .into_iter()
        .filter(|rule| {
            rule.top() >= zen.bottom() - LAYOUT_TOLERANCE && rule.bottom() <= search.top()
        })
        .collect::<Vec<_>>();
    let is_expected_rule = |rule: &Rect| {
        (rule.min - expected_rule.min).length() <= LAYOUT_TOLERANCE
            && (rule.max - expected_rule.max).length() <= LAYOUT_TOLERANCE
    };
    if !(rules.len() == 1 && rules.iter().all(is_expected_rule)) {
        failures.push(format!(
            "border-t rules {rules:?}, expected {expected_rule:?}"
        ));
    }
    let title_top = expected_rule.bottom() + ORIGINAL_BORDER_TOP_PADDING;
    match text_with_format(&drawing, &scene.text("search.title")) {
        Some((rect, format)) => {
            let looks = (
                format.font_id.size,
                format.font_id.family.clone(),
                format.color,
            );
            let expected = (
                ORIGINAL_TEXT_XS_SIZE,
                medium.clone(),
                scene.appearance.foreground,
            );
            if looks != expected
                || (rect.top() - title_top).abs() > TEXT_TOLERANCE
                || (rect.height() - ORIGINAL_TEXT_XS_LINE_HEIGHT).abs() > TEXT_TOLERANCE
            {
                failures.push(format!(
                    "title {rect:?} {looks:?}, expected top {title_top} height {ORIGINAL_TEXT_XS_LINE_HEIGHT} {expected:?}"
                ));
            }
        }
        None => failures.push("search title is not painted".into()),
    }
    let search_top = title_top + ORIGINAL_TEXT_XS_LINE_HEIGHT + ORIGINAL_CARD_CONTENT_GAP;
    if (search.top() - search_top).abs() > TEXT_TOLERANCE {
        failures.push(format!(
            "search on type {search:?}, expected top {search_top}"
        ));
    }
    let debounce = traces(&output, super::super::Numeric::SearchOnTypeDebounce.label())[0].rect;
    let description_top = debounce.bottom() + ORIGINAL_NUMERIC_DESCRIPTION_GAP;
    match text_with_format(
        &drawing,
        &scene.text("settings.searchOnTypeDebounceMsDescription"),
    ) {
        Some((rect, _)) if (rect.top() - description_top).abs() <= TEXT_TOLERANCE => {}
        other => failures.push(format!(
            "description {other:?}, expected top {description_top} below input {debounce:?}"
        )),
    }
    assert!(failures.is_empty(), "{failures:#?}");
}

#[test]
fn ai_프롬프트_목록과_vsix_문법_묶음은_원본_border_t_pt_3처럼_위끝_1px_선_아래_12px에서_내용이_시작한다()
 {
    let (mut scene, _) = catalog_scene(Vec::new());
    scene.frame(Vec::new());
    let (output, drawing) = scene.frame(Vec::new());
    let mut failures = Vec::new();
    let auto_tab = role_rect(
        &drawing,
        egui::accesskit::Role::Switch,
        &scene.text("settings.aiAutoTabToggle"),
    )
    .expect("auto tab switch");
    let list_top = auto_tab.bottom() + ORIGINAL_CARD_CONTENT_GAP;
    let expected_rule = Rect::from_x_y_ranges(
        auto_tab.x_range(),
        list_top..=list_top + ORIGINAL_BORDER_WIDTH,
    );
    let first = text_with_format(&drawing, &scene.text("prompts.autoTabTitle"))
        .expect("first prompt row")
        .0;
    let rules = horizontal_rules(&drawing, scene.appearance.border)
        .into_iter()
        .filter(|rule| {
            rule.top() >= auto_tab.bottom() - LAYOUT_TOLERANCE && rule.bottom() <= first.top()
        })
        .collect::<Vec<_>>();
    let is_expected_rule = |rule: &Rect| {
        (rule.min - expected_rule.min).length() <= LAYOUT_TOLERANCE
            && (rule.max - expected_rule.max).length() <= LAYOUT_TOLERANCE
    };
    if !(rules.len() == 1 && rules.iter().all(is_expected_rule)) {
        failures.push(format!(
            "prompt list border-t rules {rules:?}, expected {expected_rule:?}"
        ));
    }
    let row_center =
        expected_rule.bottom() + ORIGINAL_BORDER_TOP_PADDING + ORIGINAL_TEXT_XS_LINE_HEIGHT / 2.0;
    if (first.center().y - row_center).abs() > TEXT_TOLERANCE {
        failures.push(format!(
            "first prompt label {first:?}, expected row center {row_center}"
        ));
    }
    let pencils = PROMPTS
        .iter()
        .map(|(_, key)| traces(&output, key)[0].rect)
        .collect::<Vec<_>>();
    for (index, pencil) in pencils.iter().enumerate() {
        let center = row_center + index as f32 * (ORIGINAL_TEXT_XS_LINE_HEIGHT + LIST_GAP);
        if (pencil.size() - egui::Vec2::splat(ACTION_ICON_SIZE)).length() > LAYOUT_TOLERANCE
            || (pencil.center().y - center).abs() > TEXT_TOLERANCE
        {
            failures.push(format!(
                "prompt row {index} pencil {pencil:?}, expected {ACTION_ICON_SIZE}px centered at {center}"
            ));
        }
    }

    let mut scene = Scene::new();
    open_vsix(
        &mut scene,
        vec![candidate(
            0,
            "Night",
            "fixture-night",
            false,
            VSIX_WARNINGS,
            None,
        )],
        &[],
    );
    scene.frame(Vec::new());
    scene.frame(Vec::new());
    let (_, drawing) = scene.frame(Vec::new());
    let heading = text_with_format(
        &drawing,
        &scene.text("settings.pluginImportVsixGrammarsSection"),
    )
    .expect("grammars heading")
    .0;
    let rule = horizontal_rules(&drawing, scene.appearance.sections.separator)
        .into_iter()
        .filter(|rule| rule.bottom() <= heading.top() + LAYOUT_TOLERANCE)
        .max_by(|left, right| left.top().total_cmp(&right.top()));
    match rule {
        Some(rule)
            if (rule.height() - ORIGINAL_BORDER_WIDTH).abs() <= LAYOUT_TOLERANCE
                && (heading.top() - (rule.bottom() + ORIGINAL_BORDER_TOP_PADDING)).abs()
                    <= TEXT_TOLERANCE => {}
        other => failures.push(format!(
            "grammars border-t {other:?}, heading {heading:?}, expected the heading {ORIGINAL_BORDER_TOP_PADDING}px below a {ORIGINAL_BORDER_WIDTH}px rule"
        )),
    }
    assert!(failures.is_empty(), "{failures:#?}");
}

#[test]
fn 플러그인_행의_제거_아이콘_버튼은_원본_icon_button처럼_14px이라_text_xs_행보다_높지_않다() {
    let mut scene = Scene::new();
    scene.plugins(vec![plugin("fixture.one", true, None)]);
    let (output, _) = scene.frame(Vec::new());
    let trash = traces(&output, "settings.pluginUninstallButton")[0].rect;
    assert!(
        (trash.size() - egui::Vec2::splat(ACTION_ICON_SIZE)).length() <= LAYOUT_TOLERANCE,
        "{trash:?}"
    );
}

#[test]
fn 숫자_행은_원본_numeric_field처럼_80x26_panel_input_칸이_행_높이이고_이름은_세로_가운데이며_값은_오른쪽_9px_안쪽이다()
 {
    let (mut scene, _) = catalog_scene(Vec::new());
    scene.frame(Vec::new());
    let (output, drawing) = scene.frame(Vec::new());
    let mut failures = Vec::new();
    for field in [
        super::super::Numeric::ResizerThickness,
        super::super::Numeric::SearchOnTypeDebounce,
        super::super::Numeric::EditorFontSize,
        super::super::Numeric::AutoSaveDelay,
        super::super::Numeric::EditorTabSize,
        super::super::Numeric::TerminalFontSize,
        super::super::Numeric::TerminalScrollback,
    ] {
        let input = traces(&output, field.label())[0].rect;
        failures.extend(panel_input_row_failures(
            &drawing,
            &scene,
            field.label(),
            input,
            ORIGINAL_NUMERIC_SIZE,
        ));
        let value = field.value(&scene.settings).to_string();
        let shown = flat_shapes(&drawing)
            .into_iter()
            .find_map(|shape| match shape {
                egui::Shape::Text(text)
                    if text.galley.job.text == value
                        && input.contains(text.pos + text.galley.rect.center().to_vec2()) =>
                {
                    Some(text.galley.rect.translate(text.pos.to_vec2()))
                }
                _ => None,
            });
        match shown {
            Some(text)
                if (text.right() - (input.right() - ORIGINAL_NUMERIC_INSET_X)).abs()
                    <= TEXT_TOLERANCE
                    && (text.center().y - input.center().y).abs() <= TEXT_TOLERANCE => {}
            other => failures.push(format!(
                "{field:?}: value {value} at {other:?}, expected right edge {} centered in {input:?}",
                input.right() - ORIGINAL_NUMERIC_INSET_X
            )),
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}

fn panel_input_row_failures(
    drawing: &egui::FullOutput,
    scene: &Scene,
    label_key: &str,
    input: Rect,
    size: egui::Vec2,
) -> Vec<String> {
    let code = &scene.appearance.code;
    let mut failures = Vec::new();
    if (input.size() - size).length() > LAYOUT_TOLERANCE {
        failures.push(format!("{label_key}: input {input:?}, expected {size:?}"));
    }
    let frames = rect_shapes(drawing)
        .into_iter()
        .filter(|rect| {
            (rect.rect.min - input.min).length() <= TEXT_TOLERANCE
                && (rect.rect.max - input.max).length() <= TEXT_TOLERANCE
        })
        .map(|rect| (rect.fill, rect.stroke, rect.corner_radius))
        .collect::<Vec<_>>();
    let expected_frame = (
        code.input_background,
        Stroke::new(ORIGINAL_BORDER_WIDTH, code.input_border),
        egui::CornerRadius::same(ORIGINAL_NUMERIC_RADIUS),
    );
    if frames != vec![expected_frame] {
        failures.push(format!(
            "{label_key}: input frames {frames:?}, expected {expected_frame:?}"
        ));
    }
    let name = scene.text(label_key);
    let label = flat_shapes(drawing)
        .into_iter()
        .filter_map(|shape| match shape {
            egui::Shape::Text(text) if text.galley.job.text == name => {
                Some(text.galley.rect.translate(text.pos.to_vec2()))
            }
            _ => None,
        })
        .min_by(|left, right| {
            (left.center().y - input.center().y)
                .abs()
                .total_cmp(&(right.center().y - input.center().y).abs())
        });
    match label {
        Some(label) if (label.center().y - input.center().y).abs() <= TEXT_TOLERANCE => {}
        other => failures.push(format!(
            "{label_key}: label {other:?} is not centered on the input {input:?}"
        )),
    }
    failures
}

#[test]
fn 글자_입력_행은_원본_text_field처럼_224x26_panel_input_칸이_행_높이이고_이름은_세로_가운데다() {
    let (mut scene, _) = catalog_scene(Vec::new());
    scene.frame(Vec::new());
    let (output, drawing) = scene.frame(Vec::new());
    let mut failures = Vec::new();
    for label_key in [
        crate::settings_code_controls::Text::Rulers.label(),
        crate::settings_code_controls::Text::Shell.label(),
        "settings.aiOmlxBaseUrlLabel",
    ] {
        match traces(&output, label_key).first() {
            Some(trace) => failures.extend(panel_input_row_failures(
                &drawing,
                &scene,
                label_key,
                trace.rect,
                ORIGINAL_TEXT_FIELD_SIZE,
            )),
            None => failures.push(format!("{label_key}: text field is not painted")),
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}

const ORIGINAL_SCROLLBAR_SIZE: f32 = 10.0;
const ORIGINAL_SCROLLBAR_THUMB_RADIUS: u8 = 5;
const SCROLLBAR_THUMB: Color32 = Color32::from_rgb(41, 42, 43);
const SUBPIXEL_TOLERANCE: f32 = 0.5;
const LONG_COUNTER_NAME_LENGTH: usize = 400;
const OVERFLOWING_VSIX_CANDIDATES: usize = 12;

fn store_scrollbar_thumb(scene: &Scene) {
    crate::ui_tokens::Tokens {
        scrollbar_thumb: SCROLLBAR_THUMB,
        ..crate::ui_tokens::Tokens::resolve(&scene.context)
    }
    .store(&scene.context);
}

fn scrollbar_thumbs(drawing: &egui::FullOutput) -> Vec<egui::epaint::RectShape> {
    rect_shapes(drawing)
        .into_iter()
        .filter(|rect| rect.fill == SCROLLBAR_THUMB)
        .collect()
}

#[test]
fn performance_json이_넘치면_원본_pre_overflow_auto처럼_내용_바로_아래_10px_둥근_가로_막대를_그린다()
 {
    let mut scene = Scene::new();
    store_scrollbar_thumb(&scene);
    scene.is_perf_enabled = true;
    let (output, _) = scene.frame(Vec::new());
    let read = traces(&output, "settings.performanceRead")[0].rect;
    scene.data().take_requests();
    scene.frame(click(read.center()));
    scene.frame(Vec::new());
    let ticket = match scene.acts().as_slice() {
        [Action::PerfRead { ticket }] => *ticket,
        acts => panic!("one perf read: {acts:?}"),
    };
    let snapshot = taide_model::app::PerfSnapshot {
        enabled: true,
        entries: Vec::new(),
        counters: vec![taide_model::app::PerfCounterEntry {
            name: "x".repeat(LONG_COUNTER_NAME_LENGTH),
            total: 3.0,
        }],
    };
    scene.data().accept(
        Reply::PerfRead {
            ticket,
            result: Ok(snapshot.clone()),
        },
        web_time::Instant::now(),
    );
    let (_, drawing) = scene.frame(Vec::new());
    let json = crate::settings_sections_data::perf_json(&snapshot).unwrap();
    let text = text_with_format(&drawing, &json)
        .expect("native snapshot")
        .0;
    let thumbs = scrollbar_thumbs(&drawing);
    let [thumb] = thumbs.as_slice() else {
        panic!("one horizontal thumb in the first frame: {thumbs:?} under {text:?}");
    };
    assert!(
        (thumb.rect.height() - ORIGINAL_SCROLLBAR_SIZE).abs() <= LAYOUT_TOLERANCE
            && (thumb.rect.top() - text.bottom()).abs() <= SUBPIXEL_TOLERANCE
            && (thumb.rect.left() - text.left()).abs() <= SUBPIXEL_TOLERANCE,
        "the 10px bar sits right under the pre text: {thumb:?} {text:?}"
    );
    assert_eq!(
        thumb.corner_radius,
        egui::CornerRadius::same(ORIGINAL_SCROLLBAR_THUMB_RADIUS)
    );
}

#[test]
fn vsix_후보_목록이_넘치면_원본_ul_overflow_y_auto처럼_오른쪽_10px_둥근_막대가_행_폭을_줄인다() {
    let mut scene = Scene::new();
    store_scrollbar_thumb(&scene);
    open_vsix(
        &mut scene,
        (0..OVERFLOWING_VSIX_CANDIDATES)
            .map(|index| {
                candidate(
                    index,
                    &format!("Theme {index}"),
                    &format!("fixture-{index}"),
                    false,
                    0,
                    None,
                )
            })
            .collect(),
        &[],
    );
    scene.frame(Vec::new());
    scene.frame(Vec::new());
    let (_, drawing) = scene.frame(Vec::new());
    let heading = text_with_format(
        &drawing,
        &scene.text("settings.pluginImportVsixGrammarsSection"),
    )
    .expect("grammars heading")
    .0;
    let content = horizontal_rules(&drawing, scene.appearance.sections.separator)
        .into_iter()
        .filter(|rule| rule.bottom() <= heading.top() + LAYOUT_TOLERANCE)
        .max_by(|left, right| left.top().total_cmp(&right.top()))
        .expect("the grammars border-t spans the dialog content");
    let thumbs = scrollbar_thumbs(&drawing);
    let [thumb] = thumbs.as_slice() else {
        panic!("one vertical thumb: {thumbs:?}");
    };
    assert!(
        (thumb.rect.width() - ORIGINAL_SCROLLBAR_SIZE).abs() <= LAYOUT_TOLERANCE
            && (thumb.rect.right() - content.right()).abs() <= LAYOUT_TOLERANCE,
        "the 10px bar sits on the right edge of the list: {thumb:?} {content:?}"
    );
    assert_eq!(
        thumb.corner_radius,
        egui::CornerRadius::same(ORIGINAL_SCROLLBAR_THUMB_RADIUS)
    );
    let rows = rect_shapes(&drawing)
        .into_iter()
        .filter(|rect| {
            rect.stroke.color == scene.appearance.border
                && rect.corner_radius == egui::CornerRadius::same(VSIX_ROW_RADIUS)
                && rect.rect.top() < thumb.rect.bottom()
                && rect.rect.bottom() > thumb.rect.top()
        })
        .map(|rect| rect.rect)
        .collect::<Vec<_>>();
    assert!(
        !rows.is_empty()
            && rows.iter().all(|row| {
                (row.right() - (content.right() - ORIGINAL_SCROLLBAR_SIZE)).abs()
                    <= LAYOUT_TOLERANCE
            }),
        "each row ends where the bar starts: {rows:?} {content:?}"
    );
}

#[test]
fn vsix_대화상자의_테마와_문법_묶음_제목은_원본_h3_text_xs처럼_줄_16이고_내용은_gap_2_아래다() {
    let mut scene = Scene::new();
    open_vsix(&mut scene, Vec::new(), &[]);
    scene.frame(Vec::new());
    scene.frame(Vec::new());
    let (output, drawing) = scene.frame(Vec::new());
    let mut failures = Vec::new();
    let themes = text_with_format(
        &drawing,
        &scene.text("settings.pluginImportVsixThemesSection"),
    )
    .expect("themes heading")
    .0;
    let empty = text_with_format(&drawing, &scene.text("settings.pluginImportVsixNoThemes"))
        .expect("no themes text")
        .0;
    let empty_top = themes.top() + ORIGINAL_TEXT_XS_LINE_HEIGHT + ORIGINAL_VSIX_SECTION_GAP;
    if (themes.height() - ORIGINAL_TEXT_XS_LINE_HEIGHT).abs() > TEXT_TOLERANCE
        || (empty.top() - empty_top).abs() > TEXT_TOLERANCE
    {
        failures.push(format!(
            "themes heading {themes:?}, no themes text {empty:?}, expected a {ORIGINAL_TEXT_XS_LINE_HEIGHT}px heading and the text top at {empty_top}"
        ));
    }
    let grammars = text_with_format(
        &drawing,
        &scene.text("settings.pluginImportVsixGrammarsSection"),
    )
    .expect("grammars heading")
    .0;
    let rule = horizontal_rules(&drawing, scene.appearance.sections.separator)
        .into_iter()
        .filter(|rule| rule.bottom() <= grammars.top() + LAYOUT_TOLERANCE)
        .max_by(|left, right| left.top().total_cmp(&right.top()))
        .expect("grammars border-t");
    let heading_top = rule.bottom() + ORIGINAL_BORDER_TOP_PADDING;
    let button_top = heading_top + ORIGINAL_TEXT_XS_LINE_HEIGHT + ORIGINAL_VSIX_SECTION_GAP;
    let button = traces(&output, "settings.pluginImportVsixGrammars")[0].rect;
    if (grammars.height() - ORIGINAL_TEXT_XS_LINE_HEIGHT).abs() > TEXT_TOLERANCE
        || (grammars.top() - heading_top).abs() > TEXT_TOLERANCE
        || (button.top() - button_top).abs() > TEXT_TOLERANCE
    {
        failures.push(format!(
            "grammars heading {grammars:?}, import button {button:?}, expected a {ORIGINAL_TEXT_XS_LINE_HEIGHT}px heading at {heading_top} and the button top at {button_top}"
        ));
    }
    assert!(failures.is_empty(), "{failures:#?}");
}

#[test]
fn 공용_small_글자는_원본_p_text_xs처럼_줄_16이다() {
    let mut scene = Scene::new();
    open_vsix(&mut scene, Vec::new(), &[]);
    scene.frame(Vec::new());
    scene.frame(Vec::new());
    let (_, drawing) = scene.frame(Vec::new());
    let empty = text_with_format(&drawing, &scene.text("settings.pluginImportVsixNoThemes"))
        .expect("no themes text")
        .0;
    assert!(
        (empty.height() - ORIGINAL_TEXT_XS_LINE_HEIGHT).abs() <= TEXT_TOLERANCE,
        "no themes text {empty:?}, expected the {ORIGINAL_TEXT_XS_LINE_HEIGHT}px text-xs line"
    );
}

fn icon_tints(drawing: &egui::FullOutput, texture: egui::TextureId) -> Vec<(Rect, Color32)> {
    flat_shapes(drawing)
        .into_iter()
        .filter_map(|shape| match shape {
            egui::Shape::Rect(rect)
                if rect
                    .brush
                    .as_ref()
                    .is_some_and(|brush| brush.fill_texture_id == texture) =>
            {
                Some((rect.rect, rect.fill))
            }
            _ => None,
        })
        .collect()
}

const ROW_PROBE_WIDTH: f32 = 600.0;

#[test]
fn 행_버튼은_egui_sizing_pass에서도_요청한_28px_높이를_재어_popup_첫_측정이_목록을_줄이지_않는다() {
    let context = egui::Context::default();
    let mut heights = Vec::new();
    let mut drawing = context.run_ui(
        egui::RawInput {
            screen_rect: Some(Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(SCREEN[0], SCREEN[1]),
            )),
            ..Default::default()
        },
        |ui| {
            for is_sizing_pass in [false, true] {
                let builder = if is_sizing_pass {
                    egui::UiBuilder::new().sizing_pass()
                } else {
                    egui::UiBuilder::new()
                };
                let mut child = ui.new_child(builder);
                let row = super::super::leading_row_button(
                    &mut child,
                    egui::vec2(ROW_PROBE_WIDTH, ORIGINAL_COMMAND_ITEM_HEIGHT),
                    ORIGINAL_COMMAND_ITEM_PADDING_X,
                    |_, _| {
                        egui::Button::new("English")
                            .fill(Color32::TRANSPARENT)
                            .stroke(Stroke::NONE)
                    },
                );
                heights.push((is_sizing_pass, row.rect.height(), child.min_rect().height()));
            }
        },
    );
    drawing.textures_delta.clear();
    assert!(
        heights.iter().all(|(is_sizing_pass, row, allocated)| {
            *allocated == ORIGINAL_COMMAND_ITEM_HEIGHT
                && (*is_sizing_pass || *row == ORIGINAL_COMMAND_ITEM_HEIGHT)
        }),
        "(sizing pass, row height, allocated height): {heights:?}"
    );
}

const PICKER_SETTLE_FRAMES: usize = 5;
const ORIGINAL_LIST_PADDING: f32 = 4.0;
const SYNTHETIC_FONTS: [(&str, bool); 3] = [
    ("Synthetic Mono", true),
    ("Synthetic Sans", false),
    ("Synthetic Serif", false),
];

fn popover_frames(drawing: &egui::FullOutput, tokens: &crate::ui_tokens::Tokens) -> Vec<Rect> {
    rect_shapes(drawing)
        .into_iter()
        .filter(|rect| rect.fill == tokens.popover && rect.stroke.color == tokens.popover_border)
        .map(|rect| rect.rect)
        .collect()
}

fn font_scene() -> Scene {
    let mut scene = Scene::new();
    let (output, _) = scene.frame(Vec::new());
    for request in output.resources {
        if request.kind() == crate::settings_resources::Kind::Fonts {
            assert!(
                scene
                    .views
                    .accept_resource(crate::settings_resources::Reply::Fonts {
                        request,
                        result: Ok(SYNTHETIC_FONTS
                            .iter()
                            .map(|(name, monospaced)| taide_model::font::FontFamily {
                                name: (*name).into(),
                                monospaced: *monospaced,
                            })
                            .collect()),
                    })
            );
        }
    }
    scene
}

const ORIGINAL_FONT_PICKER_GAP: f32 = 8.0;

#[test]
fn 글꼴_행의_고정폭_필터_스위치는_원본_font_picker_gap_2처럼_자기_높이만_차지해_picker를_8px_아래에_둔다()
 {
    let mut scene = font_scene();
    let (output, _) = scene.frame(Vec::new());
    let mut failures = Vec::new();
    for (filter, trigger) in [
        ("editor-monospace-filter", "settings.editorFontFamily"),
        ("terminal-monospace-filter", "settings.terminalFontFamily"),
    ] {
        let filter = traces(&output, filter)[0].rect;
        let trigger = traces(&output, trigger)[0].rect;
        if (trigger.top() - filter.bottom() - ORIGINAL_FONT_PICKER_GAP).abs() > LAYOUT_TOLERANCE {
            failures.push(format!("filter {filter:?}, picker {trigger:?}"));
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}

#[test]
fn 글꼴과_선택_picker는_원본_command_list처럼_목록_전체를_popover_틀_안에_잘림_없이_그린다() {
    let mut scene = font_scene();
    let tokens = scene.appearance.tokens;
    let mut failures = Vec::new();
    let monospaced = SYNTHETIC_FONTS
        .iter()
        .filter(|(_, monospaced)| *monospaced)
        .count();
    for (label_key, options) in [
        ("settings.editorFontFamily", monospaced + 1),
        ("settings.editorCursorStyle", 0),
    ] {
        let (output, _) = scene.frame(Vec::new());
        let trigger = traces(&output, label_key)[0].rect;
        scene.frame(click(trigger.center()));
        let (output, drawing) =
            (0..PICKER_SETTLE_FRAMES).fold(scene.frame(Vec::new()), |_, _| scene.frame(Vec::new()));
        let rows = traces(&output, "picker-option")
            .into_iter()
            .map(|trace| trace.rect)
            .collect::<Vec<_>>();
        let frames = popover_frames(&drawing, &tokens);
        let [frame] = frames.as_slice() else {
            failures.push(format!("{label_key}: popover frames {frames:?}"));
            continue;
        };
        if rows.is_empty() || (options > 0 && rows.len() != options) {
            failures.push(format!("{label_key}: rows {rows:?}"));
            continue;
        }
        let inside = frame.shrink(ORIGINAL_BORDER_WIDTH);
        if let Some(row) = rows.iter().find(|row| !inside.contains_rect(**row)) {
            failures.push(format!("{label_key}: row {row:?} clipped by {frame:?}"));
        }
        let last = rows.iter().map(|row| row.bottom()).fold(f32::MIN, f32::max);
        let below = frame.bottom() - last;
        if (below - ORIGINAL_LIST_PADDING - ORIGINAL_BORDER_WIDTH).abs() > LAYOUT_TOLERANCE {
            failures.push(format!(
                "{label_key}: {below} below the last row {last} in {frame:?}"
            ));
        }
        scene.frame(key(egui::Key::Escape));
        scene.exited();
    }
    assert!(failures.is_empty(), "{failures:#?}");
}

const BELOW_TRIGGER_ROOM: f32 = 40.0;
const AREA_PIXEL_ROUNDING: f32 = 0.5;

#[test]
fn 언어_팝업은_창_아래끝_근처에서_원본_radix_flip처럼_트리거_위로_열려_목록이_창_안에_다_보인다() {
    let (mut scene, locales) = catalog_scene(Vec::new());
    let (output, _) = scene.frame(Vec::new());
    scene.screen.y = traces(&output, "language")[0].rect.bottom() + BELOW_TRIGGER_ROOM;
    let (output, _) = scene.frame(Vec::new());
    let trigger = traces(&output, "language")[0].rect;
    let screen = Rect::from_min_size(egui::Pos2::ZERO, scene.screen);
    assert!(screen.contains_rect(trigger), "{trigger:?} in {screen:?}");
    let tokens = scene.appearance.tokens;
    scene.frame(click(trigger.center()));
    let drawing = scene.exited();
    let frames = popover_frames(&drawing, &tokens);
    let [frame] = frames.as_slice() else {
        panic!("one popover frame: {frames:?}")
    };
    let mut failures = Vec::new();
    if !screen.contains_rect(*frame) {
        failures.push(format!("popover {frame:?} leaves the window {screen:?}"));
    }
    if (frame.bottom() - (trigger.top() - ORIGINAL_POPOVER_SIDE_OFFSET)).abs() > AREA_PIXEL_ROUNDING
    {
        failures.push(format!(
            "popover {frame:?} is not flipped above the trigger {trigger:?}"
        ));
    }
    let inside = frame.shrink(ORIGINAL_BORDER_WIDTH);
    for name in std::iter::once(scene.text("settings.systemLanguage")).chain(locales) {
        if !node_rects(&drawing, &name)
            .iter()
            .any(|row| inside.contains_rect(*row))
        {
            failures.push(format!("{name} is not inside {frame:?}"));
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}

#[test]
fn 테마_복제와_편집_아이콘은_원본_icon_button처럼_쉴때_sidebar_icon_default이고_hover한_버튼만_app_foreground다()
 {
    let themes = vec![taide_model::theme::ThemeSummary {
        id: "synthetic-custom-hover".into(),
        name: "Short".into(),
        theme_type: taide_model::theme::ThemeType::Dark,
        builtin: false,
    }];
    let (mut scene, _) = catalog_scene(themes);
    scene.frame(Vec::new());
    let (output, drawing) = scene.frame(Vec::new());
    let (muted, foreground) = (scene.appearance.muted, scene.appearance.foreground);
    let create = traces(&output, "create-theme")[0].rect;
    let card = crate::ui_tokens::Tokens::resolve(&scene.context).card;
    let appearance_card = rect_shapes(&drawing)
        .into_iter()
        .find(|rect| rect.fill == card && rect.rect.contains_rect(create))
        .expect("the appearance card")
        .rect;
    let textures = {
        let icons = scene.views.icons.as_ref().expect("prepared icons");
        [crate::icons::Icon::Copy, crate::icons::Icon::Pencil]
            .map(|icon| icons.texture_id(icon).expect("prepared icon texture"))
    };
    let tints = |drawing: &egui::FullOutput| {
        textures
            .iter()
            .flat_map(|texture| icon_tints(drawing, *texture))
            .filter(|(rect, _)| appearance_card.contains_rect(*rect))
            .collect::<Vec<_>>()
    };
    let resting = tints(&drawing);
    assert_eq!(
        resting.len(),
        3,
        "theme picker copy, custom list copy and edit: {resting:?}"
    );
    let mut failures = resting
        .iter()
        .filter(|(_, tint)| *tint != muted)
        .map(|(rect, tint)| format!("resting {rect:?} is {tint:?}, not {muted:?}"))
        .collect::<Vec<_>>();
    for (hovered, _) in &resting {
        scene.frame(vec![egui::Event::PointerMoved(hovered.center())]);
        let (_, drawing) = scene.frame(Vec::new());
        for (rect, tint) in tints(&drawing) {
            let expected = if rect == *hovered { foreground } else { muted };
            if tint != expected {
                failures.push(format!(
                    "hovering {hovered:?}: {rect:?} is {tint:?}, not {expected:?}"
                ));
            }
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}

const SWEEP_THEME_NAME: &str = "Sweep";

fn button_sweep_scene() -> Scene {
    let themes = vec![taide_model::theme::ThemeSummary {
        id: "synthetic-custom-sweep".into(),
        name: SWEEP_THEME_NAME.into(),
        theme_type: taide_model::theme::ThemeType::Dark,
        builtin: false,
    }];
    let (mut scene, _) = catalog_scene(themes);
    scene.is_macos = true;
    scene.plugins(vec![plugin("alpha", true, None)]);
    scene
}

fn button_sweep(scene: &mut Scene, events: Vec<egui::Event>) -> Vec<crate::button_audit::Button> {
    scene.frame(events);
    let (_, drawing) = scene.frame(Vec::new());
    crate::button_audit::buttons(
        &drawing,
        Rect::from_min_size(egui::Pos2::ZERO, scene.screen),
    )
}

#[test]
fn 설정_모든_section의_버튼은_원본_items_center_justify_center처럼_내용이_상자_가운데이고_아이콘은_글자색이며_나란한_버튼은_위끝과_높이가_같다()
 {
    let mut scene = button_sweep_scene();
    let buttons = button_sweep(&mut scene, Vec::new());
    let measured = buttons
        .iter()
        .filter(|button| button.block().is_some())
        .count();
    let theme_row = SWEEP_THEME_NAME;
    let different_sizes = [
        (
            theme_row.to_owned(),
            scene.text("themeEditor.duplicateTheme"),
        ),
        (
            scene.text("settings.snippetsOpenFolder"),
            scene.text("settings.snippetsManage"),
        ),
    ];
    let findings = crate::button_audit::findings(&buttons, |button| {
        button.rect.left() >= super::super::TOC_WIDTH && button.label != theme_row
    })
    .into_iter()
    .filter(|finding| {
        !finding.ends_with("with different heights")
            || !different_sizes.iter().any(|(a, b)| {
                finding.starts_with(&format!("{a} ")) && finding.contains(&format!(" and {b} "))
                    || finding.starts_with(&format!("{b} "))
                        && finding.contains(&format!(" and {a} "))
            })
    })
    .collect::<Vec<_>>();
    assert!(
        measured >= SETTINGS_SWEEP_MIN_MEASURED && findings.is_empty(),
        "{measured} of {} buttons measured: {findings:#?}",
        buttons.len()
    );
}

const SETTINGS_SWEEP_MIN_MEASURED: usize = 39;

#[test]
fn 플러그인_폴더_열기_버튼의_아이콘은_원본_current_color처럼_쉴때와_hover에_글자와_같은_색이다() {
    let mut scene = button_sweep_scene();
    let label = scene.text("settings.pluginsOpenFolder");
    let resting = button_sweep(&mut scene, Vec::new());
    let folder = resting
        .iter()
        .find(|button| button.label == label)
        .cloned()
        .expect("the open plugins folder button");
    let hovered = button_sweep(
        &mut scene,
        vec![egui::Event::PointerMoved(folder.rect.center())],
    );
    let mut failures = Vec::new();
    for (state, buttons) in [("resting", resting), ("hovered", hovered)] {
        let Some(button) = buttons.into_iter().find(|button| button.label == label) else {
            failures.push(format!("{state}: no button"));
            continue;
        };
        let colors = |kind| {
            button
                .of_kind(kind)
                .map(|content| content.color)
                .collect::<Vec<_>>()
        };
        let (icons, texts) = (
            colors(crate::button_audit::Kind::Icon),
            colors(crate::button_audit::Kind::Text),
        );
        if icons.len() != 1 || texts.len() != 1 || icons != texts {
            failures.push(format!("{state}: icons {icons:?}, texts {texts:?}"));
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}

const PICKER_ROW_INSET_X: f32 = 13.0;
const PICKER_ROW_GAP: f32 = 8.0;
const PICKER_ACTION_GAP: f32 = 4.0;
const PICKER_DUPLICATE_SIZE: f32 = 24.0;
const PICKER_CHECK_SIZE: f32 = 16.0;

#[test]
fn 테마_고르기_행은_원본_border_px_3_gap_2처럼_선택_칸과_이름을_테두리_안_13px에서_font_medium으로_시작하고_복제_체크를_오른쪽_13px에_붙인다()
 {
    let summary = |id: &str, name: &str, builtin| taide_model::theme::ThemeSummary {
        id: id.into(),
        name: name.into(),
        theme_type: taide_model::theme::ThemeType::Dark,
        builtin,
    };
    let rows = [
        ("taide-light", "Builtin Row", true, false),
        ("synthetic-custom-resting", "Resting Row", false, true),
        ("synthetic-custom-chosen", "Chosen Row", false, true),
    ];
    let (mut scene, _) = catalog_scene(
        rows.iter()
            .map(|(id, name, builtin, _)| summary(id, name, *builtin))
            .collect(),
    );
    scene.settings.theme_id = "synthetic-custom-chosen".into();
    let medium = register_medium_family(&scene.context);
    scene.frame(Vec::new());
    let (_, drawing) = scene.frame(Vec::new());
    let (border, focus) = (scene.appearance.border, scene.appearance.focus);
    let kind = scene.text("settings.themeDark");
    let duplicates = node_rects(&drawing, &scene.text("themeEditor.duplicateTheme"));
    let mut failures = Vec::new();
    for (id, name, _, has_duplicate) in rows {
        let selected = id == scene.settings.theme_id;
        let Some(select) = node_rects(&drawing, name).into_iter().next() else {
            failures.push(format!("{name}: no select button"));
            continue;
        };
        let Some(frame) = flat_shapes(&drawing)
            .into_iter()
            .filter_map(|shape| match shape {
                egui::Shape::Rect(rect)
                    if (rect.stroke.color == border || rect.stroke.color == focus)
                        && rect.rect.contains_rect(select) =>
                {
                    Some(rect.rect)
                }
                _ => None,
            })
            .min_by(|left, right| left.area().total_cmp(&right.area()))
        else {
            failures.push(format!("{name}: no bordered row around {select:?}"));
            continue;
        };
        let (inner_left, inner_right) = (
            frame.left() + PICKER_ROW_INSET_X,
            frame.right() - PICKER_ROW_INSET_X,
        );
        let duplicate_width = if has_duplicate {
            PICKER_DUPLICATE_SIZE
        } else {
            0.0
        };
        let actions = duplicate_width
            + if selected { PICKER_CHECK_SIZE } else { 0.0 }
            + if has_duplicate && selected {
                PICKER_ACTION_GAP
            } else {
                0.0
            };
        let mut measures = vec![
            ("select left", select.left(), inner_left),
            (
                "select right",
                select.right(),
                inner_right - actions - PICKER_ROW_GAP,
            ),
        ];
        match text_format_in(&drawing, name, frame) {
            Some((text, _, family)) => {
                measures.push(("name left", text.left(), inner_left));
                if family != medium {
                    failures.push(format!("{name}: name family {family:?} is not font-medium"));
                }
            }
            None => failures.push(format!("{name}: no name text")),
        }
        match text_format_in(&drawing, &kind, frame) {
            Some((text, ..)) => measures.push(("kind left", text.left(), inner_left)),
            None => failures.push(format!("{name}: no kind text")),
        }
        let duplicate = duplicates
            .iter()
            .find(|duplicate| frame.contains_rect(**duplicate));
        match (has_duplicate, duplicate) {
            (true, Some(duplicate)) => measures.extend([
                ("duplicate left", duplicate.left(), inner_right - actions),
                ("duplicate width", duplicate.width(), PICKER_DUPLICATE_SIZE),
                ("duplicate center y", duplicate.center().y, frame.center().y),
            ]),
            (false, None) => {}
            (_, duplicate) => failures.push(format!("{name}: duplicate {duplicate:?}")),
        }
        failures.extend(
            measures
                .into_iter()
                .filter(|(_, actual, expected)| (actual - expected).abs() > TOC_TEXT_TOLERANCE)
                .map(|(what, actual, expected)| {
                    format!("{name}: {what} {actual} instead of {expected} in {frame:?}")
                }),
        );
    }
    assert!(failures.is_empty(), "{failures:#?}");
}

const ORIGINAL_SM_TRIGGER_HEIGHT: f32 = 32.0;
const ORIGINAL_SM_TRIGGER_INSET_X: f32 = 11.0;
const ORIGINAL_TRIGGER_CHEVRON_SIZE: f32 = 16.0;
const SETTINGS_MIN_TRIGGERS: usize = 4;

fn path_center_in(drawing: &egui::FullOutput, area: Rect) -> Option<egui::Pos2> {
    flat_shapes(drawing)
        .into_iter()
        .find_map(|shape| match shape {
            egui::Shape::Path(path) if !path.points.is_empty() => {
                let center = Rect::from_points(&path.points).center();
                area.contains(center).then_some(center)
            }
            _ => None,
        })
}

#[test]
fn 설정의_combobox_트리거는_원본_button_outline_sm_justify_between처럼_글자를_테두리_안_11px에서_시작하고_16px_chevron을_오른쪽_11px_안쪽_세로_가운데에_둔다()
 {
    let mut scene = button_sweep_scene();
    scene.frame(Vec::new());
    let (_, drawing) = scene.frame(Vec::new());
    let screen = Rect::from_min_size(egui::Pos2::ZERO, scene.screen);
    let triggers =
        crate::button_audit::controls(&drawing, screen, &[egui::accesskit::Role::ComboBox]);
    let measured = triggers
        .iter()
        .filter(|trigger| trigger.block().is_some())
        .count();
    let mut failures = crate::button_audit::findings(&triggers, |_| false);
    if measured < SETTINGS_MIN_TRIGGERS {
        failures.push(format!("{measured} triggers measured: {triggers:#?}"));
    }
    for trigger in &triggers {
        let label = &trigger.label;
        let rect = trigger.rect;
        let mut measures = vec![("height", rect.height(), ORIGINAL_SM_TRIGGER_HEIGHT)];
        match trigger.block() {
            Some(text) => {
                measures.push((
                    "text left",
                    text.left(),
                    rect.left() + ORIGINAL_SM_TRIGGER_INSET_X,
                ));
            }
            None => failures.push(format!("{label}: no text in {rect:?}")),
        }
        match path_center_in(&drawing, rect) {
            Some(chevron) => measures.extend([
                (
                    "chevron center x",
                    chevron.x,
                    rect.right()
                        - ORIGINAL_SM_TRIGGER_INSET_X
                        - ORIGINAL_TRIGGER_CHEVRON_SIZE / 2.0,
                ),
                ("chevron center y", chevron.y, rect.center().y),
            ]),
            None => failures.push(format!("{label}: no chevron in {rect:?}")),
        }
        failures.extend(
            measures
                .into_iter()
                .filter(|(_, actual, expected)| {
                    (actual - expected).abs() > crate::button_audit::TOLERANCE
                })
                .map(|(what, actual, expected)| {
                    format!("{label}: {what} {actual} instead of {expected} in {rect:?}")
                }),
        );
    }
    assert!(failures.is_empty(), "{failures:#?}");
}

const VSIX_DIALOG_MIN_MEASURED: usize = 3;

#[test]
fn vsix_대화상자_본문의_버튼은_원본처럼_내용이_상자_가운데이고_후보_행_체크박스는_items_center로_두_줄_글과_세로_가운데가_같다()
 {
    let mut scene = Scene::new();
    scene.context.enable_accesskit();
    open_vsix(
        &mut scene,
        vec![
            candidate(0, "Night", "fixture-night", false, VSIX_WARNINGS, None),
            candidate(1, "Day", "fixture-day", true, 0, None),
            candidate(
                2,
                "Broken",
                "fixture-broken",
                false,
                0,
                Some(VsixThemeImportFailure::Contrast),
            ),
        ],
        &["fixture-day"],
    );
    scene.frame(Vec::new());
    let (output, drawing) = scene.frame(Vec::new());
    let save = traces(&output, "common.save")[0].rect;
    let dialog = flat_shapes(&drawing)
        .into_iter()
        .filter_map(|shape| match shape {
            egui::Shape::Rect(frame)
                if frame.fill == scene.appearance.tokens.modal_background
                    && frame.rect.contains_rect(save) =>
            {
                Some(frame.rect)
            }
            _ => None,
        })
        .max_by(|a, b| a.area().total_cmp(&b.area()))
        .expect("the vsix dialog surface");
    let buttons = crate::button_audit::buttons(&drawing, dialog);
    let measured = buttons
        .iter()
        .filter(|button| button.block().is_some())
        .count();
    let mut failures = crate::button_audit::findings(&buttons, |_| true);
    if measured < VSIX_DIALOG_MIN_MEASURED {
        failures.push(format!("{measured} buttons measured: {buttons:#?}"));
    }
    let checkboxes =
        crate::button_audit::controls(&drawing, dialog, &[egui::accesskit::Role::CheckBox]);
    if checkboxes.len() != VSIX_CANDIDATE_ROWS {
        failures.push(format!("candidate checkboxes {checkboxes:#?}"));
    }
    let failed_border = scene.appearance.border.gamma_multiply(FAILED_ROW_OPACITY);
    let rows = flat_shapes(&drawing)
        .into_iter()
        .filter_map(|shape| match shape {
            egui::Shape::Rect(frame)
                if frame.stroke.width == ORIGINAL_BORDER_WIDTH
                    && (frame.stroke.color == scene.appearance.border
                        || frame.stroke.color == failed_border) =>
            {
                Some(frame.rect)
            }
            _ => None,
        })
        .collect::<Vec<_>>();
    let failure = message(
        &scene.locale,
        failure_key(VsixThemeImportFailure::Contrast),
        &[],
    );
    match text_with_format(&drawing, &failure).map(|(text, _)| text) {
        Some(text) => match rows
            .iter()
            .filter(|row| row.contains_rect(text))
            .min_by(|a, b| a.area().total_cmp(&b.area()))
        {
            Some(row)
                if (text.center().y - row.center().y).abs() <= crate::button_audit::TOLERANCE => {}
            row => failures.push(format!(
                "failure reason {text:?} is off the items-center row center {row:?}"
            )),
        },
        None => failures.push(format!("failure reason {failure:?} is not painted")),
    }
    for checkbox in &checkboxes {
        let Some(row) = rows
            .iter()
            .filter(|row| row.contains_rect(checkbox.rect))
            .min_by(|a, b| a.area().total_cmp(&b.area()))
        else {
            failures.push(format!("checkbox {:?} has no bordered row", checkbox.rect));
            continue;
        };
        let text = crate::button_audit::content(&drawing, *row)
            .into_iter()
            .map(|content| content.rect)
            .reduce(|block, rect| block.union(rect));
        for (what, center) in [
            ("checkbox", Some(checkbox.rect.center().y)),
            ("text block", text.map(|text| text.center().y)),
        ] {
            if center.is_none_or(|center| {
                (center - row.center().y).abs() > crate::button_audit::TOLERANCE
            }) {
                failures.push(format!(
                    "row {row:?}: {what} center {center:?} is off the items-center row center (checkbox {:?}, text {text:?})",
                    checkbox.rect
                ));
            }
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}

const VSIX_CANDIDATE_ROWS: usize = 3;
const SYNC_GIST_ID: &str = "gist-fixture";

#[test]
fn sync_세부_행의_이름과_값은_원본_text_xs처럼_둘_다_16px_줄에_놓이고_세로_가운데가_같다() {
    let mut scene = Scene::new();
    scene.settings.sync_gist_id = Some(SYNC_GIST_ID.into());
    scene.statuses(Some(synced(None, Some(SYNCED_AT))));
    let (_, drawing) = scene.frame(Vec::new());
    let shapes = flat_shapes(&drawing);
    let line = |text: &str| {
        shapes.iter().find_map(|shape| match shape {
            egui::Shape::Text(shape) if shape.galley.text() == text => Some((
                shape.galley.rect.translate(shape.pos.to_vec2()),
                shape.galley.job.sections[0].format.font_id.size,
                shape.galley.rows.len(),
            )),
            _ => None,
        })
    };
    let mut failures = Vec::new();
    for (label_key, value) in [
        ("settings.syncGistIdLabel", SYNC_GIST_ID.to_owned()),
        (
            "settings.syncLastSyncedLabel",
            formatted_time(SYNCED_AT).unwrap(),
        ),
    ] {
        let label = scene.text(label_key);
        match (line(&label), line(&value)) {
            (Some(label_line), Some(value_line)) => {
                for (what, (rect, size, rows)) in [(&label, label_line), (&value, value_line)] {
                    if size != ORIGINAL_TEXT_XS_SIZE
                        || (rect.height() - ORIGINAL_TEXT_XS_LINE_HEIGHT * rows as f32).abs()
                            > crate::button_audit::TOLERANCE
                    {
                        failures.push(format!(
                            "{what}: text-xs is 12px on a 16px line, got {size}px in {rect:?} over {rows} rows"
                        ));
                    }
                }
                if (label_line.0.center().y - value_line.0.center().y).abs()
                    > crate::button_audit::TOLERANCE
                {
                    failures.push(format!(
                        "{label_key}: items-center puts {:?} and {:?} on one center line",
                        label_line.0, value_line.0
                    ));
                }
            }
            pieces => failures.push(format!("{label_key}: missing {pieces:?}")),
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}

const PLUGIN_SWEEP_SCALE: f32 = 2.0;
const PLUGIN_SWEEP_PRECISION: f32 = 0.3;
const ORIGINAL_PLUGIN_ROW_INSET_X: f32 = 13.0;
const ORIGINAL_PLUGIN_ROW_INSET_Y: f32 = 9.0;
const ORIGINAL_PLUGIN_ERROR_GAP: f32 = 2.0;
const ORIGINAL_PLUGIN_ROW_GAP: f32 = 6.0;
const ORIGINAL_PLUGIN_INLINE_GAP: f32 = 8.0;
const ORIGINAL_PLUGIN_SECTION_GAP: f32 = 12.0;
const ORIGINAL_PLUGIN_TRASH: f32 = 14.0;
const ORIGINAL_EMPTY_HEIGHT: f32 = 70.0;
const ORIGINAL_EMPTY_INSET_Y: f32 = 17.0;
const ORIGINAL_EMPTY_GAP: f32 = 4.0;
const ORIGINAL_ROUNDED_MD: f32 = 6.0;
const LONG_PLUGIN_WORDS: usize = 60;
const PLUGIN_VERSION: &str = "1.2.3";

fn texts_in(drawing: &egui::FullOutput, area: Rect) -> Vec<(String, Rect)> {
    flat_shapes(drawing)
        .into_iter()
        .filter_map(|shape| match shape {
            egui::Shape::Text(text) => Some((
                text.galley.job.text.clone(),
                text.galley.rect.translate(text.pos.to_vec2()),
            )),
            _ => None,
        })
        .filter(|(_, rect)| area.contains(rect.center()))
        .collect()
}

#[test]
fn 플러그인_목록_행은_원본_flex_items_center_gap_2처럼_이름만_줄이고_판_번호_상태_제거_버튼을_16px_줄_가운데에_둔다()
 {
    let mut scene = Scene::new();
    scene.context.set_pixels_per_point(PLUGIN_SWEEP_SCALE);
    let long = |id: &str, enabled, error| LoadedPlugin {
        manifest: taide_model::plugin::PluginManifest {
            name: vec![id; LONG_PLUGIN_WORDS].join(" "),
            ..plugin(id, enabled, error).manifest
        },
        ..plugin(id, enabled, error)
    };
    let plugins = vec![
        plugin("alpha", true, None),
        long("enabled", true, None),
        long("broken", false, Some(PluginErrorCode::GrammarMissing)),
        plugin("omega", false, None),
    ];
    scene.plugins(plugins.clone());
    scene.frame(Vec::new());
    let (output, drawing) = scene.frame(Vec::new());
    let border = scene.appearance.border;
    let trashes = traces(&output, "settings.pluginUninstallButton")
        .into_iter()
        .map(|trace| trace.rect)
        .collect::<Vec<_>>();
    assert_eq!(trashes.len(), plugins.len());
    let mut found = Vec::new();
    let mut previous: Option<Rect> = None;
    for (plugin, trash) in plugins.iter().zip(trashes) {
        let id = &plugin.manifest.id;
        let row = flat_shapes(&drawing)
            .into_iter()
            .filter_map(|shape| match shape {
                egui::Shape::Rect(rect)
                    if rect.stroke == Stroke::new(ORIGINAL_BORDER_WIDTH, border)
                        && rect.rect.contains(trash.center()) =>
                {
                    Some(rect.rect)
                }
                _ => None,
            })
            .min_by(|a, b| a.area().total_cmp(&b.area()))
            .expect("a bordered plugin row");
        let mut expect = |what: &str, actual: f32, wanted: f32| {
            if (actual - wanted).abs() > PLUGIN_SWEEP_PRECISION {
                found.push(format!("{id} {what}: {actual} instead of {wanted}"));
            }
        };
        let line_top = row.top() + ORIGINAL_PLUGIN_ROW_INSET_Y;
        let center = line_top + ORIGINAL_TEXT_XS_LINE_HEIGHT / 2.0;
        let error_height = if plugin.error.is_some() {
            ORIGINAL_PLUGIN_ERROR_GAP + ORIGINAL_TEXT_XS_LINE_HEIGHT
        } else {
            0.0
        };
        expect(
            "row height",
            row.height(),
            2.0 * ORIGINAL_PLUGIN_ROW_INSET_Y + ORIGINAL_TEXT_XS_LINE_HEIGHT + error_height,
        );
        if let Some(previous) = previous {
            expect(
                "row top",
                row.top(),
                previous.bottom() + ORIGINAL_PLUGIN_ROW_GAP,
            );
            expect("row width", row.width(), previous.width());
        }
        previous = Some(row);
        let texts = texts_in(
            &drawing,
            Rect::from_x_y_ranges(f32::NEG_INFINITY..=f32::INFINITY, row.y_range()),
        );
        let named = |wanted: &str| {
            texts
                .iter()
                .find(|(text, _)| text == wanted)
                .unwrap_or_else(|| panic!("no {wanted:?} in {texts:?}"))
                .1
        };
        let name = named(&plugin.manifest.name);
        let version = named(PLUGIN_VERSION);
        let status = named(&scene.text(if plugin.enabled {
            "settings.pluginEnabled"
        } else {
            "settings.pluginDisabled"
        }));
        for (what, rect) in [
            ("name", name),
            ("version", version),
            ("status", status),
            ("trash", trash),
        ] {
            expect(&format!("{what} center"), rect.center().y, center);
        }
        expect(
            "name left",
            name.left(),
            row.left() + ORIGINAL_PLUGIN_ROW_INSET_X,
        );
        expect(
            "trash right",
            trash.right(),
            row.right() - ORIGINAL_PLUGIN_ROW_INSET_X,
        );
        expect("trash width", trash.width(), ORIGINAL_PLUGIN_TRASH);
        expect(
            "status left",
            status.left(),
            version.right() + ORIGINAL_PLUGIN_INLINE_GAP,
        );
        if plugin.manifest.name.len() > LONG_PLUGIN_WORDS {
            expect(
                "status right before the trash",
                status.right(),
                trash.left() - ORIGINAL_PLUGIN_INLINE_GAP,
            );
            let limit = version.left() - ORIGINAL_PLUGIN_INLINE_GAP;
            expect("name right limit", name.right().max(limit), limit);
        } else {
            expect(
                "version left",
                version.left(),
                name.right() + ORIGINAL_PLUGIN_INLINE_GAP,
            );
        }
        if let Some(code) = plugin.error {
            let error = named(&scene.text(plugin_error_key(code)));
            expect(
                "error left",
                error.left(),
                row.left() + ORIGINAL_PLUGIN_ROW_INSET_X,
            );
            expect(
                "error top",
                error.top(),
                line_top + ORIGINAL_TEXT_XS_LINE_HEIGHT + ORIGINAL_PLUGIN_ERROR_GAP,
            );
            expect("error line", error.height(), ORIGINAL_TEXT_XS_LINE_HEIGHT);
        }
    }
    let install = traces(&output, "settings.pluginInstallButton")[0].rect;
    let last = previous.expect("a last row");
    if (install.top() - last.bottom() - ORIGINAL_PLUGIN_SECTION_GAP).abs() > PLUGIN_SWEEP_PRECISION
        || (install.left() - last.left()).abs() > PLUGIN_SWEEP_PRECISION
    {
        found.push(format!("actions {install:?} gap-3 below {last:?}"));
    }
    assert!(found.is_empty(), "{found:#?}");
}

#[test]
fn 플러그인이_없는_안내_상자는_원본_border_border_dashed_px_3_py_4처럼_테두리까지_70px이고_글은_테두리_안_여백에서_시작한다()
 {
    let mut scene = Scene::new();
    scene.context.set_pixels_per_point(PLUGIN_SWEEP_SCALE);
    scene.plugins(Vec::new());
    scene.frame(Vec::new());
    let (output, drawing) = scene.frame(Vec::new());
    let border = Stroke::new(ORIGINAL_BORDER_WIDTH, scene.appearance.border);
    let whole = Rect::from_min_size(egui::Pos2::ZERO, scene.screen);
    let texts = texts_in(&drawing, whole);
    let named = |key: &str| {
        let wanted = scene.text(key);
        texts
            .iter()
            .find(|(text, _)| *text == wanted)
            .unwrap_or_else(|| panic!("no {wanted:?}"))
            .1
    };
    let (empty, hint) = (
        named("settings.pluginsEmpty"),
        named("settings.pluginsManifestHint"),
    );
    let install = traces(&output, "settings.pluginInstallButton")[0].rect;
    let near = Rect::from_x_y_ranges(
        whole.x_range(),
        empty.top() - ORIGINAL_EMPTY_HEIGHT..=install.top(),
    );
    let points = flat_shapes(&drawing)
        .into_iter()
        .filter_map(|shape| match shape {
            egui::Shape::LineSegment { points, stroke }
                if stroke == border && points.iter().all(|point| near.contains(*point)) =>
            {
                Some(points)
            }
            _ => None,
        })
        .flatten()
        .collect::<Vec<_>>();
    assert!(!points.is_empty(), "a dashed border");
    let line = Rect::from_points(&points);
    let dashes = line.expand(ORIGINAL_BORDER_WIDTH / 2.0);
    let mut found = Vec::new();
    let round =
        (ORIGINAL_ROUNDED_MD - ORIGINAL_BORDER_WIDTH / 2.0) * (std::f32::consts::SQRT_2 - 1.0);
    for corner in [
        line.left_top(),
        line.right_top(),
        line.right_bottom(),
        line.left_bottom(),
    ] {
        let nearest = points
            .iter()
            .map(|point| point.distance(corner))
            .fold(f32::INFINITY, f32::min);
        if nearest < round - PLUGIN_SWEEP_PRECISION {
            found.push(format!(
                "rounded-md keeps the dashes {round} off the corner {corner:?}: {nearest}"
            ));
        }
    }
    for (what, actual, wanted) in [
        ("box height", dashes.height(), ORIGINAL_EMPTY_HEIGHT),
        ("box left", dashes.left(), install.left()),
        (
            "text left",
            empty.left(),
            dashes.left() + ORIGINAL_PLUGIN_ROW_INSET_X,
        ),
        (
            "text top",
            empty.top(),
            dashes.top() + ORIGINAL_EMPTY_INSET_Y,
        ),
        ("text line", empty.height(), ORIGINAL_TEXT_XS_LINE_HEIGHT),
        ("hint left", hint.left(), empty.left()),
        ("hint top", hint.top(), empty.bottom() + ORIGINAL_EMPTY_GAP),
        (
            "actions top",
            install.top(),
            dashes.bottom() + ORIGINAL_PLUGIN_SECTION_GAP,
        ),
    ] {
        if (actual - wanted).abs() > PLUGIN_SWEEP_PRECISION {
            found.push(format!("{what}: {actual} instead of {wanted}"));
        }
    }
    assert!(found.is_empty(), "{found:#?}");
}
