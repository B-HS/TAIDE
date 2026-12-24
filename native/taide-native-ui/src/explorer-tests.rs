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
        egui::Shape::Rect(dot)
            if dot.rect.size() == vec2(DOT_RADIUS * 2.0, DOT_RADIUS * 2.0)
                && dot.corner_radius == DOT_RADIUS.into()
                && dot.fill == untracked
                && src_row.contains(dot.rect.center())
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

#[test]
fn 우클릭한_행은_메뉴가_열려_있는_동안_원본처럼_hover가_아니라_초점_잃은_선택_색이고_닫으면_다시_hover_색이다()
 {
    let appearance = appearance();
    let project = ProjectId::new();
    let mount = ShellSlotId::new();
    let page = page(vec![
        row("a.rs", TreeEntryKind::File, 0),
        row("b.rs", TreeEntryKind::File, 0),
    ]);
    let clicked = &page.rows[1].path;
    let context = egui::Context::default();
    let mut explorer = Explorer::default();
    let mut step = |events: Vec<Event>| {
        draw(
            &context,
            &mut explorer,
            (&project, &mount),
            &page,
            (&appearance, None),
            events,
        )
    };
    let point = step(Vec::new()).output.rows[clicked].rect.center();
    step(vec![Event::PointerMoved(point)]);
    let hovered = step(Vec::new());
    assert_eq!(row_fill(&hovered, clicked), Some(appearance.item_hover));
    assert_ne!(appearance.item_hover, appearance.item_focused);

    step(secondary_click(point));
    for _ in 0..MENU_SETTLE_FRAMES {
        step(Vec::new());
    }
    let opened = step(Vec::new());
    assert!(!opened.output.menu.is_empty());
    assert_eq!(row_fill(&opened, clicked), Some(appearance.item_focused));

    step(vec![Event::Key {
        key: egui::Key::Escape,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: Modifiers::NONE,
    }]);
    for _ in 0..MENU_SETTLE_FRAMES {
        step(Vec::new());
    }
    let closed = step(vec![Event::PointerMoved(point)]);
    assert!(closed.output.menu.is_empty());
    assert_eq!(row_fill(&closed, clicked), Some(appearance.item_hover));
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

const ORIGINAL_TOOLBAR_ICON_SIZE: f32 = 16.0;
const ORIGINAL_ROUNDED_SM: f32 = 4.0;
const ORIGINAL_ROW_HEIGHT: f32 = 22.0;
const ORIGINAL_ROW_PADDING_RIGHT: f32 = 8.0;
const ORIGINAL_BADGE_GAP: f32 = 8.0;
const ORIGINAL_TEXT_XS: f32 = 12.0;
const ORIGINAL_TEXT_XS_LINE_HEIGHT: f32 = 16.0;
const ORIGINAL_DRAFT_TEXT_INSET: f32 = 5.0;
const LAYOUT_TOLERANCE: f32 = 0.01;
const TOOLBAR_FADE_FRAMES: usize = 20;
const ELIDED_TOOLTIP_FRAMES: usize = 60;
const LONG_FILE_NAME: &str =
    "a_synthetic_file_name_that_is_far_too_long_for_one_row_of_the_file_tree.rs";

struct Scene<'a> {
    context: egui::Context,
    project: ProjectId,
    mount: ShellSlotId,
    page: TreeRowPage,
    appearance: &'a Appearance,
    decorations: HashMap<String, Decoration>,
}

impl<'a> Scene<'a> {
    fn new(appearance: &'a Appearance, rows: Vec<TreeRow>) -> Self {
        let context = egui::Context::default();
        context.enable_accesskit();
        crate::ui_focus::install(&context);
        Self {
            context,
            project: ProjectId::new(),
            mount: ShellSlotId::new(),
            page: page(rows),
            appearance,
            decorations: HashMap::new(),
        }
    }

    fn frame(&self, explorer: &mut Explorer, events: Vec<Event>) -> Frame {
        draw(
            &self.context,
            explorer,
            (&self.project, &self.mount),
            &self.page,
            (self.appearance, Some(&self.decorations)),
            events,
        )
    }

