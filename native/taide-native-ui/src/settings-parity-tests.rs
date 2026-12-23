use super::*;
use crate::lucide_icons::{self, Lucide};
use crate::settings_code_controls::{Selection, Text};
use crate::settings_controls::{Numeric, Position};

const TITLE_SIZE: f32 = 18.0;
const TITLE_LINE_HEIGHT: f32 = 28.0;
const SECTION_TITLE_SIZE: f32 = 14.0;
const SECTION_TITLE_LINE_HEIGHT: f32 = 20.0;
const TEXT_XS_SIZE: f32 = 12.0;
const TEXT_XS_LINE_HEIGHT: f32 = 16.0;
const PAGE_TOP: f32 = 32.0;
const BODY_TOP: f32 = PAGE_TOP + TITLE_LINE_HEIGHT + 24.0;
const CARD_TITLE_INSET: f32 = 21.0;
const SWITCH_SIZE: egui::Vec2 = egui::vec2(32.0, 18.4);
const SWITCH_LINE_GAP: f32 = 2.0;
const SWITCH_NAME_GAP: f32 = 12.0;
const FILTER_NAME_GAP: f32 = 8.0;
const INPUT_HEIGHT: f32 = 26.0;
const INPUT_INSET_X: f32 = 9.0;
const SPIN_BUTTON_WIDTH: f32 = 12.0;
const SPIN_BUTTON_HALF: f32 = 4.0;
const THEME_GROUP_GAP: f32 = 16.0;
const GAP_2: f32 = 8.0;
const CHECK_SIZE: f32 = 16.0;
const POPOVER_LIST_HEIGHT: f32 = 240.0;
const OVERFLOWING_FONTS: usize = 12;
const ROW_CHROME_X: f32 = 13.0;
const EXPERIMENTAL_BADGE_HEIGHT: f32 = 10.0 * 4.0 / 3.0 + 2.0;
const NARROW_SCREEN_WIDTH: f32 = 620.0;
const POSITION_TOLERANCE: f32 = 0.05;
const PIXEL: f32 = 0.5;
const HOLD_SECONDS: f64 = 0.9;
const MODEL_FREE_PROVIDER: (bool, bool, bool) = (false, false, false);
const SELECTED_SHELL: &str = "/bin/zsh";
const PROJECT_NAME: &str = "alpha-project";

struct Line {
    rect: Rect,
    format: egui::TextFormat,
    painted: Color32,
}

fn lines(drawing: &egui::FullOutput, value: &str) -> Vec<Line> {
    all_lines(drawing)
        .into_iter()
        .filter(|(text, _)| text == value)
        .map(|(_, line)| line)
        .collect()
}

fn all_lines(drawing: &egui::FullOutput) -> Vec<(String, Line)> {
    flat_shapes(drawing)
        .into_iter()
        .filter_map(|shape| match shape {
            egui::Shape::Text(text) => {
                let format = text.galley.job.sections.first()?.format.clone();
                let painted = text
                    .galley
                    .rows
                    .iter()
                    .flat_map(|row| row.visuals.mesh.vertices.iter())
                    .map(|vertex| vertex.color)
                    .find(|color| color.a() > 0)
                    .unwrap_or(format.color);
                Some((
                    text.galley.job.text.clone(),
                    Line {
                        rect: text.galley.rect.translate(text.pos.to_vec2()),
                        format,
                        painted,
                    },
                ))
            }
            _ => None,
        })
        .collect()
}

fn line_in(drawing: &egui::FullOutput, value: &str, area: Rect) -> Line {
    lines(drawing, value)
        .into_iter()
        .filter(|line| area.contains(line.rect.center()))
        .min_by(|left, right| left.rect.top().total_cmp(&right.rect.top()))
        .unwrap_or_else(|| panic!("{value} is not painted in {area:?}"))
}

pub(super) fn lucide_icons_of(
    drawing: &egui::FullOutput,
    context: &egui::Context,
    icon: Lucide,
) -> Vec<(Rect, Color32)> {
    let texture = lucide_icons::texture(context, icon, CHECK_SIZE).expect("a lucide texture");
    flat_shapes(drawing)
        .into_iter()
        .filter_map(|shape| match shape {
            egui::Shape::Mesh(mesh) if mesh.texture_id == texture => {
                Some((mesh.calc_bounds(), mesh.vertices[0].color))
            }
            _ => None,
        })
        .collect()
}

fn summary(id: &str, name: &str, builtin: bool) -> taide_model::theme::ThemeSummary {
    taide_model::theme::ThemeSummary {
        id: id.into(),
        name: name.into(),
        theme_type: ThemeType::Dark,
        builtin,
    }
}

