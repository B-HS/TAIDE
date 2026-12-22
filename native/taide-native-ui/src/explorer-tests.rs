use std::collections::HashMap;

use egui::{self, Color32, Event, Id, Modifiers, PointerButton, Rect, pos2, vec2};
use taide_model::ids::{ProjectId, ShellSlotId};
use taide_model::locale::ResolvedLocale;
use taide_model::paths::AppPaths;
use taide_model::tree::{TreeEntryKind, TreeRow, TreeRowPage};

use super::{Action, Appearance, Explorer, Output, RowIcons};
use crate::explorer_git_decorations::Decoration;
use crate::icons::glyphs::Icons;

const SCREEN_WIDTH: f32 = 320.0;
const SCREEN_HEIGHT: f32 = 240.0;
const ROOT: &str = "/synthetic/root";
const DOT_RADIUS: f32 = 3.0;

fn locale() -> ResolvedLocale {
    ResolvedLocale {
        id: "en".into(),
        name: "English".into(),
        warnings: Vec::new(),
        messages: serde_json::from_str(include_str!(
            "../../../crates/taide-locale/resources/locales/en.json"
        ))
        .unwrap(),
    }
}

fn appearance() -> Appearance {
    let state = taide_runtime::AppState::new(AppPaths::new(
        std::env::temp_dir().join(format!("taide-explorer-rows-{}", ProjectId::new())),
    ));
    let theme =
        taide_runtime::theme_actions::theme_get(&state, "vscode-dark-modern".into()).unwrap();
    Appearance::new(&theme).unwrap()
}

fn row(name: &str, kind: TreeEntryKind, depth: u32) -> TreeRow {
    let path = match depth {
        0 => format!("{ROOT}/{name}"),
        _ => format!("{ROOT}/src/{name}"),
    };
    TreeRow {
        path,
        name: name.into(),
        kind,
        depth,
        expanded: kind == TreeEntryKind::Directory,
        has_children: kind == TreeEntryKind::Directory,
    }
}

fn page(rows: Vec<TreeRow>) -> TreeRowPage {
    TreeRowPage {
        total: rows.len() as u32,
        rows,
    }
}

struct Frame {
    output: Output,
    full: egui::FullOutput,
}

fn draw(
    context: &egui::Context,
    explorer: &mut Explorer,
    (project, mount): (&ProjectId, &ShellSlotId),
    page: &TreeRowPage,
    (appearance, decorations): (&Appearance, Option<&HashMap<String, Decoration>>),
    events: Vec<Event>,
) -> Frame {
    let mut glyphs = Icons::new().unwrap();
    let mut output = None;
    let mut full = context.run_ui(
        egui::RawInput {
            screen_rect: Some(Rect::from_min_size(
                pos2(0.0, 0.0),
                vec2(SCREEN_WIDTH, SCREEN_HEIGHT),
            )),
            events,
            ..Default::default()
        },
        |ui| {
            output = Some(explorer.show_with_icons(
                ui,
                project,
                mount,
                page,
                &locale(),
                RowIcons {
                    glyphs: &mut glyphs,
                    appearance,
                    decorations,
                },
            ));
        },
    );
    full.textures_delta.clear();
    Frame {
        output: output.unwrap(),
        full,
    }
}

fn row_fill(frame: &Frame, path: &str) -> Option<Color32> {
    let rect = frame.output.rows[path].rect;
    frame
        .full
        .shapes
        .iter()
        .find_map(|clipped| match &clipped.shape {
            egui::Shape::Rect(shape) if shape.rect == rect => Some(shape.fill),
            _ => None,
        })
}

fn texts(frame: &Frame) -> Vec<(String, Color32, Rect)> {
    frame
        .full
        .shapes
        .iter()
        .filter_map(|clipped| match &clipped.shape {
            egui::Shape::Text(shape) => Some((
                shape.galley.text().to_owned(),
                shape
                    .override_text_color
                    .or_else(|| shape.galley.job.sections.first().map(|s| s.format.color))
                    .unwrap_or(shape.fallback_color),
                shape.visual_bounding_rect(),
            )),
            _ => None,
        })
        .collect()
}

