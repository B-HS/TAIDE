use super::*;
use taide_native_ui::css_motion;

const EXPLORER_BACKGROUND: Color32 = Color32::from_rgb(130, 131, 132);
const RAIL_BACKGROUND: Color32 = Color32::from_rgb(133, 134, 135);
const TAB_BAR_BACKGROUND: Color32 = Color32::from_rgb(136, 137, 138);
const INACTIVE_TAB_BACKGROUND: Color32 = Color32::from_rgb(139, 140, 141);
const ACTIVE_TAB_BACKGROUND: Color32 = Color32::from_rgb(142, 143, 144);
const APP_FOREGROUND: Color32 = Color32::from_rgb(145, 146, 147);
const EDITOR_FOREGROUND: Color32 = Color32::from_rgb(148, 149, 150);
const MUTED: Color32 = Color32::from_rgb(153, 154, 155);
const LINE: Color32 = Color32::from_rgb(10, 20, 30);
const RING: Color32 = Color32::from_rgb(210, 220, 230);
const CAPTURE_SIZE: egui::Vec2 = vec2(1400.0, 900.0);
const WIDER_WINDOW: f32 = 1900.0;
const NARROW_WINDOW: f32 = 800.0;
const NARROW_FIRST_SLOT: [f32; 2] = [25.0, 75.0];
const TITLE_NARROW_WINDOW: f32 = 900.0;
const TEXT_XS: f32 = 12.0;
const TEXT_XS_LINE: f32 = 16.0;
const TITLE_GAP: f32 = 6.0;
const TITLE_BRANCH_GAP: f32 = 4.0;
const TITLE_CONTENT_HEIGHT: f32 = 28.0;
const TITLE_OPACITY: f32 = 0.7;
const ADD_CELL_WIDTH: f32 = 32.0;
const ADD_BUTTON_SIDE: f32 = 24.0;
const ADD_CELL_PROBE: f32 = 2.0;
const SMALL_RADIUS: u8 = 4;
const SORTING_SECONDS: f64 = 0.2;
const LANDING_SECONDS: f64 = 0.25;
const COLOR_SECONDS: f64 = 0.15;
const EASE_HALFWAY: f32 = 0.802_403_4;
const MOTION_TOLERANCE: f32 = 1.0;
const DRAG_SETTLE_FRAMES: usize = 14;
const SHORT_SETTLE_FRAMES: usize = 3;
const MANY_PROJECTS: usize = 40;
const SCROLL_BAR_MAX_WIDTH: f32 = 12.0;
const THREE_SLOT_PULL: f32 = 400.0;
const PROBLEMS_PULL: f32 = -120.0;
const PROBLEMS_DEFAULT: f32 = 220.0;
const LONG_NAME: &str = "a-project-name-that-is-much-wider-than-a-narrow-shell-slot-header";
const NEAR: f32 = 0.6;

struct Scene {
    context: egui::Context,
    shell: NativeShell,
    snapshot: ShellSnapshot,
    size: egui::Vec2,
    enlarged: [bool; 2],
    time: f64,
    problems: Vec<ShellSlotId>,
    welcome: Option<WelcomeContent>,
    is_auxiliary_explorer_open: bool,
}

struct Shown {
    surfaces: Surfaces,
    intents: Vec<ShellIntent>,
    output: egui::FullOutput,
}

impl Scene {
    fn new(snapshot: ShellSnapshot) -> Self {
        let shell = shell(WindowScope::Main);
        Self {
            context: themed_context(),
            shell: NativeShell {
                colors: ShellColors {
                    explorer: EXPLORER_BACKGROUND,
                    sidebar: RAIL_BACKGROUND,
                    tab_bar: TAB_BAR_BACKGROUND,
                    inactive_tab: INACTIVE_TAB_BACKGROUND,
                    active_tab: ACTIVE_TAB_BACKGROUND,
                    foreground: APP_FOREGROUND,
                    editor_foreground: EDITOR_FOREGROUND,
                    muted: MUTED,
                    border: LINE,
                    focus_border: RING,
                    ..shell.colors
                },
                ..shell
            },
            snapshot,
            size: CAPTURE_SIZE,
            enlarged: [false; 2],
            time: 0.0,
            problems: Vec::new(),
            welcome: None,
            is_auxiliary_explorer_open: true,
        }
    }

    fn step(&mut self, seconds: f64, events: Vec<egui::Event>) -> Shown {
        self.time += seconds;
        let mut surfaces = Surfaces {
            problems_open: self.problems.iter().cloned().collect(),
            welcome: self.welcome.clone(),
            branch: Some(SYNTHETIC_BRANCH),
            is_explorer_filling: true,
            is_auxiliary_explorer_open: self.is_auxiliary_explorer_open,
            ..Default::default()
        };
        let input = egui::RawInput {
            screen_rect: Some(Rect::from_min_size(pos2(0.0, 0.0), self.size)),
            time: Some(self.time),
            events,
            viewports: std::iter::once((
                egui::ViewportId::ROOT,
                egui::ViewportInfo {
                    fullscreen: Some(self.enlarged[0]),
                    maximized: Some(self.enlarged[1]),
                    ..Default::default()
                },
            ))
            .collect(),
            ..Default::default()
        };
        let mut intents = Vec::new();
        let mut output = self.context.run_ui(input, |ui| {
            intents.extend(self.shell.show(ui, &self.snapshot, &mut surfaces));
        });
        output.textures_delta.clear();
        Shown {
            surfaces,
            intents,
            output,
        }
    }

    fn settle(&mut self, frames: usize) -> Shown {
        (0..frames)
            .map(|_| self.step(FRAME_SECONDS, Vec::new()))
            .last()
            .expect("at least one frame")
    }

    fn moved(&mut self, at: egui::Pos2) -> Shown {
        self.step(FRAME_SECONDS, vec![egui::Event::PointerMoved(at)])
    }

    fn sidebar_width(&mut self) -> f32 {
        self.settle(PANEL_SETTLE_FRAMES).surfaces.explorer_rects[0].width()
    }

    fn auxiliary_sidebar_width(&mut self) -> Option<f32> {
        self.settle(PANEL_SETTLE_FRAMES)
            .surfaces
            .auxiliary_explorers
            .first()
            .map(|(_, _, rect)| rect.width())
    }

    fn collapse_sidebar(&mut self, project: &ProjectId, is_collapsed: bool) {
        self.snapshot
            .layouts
            .get_mut(project)
            .unwrap()
            .shell_view
            .sidebar_collapsed = is_collapsed;
        self.settle(PANEL_SETTLE_FRAMES);
    }

    fn show_auxiliary_window(&mut self, project: ProjectId) {
        let auxiliary = surface_layout();
        self.snapshot
            .layouts
            .get_mut(&project)
            .unwrap()
            .auxiliary_windows
            .push(AuxWindowLayout {
                slot: AUX_SLOT,
                root: auxiliary.root,
                focused_pane: auxiliary.focused_pane,
            });
        self.shell.scope = WindowScope::Auxiliary {
            project,
            slot: AUX_SLOT,
        };
    }
}

fn wants_repaint(shown: &Shown) -> bool {
    shown.output.viewport_output[&egui::ViewportId::ROOT]
        .repaint_delay
        .is_zero()
}

fn tabs_named(titles: &[&str]) -> Vec<Tab> {
    titles
        .iter()
        .map(|title| synthetic_tab(title, TabKind::Settings))
        .collect()
}

fn one_slot(titles: &[&str]) -> (Scene, ProjectId, ShellSlotId) {
    let (snapshot, project, slot) = single_slot_snapshot(tabs_named(titles));
    (Scene::new(snapshot), project, slot)
}

fn background_at(output: &egui::FullOutput, point: egui::Pos2) -> Option<Color32> {
    output
        .shapes
        .iter()
        .filter(|clipped| clipped.clip_rect.contains(point))
        .flat_map(|clipped| match &clipped.shape {
            egui::Shape::Vec(shapes) => shapes.iter().collect::<Vec<_>>(),
            shape => vec![shape],
        })
        .filter_map(|shape| match shape {
            egui::Shape::Rect(rect)
                if rect.brush.is_none() && rect.fill.a() > 0 && rect.rect.contains(point) =>
            {
                Some(rect.fill)
            }
            _ => None,
        })
        .next_back()
}

fn line_box(output: &egui::FullOutput, text: &str) -> Rect {
    let (position, galley) = text_galley(output, text).unwrap_or_else(|| panic!("{text}"));
    galley.rect.translate(position.to_vec2())
}