fn full_scene(tokens: AiTokenStatus) -> Scene {
    let mut scene = Scene::new();
    scene.context.enable_accesskit();
    paint_probe::register_weights(&scene.context);
    scene.appearance.tokens.store(&scene.context);
    scene.is_macos = true;
    scene.is_dev_build = true;
    scene.is_perf_enabled = true;
    scene.projects = vec![project_ref(PROJECT_NAME)];
    scene.settings.agent_hooks_enabled = true;
    scene.settings.shell_override = Some(SELECTED_SHELL.into());
    let (output, _) = scene.frame(Vec::new());
    let request = output.load.expect("the first frame asks for the catalog");
    let state = AppState::new(AppPaths::new(scene.directory.clone()));
    let locales = taide_runtime::locale_actions::locale_list(&state).unwrap();
    assert!(scene.views.accept(
        &request,
        Ok(super::super::super::Catalog {
            themes: Ok(vec![
                summary("taide-dark", "TAIDE Dark", true),
                summary("taide-light", "TAIDE Light", true),
                summary("nord", "Nord", true),
                summary("synthetic-custom", "Custom", false),
            ]),
            locales: Ok(locales),
        })
    ));
    for request in output.resources {
        let reply = match request.kind() {
            crate::settings_resources::Kind::Fonts => crate::settings_resources::Reply::Fonts {
                request,
                result: Ok((0..OVERFLOWING_FONTS)
                    .map(|index| taide_model::font::FontFamily {
                        name: format!("Synthetic Mono {index}"),
                        monospaced: true,
                    })
                    .collect()),
            },
            crate::settings_resources::Kind::Shells => crate::settings_resources::Reply::Shells {
                request,
                result: Ok([("bash", "/bin/bash"), ("zsh", SELECTED_SHELL)]
                    .map(|(name, path)| taide_model::terminal::ShellProfile {
                        id: name.into(),
                        name: name.into(),
                        path: path.into(),
                        args: Vec::new(),
                    })
                    .to_vec()),
            },
        };
        assert!(scene.views.accept_resource(reply));
    }
    let servers = vec![
        LspServerDetection {
            available: true,
            resolved_path: Some("/usr/bin/clangd".into()),
            ..server("clangd", LspInstallStrategy::Download)
        },
        LspServerDetection {
            sdk_available: Some(false),
            install_hint: Some("uv tool install ruff".into()),
            ..server("ruff", LspInstallStrategy::SdkDetect)
        },
        expert(),
        gopls(),
    ];
    scene.answer(|query, generation| match query {
        Query::LspServers => Some(Reply::LspServers {
            generation,
            result: Ok(servers.clone()),
        }),
        Query::AiTokens => Some(Reply::AiTokens {
            generation,
            result: Ok(tokens.clone()),
        }),
        Query::Plugins => Some(Reply::Plugins {
            generation,
            result: Ok(vec![plugin("alpha", true, None)]),
        }),
        _ => None,
    });
    scene.set_cli(cli(true, false));
    scene.frame(Vec::new());
    scene
}

fn unconfigured_scene() -> Scene {
    let (ollama_cloud, codex, omlx) = MODEL_FREE_PROVIDER;
    full_scene(tokens(ollama_cloud, codex, omlx))
}

fn content_area(scene: &Scene) -> Rect {
    Rect::from_min_max(
        egui::pos2(super::super::super::TOC_WIDTH, 0.0),
        scene.screen.to_pos2(),
    )
}

fn switches(drawing: &egui::FullOutput) -> Vec<(String, Rect)> {
    drawing
        .platform_output
        .accesskit_update
        .as_ref()
        .map(|update| {
            update
                .nodes
                .iter()
                .filter(|(_, node)| node.role() == egui::accesskit::Role::Switch)
                .filter_map(|(_, node)| {
                    let bounds = node.bounds()?;
                    Some((
                        node.label()?.to_owned(),
                        Rect::from_min_max(
                            egui::pos2(bounds.x0 as f32, bounds.y0 as f32),
                            egui::pos2(bounds.x1 as f32, bounds.y1 as f32),
                        ),
                    ))
                })
                .collect()
        })
        .unwrap_or_default()
}

fn track_in(drawing: &egui::FullOutput, row: Rect) -> Option<egui::epaint::RectShape> {
    rect_shapes(drawing).into_iter().find(|rect| {
        (rect.rect.size() - SWITCH_SIZE).length() <= POSITION_TOLERANCE
            && row.contains(rect.rect.center())
    })
}

fn key_events(key: egui::Key, count: usize) -> Vec<egui::Event> {
    (0..count).flat_map(|_| super::key(key)).collect()
}

#[test]
fn 화면_제목은_원본_text_lg_font_semibold이고_section_제목은_text_sm_semibold이며_줄_28과_20이다() {
    let mut scene = unconfigured_scene();
    let semibold = egui::FontFamily::Name(crate::font_families::SEMIBOLD_FAMILY.into());
    let (_, drawing) = scene.frame(Vec::new());
    let content = content_area(&scene);
    let mut failures = Vec::new();
    let title = lines(&drawing, &scene.text("settings.title"))
        .into_iter()
        .find(|line| line.format.font_id.size == TITLE_SIZE)
        .expect("the page title");
    if title.format.font_id.family != semibold
        || title.format.line_height != Some(TITLE_LINE_HEIGHT)
        || (title.rect.top() - PAGE_TOP).abs() > POSITION_TOLERANCE
    {
        failures.push(format!("title {:?} {:?}", title.rect, title.format));
    }
    for section in ORIGINAL_TOC {
        let value = scene.text(section.title());
        let Some(line) = lines(&drawing, &value).into_iter().find(|line| {
            content.contains(line.rect.center()) && line.format.font_id.size == SECTION_TITLE_SIZE
        }) else {
            failures.push(format!("{value}: no section title"));
            continue;
        };
        if line.format.font_id.family != semibold
            || line.format.line_height != Some(SECTION_TITLE_LINE_HEIGHT)
            || line.format.color != scene.appearance.foreground
        {
            failures.push(format!("{value}: {:?} {:?}", line.rect, line.format));
        }
    }
    let first = line_in(&drawing, &scene.text(Section::Appearance.title()), content);
    if (first.rect.top() - (BODY_TOP + CARD_TITLE_INSET)).abs() > POSITION_TOLERANCE {
        failures.push(format!("the first section title is at {:?}", first.rect));
    }
    assert!(failures.is_empty(), "{failures:#?}");
}

