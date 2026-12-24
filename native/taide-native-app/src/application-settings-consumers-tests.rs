use std::collections::HashSet;

use taide_infra::perf::PerfRegistry;
use taide_model::font::FontFamily;
use taide_model::settings::TerminalCursorStyle;
use taide_native_ui::command_registry::{ActiveEditor, CommandContext, WindowKind, registry};
use taide_native_ui::intents::terminal_agent::Intent as TerminalIntent;
use taide_native_ui::keymap::catalog::{Overrides, rows};
use taide_native_ui::settings_code_controls::{
    Change as CodeChange, Selection, Switch as CodeSwitch,
};
use taide_native_ui::settings_controls::{Change, Numeric, Section, Switch};

use super::settings_sections_tests::{Scene, missing_cli_agents, nodes, texts_of, update};
use super::*;
use crate::settings_ports::Ports;

const TOC_SCREEN: egui::Vec2 = egui::vec2(1400.0, 900.0);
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
const MONO_A: &str = "Fixture Mono A";
const MONO_B: &str = "Fixture Mono B";
const SANS: &str = "Fixture Sans";
const SEARCH: &str = "sans";
const UNMATCHED: &str = "zzz";
const COMPACT_EMPTY_PADDING_Y: f32 = 16.0;
const CAT: &str = "/bin/cat";
const OTHER_CAT: &str = "/bin/../bin/cat";
const TERMINAL_FONT_SIZE: u32 = 19;

fn toc_rect(output: &egui::FullOutput, label: &str) -> Option<egui::Rect> {
    texts_of(output, label)
        .into_iter()
        .min_by(|left, right| left.left().total_cmp(&right.left()))
}

fn card_title(output: &egui::FullOutput, label: &str) -> Option<egui::Rect> {
    texts_of(output, label)
        .into_iter()
        .max_by(|left, right| left.left().total_cmp(&right.left()))
}

fn toc_button(output: &egui::FullOutput, label: &str) -> egui::Rect {
    nodes(output, label)
        .into_iter()
        .min_by(|left, right| left.left().total_cmp(&right.left()))
        .unwrap()
}

const DEADLINE: std::time::Duration = std::time::Duration::from_secs(30);
const POLL: std::time::Duration = std::time::Duration::from_millis(5);

/// Steps the app until `ready`, failing with only `phase` and the counts of `watched` texts.
fn wait_texts(
    scene: &mut Scene,
    phase: &str,
    watched: &[&str],
    ready: impl Fn(&NativeApplication, &egui::FullOutput) -> bool,
) -> egui::FullOutput {
    let deadline = Instant::now() + DEADLINE;
    loop {
        let output = scene.step(Vec::new());
        if ready(scene.application(), &output) {
            return output;
        }
        assert!(
            Instant::now() < deadline,
            "phase={phase}, counts={:?}, nodes={:?}",
            watched
                .iter()
                .map(|text| (*text, texts_of(&output, text)))
                .collect::<Vec<_>>(),
            watched
                .iter()
                .map(|text| (*text, nodes(&output, text).len()))
                .collect::<Vec<_>>()
        );
        std::thread::sleep(POLL);
    }
}

