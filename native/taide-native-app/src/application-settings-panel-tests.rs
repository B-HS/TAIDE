use std::path::PathBuf;
use std::sync::Mutex;
use std::time::Duration;

use eframe::egui::accesskit::{Role, Toggled};
use taide_model::layout::PaneNode;
use taide_model::settings::{EditorCursorBlinking, EditorCursorStyle, EditorRenderWhitespace};
use taide_model::system::SystemUsage;
use taide_native_ui::commands::ShellMutation;
use taide_native_ui::settings_code_controls::Switch as CodeSwitch;
use taide_system::service::ProcessRecord;

use super::settings_sections_tests::{
    BLANK, Scene, errors, focus_editor_end, missing_cli_agents, nodes, successes, texts_of,
};
use super::*;
use crate::settings_ports::Ports;

const REFUSED: &str = "fixture platform refused";
const LIGHT_THEME: &str = "taide-light";
const HOST_CLOSING: &str = "native host is closing";
const USAGE_CPU: f64 = 42.0;
const USAGE_MEMORY_MEBIBYTES: f64 = 64.0;
const BYTES_PER_MEBIBYTE: f64 = 1024.0 * 1024.0;
const USAGE_ROOT_PID: u32 = 4000;
const FIELD_INSET: f32 = 12.0;
const AUTO_SAVE_FILE: &str = "auto-save.txt";
const AUTO_SAVE_SOURCE: &str = "auto save fixture";
const FIRST_EDIT: &str = ";";
const SECOND_EDIT: &str = "!";
const AUTO_SAVE_DELAY: &str = "200";
const AUTO_SAVE_DELAY_MS: u32 = 200;
const DISABLED_WAIT_FRAMES: usize = 10;
const DISABLED_WAIT_PAUSE: Duration = Duration::from_millis(60);
const TYPED_TAB_SIZE: &str = "20";
const ORIGINAL_MAX_TAB_SIZE: u32 = 8;
const TYPED_RULERS: &str = "100, 0x28, abc, 2000, 100";
const NORMALIZED_RULERS: &str = "40, 100";
const STORED_RULERS: [u32; 2] = [40, 100];

struct SwitchRow {
    field: CodeSwitch,
    label: &'static str,
    description: Option<&'static str>,
    json: &'static str,
}

const SAVE_SWITCHES: [SwitchRow; 7] = [
    SwitchRow {
        field: CodeSwitch::FormatOnSave,
        label: "settings.formatOnSave",
        description: None,
        json: "formatOnSave",
    },
    SwitchRow {
        field: CodeSwitch::OrganizeImportsOnSave,
        label: "settings.organizeImportsOnSave",
        description: Some("settings.organizeImportsOnSaveDescription"),
        json: "organizeImportsOnSave",
    },
    SwitchRow {
        field: CodeSwitch::FixAllOnSave,
        label: "settings.fixAllOnSave",
        description: Some("settings.fixAllOnSaveDescription"),
        json: "fixAllOnSave",
    },
    SwitchRow {
        field: CodeSwitch::TrimTrailingWhitespaceOnSave,
        label: "settings.trimTrailingWhitespaceOnSave",
        description: Some("settings.trimTrailingWhitespaceOnSaveDescription"),
        json: "trimTrailingWhitespaceOnSave",
    },
    SwitchRow {
        field: CodeSwitch::InsertFinalNewlineOnSave,
        label: "settings.insertFinalNewlineOnSave",
        description: Some("settings.insertFinalNewlineOnSaveDescription"),
        json: "insertFinalNewlineOnSave",
    },
    SwitchRow {
        field: CodeSwitch::EditorConfigEnabled,
        label: "settings.editorConfigEnabled",
        description: Some("settings.editorConfigEnabledDescription"),
        json: "editorConfigEnabled",
    },
    SwitchRow {
        field: CodeSwitch::EditorCodeLens,
        label: "settings.editorCodeLens",
        description: Some("settings.editorCodeLensDescription"),
        json: "editorCodeLensEnabled",
    },
];

const INDENT_SWITCHES: [SwitchRow; 2] = [
    SwitchRow {
        field: CodeSwitch::EditorLineNumbers,
        label: "settings.editorLineNumbers",
        description: None,
        json: "editorLineNumbers",
    },
    SwitchRow {
        field: CodeSwitch::EditorInsertSpaces,
        label: "settings.editorInsertSpaces",
        description: None,
        json: "editorInsertSpaces",
    },
];