#[test]
fn 행_바탕은_hover_primary_focus_선택_순서로_탐색기_토큰을_칠한다() {
    let appearance = appearance();
    let project = ProjectId::new();
    let mount = ShellSlotId::new();
    let page = page(vec![
        row("a.rs", TreeEntryKind::File, 0),
        row("b.rs", TreeEntryKind::File, 0),
        row("c.rs", TreeEntryKind::File, 0),
    ]);
    let (a, b, c) = (&page.rows[0].path, &page.rows[1].path, &page.rows[2].path);
    let mut explorer = Explorer::default();
    explorer.select_only(Some(a.clone()));
    explorer.select_row(&page.rows[1], &page.rows, Modifiers::COMMAND);
    assert_eq!(explorer.selected.as_ref(), Some(b));
    let context = egui::Context::default();
    let tree = Id::new(("native-tree-focus", &project));
    let inputs = (&project, &mount);
    let colors = (&appearance, None);
    draw(&context, &mut explorer, inputs, &page, colors, Vec::new());
    context.memory_mut(|memory| memory.request_focus(tree));
    let focused = draw(&context, &mut explorer, inputs, &page, colors, Vec::new());
    assert_eq!(row_fill(&focused, b), Some(appearance.item_selected));
    assert_eq!(row_fill(&focused, a), Some(appearance.item_focused));
    assert_eq!(row_fill(&focused, c), None);

    context.memory_mut(|memory| memory.surrender_focus(tree));
    let blurred = draw(&context, &mut explorer, inputs, &page, colors, Vec::new());
    assert_eq!(row_fill(&blurred, b), Some(appearance.item_focused));
    assert_eq!(row_fill(&blurred, a), Some(appearance.item_focused));

    context.memory_mut(|memory| memory.request_focus(tree));
    let hover = blurred.output.rows[b].rect.center();
    draw(
        &context,
        &mut explorer,
        inputs,
        &page,
        colors,
        vec![Event::PointerMoved(hover)],
    );
    let hovered = draw(
        &context,
        &mut explorer,
        inputs,
        &page,
        colors,
        vec![Event::PointerMoved(hover)],
    );
    assert_eq!(row_fill(&hovered, b), Some(appearance.item_hover));
    assert_eq!(row_fill(&hovered, a), Some(appearance.item_focused));
    assert_ne!(appearance.item_hover, appearance.item_selected);
    assert_ne!(appearance.item_selected, appearance.item_focused);
}

#[test]
fn git_데코레이션은_이름_chevron_색과_배지와_디렉터리_점과_접근성_설명을_그린다() {
    let appearance = appearance();
    let project = ProjectId::new();
    let mount = ShellSlotId::new();
    let page = page(vec![
        row("src", TreeEntryKind::Directory, 0),
        row("new.rs", TreeEntryKind::File, 1),
        row("other.rs", TreeEntryKind::File, 0),
    ]);
    let (src, new, other) = (&page.rows[0].path, &page.rows[1].path, &page.rows[2].path);
    let decorations = HashMap::from([
        (src.clone(), Decoration::Untracked),
        (new.clone(), Decoration::Untracked),
        (other.clone(), Decoration::Modified),
    ]);
    let untracked = appearance.git_color(Decoration::Untracked);
    let modified = appearance.git_color(Decoration::Modified);
    let context = egui::Context::default();
    context.enable_accesskit();
    let mut explorer = Explorer::default();
    let inputs = (&project, &mount);
    draw(
        &context,
        &mut explorer,
        inputs,
        &page,
        (&appearance, Some(&decorations)),
        Vec::new(),
    );
    let frame = draw(
        &context,
        &mut explorer,
        inputs,
        &page,
        (&appearance, Some(&decorations)),
        Vec::new(),
    );
    let texts = texts(&frame);
    let text = |name: &str, within: Rect| {
        texts
            .iter()
            .find(|(text, _, rect)| text == name && within.intersects(*rect))
            .cloned()
            .unwrap_or_else(|| panic!("{name}: {texts:?}"))
    };
    let new_row = frame.output.rows[new].rect;
    let (_, new_color, new_name) = text("new.rs", new_row);
    let (_, badge_color, badge) = text("U", new_row);
    assert_eq!(new_color, untracked);
    assert_eq!(badge_color, untracked);
    assert!(new_name.right() <= badge.left(), "{new_name:?} {badge:?}");
    assert!(badge.right() <= new_row.right() - super::ROW_RIGHT_PADDING + 1.0);
    let other_row = frame.output.rows[other].rect;
    assert_eq!(text("other.rs", other_row).1, modified);
    assert_eq!(text("M", other_row).1, modified);
    let src_row = frame.output.rows[src].rect;
    assert_eq!(text("src", src_row).1, untracked);
    assert!(frame.full.shapes.iter().any(|clipped| matches!(
        &clipped.shape,
        egui::Shape::Circle(circle)
            if circle.radius == DOT_RADIUS && circle.fill == untracked && src_row.contains(circle.center)
    )));
    assert!(
        !texts
            .iter()
            .any(|(text, _, rect)| text == "U" && src_row.intersects(*rect))
    );
    let update = frame.full.platform_output.accesskit_update.unwrap();
    let described = |name: &str| {
        update.nodes.iter().find_map(|(_, node)| {
            (node.label() == Some(name)).then(|| node.description().map(str::to_owned))
        })
    };
    assert_eq!(described("new.rs"), Some(Some("untracked".into())));
    assert_eq!(described("other.rs"), Some(Some("modified".into())));

    let plain = draw(
        &context,
        &mut explorer,
        inputs,
        &page,
        (&appearance, None),
        Vec::new(),
    );
    let texts_without = self::texts(&plain);
    assert!(
        !texts_without
            .iter()
            .any(|(text, _, _)| text == "U" || text == "M")
    );
    assert!(
        texts_without
            .iter()
            .any(|(text, color, _)| text == "new.rs" && *color != untracked)
    );
}