#[test]
fn 실제_목차는_원본에서_원격을_뺀_13항목_순서이고_클릭한_카드를_목차_첫_항목과_같은_높이로_옮긴다()
{
    let mut scene = Scene::launch(None, |_| {});
    let registry: &'static PerfRegistry = Box::leak(Box::new(PerfRegistry::new()));
    registry.set_enabled(true);
    scene.ports(Ports {
        perf: registry,
        agents: missing_cli_agents(),
        ..Default::default()
    });
    let loading = scene.text("settings.loading");
    let performance = scene.text(Section::Performance.title());
    wait_texts(&mut scene, "sections loaded", &[], |_, output| {
        texts_of(output, &loading).is_empty() && !texts_of(output, &performance).is_empty()
    });
    scene.resize(TOC_SCREEN);
    let labels = ORIGINAL_TOC
        .iter()
        .map(|section| scene.text(section.title()))
        .collect::<Vec<_>>();
    let output = wait_texts(&mut scene, "toc", &[], |_, output| {
        labels.iter().all(|label| toc_rect(output, label).is_some())
    });
    let tops = labels
        .iter()
        .map(|label| toc_rect(&output, label).unwrap().top())
        .collect::<Vec<_>>();
    assert!(tops.windows(2).all(|pair| pair[0] < pair[1]), "{tops:?}");
    assert!(texts_of(&output, &scene.text("remote.title")).is_empty());
    let appearance = &labels[0];
    assert!(
        card_title(&output, appearance).unwrap().left()
            > toc_rect(&output, appearance).unwrap().right()
    );
    let inset =
        card_title(&output, appearance).unwrap().top() - toc_button(&output, appearance).top();
    let lsp = scene.text(Section::Lsp.title());
    scene.click(toc_rect(&output, &lsp).unwrap().center());
    let active = |scene: &mut Scene| {
        scene
            .application()
            .settings_state
            .settings_views
            .inspection()
            .values()
            .map(|view| view.active)
            .collect::<Vec<_>>()
    };
    assert_eq!(active(&mut scene), vec![Section::Lsp]);
    let watched = [lsp.as_str(), appearance.as_str()];
    let output = wait_texts(&mut scene, "lsp anchored", &watched, |_, output| {
        card_title(output, &lsp).is_some_and(|title| {
            (title.top() - toc_button(output, appearance).top() - inset).abs() <= ANCHOR_TOLERANCE
        })
    });
    assert!(toc_button(&output, appearance).top() >= 0.0);
    assert!(card_title(&output, &lsp).unwrap().left() > toc_rect(&output, &lsp).unwrap().right());
    scene.click(toc_rect(&output, &performance).unwrap().center());
    wait_texts(&mut scene, "performance visible", &[], |_, output| {
        card_title(output, &performance)
            .is_some_and(|title| title.top() >= 0.0 && title.bottom() <= TOC_SCREEN.y)
    });
}

const ORIGINAL_TOC_WIDTH: f32 = 192.0;
const ORIGINAL_TOC_PADDING_X: f32 = 12.0;
const TOC_TEXT_TOLERANCE: f32 = 0.5;

#[test]
fn 실제_목차_항목_글자는_원본_text_left_px_3처럼_192px_버튼_왼쪽_12px에서_시작한다() {
    let mut scene = Scene::launch(None, |_| {});
    let registry: &'static PerfRegistry = Box::leak(Box::new(PerfRegistry::new()));
    registry.set_enabled(true);
    scene.ports(Ports {
        perf: registry,
        agents: missing_cli_agents(),
        ..Default::default()
    });
    let loading = scene.text("settings.loading");
    let performance = scene.text(Section::Performance.title());
    wait_texts(&mut scene, "sections loaded", &[], |_, output| {
        texts_of(output, &loading).is_empty() && !texts_of(output, &performance).is_empty()
    });
    scene.resize(TOC_SCREEN);
    let labels = ORIGINAL_TOC
        .iter()
        .map(|section| scene.text(section.title()))
        .collect::<Vec<_>>();
    let output = wait_texts(&mut scene, "toc", &[], |_, output| {
        labels
            .iter()
            .all(|label| toc_rect(output, label).is_some() && !nodes(output, label).is_empty())
    });
    let misplaced = labels
        .iter()
        .filter_map(|label| {
            let button = toc_button(&output, label);
            let text = toc_rect(&output, label).unwrap();
            let is_placed = (button.width() - ORIGINAL_TOC_WIDTH).abs() <= TOC_TEXT_TOLERANCE
                && (text.left() - button.left() - ORIGINAL_TOC_PADDING_X).abs()
                    <= TOC_TEXT_TOLERANCE;
            (!is_placed).then(|| format!("{label}: button {button:?}, text {text:?}"))
        })
        .collect::<Vec<_>>();
    assert!(misplaced.is_empty(), "{misplaced:#?}");
}