const DISPLAY_SWITCHES: [SwitchRow; 16] = [
    SwitchRow {
        field: CodeSwitch::EditorWordWrap,
        label: "settings.editorWordWrap",
        description: None,
        json: "editorWordWrap",
    },
    SwitchRow {
        field: CodeSwitch::EditorDetectIndentation,
        label: "settings.editorDetectIndentation",
        description: Some("settings.editorDetectIndentationHint"),
        json: "editorDetectIndentation",
    },
    SwitchRow {
        field: CodeSwitch::EditorBracketPairColorization,
        label: "settings.editorBracketPairColorization",
        description: None,
        json: "editorBracketPairColorization",
    },
    SwitchRow {
        field: CodeSwitch::EditorBracketPairGuides,
        label: "settings.editorBracketPairGuides",
        description: Some("settings.editorBracketPairGuidesDescription"),
        json: "editorBracketPairGuides",
    },
    SwitchRow {
        field: CodeSwitch::EditorFontLigatures,
        label: "settings.editorFontLigatures",
        description: None,
        json: "editorFontLigatures",
    },
    SwitchRow {
        field: CodeSwitch::EditorCursorSmoothCaretAnimation,
        label: "settings.editorCursorSmoothCaretAnimation",
        description: Some("settings.editorCursorSmoothCaretAnimationDescription"),
        json: "editorCursorSmoothCaretAnimation",
    },
    SwitchRow {
        field: CodeSwitch::EditorScrollBeyondLastLine,
        label: "settings.editorScrollBeyondLastLine",
        description: None,
        json: "editorScrollBeyondLastLine",
    },
    SwitchRow {
        field: CodeSwitch::EditorSmoothScrolling,
        label: "settings.editorSmoothScrolling",
        description: Some("settings.editorSmoothScrollingDescription"),
        json: "editorSmoothScrolling",
    },
    SwitchRow {
        field: CodeSwitch::EditorStickyScroll,
        label: "settings.editorStickyScroll",
        description: Some("settings.editorStickyScrollDescription"),
        json: "editorStickyScrollEnabled",
    },
    SwitchRow {
        field: CodeSwitch::EditorSemanticHighlighting,
        label: "settings.editorSemanticHighlighting",
        description: Some("settings.editorSemanticHighlightingDescription"),
        json: "editorSemanticHighlighting",
    },
    SwitchRow {
        field: CodeSwitch::EditorFormatOnType,
        label: "settings.editorFormatOnType",
        description: Some("settings.editorFormatOnTypeDescription"),
        json: "editorFormatOnType",
    },
    SwitchRow {
        field: CodeSwitch::EditorFormatOnPaste,
        label: "settings.editorFormatOnPaste",
        description: Some("settings.editorFormatOnPasteDescription"),
        json: "editorFormatOnPaste",
    },
    SwitchRow {
        field: CodeSwitch::EditorSuggestPreview,
        label: "settings.editorSuggestPreview",
        description: Some("settings.editorSuggestPreviewDescription"),
        json: "editorSuggestPreview",
    },
    SwitchRow {
        field: CodeSwitch::EmmetEnabled,
        label: "settings.emmetEnabled",
        description: Some("settings.emmetEnabledDescription"),
        json: "emmetEnabled",
    },
    SwitchRow {
        field: CodeSwitch::EditorDiffHideUnchangedRegions,
        label: "settings.editorDiffHideUnchangedRegions",
        description: Some("settings.editorDiffHideUnchangedRegionsDescription"),
        json: "editorDiffHideUnchangedRegions",
    },
    SwitchRow {
        field: CodeSwitch::EditorDiffShowMoves,
        label: "settings.editorDiffShowMoves",
        description: Some("settings.editorDiffShowMovesDescription"),
        json: "editorDiffShowMoves",
    },
];

const EDITOR_DISPLAY_ORDER: [&str; 24] = [
    "settings.editorWordWrap",
    "settings.editorLineNumbers",
    "settings.editorTabSize",
    "settings.editorInsertSpaces",
    "settings.editorDetectIndentation",
    "settings.editorRenderWhitespace",
    "settings.editorBracketPairColorization",
    "settings.editorBracketPairGuides",
    "settings.editorRulers",
    "settings.editorRulersHint",
    "settings.editorFontLigatures",
    "settings.editorCursorStyle",
    "settings.editorCursorBlinking",
    "settings.editorCursorSmoothCaretAnimation",
    "settings.editorScrollBeyondLastLine",
    "settings.editorSmoothScrolling",
    "settings.editorStickyScroll",
    "settings.editorSemanticHighlighting",
    "settings.editorFormatOnType",
    "settings.editorFormatOnPaste",
    "settings.editorSuggestPreview",
    "settings.emmetEnabled",
    "settings.editorDiffHideUnchangedRegions",
    "settings.editorDiffShowMoves",
];

const WHITESPACE_OPTIONS: [&str; 4] = [
    "settings.renderWhitespaceNone",
    "settings.renderWhitespaceBoundary",
    "settings.renderWhitespaceSelection",
    "settings.renderWhitespaceAll",
];
const CURSOR_STYLE_OPTIONS: [&str; 3] = [
    "settings.cursorStyleLine",
    "settings.cursorStyleBlock",
    "settings.cursorStyleUnderline",
];
const CURSOR_BLINKING_OPTIONS: [&str; 5] = [
    "settings.cursorBlinkingBlink",
    "settings.cursorBlinkingSmooth",
    "settings.cursorBlinkingPhase",
    "settings.cursorBlinkingExpand",
    "settings.cursorBlinkingSolid",
];

fn launch() -> Scene {
    let mut scene = Scene::launch(None, |_| {});
    scene.ports(Ports {
        agents: missing_cli_agents(),
        font_families: Arc::new(Vec::new),
        ..Default::default()
    });
    scene
}

fn access(
    output: &egui::FullOutput,
    role: Role,
    label: &str,
) -> Vec<(egui::Rect, Option<Toggled>)> {
    let mut found = output
        .platform_output
        .accesskit_update
        .as_ref()
        .map(|update| {
            update
                .nodes
                .iter()
                .filter(|(_, node)| node.role() == role && node.label() == Some(label))
                .filter_map(|(_, node)| {
                    node.bounds().map(|bounds| {
                        (
                            egui::Rect::from_min_max(
                                egui::pos2(bounds.x0 as f32, bounds.y0 as f32),
                                egui::pos2(bounds.x1 as f32, bounds.y1 as f32),
                            ),
                            node.toggled(),
                        )
                    })
                })
                .collect::<Vec<_>>()
        })
        .unwrap_or_default();
    found.sort_by(|left, right| left.0.top().total_cmp(&right.0.top()));
    found
}

fn toggled(value: bool) -> Option<Toggled> {
    Some(if value { Toggled::True } else { Toggled::False })
}

fn saved_settings(scene: &mut Scene) -> serde_json::Value {
    serde_json::from_str(
        &std::fs::read_to_string(scene.application().services.state.paths.settings_file()).unwrap(),
    )
    .unwrap()
}

fn is_rising(tops: &[f32]) -> bool {
    tops.windows(2).all(|pair| pair[0] < pair[1])
}