    fn rest(&self, explorer: &mut Explorer, pointer: egui::Pos2, frames: usize) -> Frame {
        self.frame(explorer, vec![Event::PointerMoved(pointer)]);
        for _ in 0..frames {
            self.frame(explorer, Vec::new());
        }
        self.frame(explorer, Vec::new())
    }
}

fn boxes(frame: &Frame) -> Vec<egui::epaint::RectShape> {
    frame
        .full
        .shapes
        .iter()
        .filter_map(|clipped| match &clipped.shape {
            egui::Shape::Rect(shape) => Some(shape.clone()),
            _ => None,
        })
        .collect()
}

fn line_boxes(frame: &Frame, wanted: &str) -> Vec<(Rect, Color32, f32, bool)> {
    frame
        .full
        .shapes
        .iter()
        .filter_map(|clipped| match &clipped.shape {
            egui::Shape::Text(shape) if shape.galley.text() == wanted => {
                let format = &shape.galley.job.sections.first()?.format;
                Some((
                    shape.galley.rect.translate(shape.pos.to_vec2()),
                    shape.override_text_color.unwrap_or(format.color),
                    format.font_id.size,
                    shape.galley.elided,
                ))
            }
            _ => None,
        })
        .collect()
}

#[test]
fn 탐색기_도구_버튼은_원본_toolbar_button_class처럼_icon_default_lucide_아이콘이고_hover에서만_글자색과_item_hover_바탕을_쓴다()
 {
    let appearance = appearance();
    let scene = Scene::new(&appearance, vec![row("a.rs", TreeEntryKind::File, 0)]);
    let mut explorer = Explorer::default();
    let tree = pos2(SCREEN_WIDTH / 2.0, SCREEN_HEIGHT - 1.0);
    let icon = |frame: &Frame, area: Rect| {
        crate::button_audit::content(&frame.full, area)
            .into_iter()
            .filter(|content| content.kind == crate::button_audit::Kind::Icon)
            .map(|content| (content.rect.size(), content.color))
            .collect::<Vec<_>>()
    };
    let size = vec2(ORIGINAL_TOOLBAR_ICON_SIZE, ORIGINAL_TOOLBAR_ICON_SIZE);
    let idle = scene.rest(&mut explorer, tree, TOOLBAR_FADE_FRAMES);
    let mut failures = Vec::new();
    for key in crate::explorer_toolbar::KEYS {
        let rect = idle.output.toolbar[key].rect;
        let found = icon(&idle, rect);
        if found != [(size, appearance.muted)] {
            failures.push(format!("{key} idle icon {found:?}"));
        }
        let hovered = scene.rest(&mut explorer, rect.center(), TOOLBAR_FADE_FRAMES);
        let found = icon(&hovered, rect);
        if found != [(size, appearance.foreground)] {
            failures.push(format!("{key} hovered icon {found:?}"));
        }
        let fills = boxes(&hovered)
            .into_iter()
            .filter(|shape| shape.rect == rect)
            .map(|shape| (shape.fill, shape.corner_radius))
            .collect::<Vec<_>>();
        if fills != [(appearance.item_hover, ORIGINAL_ROUNDED_SM.into())] {
            failures.push(format!("{key} hovered fill {fills:?}"));
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}

#[test]
fn 탐색기_도구_버튼의_키보드_초점은_원본처럼_바탕_없이_테두리만_그린다() {
    let appearance = appearance();
    let scene = Scene::new(&appearance, vec![row("a.rs", TreeEntryKind::File, 0)]);
    let mut explorer = Explorer::default();
    scene.frame(&mut explorer, Vec::new());
    let mut failures = Vec::new();
    for key in crate::explorer_toolbar::KEYS {
        scene.context.memory_mut(|memory| {
            memory.request_focus(Id::new(("native-explorer-toolbar", &scene.project, key)));
        });
        for _ in 0..TOOLBAR_FADE_FRAMES {
            scene.frame(&mut explorer, Vec::new());
        }
        let frame = scene.frame(&mut explorer, Vec::new());
        let rect = frame.output.toolbar[key].rect;
        let found = boxes(&frame)
            .into_iter()
            .filter(|shape| shape.rect == rect)
            .map(|shape| (shape.fill, shape.stroke, shape.corner_radius))
            .collect::<Vec<_>>();
        let outline = (
            Color32::TRANSPARENT,
            egui::Stroke::new(ORIGINAL_BORDER_WIDTH, appearance.search.focus_border),
            ORIGINAL_ROUNDED_SM.into(),
        );
        if found != [outline] {
            failures.push(format!("{key}: {found:?}"));
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}

#[test]
fn 이름_입력_행은_원본_draft_row처럼_행_높이의_4px_둥근_상자에_12px_글을_5px_안에서_시작하고_오른쪽_8px을_비우며_초점_테두리를_app_focus_border로_그린다()
 {
    let appearance = appearance();
    let colors = &appearance.search;
    let scene = Scene::new(
        &appearance,
        vec![
            row("a.rs", TreeEntryKind::File, 0),
            row("b.rs", TreeEntryKind::File, 0),
        ],
    );
    let placeholder = crate::presentation::message(&locale(), "explorer.entryNamePlaceholder", &[]);
    let mut failures = Vec::new();
    for is_create in [false, true] {
        let mut explorer = Explorer {
            root: Some(ROOT.into()),
            ..Explorer::default()
        };
        if is_create {
            assert_eq!(
                explorer.start_create(TreeEntryKind::File, &scene.page),
                None
            );
        } else {
            explorer.start_rename(&scene.page.rows[0]);
        }
        for _ in 0..3 {
            scene.frame(&mut explorer, Vec::new());
        }
        let frame = scene.frame(&mut explorer, Vec::new());
        let case = if is_create { "create" } else { "rename" };
        let icon = frame.output.draft_icon.expect("the draft row icon");
        let row = Rect::from_x_y_ranges(
            0.0..=SCREEN_WIDTH,
            ORIGINAL_HEADER_HEIGHT..=ORIGINAL_HEADER_HEIGHT + ORIGINAL_ROW_HEIGHT,
        );
        let wanted = Rect::from_min_max(
            pos2(icon.label_left, row.top()),
            pos2(row.right() - ORIGINAL_ROW_PADDING_RIGHT, row.bottom()),
        );
        let found = boxes(&frame)
            .into_iter()
            .filter(|shape| shape.stroke.width > 0.0 && row.contains(shape.rect.center()))
            .collect::<Vec<_>>();
        match &found[..] {
            [shape]
                if (shape.rect.min - wanted.min).length() <= LAYOUT_TOLERANCE
                    && (shape.rect.max - wanted.max).length() <= LAYOUT_TOLERANCE
                    && shape.fill == colors.input_background
                    && shape.stroke
                        == egui::Stroke::new(ORIGINAL_BORDER_WIDTH, colors.focus_border)
                    && shape.stroke_kind == egui::StrokeKind::Inside
                    && shape.corner_radius == ORIGINAL_ROUNDED_SM.into() => {}
            found => failures.push(format!("{case}: box {found:?} instead of {wanted:?}")),
        }
        let (text, color) = if is_create {
            (
                placeholder.as_str(),
                crate::ui_tokens::Tokens::resolve(&scene.context).placeholder(),
            )
        } else {
            ("a.rs", colors.foreground)
        };
        let drawn = line_boxes(&frame, text);
        match drawn[..] {
            [(line, found, size, _)]
                if size == ORIGINAL_TEXT_XS
                    && found == color
                    && (line.left() - wanted.left() - ORIGINAL_DRAFT_TEXT_INSET).abs()
                        <= LAYOUT_TOLERANCE
                    && (line.center().y - row.center().y).abs() <= LAYOUT_TOLERANCE => {}
            _ => failures.push(format!("{case}: text {drawn:?} instead of {color:?}")),
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}

#[test]
fn 이름_입력은_초점이_없으면_원본처럼_panel_input_border_테두리를_그린다() {
    let appearance = appearance();
    let scene = Scene::new(&appearance, vec![row("a.rs", TreeEntryKind::File, 0)]);
    let mut explorer = Explorer::default();
    explorer.start_rename(&scene.page.rows[0]);
    explorer.pending = Some(super::RenameRequest {
        token: 0,
        mount: None,
        from: String::new(),
        to: String::new(),
    });
    for _ in 0..2 {
        scene.frame(&mut explorer, Vec::new());
    }
    scene.context.memory_mut(|memory| {
        let focused = memory.focused().expect("the rename input");
        memory.surrender_focus(focused);
    });
    let frame = scene.frame(&mut explorer, Vec::new());
    let borders = boxes(&frame)
        .into_iter()
        .filter(|shape| shape.stroke.width > 0.0)
        .map(|shape| shape.stroke.color)
        .collect::<Vec<_>>();
    assert_eq!(borders, [appearance.search.input_border]);
}

#[test]
fn 긴_파일_이름은_원본_pr_2와_배지_앞_8px에서_줄이고_포인터를_두어도_원본에_없는_전체_이름_popup을_띄우지_않는다()
 {
    let appearance = appearance();
    let mut failures = Vec::new();
    for badge in [None, Some((Decoration::Modified, "M"))] {
        let mut scene = Scene::new(
            &appearance,
            vec![row(LONG_FILE_NAME, TreeEntryKind::File, 0)],
        );
        if let Some((decoration, _)) = badge {
            let path = scene.page.rows[0].path.clone();
            scene.decorations.insert(path, decoration);
        }
        let mut explorer = Explorer {
            title: Some(LONG_PROJECT_NAME.into()),
            ..Explorer::default()
        };
        let first = scene.frame(&mut explorer, Vec::new());
        let row = first.output.rows[&scene.page.rows[0].path].rect;
        let right = badge.map_or(row.right() - ORIGINAL_ROW_PADDING_RIGHT, |(_, letter)| {
            line_boxes(&first, letter)[0].0.left() - ORIGINAL_BADGE_GAP
        });
        let names = line_boxes(&first, LONG_FILE_NAME);
        match names[..] {
            [(line, _, _, true)] if line.right() <= right + LAYOUT_TOLERANCE => {}
            _ => failures.push(format!("{badge:?}: {names:?} instead of ending at {right}")),
        }
        for (text, point) in [
            (LONG_FILE_NAME.to_owned(), row.center()),
            (
                LONG_PROJECT_NAME.to_uppercase(),
                pos2(
                    ORIGINAL_HEADER_PADDING_X * 2.0,
                    ORIGINAL_HEADER_HEIGHT / 2.0,
                ),
            ),
        ] {
            let rested = scene.rest(&mut explorer, point, ELIDED_TOOLTIP_FRAMES);
            let shown = line_boxes(&rested, &text).len();
            if shown != 1 {
                failures.push(format!("{badge:?}: {text} is drawn {shown} times"));
            }
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}

#[test]
fn 탐색기_머리_제목과_행_이름과_git_배지는_원본_text_xs_16px_줄_상자를_머리와_행의_세로_가운데에_둔다()
 {
    let appearance = appearance();
    let mut scene = Scene::new(
        &appearance,
        vec![
            row("한글.rs", TreeEntryKind::File, 0),
            row("b.rs", TreeEntryKind::File, 0),
        ],
    );
    let path = scene.page.rows[0].path.clone();
    scene.decorations.insert(path, Decoration::Modified);
    let mut explorer = Explorer {
        title: Some(SHORT_PROJECT_NAME.into()),
        ..Explorer::default()
    };
    scene.frame(&mut explorer, Vec::new());
    let frame = scene.frame(&mut explorer, Vec::new());
    let header = (ORIGINAL_HEADER_HEIGHT - ORIGINAL_BORDER_WIDTH) / 2.0;
    let first = frame.output.rows[&scene.page.rows[0].path].rect.center().y;
    let second = frame.output.rows[&scene.page.rows[1].path].rect.center().y;
    let mut failures = Vec::new();
    for (text, center) in [
        (SHORT_PROJECT_NAME.to_uppercase().as_str(), header),
        ("한글.rs", first),
        ("M", first),
        ("b.rs", second),
    ] {
        let lines = line_boxes(&frame, text);
        match lines[..] {
            [(line, _, size, _)]
                if size == ORIGINAL_TEXT_XS
                    && (line.height() - ORIGINAL_TEXT_XS_LINE_HEIGHT).abs() <= LAYOUT_TOLERANCE
                    && (line.center().y - center).abs() <= LAYOUT_TOLERANCE => {}
            _ => failures.push(format!("{text}: {lines:?} instead of centered on {center}")),
        }
    }
    let screen = Rect::from_min_size(pos2(0.0, 0.0), vec2(SCREEN_WIDTH, SCREEN_HEIGHT));
    failures.extend(crate::button_audit::line_box_findings(&frame.full, screen));
    assert!(failures.is_empty(), "{failures:#?}");
}

const HELD_FRAMES: usize = 80;
const FAR_IN_ROW: f32 = 60.0;

fn focus_rows() -> Vec<TreeRow> {
    vec![
        row("src", TreeEntryKind::Directory, 0),
        row("main.rs", TreeEntryKind::File, 1),
        row("notes.md", TreeEntryKind::File, 0),
    ]
}

fn has_tree_focus(scene: &Scene<'_>) -> bool {
    let tree = Id::new(("native-tree-focus", &scene.project));
    scene.context.memory(|memory| memory.has_focus(tree))
}

fn key_events(key: egui::Key) -> Vec<Event> {
    [true, false]
        .map(|pressed| Event::Key {
            key,
            physical_key: Some(key),
            pressed,
            repeat: false,
            modifiers: Modifiers::NONE,
        })
        .to_vec()
}

fn named_draft(scene: &Scene<'_>, explorer: &mut Explorer, name: &str) -> Vec<Action> {
    scene.frame(explorer, Vec::new());
    scene.frame(explorer, vec![Event::Text(name.into())]);
    let committed = scene.frame(explorer, key_events(egui::Key::Enter));
    for _ in 0..HELD_FRAMES {
        scene.frame(explorer, Vec::new());
    }
    committed.output.actions
}

#[test]
fn 폴더_만들기와_이름_바꾸기의_완료_응답은_입력이_갖고_있던_초점을_트리에_준다() {
    let appearance = appearance();
    let mut scene = Scene::new(&appearance, focus_rows());
    let mut explorer = Explorer::default();
    scene.frame(&mut explorer, Vec::new());
    explorer.select_only(Some(scene.page.rows[0].path.clone()));
    assert!(
        explorer
            .start_create(TreeEntryKind::Directory, &scene.page)
            .is_none()
    );
    let actions = named_draft(&scene, &mut explorer, "made");
    let [Action::Create(request)] = &actions[..] else {
        panic!("{actions:?}");
    };
    assert!(
        !has_tree_focus(&scene),
        "the draft holds focus while pending"
    );
    scene.page = page(
        focus_rows()
            .into_iter()
            .chain([row("made", TreeEntryKind::Directory, 1)])
            .collect(),
    );
    explorer.create_finished(request, Ok(()));
    scene.frame(&mut explorer, Vec::new());
    assert!(has_tree_focus(&scene), "after creating a folder");
    scene.frame(&mut explorer, Vec::new());
    assert!(has_tree_focus(&scene), "focus stays on the tree");

    let target = scene.page.rows[2].clone();
    explorer.start_rename(&target);
    let actions = named_draft(&scene, &mut explorer, "renamed.md");
    let [Action::Rename(request)] = &actions[..] else {
        panic!("{actions:?}");
    };
    explorer.rename_finished(request, Ok(()));
    scene.frame(&mut explorer, Vec::new());
    assert!(has_tree_focus(&scene), "after renaming");
}

#[test]
fn 새_파일의_완료_응답과_그사이_다른_곳으로_옮긴_초점은_트리가_가져가지_않는다() {
    let appearance = appearance();
    let elsewhere = Id::new("synthetic-editor");
    for (kind, is_moved) in [
        (TreeEntryKind::File, false),
        (TreeEntryKind::Directory, true),
    ] {
        let scene = Scene::new(&appearance, focus_rows());
        let mut explorer = Explorer::default();
        scene.frame(&mut explorer, Vec::new());
        explorer.select_only(Some(scene.page.rows[0].path.clone()));
        assert!(explorer.start_create(kind, &scene.page).is_none());
        let actions = named_draft(&scene, &mut explorer, "made");
        let [Action::Create(request)] = &actions[..] else {
            panic!("{actions:?}");
        };
        if is_moved {
            scene
                .context
                .memory_mut(|memory| memory.request_focus(elsewhere));
        }
        explorer.create_finished(request, Ok(()));
        scene.frame(&mut explorer, Vec::new());
        assert!(!has_tree_focus(&scene), "{kind:?} {is_moved}");
    }
}

#[test]
fn 트리_아래_빈_곳을_누르면_선택은_그대로_두고_트리가_초점을_받는다() {
    let appearance = appearance();
    let scene = Scene::new(&appearance, focus_rows());
    let mut explorer = Explorer::default();
    let laid_out = scene.frame(&mut explorer, Vec::new());
    let blank = laid_out.output.blank.as_ref().unwrap().rect.center();
    let selected = scene.page.rows[2].path.clone();
    explorer.select_only(Some(selected.clone()));
    for is_focused in [false, true] {
        let tree = Id::new(("native-tree-focus", &scene.project));
        scene.context.memory_mut(|memory| {
            memory.surrender_focus(tree);
            if is_focused {
                memory.request_focus(tree);
            }
        });
        for _ in 0..HELD_FRAMES {
            scene.frame(&mut explorer, Vec::new());
        }
        let [moved, pressed, released] = &click_events(blank)[..] else {
            unreachable!()
        };
        scene.frame(&mut explorer, vec![moved.clone(), pressed.clone()]);
        assert!(
            has_tree_focus(&scene),
            "pressed, focused before: {is_focused}"
        );
        let output = scene.frame(&mut explorer, vec![released.clone()]);
        assert!(output.output.actions.is_empty());
        scene.frame(&mut explorer, Vec::new());
        assert!(
            has_tree_focus(&scene),
            "released, focused before: {is_focused}"
        );
        assert_eq!(explorer.selected.as_ref(), Some(&selected));
    }
}

#[test]
fn 끌기가_없는_행은_원본_onclick처럼_멀리_움직이거나_오래_눌러도_같은_행에서_놓으면_한_번_눌린다() {
    let appearance = appearance();
    let mut failures = Vec::new();
    for (index, travel, frames, is_same_row) in [
        (0, 0.0, 1, true),
        (0, FAR_IN_ROW, 1, true),
        (2, FAR_IN_ROW, 1, true),
        (2, 0.0, HELD_FRAMES, true),
        (2, 0.0, 1, false),
        (0, FAR_IN_ROW, HELD_FRAMES, false),
    ] {
        let scene = Scene::new(&appearance, focus_rows());
        let mut explorer = Explorer::default();
        let laid_out = scene.frame(&mut explorer, Vec::new());
        let path = &scene.page.rows[index].path;
        let from = laid_out.output.rows[path].rect.left_center() + vec2(FAR_IN_ROW, 0.0);
        let to = if is_same_row {
            from + vec2(travel, 0.0)
        } else {
            laid_out.output.rows[&scene.page.rows[1].path].rect.center() + vec2(travel, 0.0)
        };
        let button = |pos, pressed| Event::PointerButton {
            pos,
            button: PointerButton::Primary,
            pressed,
            modifiers: Modifiers::NONE,
        };
        let mut actions = Vec::new();
        for events in [vec![Event::PointerMoved(from)], vec![button(from, true)]]
            .into_iter()
            .chain((0..frames).map(|_| vec![Event::PointerMoved(to)]))
            .chain([vec![button(to, false)], Vec::new()])
        {
            actions.extend(scene.frame(&mut explorer, events).output.actions);
        }
        let expected = match (is_same_row, scene.page.rows[index].kind) {
            (false, _) => Vec::new(),
            (true, TreeEntryKind::Directory) => vec![Action::Toggle(path.clone())],
            (true, TreeEntryKind::File) => vec![Action::Open {
                path: path.clone(),
                preview: false,
            }],
        };
        if actions != expected {
            failures.push(format!(
                "row {index}, {travel}pt, {frames} frames, same row {is_same_row}: {actions:?}"
            ));
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}