const MENU_LABEL_TOLERANCE: f32 = 0.01;
const MENU_SETTLE_FRAMES: usize = 20;

fn secondary_click(point: egui::Pos2) -> Vec<Event> {
    [true, false]
        .into_iter()
        .map(|pressed| Event::PointerButton {
            pos: point,
            button: PointerButton::Secondary,
            pressed,
            modifiers: Modifiers::NONE,
        })
        .fold(vec![Event::PointerMoved(point)], |mut events, event| {
            events.push(event);
            events
        })
}

#[test]
fn 행과_빈_영역_우클릭_메뉴_항목은_아이콘_없이_항목_왼쪽_여백에서_글자를_시작한다() {
    let appearance = appearance();
    let project = ProjectId::new();
    let mount = ShellSlotId::new();
    let page = page(vec![
        row("a.rs", TreeEntryKind::File, 0),
        row("b.html", TreeEntryKind::File, 0),
    ]);
    let inputs = (&project, &mount);
    let colors = (&appearance, None);
    let context = egui::Context::default();
    let mut explorer = Explorer::default();
    let shown = draw(&context, &mut explorer, inputs, &page, colors, Vec::new());
    let targets = [
        ("row", shown.output.rows[&page.rows[1].path].rect.center()),
        ("blank", shown.output.blank.as_ref().unwrap().rect.center()),
    ];
    for (place, point) in targets {
        draw(
            &context,
            &mut explorer,
            inputs,
            &page,
            colors,
            secondary_click(point),
        );
        for _ in 0..MENU_SETTLE_FRAMES {
            draw(&context, &mut explorer, inputs, &page, colors, Vec::new());
        }
        let menu = draw(&context, &mut explorer, inputs, &page, colors, Vec::new());
        let screen = Rect::from_min_size(pos2(0.0, 0.0), vec2(SCREEN_WIDTH, SCREEN_HEIGHT));
        let shown = menu
            .output
            .menu
            .iter()
            .filter(|(_, item)| screen.contains_rect(item.rect))
            .collect::<Vec<_>>();
        assert!(
            shown.len() > 1,
            "{place}: the menu did not open at {point:?}: {:?}",
            menu.output
                .menu
                .iter()
                .map(|(key, item)| (*key, item.rect))
                .collect::<Vec<_>>()
        );
        for (key, item) in shown {
            let label_left = menu
                .full
                .shapes
                .iter()
                .filter_map(|clipped| match &clipped.shape {
                    egui::Shape::Text(text) if item.rect.contains(text.pos) => Some(text.pos.x),
                    _ => None,
                })
                .fold(f32::INFINITY, f32::min);
            assert!(
                (label_left - (item.rect.left() + crate::ui_menu::ITEM_PADDING.x)).abs()
                    <= MENU_LABEL_TOLERANCE,
                "{place} {key}: the label starts at {label_left} in {:?}",
                item.rect
            );
            let before_label =
                Rect::from_x_y_ranges(item.rect.left()..=label_left, item.rect.y_range());
            let icons = menu
                .full
                .shapes
                .iter()
                .filter_map(|clipped| match &clipped.shape {
                    egui::Shape::Mesh(mesh) => Some(mesh.calc_bounds()),
                    _ => None,
                })
                .filter(|bounds| {
                    before_label
                        .expand(MENU_LABEL_TOLERANCE)
                        .contains_rect(*bounds)
                })
                .collect::<Vec<_>>();
            assert!(
                icons.is_empty(),
                "{place} {key}: icons {icons:?} are painted before the label in {before_label:?}"
            );
        }
        draw(
            &context,
            &mut explorer,
            inputs,
            &page,
            colors,
            vec![Event::Key {
                key: egui::Key::Escape,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: Modifiers::NONE,
            }],
        );
        let closed = draw(&context, &mut explorer, inputs, &page, colors, Vec::new());
        assert!(
            closed.output.menu.is_empty(),
            "{place}: escape kept the menu"
        );
    }
}