fn settled(
    scene: &mut Scene,
    phase: &str,
    ready: impl Fn(&NativeApplication, &egui::FullOutput) -> bool,
) -> egui::FullOutput {
    let loading = scene.text("settings.loading");
    scene.until(phase, |application, output| {
        texts_of(output, &loading).is_empty() && ready(application, output)
    })
}

fn click_switch(scene: &mut Scene, label: &str) {
    let output = settled(scene, label, |_, output| {
        !access(output, Role::Switch, label).is_empty()
    });
    scene.click(access(&output, Role::Switch, label)[0].0.center());
}

fn click_node(scene: &mut Scene, label: &str) {
    let output = settled(scene, label, |_, output| nodes(output, label).len() == 1);
    scene.click(nodes(&output, label)[0].center());
}

fn toggle_rows(scene: &mut Scene, rows: &[SwitchRow]) {
    let labels = rows
        .iter()
        .map(|row| scene.text(row.label))
        .collect::<Vec<_>>();
    let output = settled(scene, "switch rows", |_, output| {
        labels
            .iter()
            .all(|label| access(output, Role::Switch, label).len() == 1)
    });
    let before = {
        let settings = scene.application().services.state.settings.read();
        rows.iter()
            .map(|row| row.field.value(&settings))
            .collect::<Vec<_>>()
    };
    let switches = labels
        .iter()
        .map(|label| access(&output, Role::Switch, label)[0])
        .collect::<Vec<_>>();
    assert!(
        is_rising(
            &switches
                .iter()
                .map(|(rect, _)| rect.top())
                .collect::<Vec<_>>()
        ),
        "original order: {labels:?}"
    );
    for ((row, (rect, state)), value) in rows.iter().zip(&switches).zip(&before) {
        assert_eq!(*state, toggled(*value), "{}", row.label);
        if let Some(description) = row.description {
            let painted = texts_of(&output, &scene.text(description));
            assert_eq!(painted.len(), 1, "{description}");
            assert!(
                rect.contains(painted[0].center()),
                "{description} in its row"
            );
        }
    }
    for label in &labels {
        click_switch(scene, label);
    }
    scene.until("switches flipped", |application, output| {
        let settings = application.services.state.settings.read();
        rows.iter()
            .zip(&before)
            .all(|(row, value)| row.field.value(&settings) != *value)
            && labels.iter().zip(&before).all(|(label, value)| {
                access(output, Role::Switch, label)
                    .first()
                    .is_some_and(|(_, state)| *state == toggled(!value))
            })
    });
    let saved = saved_settings(scene);
    for (row, value) in rows.iter().zip(&before) {
        assert_eq!(
            saved[row.json],
            serde_json::Value::Bool(!value),
            "{}",
            row.json
        );
    }
}

fn type_field(scene: &mut Scene, label: &str, text: &str) {
    let label = scene.text(label);
    let anchor = scene.text("settings.editorCodeLens");
    let output = settled(scene, &label, |_, output| {
        !texts_of(output, &label).is_empty() && !access(output, Role::Switch, &anchor).is_empty()
    });
    let row_right = access(&output, Role::Switch, &anchor)[0].0.right();
    let label = texts_of(&output, &label)[0];
    scene.click(egui::pos2(row_right - FIELD_INSET, label.center().y));
    scene.step(crate::application::inlay_hints_tests::key(
        egui::Key::A,
        egui::Modifiers::COMMAND,
    ));
    scene.step(vec![egui::Event::Text(text.into())]);
    scene.click(BLANK);
}

fn choose(scene: &mut Scene, label: &str, options: &[&str], chosen: &str) {
    let label = scene.text(label);
    let options = options
        .iter()
        .map(|option| scene.text(option))
        .collect::<Vec<_>>();
    let chosen = scene.text(chosen);
    let output = settled(scene, "picker trigger", |_, output| {
        !access(output, Role::ComboBox, &label).is_empty()
    });
    scene.click(access(&output, Role::ComboBox, &label)[0].0.center());
    let output = scene.until("picker options", |_, output| {
        options
            .iter()
            .all(|option| access(output, Role::ListBoxOption, option).len() == 1)
    });
    let tops = options
        .iter()
        .map(|option| access(&output, Role::ListBoxOption, option)[0].0.top())
        .collect::<Vec<_>>();
    assert!(is_rising(&tops), "original option order: {options:?}");
    scene.click(access(&output, Role::ListBoxOption, &chosen)[0].0.center());
    scene.until("picker closed", |_, output| {
        options
            .iter()
            .all(|option| access(output, Role::ListBoxOption, option).is_empty())
    });
}

fn active_tab(scene: &mut Scene) -> (ProjectId, taide_model::ids::TabId) {
    let state = &scene.application().services.state;
    let project = state.session.read().active_project.clone().unwrap();
    let layouts = state.layouts.read();
    let PaneNode::Leaf { active, .. } = &layouts[&project].root else {
        panic!("the settings scene has one pane");
    };
    (project, active.clone().unwrap())
}

#[derive(Default)]
struct FolderPlatform {
    revealed: Mutex<Vec<PathBuf>>,
    refusal: Mutex<Option<String>>,
}

impl taide_runtime::PlatformServices for FolderPlatform {
    fn open_path(&self, _: &std::path::Path) -> AppResult<()> {
        Err(AppError::Forbidden("synthetic platform".into()))
    }
    fn reveal_item_in_dir(&self, path: &std::path::Path) -> AppResult<()> {
        if let Some(reason) = self.refusal.lock().unwrap().clone() {
            return Err(AppError::Internal(reason));
        }
        self.revealed.lock().unwrap().push(path.to_path_buf());
        Ok(())
    }
    fn open_url(&self, _: &str) -> AppResult<()> {
        Err(AppError::Forbidden("synthetic platform".into()))
    }
    fn send_notification(&self, _: &str, _: &str) -> AppResult<()> {
        Err(AppError::Forbidden("synthetic platform".into()))
    }
}