fn text_color(output: &egui::FullOutput, text: &str) -> Color32 {
    flat_shapes(output)
        .into_iter()
        .find_map(|shape| match shape {
            egui::Shape::Text(shape) if shape.galley.text() == text => {
                let color = shape.galley.job.sections[0].format.color;
                Some(
                    shape
                        .override_text_color
                        .unwrap_or(if color == Color32::PLACEHOLDER {
                            shape.fallback_color
                        } else {
                            color
                        }),
                )
            }
            _ => None,
        })
        .unwrap_or_else(|| panic!("{text}"))
}

fn lucide_tints(
    context: &egui::Context,
    output: &egui::FullOutput,
    icon: Lucide,
    size: f32,
    area: Rect,
) -> Vec<Color32> {
    let texture = lucide_icons::texture(context, icon, size).expect("lucide raster");
    flat_shapes(output)
        .into_iter()
        .filter_map(|shape| match shape {
            egui::Shape::Mesh(mesh)
                if mesh.texture_id == texture && area.contains(mesh.calc_bounds().center()) =>
            {
                Some(mesh.vertices[0].color)
            }
            egui::Shape::Rect(rect)
                if rect
                    .brush
                    .as_ref()
                    .is_some_and(|brush| brush.fill_texture_id == texture)
                    && area.contains(rect.rect.center()) =>
            {
                Some(rect.fill)
            }
            _ => None,
        })
        .collect()
}

fn near(actual: f32, expected: f32, tolerance: f32) -> bool {
    (actual - expected).abs() <= tolerance
}

fn ease_halfway(from: f32, to: f32) -> f32 {
    from + (to - from) * EASE_HALFWAY
}

#[test]
fn ease_상수는_css_ease의_절반_시점_값이다() {
    assert!(near(css_motion::ease(0.5), EASE_HALFWAY, 0.0001));
}

#[test]
fn 사이드바_본문은_원본_explorer_panel처럼_explorer_background로_칠하고_보조창도_같다() {
    let (mut scene, project, _) = one_slot(&["only.rs"]);
    let shown = scene.settle(PANEL_SETTLE_FRAMES);
    let explorer = shown.surfaces.explorer_rects[0];
    assert_eq!(
        background_at(&shown.output, explorer.center()),
        Some(EXPLORER_BACKGROUND)
    );
    assert_eq!(
        background_at(
            &shown.output,
            pos2(PROJECT_RAIL_WIDTH / 2.0, explorer.center().y)
        ),
        Some(RAIL_BACKGROUND)
    );

    scene.show_auxiliary_window(project);
    let shown = scene.settle(PANEL_SETTLE_FRAMES);
    let explorer = shown.surfaces.auxiliary_explorers[0].2;
    assert_eq!(
        background_at(&shown.output, explorer.center()),
        Some(EXPLORER_BACKGROUND)
    );
}

#[test]
fn 탭_줄의_빈_곳과_더하기_칸은_원본_bg_tab_bar_background이고_탭은_자기_색을_칠한다() {
    let (mut scene, ..) = one_slot(&["active.rs", "other.rs"]);
    let shown = scene.settle(PANEL_SETTLE_FRAMES);
    let y = TITLE_HEIGHT + TAB_HEIGHT / 2.0;
    let last = line_box(&shown.output, "other.rs");
    let right = CAPTURE_SIZE.x;
    for x in [
        (last.right() + right) / 2.0,
        right - ADD_CELL_PROBE,
        right - ADD_CELL_WIDTH + ADD_CELL_PROBE,
    ] {
        assert_eq!(
            background_at(&shown.output, pos2(x, y)),
            Some(TAB_BAR_BACKGROUND),
            "{x}"
        );
    }
    assert_eq!(
        background_at(&shown.output, last.center()),
        Some(INACTIVE_TAB_BACKGROUND)
    );
    assert_eq!(
        background_at(
            &shown.output,
            tab_title_rect(&shown.output, "active.rs").center()
        ),
        Some(ACTIVE_TAB_BACKGROUND)
    );
}