fn click_events(point: egui::Pos2) -> Vec<Event> {
    [true, false]
        .into_iter()
        .map(|pressed| Event::PointerButton {
            pos: point,
            button: PointerButton::Primary,
            pressed,
            modifiers: Modifiers::NONE,
        })
        .fold(vec![Event::PointerMoved(point)], |mut events, event| {
            events.push(event);
            events
        })
}

fn assert_row_clicks_open_or_toggle_without_text_selection(app_context: fn() -> egui::Context) {
    let appearance = appearance();
    let project = ProjectId::new();
    let mount = ShellSlotId::new();
    let page = page(vec![
        row("src", TreeEntryKind::Directory, 0),
        row("main.rs", TreeEntryKind::File, 0),
    ]);
    let inputs = (&project, &mount);
    let decorated = HashMap::from([
        (page.rows[0].path.clone(), Decoration::Untracked),
        (page.rows[1].path.clone(), Decoration::Modified),
    ]);
    let expected = |row: &TreeRow| match row.kind {
        TreeEntryKind::Directory => Action::Toggle(row.path.clone()),
        TreeEntryKind::File => Action::Open {
            path: row.path.clone(),
            preview: false,
        },
    };
    let mut missed = Vec::new();
    for (row, decorations) in page
        .rows
        .iter()
        .flat_map(|row| [(row, None), (row, Some(&decorated))])
    {
        let colors = (&appearance, decorations);
        let laid_out = draw(
            &app_context(),
            &mut Explorer::default(),
            inputs,
            &page,
            colors,
            Vec::new(),
        );
        let row_rect = laid_out.output.rows[&row.path].rect;
        let icon = laid_out.output.icons[&row.path];
        let (_, _, name) = texts(&laid_out)
            .into_iter()
            .find(|(text, _, rect)| text == &row.name && row_rect.intersects(*rect))
            .unwrap_or_else(|| panic!("{}", row.name));
        let mut targets = vec![("name", name.center()), ("icon", icon.rect.center())];
        targets.extend(icon.chevron.map(|(rect, _)| ("chevron", rect.center())));
        for (target, point) in targets {
            let context = app_context();
            let mut explorer = Explorer::default();
            draw(&context, &mut explorer, inputs, &page, colors, Vec::new());
            let clicked = draw(
                &context,
                &mut explorer,
                inputs,
                &page,
                colors,
                click_events(point),
            );
            let has_text_selection = context.with_plugin(
                |selection: &mut egui::text_selection::LabelSelectionState| {
                    selection.has_selection()
                },
            );
            if clicked.output.actions != [expected(row)]
                || explorer.selected.as_ref() != Some(&row.path)
                || has_text_selection != Some(false)
            {
                missed.push(format!(
                    "{} {target} git={}: {:?} {:?} {has_text_selection:?}",
                    row.name,
                    decorations.is_some(),
                    clicked.output.actions,
                    explorer.selected
                ));
            }
        }
    }
    assert!(missed.is_empty(), "{missed:#?}");
}