#[test]
fn 실제_테마와_언어_폴더_버튼은_앱데이터_폴더를_만들어_가짜_플랫폼에_보이고_실패는_원본처럼_오류_문구만_알린다()
 {
    let platform = Arc::new(FolderPlatform::default());
    let mut scene = Scene::launch_on_platform(platform.clone(), |_| {});
    scene.ports(Ports {
        agents: missing_cli_agents(),
        ..Default::default()
    });
    let themes = scene.text("settings.themesOpenFolder");
    let locales = scene.text("settings.localesOpenFolder");
    let (themes_dir, locales_dir) = {
        let paths = &scene.application().services.state.paths;
        (paths.themes_dir(), paths.locales_dir())
    };
    click_node(&mut scene, &themes);
    scene.until("themes folder", |_, _| {
        platform.revealed.lock().unwrap().len() == 1
    });
    click_node(&mut scene, &locales);
    scene.until("locales folder", |_, _| {
        platform.revealed.lock().unwrap().len() == 2
    });
    assert_eq!(
        *platform.revealed.lock().unwrap(),
        vec![themes_dir.clone(), locales_dir.clone()]
    );
    assert!(themes_dir.is_dir() && locales_dir.is_dir());
    assert!(errors(scene.application()).is_empty());
    assert!(successes(scene.application()).is_empty());

    *platform.refusal.lock().unwrap() = Some(REFUSED.into());
    let described = taide_native_ui::toast::describe_error(
        &scene.application().locale,
        &AppError::Internal(REFUSED.into()),
    );
    click_node(&mut scene, &locales);
    scene.until("refused", |application, _| {
        errors(application).contains(&described)
    });
    let save_failed = scene.text("settings.saveFailed");
    assert!(
        !errors(scene.application()).contains(&save_failed),
        "opening a folder is not a settings save"
    );
    assert_eq!(platform.revealed.lock().unwrap().len(), 2);

    let output = settled(&mut scene, "themes folder button", |_, output| {
        nodes(output, &themes).len() == 1
    });
    let before = errors(scene.application());
    let bridge = scene.application().bridge.take();
    scene.click(nodes(&output, &themes)[0].center());
    let after = errors(scene.application());
    scene.application().bridge = bridge;
    let closing = taide_native_ui::toast::describe_error(
        &scene.application().locale,
        &AppError::Forbidden(HOST_CLOSING.into()),
    );
    assert_eq!(after.len(), before.len() + 1, "{after:?}");
    assert!(after.contains(&closing), "{after:?}");
    assert!(
        !after.contains(&save_failed),
        "a folder request the host refuses is not a settings save"
    );
    assert_eq!(platform.revealed.lock().unwrap().len(), 2);
}

fn catalog_generation(application: &NativeApplication) -> u64 {
    application
        .settings_state
        .settings_views
        .inspection()
        .values()
        .map(|view| view.generation)
        .max()
        .unwrap_or_default()
}

#[test]
fn 실제_테마_선택_뒤_목록_재조회는_대기_문구_없이_이전_목록을_그리고_새로만들기는_읽은_현재_테마_이름으로_편집기를_연다()
 {
    let mut scene = launch();
    let loading = scene.text("settings.loading");
    let light = taide_runtime::theme_actions::theme_get(
        &scene.application().services.state,
        LIGHT_THEME.into(),
    )
    .unwrap()
    .name;
    let output = settled(&mut scene, "theme cards", |_, output| {
        nodes(output, &light).len() == 1
    });
    let generation = catalog_generation(scene.application());
    scene.click(nodes(&output, &light)[0].center());
    scene.until("refetched theme list", |application, output| {
        assert!(
            texts_of(output, &loading).is_empty(),
            "the theme list refetch keeps Appearance drawn like the original query data"
        );
        application.settings_state.resolved_theme.id == LIGHT_THEME
            && catalog_generation(application) > generation
            && application
                .settings_state
                .settings_views
                .inspection()
                .values()
                .all(|view| view.pending.is_none() && view.catalog.is_some())
    });
    let expected = presentation::message(
        &scene.application().locale,
        "themeEditor.duplicateNameTemplate",
        &[("name", &light)],
    );
    let create = scene.text("themeEditor.createNew");
    click_node(&mut scene, &create);
    scene.until("created draft", |application, _| {
        application
            .settings_state
            .settings_views
            .preview(egui::ViewportId::ROOT, &application.services.state)
            .is_some_and(|theme| theme.name == expected)
    });
}

struct FixedUsage;

impl crate::system_usage::UsageProvider for FixedUsage {
    fn collect_app_usage(&self) -> AppResult<SystemUsage> {
        Ok(SystemUsage {
            cpu_percent: Some(USAGE_CPU),
            memory_bytes: USAGE_MEMORY_MEBIBYTES * BYTES_PER_MEBIBYTE,
        })
    }
    fn refresh_process_records(&self) -> Vec<ProcessRecord> {
        Vec::new()
    }
}