fn row_look(
    output: &egui::FullOutput,
    label: &str,
    button: egui::Rect,
) -> (
    Option<egui::Color32>,
    Option<(egui::Color32, egui::FontFamily)>,
) {
    let mut pending = output
        .shapes
        .iter()
        .map(|clipped| &clipped.shape)
        .collect::<Vec<_>>();
    let (mut fill, mut text) = (None, None);
    while let Some(shape) = pending.pop() {
        match shape {
            egui::Shape::Vec(shapes) => pending.extend(shapes),
            egui::Shape::Rect(rect)
                if rect.fill.a() > 0
                    && rect.brush.is_none()
                    && (rect.rect.min - button.min).length() <= TOC_TEXT_TOLERANCE
                    && (rect.rect.max - button.max).length() <= TOC_TEXT_TOLERANCE =>
            {
                fill = Some(rect.fill);
            }
            egui::Shape::Text(shape)
                if shape.galley.job.text == label
                    && button
                        .contains(shape.galley.rect.translate(shape.pos.to_vec2()).center()) =>
            {
                text =
                    shape.galley.job.sections.first().map(|section| {
                        (section.format.color, section.format.font_id.family.clone())
                    });
            }
            _ => (),
        }
    }
    (fill, text)
}

#[test]
fn 실제_목차_항목은_원본_font_medium이고_hover에_테마_item_hover_배경과_foreground_글자를_보인다() {
    let mut scene = Scene::launch(None, |_| {});
    let registry: &'static PerfRegistry = Box::leak(Box::new(PerfRegistry::new()));
    registry.set_enabled(true);
    scene.ports(Ports {
        perf: registry,
        agents: missing_cli_agents(),
        ..Default::default()
    });
    let loading = scene.text("settings.loading");
    let performance = scene.text(Section::Performance.title());
    wait_texts(&mut scene, "sections loaded", &[], |_, output| {
        texts_of(output, &loading).is_empty() && !texts_of(output, &performance).is_empty()
    });
    scene.resize(TOC_SCREEN);
    let appearance = scene.text(Section::Appearance.title());
    let lsp = scene.text(Section::Lsp.title());
    let output = wait_texts(&mut scene, "toc", &[], |_, output| {
        [&appearance, &lsp]
            .iter()
            .all(|label| toc_rect(output, label).is_some() && !nodes(output, label).is_empty())
    });
    let rail = scene.application().shell.colors.rail;
    let tokens = taide_native_ui::ui_tokens::Tokens::resolve(scene.context());
    let medium = egui::FontFamily::Name(taide_native_ui::font_families::MEDIUM_FAMILY.into());
    assert!(
        scene
            .context()
            .fonts(|fonts| fonts.definitions().families.contains_key(&medium)),
        "the app loads the UI medium face"
    );
    let appearance_button = toc_button(&output, &appearance);
    let lsp_button = toc_button(&output, &lsp);
    let mut failures = Vec::new();
    for (phase, actual, expected) in [
        (
            "resting active",
            row_look(&output, &appearance, appearance_button),
            (
                Some(rail.item_active),
                Some((tokens.foreground, medium.clone())),
            ),
        ),
        (
            "resting inactive",
            row_look(&output, &lsp, lsp_button),
            (None, Some((tokens.muted_foreground, medium.clone()))),
        ),
    ] {
        if actual != expected {
            failures.push(format!("{phase}: {actual:?}"));
        }
    }
    assert_ne!(
        rail.item_hover, rail.item_active,
        "the theme tells a hovered row from the active row"
    );
    for (phase, label, button) in [
        ("hovered inactive", &lsp, lsp_button),
        ("hovered active", &appearance, appearance_button),
    ] {
        scene.step(vec![egui::Event::PointerMoved(button.center())]);
        let hovered = scene.step(Vec::new());
        let actual = row_look(&hovered, label, button);
        if actual
            != (
                Some(rail.item_hover),
                Some((tokens.foreground, medium.clone())),
            )
        {
            failures.push(format!("{phase}: {actual:?}"));
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}

const ORIGINAL_COMMAND_ITEM_PADDING_X: f32 = 8.0;

#[test]
fn 실제_언어_목록_항목은_원본_command_item_px_2처럼_행_왼쪽_8px에서_글자를_시작한다() {
    let mut scene = Scene::launch(None, |_| {});
    scene.ports(Ports {
        agents: missing_cli_agents(),
        ..Default::default()
    });
    let placeholder = scene.text("settings.languageSelectPlaceholder");
    let system = scene.text("settings.systemLanguage");
    let output = wait_texts(&mut scene, "language trigger", &[], |_, output| {
        !nodes(output, &placeholder).is_empty()
    });
    let trigger = nodes(&output, &placeholder)[0];
    scene.click(trigger.center());
    let locales = taide_runtime::locale_actions::locale_list(&scene.application().services.state)
        .unwrap()
        .into_iter()
        .map(|locale| locale.name)
        .collect::<Vec<_>>();
    let output = wait_texts(&mut scene, "language list", &[], |application, output| {
        application
            .settings_state
            .settings_views
            .inspection()
            .values()
            .any(|view| view.language.is_open())
            && locales.iter().all(|name| !nodes(output, name).is_empty())
    });
    let mut checked = 0;
    let mut misplaced = Vec::new();
    for name in std::iter::once(&system).chain(&locales) {
        for row in nodes(&output, name) {
            let Some(text) = texts_of(&output, name)
                .into_iter()
                .find(|text| row.contains(text.center()))
            else {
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
fn 실제_글꼴_picker는_모노스페이스_필터_검색_시스템기본과_선택을_설정에_반영한다() {
    let mut scene = Scene::launch(None, |_| {});
    scene.ports(Ports {
        agents: missing_cli_agents(),
        font_families: std::sync::Arc::new(|| {
            vec![
                FontFamily {
                    name: MONO_A.into(),
                    monospaced: true,
                },
                FontFamily {
                    name: MONO_B.into(),
                    monospaced: true,
                },
                FontFamily {
                    name: SANS.into(),
                    monospaced: false,
                },
            ]
        }),
        ..Default::default()
    });
    let system = scene.text("settings.fontFamilySystemDefault");
    let filter = scene.text("settings.fontFamilyMonospaceOnly");
    let watched = [system.as_str(), filter.as_str(), MONO_A, MONO_B, SANS];
    let output = wait_texts(&mut scene, "pickers", &watched, |_, output| {
        texts_of(output, &system).len() == 2 && nodes(output, &filter).len() >= 2
    });
    let trigger = texts_of(&output, &system)[0];
    let tokens = taide_native_ui::ui_tokens::Tokens::resolve(scene.context());
    let border = egui::Stroke::new(taide_native_ui::ui_tokens::BORDER_WIDTH, tokens.border);
    let frame = output
        .shapes
        .iter()
        .find_map(|clipped| match &clipped.shape {
            egui::Shape::Rect(rect)
                if rect.rect.contains(trigger.center())
                    && rect.fill == tokens.background
                    && rect.rect.height() == taide_native_ui::ui_button::Size::Sm.height() =>
            {
                Some(rect.rect)
            }
            _ => None,
        })
        .expect("font picker trigger is an outline sm button");
    assert!(output.shapes.iter().any(|clipped| matches!(
        &clipped.shape,
        egui::Shape::Rect(rect) if rect.rect == frame && rect.stroke == border
    )));
    scene.click(trigger.center());
    let output = wait_texts(&mut scene, "monospace list", &watched, |_, output| {
        nodes(output, MONO_A).len() == 1
    });
    assert_eq!(nodes(&output, MONO_B).len(), 1);
    assert!(
        nodes(&output, SANS).is_empty(),
        "monospace filter is on by default"
    );
    assert_eq!(texts_of(&output, &system).len(), 3);
    scene.keys(&[egui::Key::Escape]);
    let output = wait_texts(&mut scene, "closed", &watched, |_, output| {
        nodes(output, MONO_A).is_empty()
    });
    scene.click(nodes(&output, &filter)[0].center());
    scene.click(trigger.center());
    let output = wait_texts(&mut scene, "all fonts", &watched, |_, output| {
        nodes(output, SANS).len() == 1
    });
    assert_eq!(nodes(&output, MONO_A).len(), 1);
    scene.step(vec![egui::Event::Text(SEARCH.into())]);
    let output = wait_texts(&mut scene, "search", &watched, |_, output| {
        nodes(output, MONO_A).is_empty() && nodes(output, SANS).len() == 1
    });
    scene.click(nodes(&output, SANS)[0].center());
    let output = wait_texts(&mut scene, "saved", &watched, |application, output| {
        application
            .services
            .state
            .settings
            .read()
            .editor_font_family
            .as_deref()
            == Some(SANS)
            && nodes(output, SANS).is_empty()
            && texts_of(output, &system).len() == 1
    });
    assert!(nodes(&output, MONO_B).is_empty());
    let saved =
        std::fs::read_to_string(scene.application().services.state.paths.settings_file()).unwrap();
    assert!(saved.contains(SANS));
    assert_eq!(
        crate::editor_fonts::Families::new(&scene.application().services.state.settings.read())
            .editor,
        crate::terminal_fonts::Requested::Named(SANS.into())
    );
    scene.click(trigger.center());
    let output = wait_texts(&mut scene, "reopened", &watched, |_, output| {
        texts_of(output, &system).len() == 2
    });
    let default_entry = texts_of(&output, &system)
        .into_iter()
        .filter(|rect| rect.top() > trigger.top())
        .min_by(|left, right| left.top().total_cmp(&right.top()))
        .unwrap();
    scene.click(default_entry.center());
    wait_texts(
        &mut scene,
        "system default",
        &watched,
        |application, output| {
            application
                .services
                .state
                .settings
                .read()
                .editor_font_family
                .as_deref()
                .is_none_or(str::is_empty)
                && texts_of(output, &system).len() == 2
                && nodes(output, SANS).is_empty()
        },
    );
    assert_eq!(
        crate::editor_fonts::Families::new(&scene.application().services.state.settings.read())
            .editor,
        crate::terminal_fonts::Requested::Default
    );

    scene.click(trigger.center());
    let placeholder = scene.text("settings.fontFamilySearchPlaceholder");
    let field_height =
        taide_native_ui::ui_command_list::INPUT_HEIGHT - taide_native_ui::ui_tokens::BORDER_WIDTH;
    let separator = egui::Stroke::new(
        taide_native_ui::ui_tokens::BORDER_WIDTH,
        tokens.popover_separator,
    );
    let output = wait_texts(
        &mut scene,
        "search row and its separator after the opening zoom",
        &watched,
        |_, output| {
            nodes(output, &placeholder).first().is_some_and(|field| {
                field.height() == field_height
                    && output.shapes.iter().any(|clipped| {
                        matches!(
                            &clipped.shape,
                            egui::Shape::LineSegment { points, stroke }
                                if (points[0].y
                                    - field.bottom()
                                    - taide_native_ui::ui_tokens::BORDER_WIDTH / 2.0)
                                    .abs()
                                    <= ANCHOR_TOLERANCE
                                    && *stroke == separator
                        )
                    })
            })
        },
    );
    let field = nodes(&output, &placeholder)[0];
    let search = taide_native_ui::lucide_icons::texture(
        scene.context(),
        taide_native_ui::lucide_icons::Lucide::Search,
        taide_native_ui::ui_command_list::INPUT_ICON_SIZE,
    );
    assert!(
        output.shapes.iter().any(|clipped| matches!(
            &clipped.shape,
            egui::Shape::Mesh(mesh) if Some(mesh.texture_id) == search
                && mesh.calc_bounds().right() <= field.left()
        )),
        "the search row draws the shared lucide search icon"
    );
    let no_results = scene.text("settings.fontFamilyNoResults");
    scene.step(vec![egui::Event::Text(UNMATCHED.into())]);
    let output = wait_texts(&mut scene, "no results", &watched, |_, output| {
        texts_of(output, &no_results).len() == 1
    });
    let empty = texts_of(&output, &no_results)[0];
    let row_center = (field.left()
        - taide_native_ui::ui_command_list::INPUT_GAP
        - taide_native_ui::ui_command_list::INPUT_ICON_SIZE
        - taide_native_ui::ui_command_list::INPUT_PADDING_X
        + field.right()
        + taide_native_ui::ui_command_list::INPUT_PADDING_X)
        / 2.0;
    assert!(
        (empty.center().x - row_center).abs() <= ANCHOR_TOLERANCE,
        "the empty state is centered: {empty:?} {row_center}"
    );
    let empty_top =
        field.bottom() + taide_native_ui::ui_tokens::BORDER_WIDTH + COMPACT_EMPTY_PADDING_Y;
    assert!(
        (empty.top() - empty_top).abs() <= ANCHOR_TOLERANCE,
        "py-4 under the input row, outside the hidden group's padding: {empty:?} {empty_top}"
    );
}

#[test]
fn 실제_빈_편집기_환영화면은_설정을_끄면_사라지고_빈_편집기_문구를_보인다() {
    let mut scene = Scene::launch_empty_pane(|_| {});
    let hint = scene.text("app.openFolderHint");
    let empty = scene.text("editor.noFileOpen");
    let output = scene.until("welcome", |_, output| !texts_of(output, &hint).is_empty());
    assert!(texts_of(&output, &empty).is_empty());
    update(
        &mut scene,
        Change::Switch(Switch::WelcomeOnEmptyEditor, false),
    );
    let output = scene.until("no welcome", |_, output| {
        !texts_of(output, &empty).is_empty()
    });
    assert!(texts_of(&output, &hint).is_empty());
    assert!(
        !scene
            .application()
            .services
            .state
            .settings
            .read()
            .welcome_on_empty_editor
    );
    update(
        &mut scene,
        Change::Switch(Switch::WelcomeOnEmptyEditor, true),
    );
    scene.until("welcome again", |_, output| {
        !texts_of(output, &hint).is_empty() && texts_of(output, &empty).is_empty()
    });
}

fn focused_pane(scene: &mut Scene) -> (ProjectId, PaneId) {
    let state = &scene.application().services.state;
    let project = state.session.read().active_project.clone().unwrap();
    let pane = state.layouts.read()[&project].focused_pane.clone();
    (project, pane)
}

fn cursor_of(application: &NativeApplication, session: &str) -> taide_native_terminal::CursorStyle {
    application
        .terminal_agent_state
        .terminals
        .hub()
        .get(session)
        .unwrap()
        .snapshot(|snapshot| snapshot.core.cursor_style())
        .unwrap()
        .unwrap()
}

#[test]
fn 실제_터미널_설정은_실행중_세션의_커서_깜빡임_글자크기에_반영되고_shell은_새_세션부터_쓴다() {
    let mut scene = Scene::launch_empty_pane(|state| {
        state.settings.write().shell_override = Some(CAT.into());
    });
    let (project, pane) = focused_pane(&mut scene);
    scene
        .application()
        .apply_terminal_agent_intent(TerminalIntent::NewTerminal {
            project: project.clone(),
            pane: pane.clone(),
        });
    wait_texts(&mut scene, "first terminal", &[], |application, _| {
        application
            .services
            .terminal
            .sessions_for_project(&project)
            .first()
            .is_some_and(|session| {
                session.running && application.has_terminal_agent_session(&session.id)
            })
    });
    let first = scene
        .application()
        .services
        .terminal
        .sessions_for_project(&project)[0]
        .clone();
    assert_eq!(first.shell, CAT);
    let before = cursor_of(scene.application(), &first.id);
    let blink = scene
        .application()
        .services
        .state
        .settings
        .read()
        .terminal_cursor_blink;
    update(
        &mut scene,
        Change::Code(CodeChange::Selection(Selection::TerminalCursor(
            TerminalCursorStyle::Underline,
        ))),
    );
    update(
        &mut scene,
        Change::Code(CodeChange::Switch(CodeSwitch::TerminalCursorBlink, !blink)),
    );
    update(
        &mut scene,
        Change::Numeric(Numeric::TerminalFontSize, TERMINAL_FONT_SIZE),
    );
    wait_texts(
        &mut scene,
        "running terminal follows",
        &[],
        |application, _| {
            let settings = application.services.state.settings.read();
            settings.terminal_font_size == TERMINAL_FONT_SIZE
                && settings.terminal_cursor_blink != blink
                && cursor_of(application, &first.id) == crate::terminal_settings::cursor(&settings)
                && application
                    .terminal_agent_state
                    .terminal_appearance
                    .font
                    .size
                    == TERMINAL_FONT_SIZE as f32
        },
    );
    assert_ne!(cursor_of(scene.application(), &first.id), before);
    update(
        &mut scene,
        Change::Code(CodeChange::Shell(OTHER_CAT.into())),
    );
    wait_texts(&mut scene, "shell saved", &[], |application, _| {
        application
            .services
            .state
            .settings
            .read()
            .shell_override
            .as_deref()
            == Some(OTHER_CAT)
    });
    let sessions = scene
        .application()
        .services
        .terminal
        .sessions_for_project(&project);
    assert_eq!(sessions.len(), 1);
    assert_eq!(sessions[0].shell, CAT, "a running terminal keeps its shell");
    scene
        .application()
        .apply_terminal_agent_intent(TerminalIntent::NewTerminal {
            project: project.clone(),
            pane,
        });
    wait_texts(&mut scene, "second terminal", &[], |application, _| {
        application
            .services
            .terminal
            .sessions_for_project(&project)
            .iter()
            .any(|session| session.id != first.id && session.shell == OTHER_CAT)
    });
}

#[test]
fn override로_라우팅되는_catalog_명령의_앱_실행_경로_유무를_문맥에서_판정한다() {
    let context = CommandContext {
        active_project: Some(ProjectId::new()),
        focused_shell_slot: Some(taide_model::ids::ShellSlotId::new()),
        active_editor_actions: Some(registry().unwrap().editor_action_ids(ActiveEditor {
            is_read_only: false,
            has_folding: true,
        })),
        active_diff: None,
        window: WindowKind::Main,
    };
    let is_mac = cfg!(target_os = "macos");
    let catalog = rows(&Overrides::default(), is_mac).unwrap();
    let ids = catalog
        .iter()
        .map(|row| row.id.as_str())
        .collect::<HashSet<_>>();
    assert_eq!(ids.len(), catalog.len(), "catalog rows have unique ids");
    let accepted = catalog
        .iter()
        .filter(|row| crate::command_dispatch::accepts(&row.id, true, &context))
        .count();
    let rejected = catalog
        .iter()
        .filter(|row| !crate::command_dispatch::accepts(&row.id, true, &context))
        .map(|row| row.id.as_str())
        .collect::<Vec<_>>();
    assert!(accepted > 0);
    assert!(rejected.iter().all(|id| !crate::shell_keymap::supports(id)));
    println!(
        "settings-67 accepted={accepted} rejected={}: {rejected:?}",
        rejected.len()
    );
}

fn history_of(application: &NativeApplication, session: &str) -> usize {
    application
        .terminal_agent_state
        .terminals
        .hub()
        .get(session)
        .unwrap()
        .snapshot(|snapshot| snapshot.core.history())
        .unwrap()
}

#[test]
fn 실제_터미널_scrollback_설정은_settings_경로로_실행중_세션의_history_줄_수를_바꾼다() {
    const LIVE_SCROLLBACK: u32 = 500;
    let mut scene = Scene::launch_empty_pane(|state| {
        state.settings.write().shell_override = Some(CAT.into());
    });
    let (project, pane) = focused_pane(&mut scene);
    scene
        .application()
        .apply_terminal_agent_intent(TerminalIntent::NewTerminal {
            project: project.clone(),
            pane,
        });
    wait_texts(&mut scene, "first terminal", &[], |application, _| {
        application
            .services
            .terminal
            .sessions_for_project(&project)
            .first()
            .is_some_and(|session| {
                session.running && application.has_terminal_agent_session(&session.id)
            })
    });
    let first = scene
        .application()
        .services
        .terminal
        .sessions_for_project(&project)[0]
        .clone();
    assert_eq!(
        history_of(scene.application(), &first.id),
        taide_model::settings::DEFAULT_TERMINAL_SCROLLBACK as usize
    );
    update(
        &mut scene,
        Change::Numeric(Numeric::TerminalScrollback, LIVE_SCROLLBACK),
    );
    wait_texts(
        &mut scene,
        "running scrollback follows",
        &[],
        |application, _| {
            application
                .services
                .state
                .settings
                .read()
                .terminal_scrollback
                == LIVE_SCROLLBACK
                && history_of(application, &first.id) == LIVE_SCROLLBACK as usize
        },
    );
    let settings: serde_json::Value = serde_json::from_str(
        &std::fs::read_to_string(scene.application().services.state.paths.settings_file()).unwrap(),
    )
    .unwrap();
    assert_eq!(settings["terminalScrollback"], LIVE_SCROLLBACK);
}

const MINIMAP_TEXTURE_PREFIX: &str = "native-minimap-";

fn has_minimap(context: &egui::Context, output: &egui::FullOutput) -> bool {
    let textures =
        crate::application::error_boundary_tests::texture_ids(context, MINIMAP_TEXTURE_PREFIX);
    output.shapes.iter().any(|clipped| {
        matches!(&clipped.shape, egui::Shape::Mesh(mesh) if textures.contains(&mesh.texture_id))
    })
}

#[cfg(unix)]
#[test]
fn 실제_편집기_미니맵은_settings_경로로_끄면_그리지_않고_켜면_다시_그린다() {
    let mut scene = Scene::launch(None, |_| {});
    let open = scene.text("app.openSettingsFile");
    let output = scene.until("settings file button", |_, output| {
        !nodes(output, &open).is_empty()
    });
    let rect = *nodes(&output, &open).first().unwrap();
    scene.click(rect.center());
    let context = scene.context().clone();
    scene.until("settings file tab", |application, _| {
        application
            .store
            .documents()
            .find(&taide_native_editor::document::DocumentKey::AppFile(
                taide_model::app::AppFileTarget::Settings,
            ))
            .is_some()
    });
    scene.until("minimap", |_, output| has_minimap(&context, output));
    update(&mut scene, Change::Switch(Switch::EditorMinimap, false));
    scene.until("minimap off", |application, output| {
        !application.services.state.settings.read().editor_minimap && !has_minimap(&context, output)
    });
    update(&mut scene, Change::Switch(Switch::EditorMinimap, true));
    scene.until("minimap on", |application, output| {
        application.services.state.settings.read().editor_minimap && has_minimap(&context, output)
    });
}