#[test]
fn 행의_이름_글자_아이콘_chevron_위_클릭은_글자를_고르지_않고_파일을_열거나_폴더를_토글한다() {
    assert_row_clicks_open_or_toggle_without_text_selection(|| {
        let context = egui::Context::default();
        crate::presentation::disable_label_text_selection(&context);
        context
    });
}

#[test]
fn 전역_label_선택을_끄지_않은_원격_context에서도_행의_이름_글자_아이콘_chevron_위_클릭은_글자를_고르지_않고_파일을_열거나_폴더를_토글한다()
 {
    assert_row_clicks_open_or_toggle_without_text_selection(egui::Context::default);
}

const ORIGINAL_HEADER_PADDING_X: f32 = 8.0;
const ORIGINAL_HEADER_HEIGHT: f32 = 32.0;
const ORIGINAL_TRACKING_WIDE_EM: f32 = 0.025;
const ORIGINAL_BORDER_WIDTH: f32 = 1.0;
const RETINA_PIXELS_PER_POINT: f32 = 2.0;
const HEADER_TOLERANCE: f32 = 0.5;
const SHORT_PROJECT_NAME: &str = "alpha";
const LONG_PROJECT_NAME: &str =
    "a synthetic project name that is far too long for the explorer header";
const HEADER_BORDER_THEME: &str = "catppuccin-mocha";

fn header_caption(frame: &Frame, caption: &str) -> Option<(bool, Rect, egui::text::TextFormat)> {
    frame
        .full
        .shapes
        .iter()
        .find_map(|clipped| match &clipped.shape {
            egui::Shape::Text(shape) if shape.galley.job.text == caption => Some((
                shape.galley.elided,
                shape.galley.rect.translate(shape.pos.to_vec2()),
                shape.galley.job.sections.first()?.format.clone(),
            )),
            _ => None,
        })
}

fn header_border_rows(frame: &Frame, pixels_per_point: f32) -> Vec<(Color32, egui::Rangef)> {
    frame
        .full
        .shapes
        .iter()
        .filter_map(|clipped| match &clipped.shape {
            egui::Shape::LineSegment { points, stroke }
                if points[0].y == points[1].y
                    && (points[0].y - ORIGINAL_HEADER_HEIGHT).abs() <= 1.0
                    && points[0].x.min(points[1].x) <= HEADER_TOLERANCE
                    && points[0].x.max(points[1].x) >= SCREEN_WIDTH - HEADER_TOLERANCE =>
            {
                let mut center = points[0].y;
                stroke.round_center_to_pixel(pixels_per_point, &mut center);
                Some((
                    stroke.color,
                    egui::Rangef::new(center - stroke.width / 2.0, center + stroke.width / 2.0),
                ))
            }
            _ => None,
        })
        .collect()
}