#[test]
fn 실제_시스템_사용량_스위치는_settings_경로로_끄면_상태바_사용량을_숨기고_켜면_다시_보인다() {
    let mut scene = launch();
    scene.application().shell_state.system_usage =
        crate::system_usage::Sampler::new(crate::system_usage::Ports {
            usage: Arc::new(FixedUsage),
            root_pid: Arc::new(|| Ok(USAGE_ROOT_PID)),
            cpu_count: Arc::new(|| 1),
            label_providers: Vec::new(),
        });
    let usage = presentation::message(
        &scene.application().locale,
        "window.systemUsage",
        &[
            ("cpu", &format!("{USAGE_CPU:.0}")),
            ("memory", &format!("{USAGE_MEMORY_MEBIBYTES:.0}")),
        ],
    );
    let label = scene.text("settings.showSystemUsage");
    let output = settled(&mut scene, "usage shown", |application, output| {
        application.services.state.settings.read().show_system_usage
            && nodes(output, &usage).len() == 1
            && access(output, Role::Switch, &label).len() == 1
    });
    assert_eq!(access(&output, Role::Switch, &label)[0].1, toggled(true));
    click_switch(&mut scene, &label);
    scene.until("usage hidden", |application, output| {
        !application.services.state.settings.read().show_system_usage
            && nodes(output, &usage).is_empty()
            && access(output, Role::Switch, &label)
                .first()
                .is_some_and(|(_, state)| *state == toggled(false))
    });
    assert_eq!(
        saved_settings(&mut scene)["showSystemUsage"],
        serde_json::Value::Bool(false)
    );
    click_switch(&mut scene, &label);
    scene.until("usage shown again", |application, output| {
        application.services.state.settings.read().show_system_usage
            && nodes(output, &usage).len() == 1
    });
    assert_eq!(
        saved_settings(&mut scene)["showSystemUsage"],
        serde_json::Value::Bool(true)
    );
}

#[test]
fn 실제_편집기_저장_동작_스위치_7종은_원본_순서와_설명으로_그리고_클릭하면_settings_json에_반영된다()
 {
    let mut scene = launch();
    toggle_rows(&mut scene, &SAVE_SWITCHES);
}

const ORIGINAL_CARD_CONTENT_GAP: f32 = 12.0;
const ROW_GAP_TOLERANCE: f32 = 0.01;

#[test]
fn 실제_편집기_저장_스위치_행은_원본_card_content_gap_3처럼_서로_12px_간격으로_쌓인다() {
    let mut scene = launch();
    let labels = SAVE_SWITCHES
        .iter()
        .map(|row| scene.text(row.label))
        .collect::<Vec<_>>();
    let output = settled(&mut scene, "save switches", |_, output| {
        labels
            .iter()
            .all(|label| access(output, Role::Switch, label).len() == 1)
    });
    let rows = labels
        .iter()
        .map(|label| access(&output, Role::Switch, label)[0].0)
        .collect::<Vec<_>>();
    let gaps = rows
        .windows(2)
        .map(|pair| pair[1].top() - pair[0].bottom())
        .collect::<Vec<_>>();
    assert!(
        gaps.iter()
            .all(|gap| (gap - ORIGINAL_CARD_CONTENT_GAP).abs() <= ROW_GAP_TOLERANCE),
        "rows {rows:?}, gaps {gaps:?}"
    );
}

#[test]
fn 실제_편집기_자동저장_지연은_힌트와_함께_입력해_저장되고_그_지연으로_편집한_파일을_자동_저장한다()
{
    let mut scene = launch();
    let (project, settings_tab) = active_tab(&mut scene);
    let auto_save = scene.text("settings.autoSaveDelayMs");
    let hint = scene.text("settings.autoSaveDelayHint");
    let code_lens = scene.text("settings.editorCodeLens");
    let word_wrap = scene.text("settings.editorWordWrap");
    let line_numbers = scene.text("settings.editorLineNumbers");
    let tab_size = scene.text("settings.editorTabSize");
    let insert_spaces = scene.text("settings.editorInsertSpaces");
    let output = settled(&mut scene, "editor section", |_, output| {
        access(output, Role::Switch, &insert_spaces).len() == 1
    });
    assert_eq!(texts_of(&output, &hint).len(), 1);
    let switch_top = |label: &str| access(&output, Role::Switch, label)[0].0.top();
    let painted_top = |text: &str| texts_of(&output, text)[0].top();
    assert!(is_rising(&[
        switch_top(&code_lens),
        painted_top(&auto_save),
        painted_top(&hint),
        switch_top(&word_wrap),
        switch_top(&line_numbers),
        painted_top(&tab_size),
        switch_top(&insert_spaces),
    ]));

    let root = scene.application().services.state.projects.read()[&project]
        .root
        .clone();
    let path = std::path::Path::new(&root).join(AUTO_SAVE_FILE);
    std::fs::write(&path, AUTO_SAVE_SOURCE).unwrap();
    let path = path.to_str().unwrap().to_owned();
    assert!(scene.application().submit(HostCommand::Editor(
        crate::domains::editor::Command::OpenFileTab {
            project: project.clone(),
            pane: None,
            path: path.clone(),
            preview: false,
        }
    )));
    let view = |application: &NativeApplication| {
        application.files.get(&path).and_then(|file| {
            application
                .store
                .views()
                .for_document(file.id)
                .next()
                .map(|view| (view.id, file.id, view.key.tab.clone()))
        })
    };
    scene.until("file view", |application, _| view(application).is_some());
    let (editor_view, document, file_tab) = view(scene.application()).unwrap();
    focus_editor_end(&mut scene, editor_view);
    scene.step(vec![egui::Event::Text(FIRST_EDIT.into())]);
    for _ in 0..DISABLED_WAIT_FRAMES {
        scene.step(Vec::new());
        std::thread::sleep(DISABLED_WAIT_PAUSE);
    }
    let snapshot = scene
        .application()
        .store
        .documents()
        .snapshot(document)
        .unwrap();
    assert_eq!(
        snapshot.rope.to_string(),
        format!("{AUTO_SAVE_SOURCE}{FIRST_EDIT}")
    );
    assert!(snapshot.dirty, "a zero delay never saves on its own");
    assert_eq!(std::fs::read_to_string(&path).unwrap(), AUTO_SAVE_SOURCE);

    scene
        .application()
        .controller
        .submit(ShellMutation::ActivateTab(settings_tab))
        .unwrap();
    type_field(&mut scene, "settings.autoSaveDelayMs", AUTO_SAVE_DELAY);
    scene.until("auto save delay", |application, _| {
        application
            .services
            .state
            .settings
            .read()
            .auto_save_delay_ms
            == AUTO_SAVE_DELAY_MS
    });
    assert_eq!(
        saved_settings(&mut scene)["autoSaveDelayMs"],
        serde_json::Value::from(AUTO_SAVE_DELAY_MS)
    );
    type_field(&mut scene, "settings.editorTabSize", TYPED_TAB_SIZE);
    scene.until(
        "tab size clamps to the original maximum",
        |application, _| {
            application.services.state.settings.read().editor_tab_size == ORIGINAL_MAX_TAB_SIZE
        },
    );
    toggle_rows(&mut scene, &INDENT_SWITCHES);

    scene
        .application()
        .controller
        .submit(ShellMutation::ActivateTab(file_tab))
        .unwrap();
    scene.until("file view again", |application, _| {
        view(application).is_some()
    });
    let (editor_view, _, _) = view(scene.application()).unwrap();
    focus_editor_end(&mut scene, editor_view);
    scene.step(vec![egui::Event::Text(SECOND_EDIT.into())]);
    let expected = format!("{AUTO_SAVE_SOURCE}{FIRST_EDIT}{SECOND_EDIT}");
    scene.until("auto saved after the typed delay", |_, _| {
        std::fs::read_to_string(&path).is_ok_and(|text| text.starts_with(&expected))
    });
}