#[test]
fn 설정_화면의_12px_글은_모두_원본_text_xs처럼_줄_16이고_줄_상자_가운데에_놓인다() {
    let mut failures = Vec::new();
    for tokens in [tokens(false, false, false), tokens(true, true, true)] {
        let mut scene = full_scene(tokens);
        let (_, drawing) = scene.frame(Vec::new());
        let screen = Rect::from_min_size(egui::Pos2::ZERO, scene.screen);
        failures.extend(
            all_lines(&drawing)
                .into_iter()
                .filter(|(_, line)| {
                    line.format.font_id.size == TEXT_XS_SIZE
                        && line.format.line_height != Some(TEXT_XS_LINE_HEIGHT)
                })
                .map(|(text, line)| format!("{text}: {:?}", line.format.line_height)),
        );
        let snapped_as_one = crate::button_audit::controls(
            &drawing,
            screen,
            &[
                egui::accesskit::Role::Button,
                egui::accesskit::Role::TextInput,
                egui::accesskit::Role::PasswordInput,
            ],
        );
        assert!(snapped_as_one.len() > 40, "{}", snapped_as_one.len());
        failures.extend(
            flat_shapes(&drawing)
                .into_iter()
                .filter_map(|shape| match shape {
                    egui::Shape::Text(text) => Some(text),
                    _ => None,
                })
                .filter_map(|text| {
                    let lines = text.galley.rect.translate(text.pos.to_vec2());
                    let off = crate::line_text::content_area(&text).center().y - lines.center().y;
                    let is_snapped_as_one = snapped_as_one
                        .iter()
                        .any(|control| control.rect.contains(lines.center()));
                    let limit = if is_snapped_as_one {
                        PIXEL * 2.0
                    } else {
                        PIXEL
                    };
                    (off.abs() > limit)
                        .then(|| format!("{:?} is {off} off its line boxes", text.galley.text()))
                }),
        );
    }
    failures.sort();
    failures.dedup();
    assert!(failures.is_empty(), "{} {failures:#?}", failures.len());
}

#[test]
fn 스위치와_이름_글은_원본_items_center처럼_행_가운데이고_설명이_여러_줄이어도_그대로다() {
    let mut failures = Vec::new();
    let mut wrapped = 0;
    for width in [SCREEN[0], NARROW_SCREEN_WIDTH] {
        let mut scene = unconfigured_scene();
        scene.screen.x = width;
        scene.frame(Vec::new());
        let (_, drawing) = scene.frame(Vec::new());
        let rows = switches(&drawing);
        assert!(rows.len() > 30, "{} switch rows", rows.len());
        let texts = all_lines(&drawing);
        for (label, row) in rows {
            if label == scene.text("settings.fontFamilyMonospaceOnly") {
                continue;
            }
            let block = texts
                .iter()
                .filter(|(_, line)| row.contains(line.rect.center()))
                .map(|(_, line)| line.rect)
                .collect::<Vec<_>>();
            let text_height = block.iter().map(|rect| rect.height()).sum::<f32>()
                + SWITCH_LINE_GAP * block.len().saturating_sub(1) as f32;
            wrapped += usize::from(
                block
                    .iter()
                    .any(|rect| rect.height() > TEXT_XS_LINE_HEIGHT + POSITION_TOLERANCE),
            );
            let expected = text_height.max(SWITCH_SIZE.y);
            if (row.height() - expected).abs() > POSITION_TOLERANCE {
                failures.push(format!(
                    "{width} {label}: row {row:?} instead of {expected}"
                ));
            }
            match track_in(&drawing, row) {
                Some(track)
                    if (track.rect.center().y - row.center().y).abs() <= POSITION_TOLERANCE
                        && (track.rect.right() - row.right()).abs() <= POSITION_TOLERANCE => {}
                track => failures.push(format!("{width} {label}: track {track:?} in {row:?}")),
            }
            let text = block
                .into_iter()
                .reduce(Rect::union)
                .expect("a switch name");
            if (text.center().y - row.center().y).abs() > POSITION_TOLERANCE
                || text.right() > row.right() - SWITCH_SIZE.x - SWITCH_NAME_GAP + PIXEL
            {
                failures.push(format!("{width} {label}: text {text:?} in {row:?}"));
            }
        }
    }
    assert!(wrapped > 0, "a narrow window wraps a description");
    assert!(failures.is_empty(), "{failures:#?}");
}