#[test]
fn 제목줄_글은_원본_text_xs_gap_1_5처럼_12px_16px_줄이고_기호_양옆과_branch_앞이_6px이다() {
    let (mut scene, ..) = one_slot(&["index.ts"]);
    scene.snapshot.projects[0].name = "sample".into();
    let shown = scene.settle(PANEL_SETTLE_FRAMES);
    let texts = [
        "index.ts",
        "window.titleSeparator",
        "sample",
        SYNTHETIC_BRANCH,
    ];
    let mut failures = Vec::new();
    let boxes = texts.map(|text| {
        flat_shapes(&shown.output).into_iter().find_map(|shape| {
            let egui::Shape::Text(shape) = shape else {
                return None;
            };
            let rect = shape.galley.rect.translate(shape.pos.to_vec2());
            (shape.galley.text() == text && rect.bottom() <= TITLE_HEIGHT)
                .then(|| (rect, shape.galley.job.sections[0].format.font_id.size))
        })
    });
    let [
        Some((title, _)),
        Some((separator, _)),
        Some((project, _)),
        Some((branch, _)),
    ] = boxes
    else {
        panic!("four separate texts: {boxes:?}")
    };
    for (text, (rect, size)) in texts.iter().zip(boxes.into_iter().flatten()) {
        if size != TEXT_XS
            || !near(rect.height(), TEXT_XS_LINE, NEAR)
            || !near(rect.center().y, TITLE_CONTENT_HEIGHT / 2.0, NEAR)
        {
            failures.push(format!("{text}: {size}px in {rect:?}"));
        }
    }
    let icon = shown.surfaces.title_branch_icons[0].0;
    for (name, gap, expected) in [
        (
            "title and separator",
            separator.left() - title.right(),
            TITLE_GAP,
        ),
        (
            "separator and project",
            project.left() - separator.right(),
            TITLE_GAP,
        ),
        (
            "project and branch icon",
            icon.left() - project.right(),
            TITLE_GAP,
        ),
        (
            "branch icon and name",
            branch.left() - icon.right(),
            TITLE_BRANCH_GAP,
        ),
        (
            "center",
            (title.left() + branch.right()) / 2.0,
            CAPTURE_SIZE.x / 2.0,
        ),
    ] {
        if !near(gap, expected, NEAR) {
            failures.push(format!("{name}: {gap} instead of {expected}"));
        }
    }
    for (text, color) in [
        (texts[0], APP_FOREGROUND),
        (texts[1], APP_FOREGROUND.gamma_multiply(TITLE_OPACITY)),
        (texts[2], APP_FOREGROUND.gamma_multiply(TITLE_OPACITY)),
        (texts[3], MUTED),
    ] {
        if text_color(&shown.output, text) != color {
            failures.push(format!("{text}: {:?}", text_color(&shown.output, text)));
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}

#[test]
fn 제목줄이_좁으면_원본_flex_shrink처럼_탭_제목과_프로젝트_이름이_폭에_비례해_함께_줄어든다() {
    let title = "t".repeat(LONG_TITLE_REPEAT);
    let project = "p".repeat(LONG_TITLE_REPEAT / 2);
    let (mut scene, ..) = one_slot(&[&title]);
    scene.snapshot.projects[0].name = project.clone();
    scene.size.x = TITLE_NARROW_WINDOW;
    let shown = scene.settle(PANEL_SETTLE_FRAMES);
    let texts = flat_shapes(&shown.output)
        .into_iter()
        .filter_map(|shape| match shape {
            egui::Shape::Text(text)
                if text.pos.y < TITLE_CONTENT_HEIGHT
                    && (text.galley.text() == title || text.galley.text() == project) =>
            {
                Some((
                    text.galley.rect.translate(text.pos.to_vec2()),
                    text.galley.elided,
                ))
            }
            _ => None,
        })
        .collect::<Vec<_>>();
    let [(title, true), (project, true)] = texts.as_slice() else {
        panic!("both texts end in an ellipsis: {texts:?}")
    };
    let inset = ORIGINAL_TRAFFIC_LIGHT_INSET_PX + ORIGINAL_TITLE_CENTER_PADDING_PX;
    assert!(
        title.left() >= inset - NEAR && project.right() <= TITLE_NARROW_WINDOW - inset + NEAR,
        "{title:?} {project:?}"
    );
    assert!(
        title.width() > project.width() && project.width() > title.width() / 8.0,
        "{title:?} {project:?}"
    );
}

#[test]
fn 줄어든_제목줄과_slot_머리와_환영_단축키_글에는_원본처럼_도움말이_뜨지_않는다() {
    let title = "w".repeat(LONG_TITLE_REPEAT);
    let mut scene = Scene::new(fixture());
    for project in &mut scene.snapshot.projects {
        project.name = LONG_NAME.repeat(3);
    }
    for layout in scene.snapshot.layouts.values_mut() {
        let PaneNode::Leaf { tabs, active, .. } = &mut layout.root else {
            panic!("expected leaf")
        };
        *tabs = vec![synthetic_tab(&title, TabKind::Welcome)];
        *active = Some(tabs[0].id.clone());
    }
    let description = "d".repeat(LONG_TITLE_REPEAT);
    scene.welcome = Some(WelcomeContent {
        recent: Some(Vec::new()),
        shortcuts: vec![WelcomeShortcutRow {
            description: description.clone(),
            label: "K".into(),
        }],
    });
    let shown = scene.settle(SHORT_SETTLE_FRAMES);
    let count = |output: &egui::FullOutput, text: &str| {
        texts_of(output)
            .iter()
            .filter(|shown| *shown == text)
            .count()
    };
    let name = scene.snapshot.projects[0].name.clone();
    let mut failures = Vec::new();
    let title_y = TITLE_CONTENT_HEIGHT / 2.0;
    let header_y = TITLE_HEIGHT + SLOT_HEADER_HEIGHT / 2.0;
    let description_y = line_box(&shown.output, &description).center();
    for (text, at) in [
        (&title, pos2(CAPTURE_SIZE.x / 3.0, title_y)),
        (&name, pos2(PROJECT_RAIL_WIDTH + CONTENT_PROBE, header_y)),
        (&description, description_y),
    ] {
        scene.moved(at);
        scene.step(TOOLTIP_HOVER_SECONDS, Vec::new());
        let hovered = scene.settle(SHORT_SETTLE_FRAMES);
        let (before, after) = (count(&shown.output, text), count(&hovered.output, text));
        if before != after {
            failures.push(format!("{before} -> {after} at {at:?}"));
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}

#[test]
fn 탭_위의_커서는_원본_cursor_pointer이고_닫기_버튼_위에서는_브라우저_button처럼_기본이다() {
    let (mut scene, ..) = one_slot(&["active.rs", "other.rs"]);
    let shown = scene.settle(PANEL_SETTLE_FRAMES);
    let title = line_box(&shown.output, "other.rs");
    let close = access_node(
        &shown.output,
        &trailing_label("tab.closeAriaLabel", "other.rs"),
    )
    .expect("the close button")
    .0;
    let mut cursor = |at: egui::Pos2| {
        scene.moved(at);
        scene
            .settle(PANEL_SETTLE_FRAMES)
            .output
            .platform_output
            .cursor_icon
    };
    let edge = pos2(
        title.left() - TAB_ICON_SIDE - TAB_ICON_GAP,
        title.center().y,
    );
    let filler = pos2(CAPTURE_SIZE.x / 2.0 + CONTENT_PROBE, title.center().y);
    assert_eq!(
        [
            title.center(),
            edge,
            close.center(),
            close.center() + vec2(ORIGINAL_ICON_BUTTON_PX, 0.0),
            filler
        ]
        .map(&mut cursor),
        [
            egui::CursorIcon::PointingHand,
            egui::CursorIcon::PointingHand,
            egui::CursorIcon::Default,
            egui::CursorIcon::PointingHand,
            egui::CursorIcon::Default
        ]
    );
}

#[test]
fn 더하기_버튼_두_개는_원본처럼_hover에_item_hover_배경이_생기고_탭_줄의_더하기만_그림도_밝아진다()
{
    let (mut scene, ..) = one_slot(&["only.rs"]);
    let mut failures = Vec::new();
    for (label, side, radius, glyph, hovered_tint) in [
        (
            "tab.newTabMenu",
            ADD_BUTTON_SIDE,
            SMALL_RADIUS,
            TAB_ICON_SIDE,
            APP_FOREGROUND,
        ),
        (
            "sidebar.addProjectMenu",
            RAIL_BUTTON_SIDE,
            CSS_RADIUS_MEDIUM,
            RAIL_GLYPH_ICON_SIDE,
            MUTED,
        ),
    ] {
        scene.moved(pos2(CAPTURE_SIZE.x / 2.0, CAPTURE_SIZE.y / 2.0));
        let resting = scene.settle(PANEL_SETTLE_FRAMES);
        let button = access_node(&resting.output, label).expect(label).0;
        let hover_boxes = |output: &egui::FullOutput| {
            painted_boxes_within(output, button)
                .into_iter()
                .filter(|(_, fill, _)| *fill == RAIL_HOVER)
                .collect::<Vec<_>>()
        };
        let tints = |output: &egui::FullOutput| {
            lucide_tints(&scene.context, output, Lucide::Plus, glyph, button)
        };
        if !hover_boxes(&resting.output).is_empty() || tints(&resting.output) != [MUTED] {
            failures.push(format!("{label}: resting {:?}", tints(&resting.output)));
        }
        scene.moved(button.center());
        let hovered = scene.settle(PANEL_SETTLE_FRAMES);
        let boxes = hover_boxes(&hovered.output);
        let is_original = matches!(boxes.as_slice(), [(rect, _, corner)]
            if near(rect.width(), side, NEAR)
                && near(rect.height(), side, NEAR)
                && *corner == CornerRadius::same(radius));
        if !is_original {
            failures.push(format!("{label}: hover {boxes:?}"));
        }
        let tints = lucide_tints(&scene.context, &hovered.output, Lucide::Plus, glyph, button);
        if tints != [hovered_tint] {
            failures.push(format!("{label}: hover glyph {tints:?}"));
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}

#[test]
fn 탭_줄의_더하기_칸은_원본처럼_32x36_전체에서_우클릭_메뉴를_연다() {
    let y = TITLE_HEIGHT;
    let right = CAPTURE_SIZE.x;
    for at in [
        pos2(right - ADD_CELL_PROBE, y + TAB_HEIGHT / 2.0),
        pos2(
            right - ADD_CELL_WIDTH + ADD_CELL_PROBE,
            y + TAB_HEIGHT / 2.0,
        ),
        pos2(right - ADD_CELL_WIDTH / 2.0, y + ADD_CELL_PROBE),
        pos2(
            right - ADD_CELL_WIDTH / 2.0,
            y + TAB_HEIGHT - ADD_CELL_PROBE * 2.0,
        ),
        pos2(right - ADD_CELL_WIDTH / 2.0, y + TAB_HEIGHT / 2.0),
    ] {
        let (mut scene, ..) = one_slot(&["only.rs"]);
        scene.settle(PANEL_SETTLE_FRAMES);
        scene.step(FRAME_SECONDS, pointer(at, egui::PointerButton::Secondary));
        let shown = scene.settle(DRAG_SETTLE_FRAMES);
        assert_eq!(
            texts_of(&shown.output)
                .iter()
                .filter(|text| *text == "tab.openWelcome")
                .count(),
            1,
            "{at:?}"
        );
    }
}

fn welcome_scene(is_pane: bool) -> Scene {
    let (snapshot, ..) = single_slot_snapshot(vec![synthetic_tab("Welcome", TabKind::Welcome)]);
    let mut scene = Scene::new(snapshot);
    if !is_pane {
        scene.snapshot.projects.clear();
        scene.snapshot.shell.tree = None;
        scene.snapshot.shell.focused = None;
    }
    scene.welcome = Some(WelcomeContent {
        recent: Some(Vec::new()),
        shortcuts: (0..6)
            .map(|index| WelcomeShortcutRow {
                description: format!("shortcut-{index}"),
                label: format!("key-{index}"),
            })
            .collect(),
    });
    scene
}

#[test]
fn 환영_화면의_글과_버튼과_카드는_원본_간격_class를_더한_자리에_놓인다() {
    const TITLE_LINE: f32 = 32.0;
    const HINT_LINE: f32 = 19.5;
    const BLOCK_GAP: f32 = 24.0;
    const BUTTON_HEIGHT: f32 = 36.0;
    const BUTTON_GAP: f32 = 8.0;
    const CARD_EDGE: f32 = 1.0 + 16.0;
    const CARD_GAP: f32 = 16.0;
    const ROW_STEP: f32 = 22.0;
    let mut scene = welcome_scene(true);
    let shown = scene.settle(SHORT_SETTLE_FRAMES);
    let button_top = |label: &str| access_node(&shown.output, label).expect(label).0.top();
    let button_rows = button_top("keymap.newTerminal") - button_top("app.openFolder");
    assert!(
        [0.0, BUTTON_HEIGHT + BUTTON_GAP].contains(&button_rows),
        "the keys used as labels wrap onto a second row at most: {button_rows}"
    );
    let hint = TITLE_LINE + 4.0;
    let buttons = hint + HINT_LINE + BLOCK_GAP;
    let card = buttons + button_rows + BUTTON_HEIGHT + BLOCK_GAP;
    let card_title = card + CARD_EDGE;
    let rows = card_title + TEXT_XS_LINE + CARD_GAP;
    let total = rows + ROW_STEP * 2.0 + TEXT_XS_LINE + CARD_EDGE;
    let pane_top = TITLE_HEIGHT + TAB_HEIGHT;
    let top = (pane_top + CAPTURE_SIZE.y - STATUS_HEIGHT - total) / 2.0;
    let mut failures = Vec::new();
    let mut check = |name: &str, actual: f32, expected: f32| {
        if !near(actual, top + expected, NEAR) {
            failures.push(format!("{name}: {actual} instead of {}", top + expected));
        }
    };
    check("title", line_box(&shown.output, "TAIDE").top(), 0.0);
    check(
        "hint",
        line_box(&shown.output, "app.openFolderHint").center().y,
        hint + HINT_LINE / 2.0,
    );
    check("buttons", button_top("app.openFolder"), buttons);
    let title = line_box(&shown.output, "app.keyboardShortcutsTitle");
    check("card title", title.top(), card_title);
    for (index, text) in ["shortcut-0", "shortcut-2", "shortcut-4", "key-0", "key-5"]
        .iter()
        .enumerate()
    {
        let row = [0.0, 1.0, 2.0, 0.0, 2.0][index];
        check(
            text,
            line_box(&shown.output, text).top(),
            rows + ROW_STEP * row,
        );
    }
    if !near(title.height(), TEXT_XS_LINE, NEAR) {
        failures.push(format!("card title height {}", title.height()));
    }
    let keyboards = lucide_rects(&scene.context, &shown.output, Lucide::Keyboard, 14.0);
    if keyboards.len() != 1 || !near(keyboards[0].center().y, title.center().y, NEAR) {
        failures.push(format!(
            "one size-3.5 lucide keyboard beside the title: {keyboards:?}"
        ));
    }
    assert!(failures.is_empty(), "{failures:#?}");
}

#[test]
fn 환영_화면의_글은_상자마다_원본_css처럼_줄_가운데에_놓인다() {
    let mut scene = welcome_scene(true);
    let shown = scene.settle(SHORT_SETTLE_FRAMES);
    let findings = button_audit::line_box_findings(&shown.output, Rect::EVERYTHING);
    assert!(findings.is_empty(), "{findings:#?}");
}

#[test]
fn 환영_화면의_제목과_이름과_테두리_버튼은_pane_안에서만_editor_foreground를_물려받는다() {
    for (is_pane, inherited) in [(true, EDITOR_FOREGROUND), (false, APP_FOREGROUND)] {
        let mut scene = welcome_scene(is_pane);
        scene.welcome.as_mut().unwrap().recent = Some(vec![WelcomeRecent {
            id: ProjectId::new(),
            name: "alpha".into(),
            root: "/work/alpha".into(),
            root_missing: false,
        }]);
        let shown = scene.settle(SHORT_SETTLE_FRAMES);
        let color = |text: &str| text_color(&shown.output, text);
        assert_eq!(color("TAIDE"), inherited, "{is_pane}");
        assert_eq!(color("alpha"), inherited, "{is_pane}");
        if is_pane {
            assert_eq!(color("app.openFile"), inherited);
            assert_eq!(color("keymap.newTerminal"), inherited);
        }
        assert_eq!(color("app.keyboardShortcutsTitle"), APP_FOREGROUND);
        assert_eq!(color("key-0"), APP_FOREGROUND.gamma_multiply(TITLE_OPACITY));
    }
}

fn faded_texts(output: &egui::FullOutput, text: &str) -> Vec<(f32, f32)> {
    painted_texts(output, text)
        .into_iter()
        .filter(|(position, _)| position.y < TITLE_HEIGHT + TAB_HEIGHT)
        .map(|(position, opacity)| (position.x, opacity))
        .collect()
}

fn undragged(output: &egui::FullOutput, text: &str) -> f32 {
    let texts = faded_texts(output, text);
    let [(x, _)] = texts.as_slice() else {
        panic!("{text}: {texts:?}")
    };
    *x
}

struct TabDrag {
    scene: Scene,
    project: ProjectId,
    nodes: [Rect; 3],
    resting: [f32; 3],
}

fn started_tab_drag() -> TabDrag {
    let titles = ["a.rs", "b.rs", "c.rs"];
    let (mut scene, project, _) = one_slot(&titles);
    if let PaneNode::Leaf { active, .. } =
        &mut scene.snapshot.layouts.get_mut(&project).unwrap().root
    {
        *active = None;
    }
    let shown = scene.settle(PANEL_SETTLE_FRAMES);
    let nodes = titles.map(|title| tab_node(&shown.output, title));
    let resting = titles.map(|title| undragged(&shown.output, title));
    scene.step(FRAME_SECONDS, primary_button(nodes[0].center(), true));
    TabDrag {
        scene,
        project,
        nodes,
        resting,
    }
}

#[test]
fn 탭을_끄는_동안_옆_탭과_자리는_원본_sortable처럼_200ms_ease로_비키고_되돌아온다() {
    let TabDrag {
        mut scene,
        nodes,
        resting,
        ..
    } = started_tab_drag();
    let step = nodes[1].left() - nodes[0].left();
    let first = scene.moved(nodes[2].center());
    assert!(
        near(
            undragged(&first.output, "c.rs"),
            resting[2],
            MOTION_TOLERANCE
        ),
        "the first frame starts from the resting place: {:?}",
        faded_texts(&first.output, "c.rs")
    );
    let halfway = scene.step(SORTING_SECONDS / 2.0, Vec::new());
    for (index, title) in [(1, "b.rs"), (2, "c.rs")] {
        let x = undragged(&halfway.output, title);
        assert!(
            near(
                x,
                ease_halfway(resting[index], resting[index] - step),
                MOTION_TOLERANCE
            ),
            "{title} halfway at {x} from {}",
            resting[index]
        );
    }
    let done = scene.step(SORTING_SECONDS / 2.0, Vec::new());
    assert!(near(
        undragged(&done.output, "c.rs"),
        resting[2] - step,
        MOTION_TOLERANCE
    ));

    let outside = pos2(CAPTURE_SIZE.x / 2.0, TITLE_CONTENT_HEIGHT / 2.0);
    scene.moved(outside);
    let halfway = scene.step(SORTING_SECONDS / 2.0, Vec::new());
    assert!(near(
        undragged(&halfway.output, "c.rs"),
        ease_halfway(resting[2] - step, resting[2]),
        MOTION_TOLERANCE
    ));
}

#[test]
fn 빈_곳에_놓은_탭_미리보기는_원본_drag_overlay처럼_250ms_ease로_제자리에_돌아가고_그동안_탭은_숨는다()
 {
    let TabDrag {
        mut scene,
        nodes,
        resting,
        ..
    } = started_tab_drag();
    let outside = pos2(CAPTURE_SIZE.x / 2.0, TITLE_CONTENT_HEIGHT / 2.0);
    scene.moved(outside);
    scene.settle(DRAG_SETTLE_FRAMES);
    let released = scene.step(FRAME_SECONDS, primary_button(outside, false));
    assert!(tab_drops(&released.intents).is_empty());
    let from = resting[0] + outside.x - nodes[0].center().x;
    let overlay = |shown: &Shown| {
        faded_texts(&shown.output, "a.rs")
            .into_iter()
            .filter(|(_, opacity)| is_faded_to(*opacity, DRAG_PREVIEW_OPACITY))
            .map(|(x, _)| x)
            .collect::<Vec<_>>()
    };
    let halfway = scene.step(LANDING_SECONDS / 2.0, Vec::new());
    let shown = overlay(&halfway);
    assert!(
        matches!(shown.as_slice(), [x]
            if near(*x, ease_halfway(from, resting[0]), MOTION_TOLERANCE)),
        "{shown:?}, from {from} to {}",
        resting[0]
    );
    assert!(
        !faded_texts(&halfway.output, "a.rs")
            .iter()
            .any(|(x, opacity)| near(*x, resting[0], MOTION_TOLERANCE) && *opacity > 0.0),
        "the tab itself stays hidden until the preview lands"
    );
    assert!(!tab_drag::is_dragging(&scene.context));
    scene.step(LANDING_SECONDS / 2.0, Vec::new());
    let landed = scene.settle(PANEL_SETTLE_FRAMES);
    let texts = faded_texts(&landed.output, "a.rs");
    assert!(
        matches!(texts.as_slice(), [(x, opacity)]
            if near(*x, resting[0], MOTION_TOLERANCE) && is_faded_to(*opacity, 1.0)),
        "{texts:?}"
    );
}

#[test]
fn 옮긴_탭은_새_순서가_올_때까지_비킨_자리를_지키고_순서가_오면_튀지_않으며_미리보기는_새_자리에_닿는다()
 {
    let TabDrag {
        mut scene,
        project,
        nodes,
        resting,
    } = started_tab_drag();
    let step = nodes[1].left() - nodes[0].left();
    scene.moved(nodes[2].center());
    scene.settle(DRAG_SETTLE_FRAMES);
    let released = scene.step(FRAME_SECONDS, primary_button(nodes[2].center(), false));
    assert_eq!(
        tab_drops(&released.intents).len(),
        1,
        "{:?}",
        released.intents
    );
    let waiting = scene.settle(PANEL_SETTLE_FRAMES);
    for (title, index) in [("b.rs", 1), ("c.rs", 2)] {
        assert!(
            near(
                undragged(&waiting.output, title),
                resting[index] - step,
                MOTION_TOLERANCE
            ),
            "{title} waits where it moved to"
        );
    }
    let PaneNode::Leaf { tabs, .. } = &mut scene.snapshot.layouts.get_mut(&project).unwrap().root
    else {
        panic!("expected leaf")
    };
    let moved = tabs.remove(0);
    tabs.push(moved);
    let reordered = scene.settle(1);
    for (title, index) in [("b.rs", 1), ("c.rs", 2)] {
        assert!(
            near(
                undragged(&reordered.output, title),
                resting[index] - step,
                MOTION_TOLERANCE
            ),
            "{title} does not jump"
        );
    }
    let landed = scene.settle(DRAG_SETTLE_FRAMES * 2);
    let texts = faded_texts(&landed.output, "a.rs");
    assert!(
        matches!(texts.as_slice(), [(x, opacity)]
            if near(*x, resting[2], MOTION_TOLERANCE) && is_faded_to(*opacity, 1.0)),
        "{texts:?}"
    );
}

#[test]
fn 동작_줄이기에서는_옆_탭이_바로_비키고_놓은_미리보기도_바로_사라진다() {
    let TabDrag {
        mut scene,
        nodes,
        resting,
        ..
    } = started_tab_drag();
    css_motion::set_reduced_motion(&scene.context, true);
    let step = nodes[1].left() - nodes[0].left();
    let first = scene.moved(nodes[2].center());
    assert!(near(
        undragged(&first.output, "c.rs"),
        resting[2] - step,
        MOTION_TOLERANCE
    ));
    let outside = pos2(CAPTURE_SIZE.x / 2.0, TITLE_CONTENT_HEIGHT / 2.0);
    scene.moved(outside);
    scene.step(FRAME_SECONDS, primary_button(outside, false));
    let shown = scene.settle(1);
    let texts = faded_texts(&shown.output, "a.rs");
    assert!(
        matches!(texts.as_slice(), [(x, opacity)]
            if near(*x, resting[0], MOTION_TOLERANCE) && is_faded_to(*opacity, 1.0)),
        "{texts:?}"
    );
}

fn rail_scene_of(count: usize) -> Scene {
    let mut snapshot = fixture();
    let template = snapshot.projects[0].clone();
    snapshot
        .projects
        .extend((snapshot.projects.len()..count).map(|index| ProjectRef {
            id: ProjectId::new(),
            name: format!("rail-{index}"),
            ..template.clone()
        }));
    Scene::new(snapshot)
}

fn rail_glyphs(shown: &Shown) -> Vec<(egui::Pos2, f32)> {
    shown
        .surfaces
        .rail_icons
        .iter()
        .map(|(_, rect, _, opacity)| (rect.center(), *opacity))
        .collect()
}

#[test]
fn rail_끌기도_200ms_ease로_비키고_놓은_타일은_250ms_ease로_아이콘_자리에_돌아간다() {
    let mut scene = rail_scene_of(3);
    let shown = scene.settle(PANEL_SETTLE_FRAMES);
    let icons = [0, 1, 2]
        .map(|index| rail_node(&shown.output, &scene.snapshot.projects[index].name).center());
    let gap = icons[1].y - icons[0].y;
    scene.step(FRAME_SECONDS, primary_button(icons[0], true));
    scene.moved(icons[1]);
    let halfway = scene.step(SORTING_SECONDS / 2.0, Vec::new());
    let expected = ease_halfway(icons[1].y, icons[1].y - gap);
    assert!(
        rail_glyphs(&halfway).iter().any(|(center, opacity)| near(
            center.y,
            expected,
            MOTION_TOLERANCE
        ) && *opacity == 1.0),
        "{expected}: {:?}",
        rail_glyphs(&halfway)
    );
    let outside = pos2(CAPTURE_SIZE.x / 2.0, TITLE_CONTENT_HEIGHT / 2.0);
    scene.moved(outside);
    scene.settle(DRAG_SETTLE_FRAMES);
    scene.step(FRAME_SECONDS, primary_button(outside, false));
    let halfway = scene.step(LANDING_SECONDS / 2.0, Vec::new());
    let expected = outside + (icons[0] - outside) * EASE_HALFWAY;
    assert!(
        rail_glyphs(&halfway)
            .iter()
            .any(
                |(center, opacity)| (*center - expected).length() <= MOTION_TOLERANCE * 2.0
                    && near(*opacity, DRAG_PREVIEW_OPACITY, 0.01)
            ),
        "{expected:?}: {:?}",
        rail_glyphs(&halfway)
    );
    scene.step(LANDING_SECONDS / 2.0, Vec::new());
    let landed = scene.settle(PANEL_SETTLE_FRAMES);
    assert_eq!(
        rail_glyphs(&landed).len(),
        scene.snapshot.projects.len(),
        "the tile is gone"
    );
    assert!(
        rail_glyphs(&landed)
            .iter()
            .all(|(_, opacity)| *opacity == 1.0)
    );
}

#[test]
fn 끌기는_비킴이_끝나거나_비키던_항목이_화면에서_없어지면_다시_그리기를_요청하지_않는다() {
    let TabDrag {
        mut scene,
        project,
        nodes,
        ..
    } = started_tab_drag();
    scene.moved(nodes[2].center());
    let moving = scene.step(SORTING_SECONDS / 2.0, Vec::new());
    assert!(wants_repaint(&moving), "tabs on their way");
    let done = scene.settle(DRAG_SETTLE_FRAMES);
    assert!(!wants_repaint(&done), "tabs in their places");
    scene.moved(pos2(CAPTURE_SIZE.x / 2.0, TITLE_CONTENT_HEIGHT / 2.0));
    let moving = scene.step(SORTING_SECONDS / 2.0, Vec::new());
    assert!(wants_repaint(&moving), "tabs on their way back");
    let PaneNode::Leaf { tabs, .. } = &mut scene.snapshot.layouts.get_mut(&project).unwrap().root
    else {
        panic!("expected leaf")
    };
    tabs.truncate(1);
    let closed = scene.settle(DRAG_SETTLE_FRAMES);
    assert!(!wants_repaint(&closed), "the moving tabs were closed");

    let mut scene = rail_scene_of(3);
    let shown = scene.settle(PANEL_SETTLE_FRAMES);
    let icons =
        [0, 1].map(|index| rail_node(&shown.output, &scene.snapshot.projects[index].name).center());
    scene.step(FRAME_SECONDS, primary_button(icons[0], true));
    scene.moved(icons[1]);
    let moving = scene.step(SORTING_SECONDS / 2.0, Vec::new());
    assert!(wants_repaint(&moving), "rail icons on their way");
    scene.snapshot.shell.window_chrome.sidebar_rail_collapsed = true;
    let hidden = scene.settle(DRAG_SETTLE_FRAMES);
    assert!(!wants_repaint(&hidden), "the rail was collapsed");
}

#[test]
fn 끌리는_프로젝트_타일의_그림자는_원본_shadow_lg의_두_겹이다() {
    let mut scene = rail_scene_of(2);
    let shown = scene.settle(PANEL_SETTLE_FRAMES);
    let icon = rail_node(&shown.output, &scene.snapshot.projects[0].name).center();
    scene.step(FRAME_SECONDS, primary_button(icon, true));
    let at = pos2(CAPTURE_SIZE.x / 2.0, CAPTURE_SIZE.y / 2.0);
    scene.moved(at);
    let shown = scene.settle(1);
    let tile = Rect::from_center_size(at, egui::Vec2::splat(RAIL_BUTTON_SIDE));
    let color = Color32::from_black_alpha(26);
    let expected = [([0, 10], 15, 3.0), ([0, 4], 6, 4.0)].map(|(offset, blur, inset)| {
        let shape = css_shadow(offset, blur, color).as_shape(
            tile.shrink(inset),
            CornerRadius::same(CSS_RADIUS_MEDIUM - inset as u8),
        );
        (shape.rect, shape.blur_width)
    });
    let shadows = flat_shapes(&shown.output)
        .into_iter()
        .filter_map(|shape| match shape {
            egui::Shape::Rect(rect)
                if rect.blur_width > 0.0
                    && (rect.rect.center().x - at.x).abs() <= MOTION_TOLERANCE =>
            {
                Some((rect.rect, rect.blur_width, rect.fill))
            }
            _ => None,
        })
        .collect::<Vec<_>>();
    assert_eq!(shadows.len(), expected.len(), "{shadows:?}");
    for ((rect, blur, fill), (expected_rect, expected_blur)) in shadows.iter().zip(expected) {
        assert!(
            (rect.center() - expected_rect.center()).length() <= NEAR
                && (rect.size() - expected_rect.size()).length() <= NEAR
                && *blur == expected_blur
                && *fill == color.gamma_multiply(DRAG_PREVIEW_OPACITY),
            "{rect:?} {blur} {fill:?} instead of {expected_rect:?} {expected_blur}"
        );
    }
}

fn three_slots() -> ShellSnapshot {
    let mut snapshot = fixture();
    let project = ProjectRef {
        id: ProjectId::new(),
        ..snapshot.projects[0].clone()
    };
    let slot = ShellSlotId::new();
    snapshot
        .layouts
        .insert(project.id.clone(), surface_layout());
    let Some(ShellSlotTree::Split {
        children, sizes, ..
    }) = &mut snapshot.shell.tree
    else {
        panic!("expected split")
    };
    children.push(ShellSlotTree::Leaf {
        slot_id: slot,
        project_id: project.id.clone(),
    });
    *sizes = vec![PERCENT_TOTAL / 3.0; 3];
    snapshot.projects.push(project);
    snapshot
}

#[test]
fn 세_칸의_첫_분할선을_끌면_원본_adjust_layout_by_delta처럼_둘째_칸이_최소가_된_뒤_셋째_칸이_줄고_되돌리면_처음_배치다()
 {
    let mut scene = Scene::new(three_slots());
    scene.settle(PANEL_SETTLE_FRAMES);
    let root: &[u32] = &[];
    let divider = egui::Id::new(("shell-split", root)).with(0usize);
    let start = scene
        .context
        .read_response(divider)
        .expect("the first divider")
        .rect
        .center();
    let extent = CAPTURE_SIZE.x - PROJECT_RAIL_WIDTH - SPLIT_THICKNESS * 2.0;
    let slot = extent / 3.0;
    scene.step(FRAME_SECONDS, primary_button(start, true));
    let far = start + vec2(THREE_SLOT_PULL, 0.0);
    scene.moved(far);
    let back = start + vec2(RESIZE_DELTA, 0.0);
    scene.moved(back);
    scene.moved(far);
    let released = scene.step(FRAME_SECONDS, primary_button(far, false));
    let resized = slot_resizes(&released.intents);
    let [(_, sizes)] = resized.as_slice() else {
        panic!("{:?}", released.intents)
    };
    let widths = sizes
        .iter()
        .map(|size| size / PERCENT_TOTAL * extent)
        .collect::<Vec<_>>();
    let expected = [
        slot + THREE_SLOT_PULL,
        MIN_PANE_SIZE,
        slot * 2.0 - THREE_SLOT_PULL - MIN_PANE_SIZE,
    ];
    assert!(
        widths
            .iter()
            .zip(expected)
            .all(|(width, expected)| near(*width, expected, NEAR)),
        "{widths:?} instead of {expected:?}"
    );
}

#[test]
fn slot_분할선의_화살표와_home_end는_원본_라이브러리처럼_5퍼센트와_최소까지_움직인다() {
    let extent = CAPTURE_SIZE.x - PROJECT_RAIL_WIDTH - SPLIT_THICKNESS;
    let minimum = MIN_PANE_SIZE / extent * PERCENT_TOTAL;
    for (key, first) in [
        (
            egui::Key::ArrowLeft,
            EQUAL_HALF_PERCENT - ORIGINAL_SEPARATOR_KEYBOARD_PERCENT,
        ),
        (
            egui::Key::ArrowRight,
            EQUAL_HALF_PERCENT + ORIGINAL_SEPARATOR_KEYBOARD_PERCENT,
        ),
        (egui::Key::Home, minimum),
        (egui::Key::End, PERCENT_TOTAL - minimum),
    ] {
        let mut scene = Scene::new(fixture());
        scene.settle(PANEL_SETTLE_FRAMES);
        let root: &[u32] = &[];
        let divider = egui::Id::new(("shell-split", root)).with(0usize);
        scene
            .context
            .memory_mut(|memory| memory.request_focus(divider));
        scene.settle(1);
        let shown = scene.step(FRAME_SECONDS, key_press(key));
        let resized = slot_resizes(&shown.intents);
        assert!(
            matches!(resized.as_slice(), [(_, sizes)] if is_split_of(sizes, first)),
            "{key:?}: {resized:?} instead of {first}"
        );
    }
}

fn sidebar_share(width: f32, window: f32) -> f32 {
    width / (window - PROJECT_RAIL_WIDTH - SPLIT_THICKNESS)
}

fn scaled_sidebar(width: f32, from: f32, to: f32) -> f32 {
    sidebar_share(width, from) * (to - PROJECT_RAIL_WIDTH - SPLIT_THICKNESS)
}

#[test]
fn 사이드바는_원본_preserve_relative_size처럼_창_폭에_비례하고_최소_180px와_40퍼센트를_지키며_다시_켜면_240px이다()
 {
    let (mut scene, ..) = one_slot(&["only.rs"]);
    let window = CAPTURE_SIZE.x;
    assert!(near(
        scene.sidebar_width(),
        ORIGINAL_EXPLORER_DEFAULT_PX,
        NEAR
    ));
    scene.size.x = WIDER_WINDOW;
    let wider = scene.sidebar_width();
    let expected = scaled_sidebar(ORIGINAL_EXPLORER_DEFAULT_PX, window, WIDER_WINDOW);
    assert!(near(wider, expected, NEAR), "{wider} instead of {expected}");
    scene.size.x = window;
    assert!(near(
        scene.sidebar_width(),
        ORIGINAL_EXPLORER_DEFAULT_PX,
        NEAR
    ));
    scene.size.x = NARROW_WINDOW;
    let narrow = scene.sidebar_width();
    assert!(near(narrow, ORIGINAL_EXPLORER_MIN_PX, NEAR), "{narrow}");
    scene.size.x = window;
    let restored = scene.sidebar_width();
    let expected = scaled_sidebar(ORIGINAL_EXPLORER_MIN_PX, NARROW_WINDOW, window);
    assert!(
        near(restored, expected, NEAR),
        "the minimum becomes the new share: {restored} instead of {expected}"
    );

    let (mut restarted, ..) = one_slot(&["only.rs"]);
    restarted.size.x = WIDER_WINDOW;
    assert!(
        near(
            restarted.sidebar_width(),
            ORIGINAL_EXPLORER_DEFAULT_PX,
            NEAR
        ),
        "the width is not stored, so a new window starts from the default"
    );
}

#[test]
fn 전체_화면이나_최대화로_열리는_창은_다_커진_폭에서_240px로_시작하고_누른_뒤에는_비율을_지킨다() {
    for enlarged in [[true, false], [false, true]] {
        let (mut scene, ..) = one_slot(&["only.rs"]);
        scene.sidebar_width();
        scene.enlarged = enlarged;
        scene.size.x = WIDER_WINDOW;
        assert!(near(
            scene.sidebar_width(),
            ORIGINAL_EXPLORER_DEFAULT_PX,
            NEAR
        ));
        scene.step(FRAME_SECONDS, key_press(egui::Key::A));
        scene.enlarged = [false; 2];
        scene.size.x = CAPTURE_SIZE.x;
        let windowed = scene.sidebar_width();
        let expected = scaled_sidebar(ORIGINAL_EXPLORER_DEFAULT_PX, WIDER_WINDOW, CAPTURE_SIZE.x)
            .max(ORIGINAL_EXPLORER_MIN_PX);
        assert!(
            near(windowed, expected, NEAR),
            "{windowed} instead of {expected}"
        );
        scene.enlarged = enlarged;
        scene.size.x = WIDER_WINDOW;
        let restored = scene.sidebar_width();
        let expected = scaled_sidebar(windowed, CAPTURE_SIZE.x, WIDER_WINDOW);
        assert!(
            near(restored, expected, NEAR),
            "{restored} instead of {expected}"
        );
    }
}

#[test]
fn slot이_나뉘거나_합쳐지면_원본이_셸을_다시_만들듯_사이드바는_240px에서_시작하고_분할선을_끌면_비율을_지킨다()
 {
    let split = fixture();
    let mut single = split.clone();
    let Some(ShellSlotTree::Split { children, .. }) = &split.shell.tree else {
        panic!("expected split")
    };
    single.shell.tree = Some(children[0].clone());
    let mut scene = Scene::new(single.clone());
    assert!(near(
        scene.sidebar_width(),
        ORIGINAL_EXPLORER_DEFAULT_PX,
        NEAR
    ));
    scene.snapshot = split;
    let widths = scene
        .settle(PANEL_SETTLE_FRAMES)
        .surfaces
        .explorer_rects
        .iter()
        .map(Rect::width)
        .collect::<Vec<_>>();
    assert!(
        widths.len() == 2
            && widths
                .iter()
                .all(|width| near(*width, ORIGINAL_EXPLORER_DEFAULT_PX, NEAR)),
        "{widths:?}"
    );
    let root: &[u32] = &[];
    let divider = egui::Id::new(("shell-split", root)).with(0usize);
    let start = scene.context.read_response(divider).unwrap().rect.center();
    scene.step(FRAME_SECONDS, primary_button(start, true));
    scene.moved(start + vec2(RESIZE_DELTA, 0.0));
    let widths = scene
        .settle(1)
        .surfaces
        .explorer_rects
        .iter()
        .map(Rect::width)
        .collect::<Vec<_>>();
    let half = (CAPTURE_SIZE.x - PROJECT_RAIL_WIDTH - SPLIT_THICKNESS) / 2.0;
    let share = ORIGINAL_EXPLORER_DEFAULT_PX / (half - SPLIT_THICKNESS);
    let expected = [
        share * (half + RESIZE_DELTA - SPLIT_THICKNESS),
        share * (half - RESIZE_DELTA - SPLIT_THICKNESS),
    ];
    assert!(
        widths
            .iter()
            .zip(expected)
            .all(|(width, expected)| near(*width, expected, NEAR)),
        "{widths:?} instead of {expected:?}"
    );
    scene.step(
        FRAME_SECONDS,
        primary_button(start + vec2(RESIZE_DELTA, 0.0), false),
    );
    scene.snapshot = single;
    assert!(near(
        scene.sidebar_width(),
        ORIGINAL_EXPLORER_DEFAULT_PX,
        NEAR
    ));
}

#[test]
fn 접힌_사이드바는_원본_expand_to_size처럼_접을_때의_비율을_기억해_창이_좁아졌다_넓어져도_240px로_펼쳐진다()
 {
    let (mut scene, project, _) = one_slot(&["only.rs"]);
    let window = CAPTURE_SIZE.x;
    scene.sidebar_width();
    scene.collapse_sidebar(&project, true);
    let collapsed = scene.settle(1);
    assert!(collapsed.surfaces.explorer_rects.is_empty());
    for width in [NARROW_WINDOW, window] {
        scene.size.x = width;
        scene.settle(PANEL_SETTLE_FRAMES);
    }
    scene.collapse_sidebar(&project, false);
    let expanded = scene.sidebar_width();
    assert!(
        near(expanded, ORIGINAL_EXPLORER_DEFAULT_PX, NEAR),
        "{expanded} instead of {ORIGINAL_EXPLORER_DEFAULT_PX}"
    );

    scene.collapse_sidebar(&project, true);
    scene.size.x = WIDER_WINDOW;
    scene.collapse_sidebar(&project, false);
    let wider = scene.sidebar_width();
    let expected = scaled_sidebar(ORIGINAL_EXPLORER_DEFAULT_PX, window, WIDER_WINDOW);
    assert!(near(wider, expected, NEAR), "{wider} instead of {expected}");

    scene.collapse_sidebar(&project, true);
    scene.size.x = NARROW_WINDOW;
    scene.collapse_sidebar(&project, false);
    let narrow = scene.sidebar_width();
    assert!(near(narrow, ORIGINAL_EXPLORER_MIN_PX, NEAR), "{narrow}");
    scene.size.x = window;
    let restored = scene.sidebar_width();
    let expected = scaled_sidebar(ORIGINAL_EXPLORER_MIN_PX, NARROW_WINDOW, window);
    assert!(
        near(restored, expected, NEAR),
        "opened at the minimum, the minimum becomes the new share: {restored} instead of {expected}"
    );
}

#[test]
fn 접힌_사이드바의_비율은_slot이_좁아졌다_넓어져도_그대로다() {
    let mut scene = Scene::new(fixture());
    let Some(ShellSlotTree::Split {
        children, sizes, ..
    }) = scene.snapshot.shell.tree.clone()
    else {
        panic!("expected split")
    };
    let ShellSlotTree::Leaf { project_id, .. } = &children[0] else {
        panic!("expected leaf")
    };
    scene.sidebar_width();
    scene.collapse_sidebar(project_id, true);
    for next in [NARROW_FIRST_SLOT.to_vec(), sizes] {
        let Some(ShellSlotTree::Split { sizes, .. }) = &mut scene.snapshot.shell.tree else {
            panic!("expected split")
        };
        *sizes = next;
        scene.settle(PANEL_SETTLE_FRAMES);
    }
    scene.collapse_sidebar(project_id, false);
    let expanded = scene.sidebar_width();
    assert!(
        near(expanded, ORIGINAL_EXPLORER_DEFAULT_PX, NEAR),
        "{expanded} instead of {ORIGINAL_EXPLORER_DEFAULT_PX}"
    );
}

#[test]
fn 보조_창의_접힌_사이드바도_창이_좁아졌다_넓어지면_240px로_펼쳐진다() {
    let (mut scene, project, _) = one_slot(&["only.rs"]);
    scene.show_auxiliary_window(project);
    let resting = scene.auxiliary_sidebar_width().unwrap();
    assert!(
        near(resting, ORIGINAL_EXPLORER_DEFAULT_PX, NEAR),
        "{resting}"
    );
    scene.is_auxiliary_explorer_open = false;
    for width in [NARROW_WINDOW, CAPTURE_SIZE.x] {
        scene.size.x = width;
        assert_eq!(scene.auxiliary_sidebar_width(), None);
    }
    scene.is_auxiliary_explorer_open = true;
    let expanded = scene.auxiliary_sidebar_width().unwrap();
    assert!(
        near(expanded, ORIGINAL_EXPLORER_DEFAULT_PX, NEAR),
        "{expanded} instead of {ORIGINAL_EXPLORER_DEFAULT_PX}"
    );
}

#[test]
fn slot_머리의_긴_이름은_원본_truncate처럼_닫기_버튼_4px_앞에서_줄어들고_버튼은_머리_안에_남는다() {
    let mut scene = Scene::new(fixture());
    for project in &mut scene.snapshot.projects {
        project.name = LONG_NAME.repeat(3);
    }
    let shown = scene.settle(PANEL_SETTLE_FRAMES);
    let name = scene.snapshot.projects[0].name.clone();
    let slot_right = PROJECT_RAIL_WIDTH
        + (CAPTURE_SIZE.x - PROJECT_RAIL_WIDTH - SPLIT_THICKNESS) * EQUAL_HALF_PERCENT
            / PERCENT_TOTAL;
    let content_right = slot_right - ORIGINAL_SLOT_HEADER_PADDING_X;
    let close = node_rects(&shown.output, "shellSlot.close")
        .into_iter()
        .min_by(|left, right| left.left().total_cmp(&right.left()))
        .expect("the first slot's close button");
    let label = flat_shapes(&shown.output)
        .into_iter()
        .find_map(|shape| match shape {
            egui::Shape::Text(text)
                if text.galley.text() == name
                    && text.pos.y > TITLE_HEIGHT
                    && text.pos.x > PROJECT_RAIL_WIDTH =>
            {
                Some((
                    text.galley.rect.translate(text.pos.to_vec2()),
                    text.galley.elided,
                ))
            }
            _ => None,
        })
        .expect("the slot name");
    assert!(near(close.right(), content_right, NEAR), "{close:?}");
    assert!(near(close.width(), ORIGINAL_ICON_BUTTON_PX, NEAR));
    assert!(
        label.1 && label.0.right() <= close.left() - SLOT_HEADER_GAP + NEAR,
        "{label:?} before {close:?}"
    );
    assert!(near(label.0.height(), TEXT_XS_LINE, NEAR), "{label:?}");
}

fn divider_color(output: &egui::FullOutput, line: Rect) -> Color32 {
    flat_shapes(output)
        .into_iter()
        .filter_map(|shape| match shape {
            egui::Shape::Rect(rect)
                if (rect.rect.center() - line.center()).length() <= NEAR
                    && rect.rect.width().min(rect.rect.height()) <= SPLIT_THICKNESS + NEAR =>
            {
                Some(rect.fill)
            }
            egui::Shape::LineSegment { points, stroke }
                if (points[0].lerp(points[1], 0.5) - line.center()).length() <= NEAR =>
            {
                Some(stroke.color)
            }
            _ => None,
        })
        .next_back()
        .expect("the divider line")
}

#[test]
fn 분할선의_hover_색은_원본_transition_colors처럼_150ms에_걸쳐_바뀌고_동작_줄이기에서는_바로_바뀐다()
 {
    let snapshot = fixture();
    let slot = snapshot.shell.focused.clone().unwrap();
    let root: &[u32] = &[];
    let dividers = [
        ("slot", egui::Id::new(("shell-split", root)).with(0usize)),
        ("explorer", egui::Id::new(("explorer-separator", &slot))),
        ("problems", egui::Id::new(("problems-divider", &slot))),
    ];
    let mut failures = Vec::new();
    for is_reduced in [false, true] {
        for (name, id) in dividers {
            let mut scene = Scene::new(snapshot.clone());
            scene.problems = vec![slot.clone()];
            css_motion::set_reduced_motion(&scene.context, is_reduced);
            scene.settle(SHORT_SETTLE_FRAMES);
            let target = scene.context.read_response(id).expect(name).rect;
            scene.moved(target.center());
            let first = divider_color(&scene.settle(1).output, target);
            let halfway =
                divider_color(&scene.step(COLOR_SECONDS / 2.0, Vec::new()).output, target);
            let done = divider_color(&scene.step(COLOR_SECONDS, Vec::new()).output, target);
            let is_between = halfway.r() > LINE.r() && halfway.r() < RING.r();
            let is_original = if is_reduced {
                first == RING && halfway == RING
            } else {
                first != RING && is_between
            };
            if !is_original || done != RING {
                failures.push(format!(
                    "{name}, reduced {is_reduced}: {first:?}, {halfway:?}, {done:?}"
                ));
            }
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}

#[test]
fn problems_분할선을_두_번_누르면_원본_default_size처럼_220px로_돌아간다() {
    let (mut scene, _, slot) = one_slot(&["only.rs"]);
    scene.problems = vec![slot.clone()];
    let shown = scene.settle(SHORT_SETTLE_FRAMES);
    let height = |shown: &Shown| shown.surfaces.problems[0].1.height();
    assert!(near(height(&shown), PROBLEMS_DEFAULT, NEAR));
    let divider = egui::Id::new(("problems-divider", &slot));
    let start = scene.context.read_response(divider).unwrap().rect.center();
    let moved = start + vec2(0.0, PROBLEMS_PULL);
    scene.step(FRAME_SECONDS, primary_button(start, true));
    scene.moved(moved);
    scene.step(FRAME_SECONDS, primary_button(moved, false));
    let resized = scene.settle(CLICK_COUNT_RESET_FRAMES);
    assert!(
        near(height(&resized), PROBLEMS_DEFAULT - PROBLEMS_PULL, NEAR),
        "{}",
        height(&resized)
    );
    let at = scene.context.read_response(divider).unwrap().rect.center();
    for _ in 0..2 {
        scene.step(FRAME_SECONDS, pointer(at, egui::PointerButton::Primary));
    }
    let restored = scene.settle(SHORT_SETTLE_FRAMES);
    assert!(
        near(height(&restored), PROBLEMS_DEFAULT, NEAR),
        "{}",
        height(&restored)
    );
}

#[test]
fn 프로젝트가_넘친_rail은_스크롤되지만_원본처럼_막대를_그리지_않는다() {
    let mut scene = rail_scene_of(MANY_PROJECTS);
    let shown = scene.settle(PANEL_SETTLE_FRAMES);
    let first = scene.snapshot.projects[2].name.clone();
    let before = rail_node(&shown.output, &first).top();
    let at = pos2(PROJECT_RAIL_WIDTH / 2.0, CAPTURE_SIZE.y / 2.0);
    scene.moved(at);
    scene.step(
        FRAME_SECONDS,
        vec![egui::Event::MouseWheel {
            unit: egui::MouseWheelUnit::Point,
            delta: vec2(0.0, WHEEL_DELTA),
            phase: egui::TouchPhase::Move,
            modifiers: egui::Modifiers::NONE,
        }],
    );
    let shown = scene.settle(WHEEL_SETTLE_FRAMES);
    let after = rail_node(&shown.output, &first).top();
    assert!(after < before, "{before} -> {after}");
    let bars = flat_shapes(&shown.output)
        .into_iter()
        .filter_map(|shape| match shape {
            egui::Shape::Rect(rect)
                if rect.fill.a() > 0
                    && rect.rect.right() <= PROJECT_RAIL_WIDTH
                    && rect.rect.width() <= SCROLL_BAR_MAX_WIDTH
                    && rect.rect.height() > RAIL_BUTTON_SIDE =>
            {
                Some(rect.rect)
            }
            _ => None,
        })
        .collect::<Vec<_>>();
    assert!(bars.is_empty(), "{bars:?}");
}

#[test]
fn rail과_탭_줄과_slot_머리의_단추는_키보드로_온_초점에만_app_focus_border_테두리를_그린다() {
    let snapshot = fixture();
    let mut failures = Vec::new();
    let name = snapshot.projects[0].name.clone();
    for (label, side) in [
        ("sidebar.addProjectMenu", RAIL_BUTTON_SIDE),
        ("sidebar.settingsAriaLabel", RAIL_BUTTON_SIDE),
        (name.as_str(), RAIL_BUTTON_SIDE),
        ("tab.newTabMenu", ADD_BUTTON_SIDE),
        ("shellSlot.close", ORIGINAL_ICON_BUTTON_PX),
    ] {
        for is_keyboard in [true, false] {
            let mut scene = Scene::new(snapshot.clone());
            taide_native_ui::ui_focus::install(&scene.context);
            let shown = scene.settle(PANEL_SETTLE_FRAMES);
            let update = shown.output.platform_output.accesskit_update.unwrap();
            let node = update
                .nodes
                .iter()
                .find(|(_, node)| {
                    node.label() == Some(label)
                        && node.role() != egui::accesskit::Role::Label
                        && node
                            .bounds()
                            .is_some_and(|bounds| near((bounds.x1 - bounds.x0) as f32, side, NEAR))
                })
                .unwrap_or_else(|| panic!("{label}"));
            let bounds = node.1.bounds().unwrap();
            let center = pos2(
                ((bounds.x0 + bounds.x1) / 2.0) as f32,
                ((bounds.y0 + bounds.y1) / 2.0) as f32,
            );
            if !is_keyboard {
                let corner = pos2(CAPTURE_SIZE.x / 2.0, TITLE_CONTENT_HEIGHT / 2.0);
                scene.step(FRAME_SECONDS, pointer(corner, egui::PointerButton::Primary));
            }
            let id = scene
                .context
                .viewport(|viewport| viewport.prev_pass.widgets.clone())
                .layers()
                .flat_map(|(_, widgets)| widgets.iter())
                .find(|widget| widget.id.accesskit_id() == node.0 && widget.rect.contains(center))
                .map(|widget| widget.id)
                .unwrap_or_else(|| panic!("{label}: no widget"));
            scene.context.memory_mut(|memory| memory.request_focus(id));
            let shown = scene.settle(PANEL_SETTLE_FRAMES);
            let outlines = flat_shapes(&shown.output)
                .into_iter()
                .filter(|shape| {
                    matches!(shape, egui::Shape::Rect(rect)
                        if rect.stroke.color == RING
                            && near(rect.rect.width(), side, NEAR)
                            && (rect.rect.center() - center).length() <= NEAR)
                })
                .count();
            if outlines != usize::from(is_keyboard) {
                failures.push(format!(
                    "{label}, keyboard {is_keyboard}: {outlines} outlines"
                ));
            }
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}