#[test]
fn 실제_편집기_표시_입력_옵션은_원본_순서로_그려지고_선택_rulers_스위치가_settings_json에_반영된다()
{
    let mut scene = launch();
    let order = EDITOR_DISPLAY_ORDER
        .iter()
        .map(|key| scene.text(key))
        .collect::<Vec<_>>();
    let placeholder = scene.text("settings.editorRulersPlaceholder");
    let output = settled(&mut scene, "editor display controls", |_, output| {
        order.iter().all(|text| !texts_of(output, text).is_empty())
            && texts_of(output, &placeholder).len() == 1
    });
    assert!(
        is_rising(
            &order
                .iter()
                .map(|text| texts_of(&output, text)[0].top())
                .collect::<Vec<_>>()
        ),
        "original Editor section order"
    );
    toggle_rows(&mut scene, &DISPLAY_SWITCHES);

    choose(
        &mut scene,
        "settings.editorRenderWhitespace",
        &WHITESPACE_OPTIONS,
        WHITESPACE_OPTIONS[3],
    );
    choose(
        &mut scene,
        "settings.editorCursorStyle",
        &CURSOR_STYLE_OPTIONS,
        CURSOR_STYLE_OPTIONS[1],
    );
    choose(
        &mut scene,
        "settings.editorCursorBlinking",
        &CURSOR_BLINKING_OPTIONS,
        CURSOR_BLINKING_OPTIONS[2],
    );
    scene.until("selections", |application, _| {
        let settings = application.services.state.settings.read();
        settings.editor_render_whitespace == EditorRenderWhitespace::All
            && settings.editor_cursor_style == EditorCursorStyle::Block
            && settings.editor_cursor_blinking == EditorCursorBlinking::Phase
    });

    settled(&mut scene, "rulers placeholder", |_, output| {
        texts_of(output, &placeholder).len() == 1
    });
    type_field(&mut scene, "settings.editorRulers", TYPED_RULERS);
    scene.until("normalized rulers", |application, output| {
        application.services.state.settings.read().editor_rulers == STORED_RULERS
            && texts_of(output, NORMALIZED_RULERS).len() == 1
            && texts_of(output, &placeholder).is_empty()
    });
    let saved = saved_settings(&mut scene);
    assert_eq!(saved["editorRulers"], serde_json::json!(STORED_RULERS));
    assert_eq!(saved["editorRenderWhitespace"], "all");
    assert_eq!(saved["editorCursorStyle"], "block");
    assert_eq!(saved["editorCursorBlinking"], "phase");
}

const KEYMAP_ROW: &str = "font-size-up";
const KEYMAP_CONFLICT_OWNER: &str = "save";
const OPEN_SETTINGS_FILE: &str = "app.openSettingsFile";
const SETTINGS_FILE_TITLE: &str = "settings.json";
const EMPTY_SETTLE_FRAMES: usize = 4;
const NOTICE_DEADLINE: Duration = Duration::from_secs(10);

#[test]
fn 실제_snippet과_plugin_폴더_버튼은_앱데이터_폴더를_만들어_가짜_플랫폼에_보이고_snippet_관리는_편집기로_바꾼다()
 {
    let platform = Arc::new(FolderPlatform::default());
    let mut scene = Scene::launch_on_platform(platform.clone(), |_| {});
    scene.ports(Ports {
        agents: missing_cli_agents(),
        ..Default::default()
    });
    let snippets = scene.text("settings.snippetsOpenFolder");
    let plugins = scene.text("settings.pluginsOpenFolder");
    let (snippets_dir, plugins_dir) = {
        let paths = &scene.application().services.state.paths;
        (paths.snippets_dir(), paths.plugins_dir())
    };
    click_node(&mut scene, &snippets);
    scene.until("snippets folder", |_, _| {
        platform.revealed.lock().unwrap().len() == 1
    });
    click_node(&mut scene, &plugins);
    scene.until("plugins folder", |_, _| {
        platform.revealed.lock().unwrap().len() == 2
    });
    assert_eq!(
        *platform.revealed.lock().unwrap(),
        vec![snippets_dir.clone(), plugins_dir.clone()]
    );
    assert!(snippets_dir.is_dir() && plugins_dir.is_dir());
    assert!(errors(scene.application()).is_empty());
    assert!(successes(scene.application()).is_empty());

    *platform.refusal.lock().unwrap() = Some(REFUSED.into());
    let described = taide_native_ui::toast::describe_error(
        &scene.application().locale,
        &AppError::Internal(REFUSED.into()),
    );
    click_node(&mut scene, &plugins);
    scene.until("refused", |application, _| {
        errors(application).contains(&described)
    });
    let save_failed = scene.text("settings.saveFailed");
    assert!(!errors(scene.application()).contains(&save_failed));
    assert_eq!(platform.revealed.lock().unwrap().len(), 2);

    let manage = scene.text("settings.snippetsManage");
    let back = scene.text("snippetEditor.backToSettings");
    let files = scene.text("snippetEditor.fileListTitle");
    click_node(&mut scene, &manage);
    scene.until("snippet editor", |_, output| {
        !texts_of(output, &files).is_empty()
            && nodes(output, &back).len() == 1
            && nodes(output, &snippets).is_empty()
    });
    click_node(&mut scene, &back);
    settled(&mut scene, "settings again", |_, output| {
        nodes(output, &snippets).len() == 1 && texts_of(output, &files).is_empty()
    });
    assert_eq!(platform.revealed.lock().unwrap().len(), 2);
}