#[test]
fn 이름_글을_누르면_원본_label처럼_입력은_초점을_받고_고르기는_목록을_연다() {
    let mut failures = Vec::new();
    let inputs = [
        Numeric::ResizerThickness.label(),
        Numeric::SearchOnTypeDebounce.label(),
        Numeric::EditorFontSize.label(),
        Numeric::AutoSaveDelay.label(),
        Numeric::EditorTabSize.label(),
        Numeric::TerminalFontSize.label(),
        Numeric::TerminalScrollback.label(),
        Text::Rulers.label(),
        Text::Shell.label(),
        "settings.aiOmlxBaseUrlLabel",
    ];
    for field in inputs {
        for is_between in [false, true] {
            let mut scene = unconfigured_scene();
            let (output, drawing) = scene.frame(Vec::new());
            let input = traces(&output, field)[0].rect;
            let row = Rect::from_x_y_ranges(content_area(&scene).x_range(), input.y_range());
            let name = line_in(&drawing, &scene.text(field), row).rect;
            let target = if is_between {
                egui::pos2(input.left() - SWITCH_NAME_GAP / 2.0, input.top() + 1.0)
            } else {
                name.center()
            };
            scene.frame(click(target));
            let (output, _) = scene.frame(Vec::new());
            if !traces(&output, field)[0].has_focus {
                failures.push(format!("{field}: no focus after a press at {target:?}"));
            }
        }
    }
    let defaults = Settings::default();
    for field in [
        Selection::Whitespace(defaults.editor_render_whitespace).label(),
        Selection::EditorCursor(defaults.editor_cursor_style).label(),
        Selection::EditorBlinking(defaults.editor_cursor_blinking).label(),
        Selection::TerminalCursor(defaults.terminal_cursor_style).label(),
        "settings.aiProviderLabel",
    ] {
        let mut scene = unconfigured_scene();
        let (output, drawing) = scene.frame(Vec::new());
        let trigger = traces(&output, field)[0].rect;
        let row = Rect::from_x_y_ranges(content_area(&scene).x_range(), trigger.y_range());
        let name = line_in(&drawing, &scene.text(field), row).rect;
        if (name.center().y - trigger.center().y).abs() > POSITION_TOLERANCE {
            failures.push(format!("{field}: name {name:?} beside {trigger:?}"));
        }
        scene.frame(click(name.center()));
        let (output, _) = scene.frame(Vec::new());
        if !output
            .popup_traces
            .iter()
            .any(|popup| popup.field == field && popup.open)
        {
            failures.push(format!("{field}: the list stays closed"));
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}

#[test]
fn 토큰_입력은_원본_px_2_py_1_rounded_sm처럼_26px이고_안내_글은_글자색의_절반이며_버튼과_가운데가_같다()
 {
    let mut scene = unconfigured_scene();
    let (output, drawing) = scene.frame(Vec::new());
    let placeholder = scene.appearance.tokens.placeholder();
    let mut failures = Vec::new();
    for (field, text, button) in [
        (
            "settings.aiTokenPlaceholder",
            None,
            Some("settings.aiTokenSave"),
        ),
        (
            "settings.aiOmlxApiKeyOptional",
            None,
            Some("settings.aiTokenClear"),
        ),
        (
            "settings.syncTokenPlaceholder",
            None,
            Some("settings.syncConnect"),
        ),
        (
            Text::Rulers.label(),
            Some(scene.text("settings.editorRulersPlaceholder")),
            None,
        ),
        (
            "settings.aiOmlxBaseUrlLabel",
            Some(scene.text("settings.aiOmlxBaseUrlPlaceholder")),
            None,
        ),
    ] {
        let input = traces(&output, field)[0].rect;
        let frames = rect_shapes(&drawing)
            .into_iter()
            .filter(|rect| rect.rect == input)
            .map(|rect| (rect.corner_radius, rect.stroke.width))
            .collect::<Vec<_>>();
        if (input.height() - INPUT_HEIGHT).abs() > POSITION_TOLERANCE
            || frames
                != vec![(
                    egui::CornerRadius::same(ORIGINAL_NUMERIC_RADIUS),
                    ORIGINAL_BORDER_WIDTH,
                )]
        {
            failures.push(format!("{field}: {input:?} {frames:?}"));
        }
        let text = text.unwrap_or_else(|| scene.text(field));
        let line = line_in(&drawing, &text, input);
        if (line.rect.left() - input.left() - INPUT_INSET_X).abs() > POSITION_TOLERANCE
            || (line.rect.center().y - input.center().y).abs() > POSITION_TOLERANCE
            || line.painted != placeholder
            || line.format.font_id.size != TEXT_XS_SIZE
            || line.format.line_height != Some(TEXT_XS_LINE_HEIGHT)
        {
            failures.push(format!(
                "{field}: placeholder {:?} {:?} {:?}",
                line.rect, line.painted, line.format
            ));
        }
        let Some(button) = button else {
            continue;
        };
        let is_beside = traces(&output, button)
            .into_iter()
            .any(|trace| (trace.rect.center().y - input.center().y).abs() <= POSITION_TOLERANCE);
        if !is_beside {
            failures.push(format!("{field}: no {button} centered on {input:?}"));
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}

#[test]
fn 토큰_입력은_줄_높이를_줘도_입력한_글자를_가린다() {
    let mut scene = unconfigured_scene();
    scene.type_trace("settings.syncTokenPlaceholder", "ghp_secret");
    let (_, drawing) = scene.frame(Vec::new());
    assert_eq!(count(&drawing, "ghp_secret"), 0);
    let masked = egui::epaint::text::PASSWORD_REPLACEMENT_CHAR
        .to_string()
        .repeat("ghp_secret".len());
    assert_eq!(count(&drawing, &masked), 1);
}

#[test]
fn omlx_주소_입력은_원본_justify_between처럼_행_테두리_안_오른쪽_끝에_붙는다() {
    let mut scene = unconfigured_scene();
    let (output, drawing) = scene.frame(Vec::new());
    let input = traces(&output, "settings.aiOmlxBaseUrlLabel")[0].rect;
    let row = rect_shapes(&drawing)
        .into_iter()
        .map(|rect| rect.rect)
        .filter(|rect| rect.contains_rect(input) && *rect != input)
        .min_by(|left, right| left.area().total_cmp(&right.area()))
        .expect("the oMLX row");
    assert!(
        (row.right() - input.right() - ROW_CHROME_X).abs() <= POSITION_TOLERANCE,
        "input {input:?} in {row:?}"
    );
}

#[test]
fn 토큰이_없으면_자동완성_스위치만_흐리고_이름과_안내는_원본처럼_본래_색이다() {
    let mut scene = unconfigured_scene();
    let (output, drawing) = scene.frame(Vec::new());
    let row = traces(&output, "settings.aiAutoTabToggle")[0];
    assert!(!row.enabled);
    let name = line_in(&drawing, &scene.text("settings.aiAutoTabToggle"), row.rect);
    let hint = line_in(
        &drawing,
        &scene.text("settings.aiAutoTabProviderRequired"),
        row.rect,
    );
    let track = track_in(&drawing, row.rect).expect("the switch track");
    assert_eq!(
        (name.painted, hint.painted, track.fill),
        (
            scene.appearance.foreground,
            scene.appearance.muted,
            crate::ui_tokens::enabled_color(scene.appearance.tokens.input, false),
        )
    );
}

#[test]
fn provider와_언어_서버_이름은_원본_font_medium이고_실험적_표시는_10px_줄_높이만큼만_높다() {
    let mut scene = unconfigured_scene();
    let medium = egui::FontFamily::Name(crate::font_families::MEDIUM_FAMILY.into());
    let (_, drawing) = scene.frame(Vec::new());
    let content = content_area(&scene);
    let mut failures = Vec::new();
    let names = AI_PROVIDERS
        .iter()
        .filter(|(provider, _)| *provider != AiProviderId::Omlx)
        .map(|(_, key)| scene.text(key))
        .chain(["clangd server".into(), "expert server".into()]);
    for name in names {
        let is_medium = lines(&drawing, &name).iter().any(|line| {
            content.contains(line.rect.center()) && line.format.font_id.family == medium
        });
        if !is_medium {
            failures.push(format!("{name} is not medium"));
        }
    }
    let label = line_in(&drawing, &scene.text("settings.lspExperimental"), content).rect;
    let name = line_in(&drawing, "expert server", content).rect;
    let badge = rect_shapes(&drawing)
        .into_iter()
        .map(|rect| rect.rect)
        .filter(|rect| rect.contains_rect(label.shrink(1.0)))
        .min_by(|left, right| left.area().total_cmp(&right.area()))
        .expect("the experimental badge");
    if (badge.height() - EXPERIMENTAL_BADGE_HEIGHT).abs() > POSITION_TOLERANCE
        || (badge.center().y - name.center().y).abs() > PIXEL
        || (label.center().y - badge.center().y).abs() > PIXEL
    {
        failures.push(format!("badge {badge:?} with {label:?} beside {name:?}"));
    }
    assert!(failures.is_empty(), "{failures:#?}");
}

#[test]
fn 설치_명령_줄은_원본_items_center처럼_글과_복사_버튼의_가운데가_같다() {
    let mut scene = unconfigured_scene();
    let (output, drawing) = scene.frame(Vec::new());
    let copy = traces(&output, "settings.lspCopyCommand")[0].rect;
    let hint = lines(&drawing, "mix archive.install expert")
        .into_iter()
        .next()
        .expect("the install command");
    assert!(
        (copy.center().y - hint.rect.center().y).abs() <= POSITION_TOLERANCE,
        "command {:?} beside {copy:?}",
        hint.rect
    );
}

#[test]
fn 고정폭_폰트만_글은_원본처럼_흐린_색이고_스위치와_8px_떨어진다() {
    let mut scene = unconfigured_scene();
    let (output, drawing) = scene.frame(Vec::new());
    let mut failures = Vec::new();
    for (filter, name) in [
        ("editor-monospace-filter", "settings.editorFontFamily"),
        ("terminal-monospace-filter", "settings.terminalFontFamily"),
    ] {
        let row = traces(&output, filter)[0].rect;
        let text = line_in(
            &drawing,
            &scene.text("settings.fontFamilyMonospaceOnly"),
            row,
        );
        let track = track_in(&drawing, row).expect("the filter switch").rect;
        if text.painted != scene.appearance.muted
            || (track.left() - text.rect.right() - FILTER_NAME_GAP).abs() > POSITION_TOLERANCE
            || (track.center().y - text.rect.center().y).abs() > POSITION_TOLERANCE
        {
            failures.push(format!(
                "{filter}: {:?} {:?} {track:?}",
                text.rect, text.painted
            ));
        }
        let line = Rect::from_x_y_ranges(content_area(&scene).x_range(), row.y_range());
        let name = line_in(&drawing, &scene.text(name), line).rect;
        if (name.center().y - track.center().y).abs() > POSITION_TOLERANCE {
            failures.push(format!("{filter}: name {name:?} beside {track:?}"));
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}

#[test]
fn 숫자_입력은_원본_type_number처럼_위아래_화살표로_1씩_범위_안에서_바뀌고_blur에_저장한다() {
    let mut failures = Vec::new();
    for (field, stored, key, presses, expected) in [
        (Numeric::EditorFontSize, 13, egui::Key::ArrowUp, 2, 15),
        (Numeric::EditorFontSize, 13, egui::Key::ArrowDown, 3, 10),
        (Numeric::EditorTabSize, 7, egui::Key::ArrowUp, 4, 8),
        (Numeric::EditorTabSize, 2, egui::Key::ArrowDown, 4, 1),
        (Numeric::TerminalScrollback, 100, egui::Key::ArrowUp, 1, 101),
    ] {
        let mut scene = unconfigured_scene();
        match field {
            Numeric::EditorFontSize => scene.settings.editor_font_size = stored,
            Numeric::EditorTabSize => scene.settings.editor_tab_size = stored,
            _ => scene.settings.terminal_scrollback = stored,
        }
        let (output, _) = scene.frame(Vec::new());
        let input = traces(&output, field.label())[0].rect;
        scene.frame(click(input.left_center() + egui::vec2(INPUT_INSET_X, 0.0)));
        scene.frame(Vec::new());
        let (output, _) = scene.frame(key_events(key, presses));
        if !output.changes.is_empty() {
            failures.push(format!("{field:?}: saved before blur {:?}", output.changes));
        }
        let (_, drawing) = scene.frame(Vec::new());
        let shown = all_lines(&drawing)
            .into_iter()
            .find(|(_, line)| input.contains(line.rect.center()))
            .map(|(text, _)| text);
        if shown != Some(expected.to_string()) {
            failures.push(format!("{field:?} {key:?} x{presses}: shows {shown:?}"));
        }
        let changes = (0..2)
            .flat_map(|_| {
                let (output, _) = scene.frame(click(OUTSIDE));
                output.changes
            })
            .collect::<Vec<_>>();
        if changes != vec![Change::Numeric(field, expected)] {
            failures.push(format!("{field:?} {key:?} x{presses}: saves {changes:?}"));
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}

#[test]
fn 숫자_입력의_증감_버튼은_원본_webkit처럼_값_오른쪽_12px이고_누르면_1씩_바뀌며_누르고_있으면_반복한다()
 {
    let mut scene = unconfigured_scene();
    scene.settings.editor_font_size = 13;
    let field = Numeric::EditorFontSize;
    let (output, _) = scene.frame(Vec::new());
    let input = traces(&output, field.label())[0].rect;
    let button = Rect::from_min_max(
        egui::pos2(
            input.right() - INPUT_INSET_X - SPIN_BUTTON_WIDTH,
            input.top(),
        ),
        egui::pos2(input.right() - INPUT_INSET_X, input.bottom()),
    );
    let up = button.center() - egui::vec2(0.0, SPIN_BUTTON_HALF);
    let down = button.center() + egui::vec2(0.0, SPIN_BUTTON_HALF);
    let shown = |scene: &mut Scene| {
        let (output, drawing) = scene.frame(Vec::new());
        assert!(output.changes.is_empty(), "{:?}", output.changes);
        let (value, line) = all_lines(&drawing)
            .into_iter()
            .find(|(_, line)| input.contains(line.rect.center()))
            .expect("the value");
        assert!(
            (line.rect.right() - button.left()).abs() <= POSITION_TOLERANCE,
            "{:?} beside {button:?}",
            line.rect
        );
        (value, traces(&output, field.label())[0].has_focus)
    };
    assert_eq!(shown(&mut scene), ("13".into(), false));
    scene.frame(click(up));
    assert_eq!(shown(&mut scene), ("14".into(), true));
    scene.frame(click(up));
    assert_eq!(shown(&mut scene), ("15".into(), true));
    scene.frame(click(down));
    assert_eq!(shown(&mut scene), ("14".into(), true));
    let [press, _, release] = drag(up, up);
    scene.frame(press);
    let started = scene.time;
    let (first, _) = shown(&mut scene);
    assert_eq!(first, "15");
    while scene.time < started + HOLD_SECONDS {
        scene.frame(Vec::new());
    }
    scene.frame(release);
    let (repeated, _) = shown(&mut scene);
    let repeated = repeated.parse::<u32>().unwrap();
    assert!(repeated > 16, "a held button repeats: {repeated}");
    assert_eq!(shown(&mut scene).0, repeated.to_string());
}

#[test]
fn 선택된_테마_카드와_셸과_알림_위치도_원본_hover_변형처럼_포인터를_올리면_hover_색이다() {
    let mut scene = unconfigured_scene();
    let (output, drawing) = scene.frame(Vec::new());
    let content = content_area(&scene);
    let card_of = |value: &str| {
        let text = line_in(&drawing, value, content).rect;
        rect_shapes(&drawing)
            .into_iter()
            .map(|rect| rect.rect)
            .filter(|rect| rect.contains_rect(text))
            .min_by(|left, right| left.area().total_cmp(&right.area()))
            .expect("the theme card")
    };
    let position = Position::ALL
        .into_iter()
        .find(|position| position.value() == scene.settings.toast_position)
        .expect("the stored position");
    let position = node_rects(&drawing, &scene.text(position.label()))[0];
    let shell = traces(&output, "shell-profile")[1].rect;
    let active = scene.appearance.active;
    let targets = [
        ("theme", card_of("TAIDE Dark"), Some(active)),
        ("other theme", card_of("Nord"), None),
        ("shell", shell, Some(active)),
        (
            "position",
            position,
            Some(scene.appearance.accent.gamma_multiply(0.2)),
        ),
    ];
    let mut failures = Vec::new();
    for (name, rect, resting) in targets {
        scene.frame(vec![egui::Event::PointerMoved(OUTSIDE)]);
        let (_, drawing) = scene.frame(Vec::new());
        let before = row_fill(&drawing, rect);
        scene.frame(vec![egui::Event::PointerMoved(
            rect.left_center() + egui::vec2(CHECK_SIZE, 0.0),
        )]);
        let (_, drawing) = scene.frame(Vec::new());
        let after = row_fill(&drawing, rect);
        if (before, after) != (resting, Some(scene.appearance.hover)) {
            failures.push(format!("{name}: {before:?} -> {after:?} at {rect:?}"));
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}

#[test]
fn 테마_묶음은_원본_gap_4로_떨어지고_묶음_제목은_font_medium이다() {
    let mut scene = unconfigured_scene();
    let medium = egui::FontFamily::Name(crate::font_families::MEDIUM_FAMILY.into());
    let (_, drawing) = scene.frame(Vec::new());
    let content = content_area(&scene);
    let mut failures = Vec::new();
    for (title, above) in [
        ("settings.bundledThemesSection", "TAIDE Dark"),
        ("themeEditor.customThemes", "Nord"),
    ] {
        let title = line_in(&drawing, &scene.text(title), content);
        let above = line_in(&drawing, above, content).rect;
        let card = rect_shapes(&drawing)
            .into_iter()
            .map(|rect| rect.rect)
            .filter(|rect| rect.contains_rect(above))
            .min_by(|left, right| left.area().total_cmp(&right.area()))
            .expect("the theme card");
        if title.format.font_id.family != medium
            || (title.rect.top() - card.bottom() - THEME_GROUP_GAP).abs() > POSITION_TOLERANCE
        {
            failures.push(format!(
                "{:?} {:?} below {card:?}",
                title.rect, title.format.font_id
            ));
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}

#[test]
fn 단축키_편집_버튼은_원본_flex_col의_자식처럼_카드_안쪽_폭을_채운다() {
    let mut scene = unconfigured_scene();
    let (output, _) = scene.frame(Vec::new());
    let button = traces(&output, "settings.keymapOpenEditor")[0].rect;
    let row = traces(&output, "settings.terminalCursorBlink")[0].rect;
    assert_eq!(button.x_range(), row.x_range());
}

#[test]
fn 알림_위치_이름과_격자_테마_폴더와_만들기_버튼은_원본_gap_2로_떨어진다() {
    let mut scene = unconfigured_scene();
    let (output, drawing) = scene.frame(Vec::new());
    let name = line_in(
        &drawing,
        &scene.text("settings.toastPosition"),
        content_area(&scene),
    )
    .rect;
    let grid = node_rects(&drawing, &scene.text(Position::ALL[0].label()))[0];
    let folder = traces(&output, "themes-folder")[0].rect;
    let create = traces(&output, "create-theme")[0].rect;
    let gaps = [grid.top() - name.bottom(), create.left() - folder.right()];
    assert!(
        gaps.iter()
            .all(|gap| (gap - GAP_2).abs() <= POSITION_TOLERANCE),
        "{gaps:?}"
    );
}

#[test]
fn 언어_목록은_원본_popover처럼_커지며_나타나고_작아지며_사라지고_동작_줄이기에서는_바로_바뀐다() {
    const LANGUAGE: &str = "settings.languageSelectPlaceholder";
    let popover = |scene: &Scene, drawing: &egui::FullOutput| {
        rect_shapes(drawing)
            .into_iter()
            .find(|rect| {
                rect.corner_radius == egui::CornerRadius::same(ORIGINAL_POPOVER_RADIUS)
                    && rect.fill.a() > 0
                    && rect.fill
                        == scene
                            .appearance
                            .tokens
                            .popover
                            .gamma_multiply(f32::from(rect.fill.a()) / 255.0)
                    && rect.stroke.width == ORIGINAL_BORDER_WIDTH
                    && rect.rect.height() > ORIGINAL_COMMAND_ITEM_HEIGHT * 2.0
            })
            .map(|rect| rect.fill.a())
    };
    for is_reduced in [false, true] {
        let mut scene = unconfigured_scene();
        crate::css_motion::set_reduced_motion(&scene.context, is_reduced);
        let (_, drawing) = scene.frame(Vec::new());
        let trigger = node_rects(&drawing, &scene.text(LANGUAGE))[0];
        let sample = |output: &Output| {
            output
                .popup_traces
                .iter()
                .find(|popup| popup.field == LANGUAGE)
                .map(|popup| (popup.open, popup.opacity, popup.scale))
        };
        scene.frame(click(trigger.center()));
        let (output, _) = scene.frame(Vec::new());
        let opening = sample(&output).expect("an open list");
        let (output, drawing) = settle(&mut scene);
        assert_eq!(sample(&output), Some((true, 1.0, 1.0)));
        assert_eq!(popover(&scene, &drawing), Some(u8::MAX));
        scene.frame(key(egui::Key::Escape));
        let (output, _) = scene.frame(Vec::new());
        let closing = sample(&output);
        if is_reduced {
            assert_eq!((opening, closing), ((true, 1.0, 1.0), None));
        } else {
            assert!(
                opening.1 > 0.0 && opening.1 < 1.0 && opening.2 > 0.95 && opening.2 < 1.0,
                "{opening:?}"
            );
            let closing = closing.expect("the closing list");
            assert!(
                !closing.0 && closing.1 < 1.0 && closing.2 < 1.0,
                "{closing:?}"
            );
        }
        let (output, drawing) = settle(&mut scene);
        assert_eq!(sample(&output), None);
        assert_eq!(popover(&scene, &drawing), None);
    }
}

#[test]
fn 언어_목록의_화살표는_원본_command처럼_처음과_끝에서_멈춘다() {
    let state_locales = |scene: &Scene| {
        let state = AppState::new(AppPaths::new(scene.directory.clone()));
        taide_runtime::locale_actions::locale_list(&state)
            .unwrap()
            .into_iter()
            .map(|locale| locale.id)
            .collect::<Vec<_>>()
    };
    let locales = state_locales(&unconfigured_scene());
    let mut chosen = Vec::new();
    for (key_pressed, presses) in [
        (egui::Key::ArrowUp, 1),
        (egui::Key::ArrowDown, locales.len() + 3),
    ] {
        let mut scene = unconfigured_scene();
        let (_, drawing) = scene.frame(Vec::new());
        let trigger = node_rects(&drawing, &scene.text("settings.languageSelectPlaceholder"))[0];
        scene.frame(click(trigger.center()));
        settle(&mut scene);
        for _ in 0..presses {
            scene.frame(key(key_pressed));
        }
        chosen.extend(scene.frame(key(egui::Key::Enter)).0.changes);
    }
    assert_eq!(
        chosen,
        vec![
            Change::Language("system".into()),
            Change::Language(locales.last().unwrap().clone()),
        ]
    );
}

#[test]
fn 설정_화면과_고르기_목록의_위아래_끝은_원본처럼_흐려지지_않는다() {
    let mut scene = unconfigured_scene();
    crate::presentation::disable_scroll_fade(&scene.context);
    scene.screen.y = TOC_SCREEN_HEIGHT;
    let screen = Rect::from_min_size(egui::Pos2::ZERO, scene.screen);
    settle(&mut scene);
    scene.frame(vec![
        egui::Event::PointerMoved(screen.center()),
        egui::Event::MouseWheel {
            unit: egui::MouseWheelUnit::Point,
            delta: egui::vec2(0.0, WHEEL_DELTA),
            phase: egui::TouchPhase::Move,
            modifiers: egui::Modifiers::NONE,
        },
    ]);
    let (output, drawing) = settle(&mut scene);
    let offset = output.scroll.expect("the settings scroll area").1;
    assert!(offset.y > 0.0, "{offset:?}");
    assert!(!paint_probe::has_edge_fade(&drawing, screen));
    let mut scene = unconfigured_scene();
    crate::presentation::disable_scroll_fade(&scene.context);
    let (output, _) = scene.frame(Vec::new());
    let trigger = traces(&output, "settings.editorFontFamily")[0].rect;
    scene.frame(click(trigger.center()));
    let (_, drawing) = settle(&mut scene);
    let list = Rect::from_min_size(
        trigger.left_bottom(),
        egui::vec2(trigger.width(), POPOVER_LIST_HEIGHT),
    );
    assert!(!paint_probe::has_edge_fade(&drawing, list));
}

#[test]
fn 여는_중에_다시_눌러_닫은_고르기는_초점을_버튼에_두어_화살표로_다시_열린다() {
    const LANGUAGE: &str = "settings.languageSelectPlaceholder";
    let mut scene = unconfigured_scene();
    let (output, _) = scene.frame(Vec::new());
    let trigger = traces(&output, LANGUAGE)[0];
    let (id, position) = (trigger.id, trigger.rect.center());
    scene.frame(click(position));
    scene.frame(click(position));
    let is_open = |scene: &Scene| scene.views.inspection()[&scene.owner].language.is_open();
    assert!(!is_open(&scene));
    assert_eq!(focused(&scene), Some(id));
    scene.frame(key(egui::Key::ArrowDown));
    assert!(is_open(&scene));
    scene.frame(Vec::new());
    scene.frame(key(egui::Key::ArrowDown));
    let (output, _) = scene.frame(key(egui::Key::Enter));
    assert_eq!(output.changes, vec![Change::Language("en".into())]);
}

#[test]
fn 닫히는_중에_다시_누른_고르기는_원본_popover처럼_다시_열리고_목록이_초점을_받는다() {
    let option = Selection::Whitespace(Settings::default().editor_render_whitespace).label();
    for (field, is_name_pressed) in [
        ("settings.editorFontFamily", false),
        (option, false),
        (option, true),
    ] {
        let mut scene = unconfigured_scene();
        let (output, drawing) = scene.frame(Vec::new());
        let trigger = traces(&output, field)[0];
        let (id, rect) = (trigger.id, trigger.rect);
        let sample = |output: &Output| {
            output
                .popup_traces
                .iter()
                .find(|popup| popup.field == field)
                .map(|popup| (popup.open, popup.active))
        };
        scene.frame(click(rect.center()));
        assert_eq!(sample(&settle(&mut scene).0), Some((true, false)));
        let (output, _) = scene.frame(click(rect.center()));
        assert_eq!(sample(&output), Some((false, true)));
        let target = if is_name_pressed {
            let row = Rect::from_x_y_ranges(content_area(&scene).x_range(), rect.y_range());
            line_in(&drawing, &scene.text(field), row).rect
        } else {
            rect
        };
        scene.frame(click(target.center()));
        let (output, _) = settle(&mut scene);
        assert_eq!(
            sample(&output),
            Some((true, false)),
            "{field}, name pressed: {is_name_pressed}"
        );
        let focus = focused(&scene);
        assert!(
            focus.is_some() && focus != Some(id),
            "{field}, name pressed: {is_name_pressed}, focus {focus:?}"
        );
    }
}

#[test]
fn 실험적_표시는_접근성_트리에도_글로_남는다() {
    let mut scene = unconfigured_scene();
    let (_, drawing) = scene.frame(Vec::new());
    let label = scene.text("settings.lspExperimental");
    let painted = line_in(&drawing, &label, content_area(&scene)).rect;
    let update = drawing.platform_output.accesskit_update.as_ref().unwrap();
    let node = update
        .nodes
        .iter()
        .map(|(_, node)| node)
        .find(|node| {
            node.role() == egui::accesskit::Role::Label && node.value() == Some(label.as_str())
        })
        .expect("the experimental badge node");
    let bounds = node.bounds().expect("the bounds of the badge");
    let center = painted.center();
    assert!((bounds.x0..=bounds.x1).contains(&f64::from(center.x)));
    assert!((bounds.y0..=bounds.y1).contains(&f64::from(center.y)));
}

#[test]
fn 체크와_고르기_화살표는_원본_lucide_check와_chevron_down을_16px로_그린다() {
    let mut scene = unconfigured_scene();
    let (_, drawing) = scene.frame(Vec::new());
    let checks = lucide_icons_of(&drawing, &scene.context, Lucide::Check);
    let chevrons = lucide_icons_of(&drawing, &scene.context, Lucide::ChevronDown);
    let is_expected = |(rect, tint): &(Rect, Color32), color: Color32| {
        (rect.size() - egui::Vec2::splat(CHECK_SIZE)).length() <= POSITION_TOLERANCE
            && *tint == color
    };
    assert_eq!(checks.len(), 2, "the active theme and shell: {checks:?}");
    assert!(
        checks
            .iter()
            .all(|check| is_expected(check, scene.appearance.accent)),
        "{checks:?}"
    );
    assert_eq!(chevrons.len(), 8, "every picker trigger: {chevrons:?}");
    assert!(
        chevrons
            .iter()
            .all(|chevron| is_expected(chevron, scene.appearance.muted)),
        "{chevrons:?}"
    );
}

#[test]
fn 줄어든_이름에_포인터를_올려도_원본처럼_도움말이_뜨지_않는다() {
    const TINY_SCREEN_WIDTH: f32 = 480.0;
    const HOVER_FRAMES: usize = 30;
    let mut scene = unconfigured_scene();
    scene.screen.x = TINY_SCREEN_WIDTH;
    let (_, drawing) = settle(&mut scene);
    let screen = Rect::from_min_size(egui::Pos2::ZERO, scene.screen);
    let elided = paint_probe::texts(&drawing)
        .into_iter()
        .filter(|text| text.is_elided && screen.contains_rect(text.rect))
        .collect::<Vec<_>>();
    assert!(!elided.is_empty());
    let mut shown = Vec::new();
    for text in elided {
        let count = |drawing: &egui::FullOutput| {
            paint_probe::texts(drawing)
                .iter()
                .filter(|other| other.value == text.value)
                .count()
        };
        let resting = count(&drawing);
        scene.frame(vec![egui::Event::PointerMoved(text.rect.center())]);
        let mut hovered = scene.frame(Vec::new()).1;
        for _ in 0..HOVER_FRAMES {
            hovered = scene.frame(Vec::new()).1;
        }
        if count(&hovered) > resting {
            shown.push(text.value.clone());
        }
        scene.frame(vec![egui::Event::PointerGone]);
    }
    assert!(shown.is_empty(), "{shown:?}");
}

#[path = "settings-narrow-tests.rs"]
mod narrow;