#[test]
fn 탐색기_머리_제목은_원본_px_2_font_medium_tracking_wide처럼_패널_왼쪽_8px에서_시작하고_하단선은_h_8_안_마지막_1px에_tab_border로_그린다()
 {
    let state = taide_runtime::AppState::new(AppPaths::new(
        std::env::temp_dir().join(format!("taide-explorer-header-{}", ProjectId::new())),
    ));
    let theme =
        taide_runtime::theme_actions::theme_get(&state, HEADER_BORDER_THEME.into()).unwrap();
    let appearance = Appearance::new(&theme).unwrap();
    let tab_border = crate::presentation::shell_colors(&theme)
        .unwrap()
        .tab_border;
    let app_border = crate::presentation::color(&theme, "app.border").unwrap();
    assert_ne!(
        tab_border, app_border,
        "{HEADER_BORDER_THEME} tells the tokens apart"
    );
    let project = ProjectId::new();
    let mount = ShellSlotId::new();
    let page = page(vec![row("a.rs", TreeEntryKind::File, 0)]);
    let context = egui::Context::default();
    let medium = egui::FontFamily::Name(crate::font_families::MEDIUM_FAMILY.into());
    let mut fonts = egui::FontDefinitions::default();
    let proportional = fonts.families[&egui::FontFamily::Proportional].clone();
    fonts.families.insert(medium.clone(), proportional);
    context.set_fonts(fonts);
    let mut failures = Vec::new();
    for name in [SHORT_PROJECT_NAME, LONG_PROJECT_NAME] {
        let mut explorer = Explorer {
            title: Some(name.into()),
            ..Explorer::default()
        };
        let inputs = (&project, &mount);
        draw(
            &context,
            &mut explorer,
            inputs,
            &page,
            (&appearance, None),
            Vec::new(),
        );
        let frame = draw(
            &context,
            &mut explorer,
            inputs,
            &page,
            (&appearance, None),
            Vec::new(),
        );
        let caption = name.to_uppercase();
        let Some((elided, text, format)) = header_caption(&frame, &caption) else {
            failures.push(format!("{name}: no header caption"));
            continue;
        };
        if (text.left() - ORIGINAL_HEADER_PADDING_X).abs() > HEADER_TOLERANCE {
            failures.push(format!("{name}: caption {text:?} does not start at px-2"));
        }
        if (text.center().y - ORIGINAL_HEADER_HEIGHT / 2.0).abs() > HEADER_TOLERANCE {
            failures.push(format!("{name}: caption {text:?} is not centered in h-8"));
        }
        if format.font_id.family != medium {
            failures.push(format!("{name}: family {:?}", format.font_id.family));
        }
        let tracking = format.font_id.size * ORIGINAL_TRACKING_WIDE_EM;
        if (format.extra_letter_spacing - tracking).abs() > f32::EPSILON {
            failures.push(format!(
                "{name}: letter spacing {} instead of {tracking}",
                format.extra_letter_spacing
            ));
        }
        let toolbar_left = frame
            .output
            .toolbar
            .values()
            .map(|response| response.rect.left())
            .fold(f32::INFINITY, f32::min);
        if text.right() > toolbar_left {
            failures.push(format!(
                "{name}: caption {text:?} runs under the toolbar at {toolbar_left}"
            ));
        }
        if (name == LONG_PROJECT_NAME) != elided {
            failures.push(format!("{name}: elided {elided}"));
        }
        let inside = egui::Rangef::new(
            ORIGINAL_HEADER_HEIGHT - ORIGINAL_BORDER_WIDTH,
            ORIGINAL_HEADER_HEIGHT,
        );
        for pixels_per_point in [1.0, RETINA_PIXELS_PER_POINT] {
            let rows = header_border_rows(&frame, pixels_per_point);
            if rows != [(tab_border, inside)] {
                failures.push(format!("{name} ppp={pixels_per_point}: border {rows:?}"));
            }
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}

const MISSING_SCREENS: [egui::Vec2; 2] = [vec2(320.0, 520.0), vec2(220.0, 200.0)];

#[test]
fn root_누락_안내는_원본_explorer_panel처럼_머리_아래_본문의_가로세로_가운데에_묶음을_둔다() {
    let context = egui::Context::default();
    context.enable_accesskit();
    let appearance = appearance();
    let project = ProjectId::new();
    let mut failures = Vec::new();
    for screen in MISSING_SCREENS {
        let mut explorer = Explorer::default();
        let mut glyphs = Icons::new().unwrap();
        let mut full = egui::FullOutput::default();
        for _ in 0..2 {
            full = context.run_ui(
                egui::RawInput {
                    screen_rect: Some(Rect::from_min_size(pos2(0.0, 0.0), screen)),
                    ..Default::default()
                },
                |ui| {
                    explorer.show_missing(
                        ui,
                        &project,
                        Some(ROOT),
                        &locale(),
                        RowIcons {
                            glyphs: &mut glyphs,
                            appearance: &appearance,
                            decorations: None,
                        },
                    );
                },
            );
            full.textures_delta.clear();
        }
        let body = Rect::from_min_max(pos2(0.0, ORIGINAL_HEADER_HEIGHT), screen.to_pos2());
        failures.extend(
            crate::button_audit::empty_state_findings(&full, body)
                .into_iter()
                .map(|finding| format!("{screen:?}: {finding}")),
        );
    }
    assert!(failures.is_empty(), "{failures:#?}");
}

const ORIGINAL_TOOLBAR_BUTTON_SIZE: f32 = 24.0;
const ORIGINAL_TOOLBAR_GAP: f32 = 2.0;
const SWEEP_ROWS: usize = 3;

#[test]
fn 탐색기_도구_줄_버튼과_트리_행은_원본_h_8_items_center와_gap_0_5처럼_머리_세로_가운데에_같은_24px_버튼을_2px_간격으로_두고_행_내용을_행_세로_가운데에_둔다()
 {
    let context = egui::Context::default();
    context.enable_accesskit();
    let appearance = appearance();
    let project = ProjectId::new();
    let mount = ShellSlotId::new();
    let page = page(vec![
        row("src", TreeEntryKind::Directory, 0),
        row("src/main.rs", TreeEntryKind::File, 1),
        row("README.md", TreeEntryKind::File, 0),
    ]);
    let mut explorer = Explorer {
        title: Some(SHORT_PROJECT_NAME.into()),
        ..Explorer::default()
    };
    let inputs = (&project, &mount);
    draw(
        &context,
        &mut explorer,
        inputs,
        &page,
        (&appearance, None),
        Vec::new(),
    );
    let frame = draw(
        &context,
        &mut explorer,
        inputs,
        &page,
        (&appearance, None),
        Vec::new(),
    );
    let screen = Rect::from_min_size(pos2(0.0, 0.0), vec2(SCREEN_WIDTH, SCREEN_HEIGHT));
    let locale = locale();
    let labels =
        crate::explorer_toolbar::KEYS.map(|key| crate::presentation::message(&locale, key, &[]));
    let mut toolbar = crate::button_audit::buttons(&frame.full, screen)
        .into_iter()
        .filter(|button| labels.contains(&button.label))
        .collect::<Vec<_>>();
    toolbar.sort_by(|a, b| a.rect.left().total_cmp(&b.rect.left()));
    let mut failures = crate::button_audit::findings(&toolbar, |_| true);
    if toolbar.len() != labels.len() {
        failures.push(format!("toolbar buttons {toolbar:#?}"));
    }
    let header_center = (ORIGINAL_HEADER_HEIGHT - ORIGINAL_BORDER_WIDTH) / 2.0;
    let mut measures = Vec::new();
    for (index, button) in toolbar.iter().enumerate() {
        let rect = button.rect;
        measures.extend([
            (
                format!("{} width", button.label),
                rect.width(),
                ORIGINAL_TOOLBAR_BUTTON_SIZE,
            ),
            (
                format!("{} height", button.label),
                rect.height(),
                ORIGINAL_TOOLBAR_BUTTON_SIZE,
            ),
            (
                format!("{} center y", button.label),
                rect.center().y,
                header_center,
            ),
        ]);
        if let Some(next) = toolbar.get(index + 1) {
            measures.push((
                format!("{} gap", button.label),
                next.rect.left() - rect.right(),
                ORIGINAL_TOOLBAR_GAP,
            ));
        }
    }
    if let Some(last) = toolbar.last() {
        measures.push((
            "toolbar right".into(),
            last.rect.right(),
            SCREEN_WIDTH - ORIGINAL_HEADER_PADDING_X,
        ));
    }
    failures.extend(
        measures
            .into_iter()
            .filter(|(_, actual, expected)| {
                (actual - expected).abs() > crate::button_audit::TOLERANCE
            })
            .map(|(what, actual, expected)| format!("{what} {actual} instead of {expected}")),
    );
    let rows = crate::button_audit::targets(
        &frame.full,
        frame
            .output
            .rows
            .iter()
            .map(|(path, response)| (path.clone(), response.rect)),
    );
    let measured = rows.iter().filter(|row| row.block().is_some()).count();
    if measured < SWEEP_ROWS {
        failures.push(format!("{measured} rows measured: {rows:#?}"));
    }
    failures.extend(
        crate::button_audit::findings(&rows, |_| false)
            .into_iter()
            .filter(|finding| !finding.contains(": icon ")),
    );
    assert!(failures.is_empty(), "{failures:#?}");
}