fn command_modifiers() -> egui::Modifiers {
    if cfg!(target_os = "macos") {
        egui::Modifiers::MAC_CMD | egui::Modifiers::COMMAND
    } else {
        egui::Modifiers::CTRL | egui::Modifiers::COMMAND
    }
}

fn warnings(application: &NativeApplication) -> Vec<String> {
    application
        .toasts
        .inspection()
        .into_iter()
        .filter(|toast| toast.kind == taide_native_ui::toast::Kind::Warning)
        .map(|toast| toast.title)
        .collect()
}

fn keymap_overrides(application: &NativeApplication) -> serde_json::Value {
    application
        .services
        .state
        .settings
        .read()
        .keymap_overrides
        .as_deref()
        .map_or(serde_json::Value::Null, |raw| {
            serde_json::from_str(raw).unwrap()
        })
}

fn keymap_label(scene: &mut Scene, id: &str) -> String {
    let rows =
        taide_native_ui::keymap::catalog::rows(&Default::default(), cfg!(target_os = "macos"))
            .unwrap();
    taide_native_ui::keybinding_search::label(
        rows.iter().find(|row| row.id == id).unwrap(),
        &scene.application().locale,
    )
}

fn nearest(rects: Vec<egui::Rect>, y: f32) -> egui::Rect {
    rects
        .into_iter()
        .min_by(|left, right| {
            (left.center().y - y)
                .abs()
                .total_cmp(&(right.center().y - y).abs())
        })
        .unwrap()
}

#[test]
fn 실제_keymap_버튼은_키바인딩_편집기를_열고_충돌_배정은_경고_toast와_함께_settings에_저장되며_행의_충돌_해제와_해제_아이콘도_저장된다()
 {
    let mut scene = launch();
    let open = scene.text("settings.keymapOpenEditor");
    click_node(&mut scene, &open);
    scene.until("keybindings editor", |application, _| {
        application.commands_state.keybindings.is_open()
    });
    scene.step(Vec::new());
    scene.step(vec![egui::Event::Text(KEYMAP_ROW.into())]);
    let title = keymap_label(&mut scene, KEYMAP_ROW);
    let change = scene.text("settings.keymapChange");
    let output = scene.until("filtered row", |_, output| {
        texts_of(output, &title).len() == 1 && !texts_of(output, &change).is_empty()
    });
    let row = texts_of(&output, &title)[0];
    scene.click(nearest(texts_of(&output, &change), row.center().y).center());
    scene.until("capturing", |application, _| {
        application.commands_state.keybindings.is_capturing()
    });
    scene.step(Vec::new());
    scene.step(crate::application::inlay_hints_tests::key(
        egui::Key::S,
        command_modifiers(),
    ));
    scene.step(crate::application::inlay_hints_tests::key(
        egui::Key::Enter,
        egui::Modifiers::NONE,
    ));
    let owner = keymap_label(&mut scene, KEYMAP_CONFLICT_OWNER);
    let conflict = presentation::message(
        &scene.application().locale,
        "settings.keymapConflictWarning",
        &[("action", &owner)],
    );
    let assigned = serde_json::json!([{"actionId": KEYMAP_ROW, "key": "s", "mods": ["mod"]}]);
    scene.until("conflict saved", |application, _| {
        warnings(application) == [conflict.clone()] && keymap_overrides(application) == assigned
    });
    let stored = |scene: &mut Scene| {
        serde_json::from_str::<serde_json::Value>(
            saved_settings(scene)["keymapOverrides"].as_str().unwrap(),
        )
        .unwrap()
    };
    assert_eq!(stored(&mut scene), assigned);

    let unbind = scene.text("settings.keymapUnbind");
    let output = scene.until("conflict row", |_, output| {
        let change_left = texts_of(output, &change).first().map(egui::Rect::left);
        nodes(output, &unbind)
            .iter()
            .any(|rect| change_left.is_some_and(|left| rect.center().x < left))
    });
    let listed = nodes(&output, &unbind).len();
    let resolve = nodes(&output, &unbind)
        .into_iter()
        .min_by(|left, right| left.center().x.total_cmp(&right.center().x))
        .unwrap();
    scene.click(resolve.center());
    let resolved = serde_json::json!([
        {"actionId": KEYMAP_ROW, "key": "s", "mods": ["mod"]},
        {"actionId": KEYMAP_CONFLICT_OWNER, "key": "", "mods": []},
    ]);
    scene.until("conflict resolved", |application, _| {
        keymap_overrides(application) == resolved
    });
    let output = scene.until("row icons", |_, output| {
        nodes(output, &unbind).len() == listed - 1
    });
    let row = texts_of(&output, &title)[0];
    scene.click(nearest(nodes(&output, &unbind), row.center().y).center());
    let unbound = serde_json::json!([
        {"actionId": KEYMAP_CONFLICT_OWNER, "key": "", "mods": []},
        {"actionId": KEYMAP_ROW, "key": "", "mods": []},
    ]);
    scene.until("row unbound", |application, _| {
        keymap_overrides(application) == unbound
    });
    assert_eq!(stored(&mut scene), unbound);
    assert_eq!(warnings(scene.application()), [conflict]);
}

fn run_palette_in(scene: &mut Scene, command: &str) {
    let context = scene.context().clone();
    scene.application().commands_state.palette.open(
        &context,
        taide_native_ui::command_registry::PaletteEntry::Commands,
    );
    scene.until("palette input", |application, _| {
        application
            .commands_state
            .palette
            .inspection()
            .has_input_focus
    });
    let label = crate::command_registry::registry()
        .unwrap()
        .command(command)
        .unwrap()
        .label(&scene.application().locale);
    scene.step(vec![egui::Event::Text(label)]);
    scene.until("palette row", |application, _| {
        application
            .commands_state
            .palette
            .inspection()
            .rows
            .iter()
            .any(|row| row.key == command && row.is_enabled && row.is_selected)
    });
    scene.step(crate::application::inlay_hints_tests::key(
        egui::Key::Enter,
        egui::Modifiers::NONE,
    ));
}

fn pane_tabs(scene: &mut Scene) -> (Vec<Tab>, Option<taide_model::ids::TabId>) {
    let state = &scene.application().services.state;
    let project = state.session.read().active_project.clone().unwrap();
    let layouts = state.layouts.read();
    let PaneNode::Leaf { tabs, active, .. } = &layouts[&project].root else {
        panic!("the settings scene has one pane");
    };
    (tabs.clone(), active.clone())
}

#[test]
fn 실제_팔레트_settings_파일_열기는_포커스_pane에_settings_json_탭을_열고_재실행은_그_탭을_활성화한다()
 {
    let mut scene = launch();
    let (_, settings_tab) = active_tab(&mut scene);
    let (before, _) = pane_tabs(&mut scene);
    let app_file = taide_native_editor::document::DocumentKey::AppFile(
        taide_model::app::AppFileTarget::Settings,
    );
    run_palette_in(&mut scene, OPEN_SETTINGS_FILE);
    scene.until("settings file tab", |application, _| {
        application.store.documents().find(&app_file).is_some()
    });
    let (tabs, active) = pane_tabs(&mut scene);
    assert_eq!(tabs.len(), before.len() + 1);
    let file_tab = tabs.last().unwrap().clone();
    assert_eq!(
        file_tab.kind,
        TabKind::AppFile {
            target: taide_model::app::AppFileTarget::Settings,
        }
    );
    assert_eq!(file_tab.title, SETTINGS_FILE_TITLE);
    assert!(!file_tab.preview);
    assert_eq!(active, Some(file_tab.id.clone()));

    assert!(
        scene
            .application()
            .controller
            .submit(ShellMutation::ActivateTab(settings_tab.clone()))
            .is_ok()
    );
    scene.until("settings tab active", |application, _| {
        let state = &application.services.state;
        let project = state.session.read().active_project.clone().unwrap();
        matches!(
            &state.layouts.read()[&project].root,
            PaneNode::Leaf { active, .. } if *active == Some(settings_tab.clone())
        )
    });
    run_palette_in(&mut scene, OPEN_SETTINGS_FILE);
    scene.until("settings file reactivated", |application, _| {
        let state = &application.services.state;
        let project = state.session.read().active_project.clone().unwrap();
        matches!(
            &state.layouts.read()[&project].root,
            PaneNode::Leaf { active, .. } if *active == Some(file_tab.id.clone())
        )
    });
    let (tabs, _) = pane_tabs(&mut scene);
    assert_eq!(
        tabs.iter().map(|tab| &tab.id).collect::<Vec<_>>(),
        before
            .iter()
            .map(|tab| &tab.id)
            .chain([&file_tab.id])
            .collect::<Vec<_>>()
    );
}

#[test]
fn 실제_프로젝트가_없으면_팔레트_settings_파일_열기는_프로젝트_먼저_열기_안내만_보인다() {
    use crate::application::project_rail_tests::{Fixture, isolated_state, launch, step};

    let mut fixture = Fixture {
        directory: std::env::temp_dir()
            .join(format!("taide-settings-file-empty-{}", ProjectId::new())),
        application: None,
    };
    std::fs::create_dir_all(fixture.directory.join("data")).unwrap();
    let state = isolated_state(fixture.directory.join("data"));
    let context = launch(&mut fixture, state);
    let application = fixture.application.as_mut().unwrap();
    for _ in 0..EMPTY_SETTLE_FRAMES {
        step(application, &context, Vec::new());
    }
    application.toasts = crate::toast_layers::ToastLayers::new().unwrap();
    let notice = presentation::message(&application.locale, "app.openProjectFirst", &[]);

    crate::application::selection_ranges_tests::run_palette(
        application,
        &context,
        OPEN_SETTINGS_FILE,
    );
    let visible = |application: &NativeApplication| {
        application
            .toasts
            .inspection()
            .into_iter()
            .filter(|toast| !toast.is_dismissed)
            .map(|toast| (toast.kind, toast.title))
            .collect::<Vec<_>>()
    };
    let deadline = Instant::now() + NOTICE_DEADLINE;
    while visible(application).is_empty() {
        assert!(Instant::now() < deadline, "open project notice");
        step(application, &context, Vec::new());
        crate::idle_step::idle(&context);
    }
    for _ in 0..EMPTY_SETTLE_FRAMES {
        step(application, &context, Vec::new());
    }
    assert_eq!(
        visible(application),
        [(taide_native_ui::toast::Kind::Info, notice)]
    );
    assert!(application.services.state.layouts.read().is_empty());
    assert!(
        application
            .store
            .documents()
            .find(&taide_native_editor::document::DocumentKey::AppFile(
                taide_model::app::AppFileTarget::Settings,
            ))
            .is_none()
    );
}
