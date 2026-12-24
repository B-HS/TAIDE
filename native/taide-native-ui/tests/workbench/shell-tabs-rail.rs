use super::*;

const SCALE: f32 = 2.0;
const TOLERANCE: f32 = 0.3;
const WIDE_WINDOW: [f32; 2] = [1800.0, 800.0];
const NARROW_BAR_WINDOW: [f32; 2] = [760.0, 800.0];
const ACTIVE_TAB: Color32 = Color32::from_rgb(110, 111, 112);
const INACTIVE_TAB: Color32 = Color32::from_rgb(113, 114, 115);
const TAB_BORDER: Color32 = Color32::from_rgb(116, 117, 118);
const FOCUS_BORDER: Color32 = Color32::from_rgb(119, 120, 121);
const RAIL_LINE: Color32 = Color32::from_rgb(122, 123, 124);
const TEXT_XS: f32 = 12.0;
const TAB_HEIGHT_PX: f32 = 36.0;
const TAB_MIN_WIDTH_PX: f32 = 96.0;
const TAB_MAX_WIDTH_PX: f32 = 208.0;
const TAB_ICON_PX: f32 = 14.0;
const TAB_ACTION_PX: f32 = 16.0;
const TAB_BORDER_PX: f32 = 1.0;
const TAB_CHROME: f32 = ORIGINAL_TAB_PADDING_X_PX * 2.0
    + TAB_ICON_PX
    + ORIGINAL_TAB_GAP_PX * 2.0
    + TAB_ACTION_PX
    + TAB_BORDER_PX;
const ADD_BUTTON_PX: f32 = 24.0;
const ADD_ICON_PX: f32 = 14.0;
const ADD_AREA_PADDING_X: f32 = 4.0;
const ADD_AREA_WIDTH: f32 = ADD_BUTTON_PX + ADD_AREA_PADDING_X * 2.0;
const RAIL_CONTENT_CENTER_X: f32 = (PROJECT_RAIL_WIDTH - CSS_BORDER_WIDTH) / 2.0;
const RAIL_PADDING_Y: f32 = 8.0;
const RAIL_GAP: f32 = 4.0;
const RAIL_ADD_ICON_PX: f32 = 20.0;
const RAIL_SETTINGS_ICON_PX: f32 = 20.0;
const ACTIVE_INDICATOR: egui::Vec2 = vec2(2.0, 20.0);
const ACTIVE_INDICATOR_OFFSET: f32 = 6.0;
const GROUP_HEADER_WIDTH: f32 = 44.0;
const GROUP_HEADER_HEIGHT: f32 = 17.5;
const GROUP_PADDING_X: f32 = 4.0;
const GROUP_GAP: f32 = 2.0;
const GROUP_CHEVRON_PX: f32 = 12.0;
const UNGROUPED_BORDER_AND_PADDING: f32 = 5.0;
const MENU_SIDE_OFFSET: f32 = 4.0;
const MENU_CHROME: f32 = 5.0;
const MENU_ITEM_HEIGHT: f32 = 32.0;
const MENU_ITEM_PADDING: egui::Vec2 = vec2(8.0, 6.0);
const MENU_SEPARATOR_HEIGHT: f32 = 9.0;
const MENU_LABEL_HEIGHT: f32 = 28.0;
const MENU_RECENT_HEIGHT: f32 = 48.0;
const MENU_NAME_LINE: f32 = 20.0;
const MENU_FADE_SECONDS: f64 = 1.0;
const TAB_STATES: usize = 9;
const HOVERED_TAB_STATES: usize = 3;
const DRAGGED_TAB_COPIES: usize = 2;
const TAB_DRAG_MOVE: egui::Vec2 = vec2(60.0, 80.0);

struct Checks {
    measured: usize,
    failures: Vec<String>,
}

impl Checks {
    fn new() -> Self {
        Self {
            measured: 0,
            failures: Vec::new(),
        }
    }

    fn near(&mut self, name: &str, actual: f32, expected: f32) {
        self.measured += 1;
        if (actual - expected).abs() > TOLERANCE {
            self.failures
                .push(format!("{name}: {actual} instead of {expected}"));
        }
    }

    fn hold(&mut self, name: &str, is_true: bool) {
        self.measured += 1;
        if !is_true {
            self.failures.push(name.to_owned());
        }
    }

    fn finish(self, minimum: usize) {
        assert!(
            self.measured >= minimum,
            "{} measured, at least {minimum}",
            self.measured
        );
        assert!(self.failures.is_empty(), "{:#?}", self.failures);
    }
}

fn sweep_context() -> egui::Context {
    let context = themed_context();
    context.set_pixels_per_point(SCALE);
    context
}

fn sweep_shell() -> NativeShell {
    let shell = shell(WindowScope::Main);
    NativeShell {
        colors: ShellColors {
            border: RAIL_LINE,
            active_tab: ACTIVE_TAB,
            inactive_tab: INACTIVE_TAB,
            tab_border: TAB_BORDER,
            focus_border: FOCUS_BORDER,
            ..shell.colors
        },
        ..shell
    }
}

fn sweep_frame(
    context: &egui::Context,
    snapshot: &ShellSnapshot,
    mut surfaces: Surfaces,
    window: [f32; 2],
    time: f64,
    events: Vec<egui::Event>,
) -> (Surfaces, egui::FullOutput) {
    let input = egui::RawInput {
        screen_rect: Some(Rect::from_min_size(
            pos2(0.0, 0.0),
            vec2(window[0], window[1]),
        )),
        time: Some(time),
        events,
        ..Default::default()
    };
    let mut output = context.run_ui(input, |ui| {
        sweep_shell().show(ui, snapshot, &mut surfaces);
    });
    output.textures_delta.clear();
    (surfaces, output)
}

fn filled(output: &egui::FullOutput, fill: Color32) -> Vec<Rect> {
    flat_shapes(output)
        .into_iter()
        .filter_map(|shape| match shape {
            egui::Shape::Rect(rect) if rect.brush.is_none() && rect.fill == fill => Some(rect.rect),
            _ => None,
        })
        .collect()
}

fn smallest_around(rects: Vec<Rect>, point: egui::Pos2) -> Option<Rect> {
    rects
        .into_iter()
        .filter(|rect| rect.contains(point))
        .min_by(|a, b| a.area().total_cmp(&b.area()))
}

fn text_box(output: &egui::FullOutput, text: &str, area: Rect) -> Option<(Rect, f32)> {
    flat_shapes(output)
        .into_iter()
        .find_map(|shape| match shape {
            egui::Shape::Text(shape) if shape.galley.text() == text => {
                let rect = shape.galley.rect.translate(shape.pos.to_vec2());
                area.contains(rect.center())
                    .then(|| (rect, shape.galley.job.sections[0].format.font_id.size))
            }
            _ => None,
        })
}

fn dirty_dots(output: &egui::FullOutput, area: Rect) -> Vec<egui::Pos2> {
    flat_shapes(output)
        .into_iter()
        .filter_map(|shape| match shape {
            egui::Shape::Circle(circle)
                if circle.radius == ORIGINAL_DIRTY_DOT_RADIUS_PX
                    && area.contains(circle.center) =>
            {
                Some(circle.center)
            }
            _ => None,
        })
        .collect()
}

fn lines(output: &egui::FullOutput, color: Color32) -> Vec<Rect> {
    flat_shapes(output)
        .into_iter()
        .filter_map(|shape| match shape {
            egui::Shape::LineSegment { points, stroke } if stroke.color == color => {
                let across = if points[0].y == points[1].y {
                    vec2(0.0, stroke.width / 2.0)
                } else {
                    vec2(stroke.width / 2.0, 0.0)
                };
                Some(Rect::from_two_pos(points[0], points[1]).expand2(across))
            }
            _ => None,
        })
        .collect()
}

fn tab_box(surfaces: &Surfaces, output: &egui::FullOutput, tab: &Tab, is_active: bool) -> Rect {
    let icon = tab_slot(surfaces, tab);
    let fill = if is_active { ACTIVE_TAB } else { INACTIVE_TAB };
    smallest_around(filled(output, fill), icon.center())
        .unwrap_or_else(|| panic!("{}: no tab box around {icon:?}", tab.title))
}

fn tab_slot(surfaces: &Surfaces, tab: &Tab) -> Rect {
    surfaces
        .tab_icons
        .iter()
        .find(|(id, ..)| id == &tab.id)
        .unwrap_or_else(|| panic!("{}: no icon slot", tab.title))
        .1
}

fn trailing_node(output: &egui::FullOutput, tab: &Tab) -> Rect {
    let key = if tab.pinned {
        "tab.unpinAriaLabel"
    } else {
        "tab.closeAriaLabel"
    };
    access_node(output, &trailing_label(key, &tab.title))
        .unwrap_or_else(|| panic!("{}: no trailing button", tab.title))
        .0
}

fn check_trailing(
    checks: &mut Checks,
    context: &egui::Context,
    output: &egui::FullOutput,
    tab: &Tab,
    tab_box: Rect,
    is_hovered: bool,
) {
    let title = &tab.title;
    let button = trailing_node(output, tab);
    checks.near(
        &format!("{title} size-4 width"),
        button.width(),
        TAB_ACTION_PX,
    );
    checks.near(
        &format!("{title} size-4 height"),
        button.height(),
        TAB_ACTION_PX,
    );
    checks.near(
        &format!("{title} trailing center y"),
        button.center().y,
        tab_box.center().y,
    );
    if tab_box.width() > TAB_MIN_WIDTH_PX + TOLERANCE {
        checks.near(
            &format!("{title} trailing right inset"),
            tab_box.right() - button.right(),
            ORIGINAL_TAB_PADDING_X_PX + TAB_BORDER_PX,
        );
    }
    let dots = dirty_dots(output, tab_box);
    let icon = if tab.pinned { Lucide::Pin } else { Lucide::X };
    let glyphs = lucide_rects(context, output, icon, ORIGINAL_TAB_ACTION_ICON_PX)
        .into_iter()
        .filter(|rect| tab_box.contains(rect.center()))
        .collect::<Vec<_>>();
    let shown = if tab.dirty && !is_hovered {
        checks.hold(
            &format!("{title}: only the dot, not {glyphs:?}"),
            glyphs.is_empty(),
        );
        dots.first().copied()
    } else {
        checks.hold(
            &format!("{title}: only the glyph, not {dots:?}"),
            dots.is_empty(),
        );
        glyphs.first().map(Rect::center)
    };
    match shown {
        Some(center) => {
            checks.near(
                &format!("{title} trailing mark x"),
                center.x,
                button.center().x,
            );
            checks.near(
                &format!("{title} trailing mark y"),
                center.y,
                button.center().y,
            );
        }
        None => checks.hold(&format!("{title}: no mark in {button:?}"), false),
    }
}

fn check_tab(
    checks: &mut Checks,
    context: &egui::Context,
    (surfaces, output): (&Surfaces, &egui::FullOutput),
    tab: &Tab,
    is_active: bool,
    is_hovered: bool,
) -> Rect {
    let title = &tab.title;
    let tab_box = tab_box(surfaces, output, tab, is_active);
    let icon = tab_slot(surfaces, tab);
    let (text, size) =
        text_box(output, title, tab_box).unwrap_or_else(|| panic!("{title}: no title"));
    checks.near(&format!("{title} h-9"), tab_box.height(), TAB_HEIGHT_PX);
    checks.near(
        &format!("{title} px-3 left"),
        icon.left() - tab_box.left(),
        ORIGINAL_TAB_PADDING_X_PX,
    );
    checks.near(&format!("{title} size-3.5"), icon.width(), TAB_ICON_PX);
    checks.near(
        &format!("{title} icon center y"),
        icon.center().y,
        tab_box.center().y,
    );
    checks.near(&format!("{title} text-xs"), size, TEXT_XS);
    checks.near(
        &format!("{title} gap-1.5 after the icon"),
        text.left() - icon.right(),
        ORIGINAL_TAB_GAP_PX,
    );
    checks.near(
        &format!("{title} title center y"),
        text.center().y,
        tab_box.center().y,
    );
    let natural = text.width() + TAB_CHROME;
    checks.near(
        &format!("{title} width"),
        tab_box.width(),
        natural.clamp(TAB_MIN_WIDTH_PX, TAB_MAX_WIDTH_PX),
    );
    checks.near(
        &format!("{title} gap-1.5 before the trailing button"),
        trailing_node(output, tab).left() - text.right(),
        ORIGINAL_TAB_GAP_PX,
    );
    check_trailing(checks, context, output, tab, tab_box, is_hovered);
    let borders = lines(output, TAB_BORDER)
        .into_iter()
        .filter(|line| line.width() <= TAB_BORDER_PX && line.height() > TAB_BORDER_PX)
        .filter(|line| (line.right() - tab_box.right()).abs() <= TOLERANCE)
        .count();
    checks.hold(
        &format!("{title}: {borders} border-r lines inside the right edge"),
        borders == 1,
    );
    tab_box
}

#[test]
fn 탭은_상태마다_원본_h_9_px_3_gap_1_5_text_xs처럼_아이콘과_제목과_끝_버튼이_탭_세로_가운데이고_변경_점과_닫기가_같은_자리다()
 {
    let mark = |title: &str, change: fn(&mut Tab)| {
        let mut tab = synthetic_tab(title, TabKind::Settings);
        change(&mut tab);
        tab
    };
    let tabs = vec![
        mark("pinned.rs", |tab| tab.pinned = true),
        mark("pinned-dirty.rs", |tab| {
            tab.pinned = true;
            tab.dirty = true;
        }),
        mark("active-tab.rs", |_| {}),
        mark("q", |_| {}),
        mark("plain-tab.rs", |_| {}),
        mark("preview-tab.rs", |tab| tab.preview = true),
        mark("dirty-tab.rs", |tab| tab.dirty = true),
        synthetic_tab("agent-terminal", terminal_kind("agent-session")),
        mark(&"synthetic-long-title-".repeat(LONG_TITLE_REPEAT), |_| {}),
    ];
    let (mut snapshot, project, _) = single_slot_snapshot(tabs.clone());
    let active_id = tabs[2].id.clone();
    let PaneNode::Leaf { active, .. } = &mut snapshot.layouts.get_mut(&project).unwrap().root
    else {
        panic!("expected leaf")
    };
    *active = Some(active_id.clone());
    let context = sweep_context();
    let mut time = 0.0;
    let mut step = |events: Vec<egui::Event>| {
        time += FRAME_SECONDS;
        let surfaces = Surfaces {
            agents: [(
                project.clone(),
                vec![rail_agent(
                    "agent-session",
                    "agent",
                    AgentActivity::Working,
                    None,
                )],
            )]
            .into(),
            ..Default::default()
        };
        sweep_frame(&context, &snapshot, surfaces, WIDE_WINDOW, time, events)
    };
    step(Vec::new());
    let (surfaces, output) = step(Vec::new());
    let mut checks = Checks::new();
    let boxes = tabs
        .iter()
        .map(|tab| {
            check_tab(
                &mut checks,
                &context,
                (&surfaces, &output),
                tab,
                tab.id == active_id,
                false,
            )
        })
        .collect::<Vec<_>>();
    assert_eq!(boxes.len(), TAB_STATES);
    for (pair, tab) in boxes.windows(2).zip(&tabs) {
        checks.near(
            &format!("{} touches the next tab", tab.title),
            pair[1].left(),
            pair[0].right(),
        );
    }
    let hovered = tabs
        .iter()
        .zip(&boxes)
        .filter(|(tab, _)| tab.dirty || tab.title == "plain-tab.rs")
        .collect::<Vec<_>>();
    assert_eq!(hovered.len(), HOVERED_TAB_STATES);
    for (tab, resting) in hovered {
        step(vec![egui::Event::PointerMoved(
            tab_slot(&surfaces, tab).center(),
        )]);
        let (surfaces, output) = step(Vec::new());
        let now = check_tab(
            &mut checks,
            &context,
            (&surfaces, &output),
            tab,
            false,
            true,
        );
        checks.near(
            &format!("{} keeps its width on hover", tab.title),
            now.width(),
            resting.width(),
        );
        checks.near(
            &format!("{} keeps its place on hover", tab.title),
            now.left(),
            resting.left(),
        );
    }
    checks.finish(TAB_STATES * 15);
}

#[test]
fn 끄는_탭의_미리보기도_원본_drag_overlay_tab_item처럼_text_xs_제목을_아이콘_6px_뒤에_닫기를_제목_6px_뒤에_그린다()
 {
    let dragged = synthetic_tab("q", TabKind::Settings);
    let tabs = vec![
        synthetic_tab("active-tab.rs", TabKind::Settings),
        dragged.clone(),
    ];
    let (snapshot, ..) = single_slot_snapshot(tabs);
    let context = sweep_context();
    let mut time = 0.0;
    let mut step = |events: Vec<egui::Event>| {
        time += FRAME_SECONDS;
        sweep_frame(
            &context,
            &snapshot,
            Surfaces::default(),
            WIDE_WINDOW,
            time,
            events,
        )
    };
    step(Vec::new());
    let start = tab_slot(&step(Vec::new()).0, &dragged).center();
    step(primary_button(start, true));
    step(vec![egui::Event::PointerMoved(
        start + vec2(ABOVE_ACTIVATION_DISTANCE, 0.0),
    )]);
    step(vec![egui::Event::PointerMoved(start + TAB_DRAG_MOVE)]);
    let (surfaces, output) = step(Vec::new());
    let mut checks = Checks::new();
    let icons = surfaces
        .tab_icons
        .iter()
        .filter(|(id, ..)| *id == dragged.id)
        .map(|(_, rect, _)| *rect)
        .collect::<Vec<_>>();
    let titles = flat_shapes(&output)
        .into_iter()
        .filter_map(|shape| match shape {
            egui::Shape::Text(text) if text.galley.text() == dragged.title => Some((
                text.galley.rect.translate(text.pos.to_vec2()),
                text.galley.job.sections[0].format.font_id.size,
            )),
            _ => None,
        })
        .collect::<Vec<_>>();
    let glyphs = lucide_rects(&context, &output, Lucide::X, ORIGINAL_TAB_ACTION_ICON_PX);
    checks.hold(
        &format!("the faded tab and its preview: {icons:?} {titles:?}"),
        icons.len() == DRAGGED_TAB_COPIES && titles.len() == DRAGGED_TAB_COPIES,
    );
    for (_, size) in &titles {
        checks.near("text-xs", *size, TEXT_XS);
    }
    if let (Some(icon), Some((title, _))) = (icons.last(), titles.last()) {
        checks.near(
            "preview gap-1.5",
            title.left() - icon.right(),
            ORIGINAL_TAB_GAP_PX,
        );
        checks.near("preview center y", title.center().y, icon.center().y);
        let close = glyphs
            .iter()
            .find(|glyph| glyph.center().y > start.y + TAB_HEIGHT_PX)
            .map_or(f32::NAN, |glyph| glyph.center().x);
        checks.hold(
            &format!("preview gap-1.5 before the close glyph: {close} after {title:?}"),
            (close - title.right() - ORIGINAL_TAB_GAP_PX - TAB_ACTION_PX / 2.0).abs() <= TOLERANCE,
        );
        checks.hold(
            &format!("the preview follows the pointer: {icon:?} from {start:?}"),
            icon.center().y > start.y + TAB_HEIGHT_PX,
        );
    }
    checks.finish(6);
}

fn check_add_button(
    checks: &mut Checks,
    context: &egui::Context,
    output: &egui::FullOutput,
    case: &str,
    bar: Rect,
) {
    let button = access_node(output, "tab.newTabMenu")
        .expect("the tab bar's add button")
        .0;
    checks.near(
        &format!("{case} size-6 width"),
        button.width(),
        ADD_BUTTON_PX,
    );
    checks.near(
        &format!("{case} size-6 height"),
        button.height(),
        ADD_BUTTON_PX,
    );
    checks.near(
        &format!("{case} px-1 right"),
        bar.right() - button.right(),
        ADD_AREA_PADDING_X,
    );
    checks.near(
        &format!("{case} center y above border-b"),
        button.center().y,
        bar.top() + (TAB_HEIGHT_PX - CSS_BORDER_WIDTH) / 2.0,
    );
    let glyphs = lucide_rects(context, output, Lucide::Plus, ADD_ICON_PX);
    checks.hold(
        &format!("{case}: one size-3.5 lucide Plus, not {glyphs:?}"),
        glyphs.len() == 1,
    );
    for glyph in glyphs {
        checks.near(
            &format!("{case} plus center x"),
            glyph.center().x,
            button.center().x,
        );
        checks.near(
            &format!("{case} plus center y"),
            glyph.center().y,
            button.center().y,
        );
    }
}

#[test]
fn 탭바_더하기_버튼은_원본_px_1_items_center처럼_탭바_오른쪽_4px_하단선_위_가운데에_14px_lucide_plus를_그리고_탭은_그_32px_칸_앞에서_잘린다()
 {
    let mut checks = Checks::new();
    let many = (0..OVERFLOWING_TAB_COUNT)
        .map(|index| synthetic_tab(&format!("tab-{index:02}.rs"), TabKind::Settings))
        .collect::<Vec<_>>();
    for (case, tabs, window) in [
        (
            "one tab",
            vec![synthetic_tab("only.rs", TabKind::Settings)],
            WIDE_WINDOW,
        ),
        ("overflow", many, WIDE_WINDOW),
        (
            "narrow",
            vec![synthetic_tab("only.rs", TabKind::Settings)],
            NARROW_BAR_WINDOW,
        ),
    ] {
        let (snapshot, project, _) = single_slot_snapshot(tabs.clone());
        let context = sweep_context();
        sweep_frame(
            &context,
            &snapshot,
            Surfaces::default(),
            window,
            0.0,
            Vec::new(),
        );
        let (surfaces, output) = sweep_frame(
            &context,
            &snapshot,
            Surfaces::default(),
            window,
            FRAME_SECONDS,
            Vec::new(),
        );
        let content = surfaces
            .panes
            .iter()
            .find(|pane| pane.0 == project)
            .expect("the pane content")
            .3;
        let bar = Rect::from_min_max(
            pos2(content.left(), content.top() - TAB_HEIGHT_PX),
            content.right_top(),
        );
        check_add_button(&mut checks, &context, &output, case, bar);
        let clip = output
            .shapes
            .iter()
            .find_map(|clipped| match &clipped.shape {
                egui::Shape::Text(text)
                    if text.galley.text() == tabs[0].title && bar.contains(text.pos) =>
                {
                    Some(clipped.clip_rect)
                }
                _ => None,
            })
            .expect("the first tab title");
        checks.near(
            &format!("{case} tab list right edge"),
            clip.right(),
            bar.right() - ADD_AREA_WIDTH,
        );
    }
    checks.finish(15);
}

fn rail_scene(groups: usize, ungrouped: usize) -> ShellSnapshot {
    let mut snapshot = fixture();
    let template = snapshot.projects[0].clone();
    let slot = ShellSlotId::new();
    let projects = (0..groups + ungrouped)
        .map(|index| ProjectRef {
            id: ProjectId::new(),
            name: format!("project-{index}"),
            ..template.clone()
        })
        .collect::<Vec<_>>();
    snapshot.groups = projects
        .iter()
        .take(groups)
        .enumerate()
        .map(|(index, project)| ProjectGroup {
            id: ProjectGroupId::new(),
            name: if index == 0 {
                "group with a long name".into()
            } else {
                "g".into()
            },
            color: (index == 0).then(|| "lane3".to_owned()),
            members: vec![project.id.clone()],
            collapsed: index > 0,
        })
        .collect();
    snapshot.shell.tree = projects.first().map(|project| ShellSlotTree::Leaf {
        slot_id: slot.clone(),
        project_id: project.id.clone(),
    });
    snapshot.shell.focused = projects.first().map(|_| slot);
    snapshot.layouts = projects
        .iter()
        .map(|project| (project.id.clone(), surface_layout()))
        .collect();
    snapshot.projects = projects;
    snapshot
}

fn settled_rail(context: &egui::Context, snapshot: &ShellSnapshot) -> (Surfaces, egui::FullOutput) {
    sweep_frame(
        context,
        snapshot,
        Surfaces::default(),
        WINDOW_SIZE,
        0.0,
        Vec::new(),
    );
    sweep_frame(
        context,
        snapshot,
        Surfaces::default(),
        WINDOW_SIZE,
        FRAME_SECONDS,
        Vec::new(),
    )
}

fn check_rail_box(
    checks: &mut Checks,
    output: &egui::FullOutput,
    label: &str,
    size: egui::Vec2,
    top: f32,
) -> Rect {
    let rect = access_node(output, label)
        .unwrap_or_else(|| panic!("{label}"))
        .0;
    checks.near(&format!("{label} width"), rect.width(), size.x);
    checks.near(&format!("{label} height"), rect.height(), size.y);
    checks.near(
        &format!("{label} center x left of border-r"),
        rect.center().x,
        RAIL_CONTENT_CENTER_X,
    );
    checks.near(&format!("{label} top"), rect.top(), top);
    rect
}

fn check_group_header(
    checks: &mut Checks,
    output: &egui::FullOutput,
    group: &ProjectGroup,
    top: f32,
) -> Rect {
    let name = &group.name;
    let header = check_rail_box(
        checks,
        output,
        name,
        vec2(GROUP_HEADER_WIDTH, GROUP_HEADER_HEIGHT),
        top,
    );
    let (points, _) = group_chevron(output, header);
    let chevron = Rect::from_points(&points).center();
    checks.near(
        &format!("{name} chevron center x"),
        chevron.x,
        header.left() + GROUP_PADDING_X + GROUP_CHEVRON_PX / 2.0,
    );
    checks.near(
        &format!("{name} chevron center y"),
        chevron.y,
        header.center().y,
    );
    let (text, size) =
        text_box(output, name, header).unwrap_or_else(|| panic!("{name}: no header text"));
    checks.near(&format!("{name} text-[9px]"), size, GROUP_NAME_FONT_SIZE);
    checks.near(
        &format!("{name} text left"),
        text.left(),
        header.left() + GROUP_PADDING_X + GROUP_CHEVRON_PX + GROUP_GAP,
    );
    checks.near(
        &format!("{name} text center y"),
        text.center().y,
        header.center().y,
    );
    checks.hold(
        &format!("{name}: {text:?} stays inside px-1 of {header:?}"),
        text.right() <= header.right() - GROUP_PADDING_X + TOLERANCE,
    );
    header
}

#[test]
fn rail은_원본_w_14_border_r_items_center_gap_1_py_2처럼_그룹_머리와_프로젝트와_더하기와_설정을_55px_가운데에_4px_간격으로_쌓는다()
 {
    let button = egui::Vec2::splat(RAIL_BUTTON_SIDE);
    let body = window_body();
    let mut checks = Checks::new();
    for (groups, ungrouped) in [(2, 2), (1, 0), (0, 2)] {
        let snapshot = rail_scene(groups, ungrouped);
        let context = sweep_context();
        let (surfaces, output) = settled_rail(&context, &snapshot);
        let before = checks.failures.len();
        let mut top = body.top() + RAIL_PADDING_Y;
        for group in &snapshot.groups {
            top = check_group_header(&mut checks, &output, group, top).bottom() + RAIL_GAP;
            if !group.collapsed {
                let member = snapshot
                    .projects
                    .iter()
                    .find(|project| group.members.contains(&project.id))
                    .expect("the group's member");
                top = check_rail_box(&mut checks, &output, &member.name, button, top).bottom()
                    + RAIL_GAP;
            }
        }
        let dividers = lines(&output, RAIL_LINE)
            .into_iter()
            .filter(|line| line.height() <= CSS_BORDER_WIDTH && line.width() > RAIL_BUTTON_SIDE)
            .filter(|line| line.right() <= PROJECT_RAIL_WIDTH + TOLERANCE)
            .collect::<Vec<_>>();
        if groups > 0 && ungrouped > 0 {
            checks.hold(&format!("one border-t: {dividers:?}"), dividers.len() == 1);
            for divider in &dividers {
                checks.near("border-t top", divider.top(), top);
            }
            top += UNGROUPED_BORDER_AND_PADDING;
        } else {
            checks.hold(&format!("no border-t: {dividers:?}"), dividers.is_empty());
        }
        for project in &snapshot.projects[groups..] {
            top = check_rail_box(&mut checks, &output, &project.name, button, top).bottom()
                + RAIL_GAP;
        }
        if ungrouped == 0 {
            top += RAIL_GAP;
        }
        let indicators = filled(&output, RAIL_ACCENT);
        checks.hold(
            &format!("one active indicator: {indicators:?}"),
            indicators.len() == 1,
        );
        let active = access_node(&output, &snapshot.projects[0].name)
            .expect("the active project")
            .0;
        for indicator in indicators {
            checks.near("w-0.5", indicator.width(), ACTIVE_INDICATOR.x);
            checks.near("h-5", indicator.height(), ACTIVE_INDICATOR.y);
            checks.near(
                "-translate-x-1.5",
                indicator.left(),
                active.left() - ACTIVE_INDICATOR_OFFSET,
            );
            checks.near("top-1/2", indicator.center().y, active.center().y);
        }
        for (_, glyph, ..) in &surfaces.rail_icons {
            checks.near(
                "project glyph center x",
                glyph.center().x,
                RAIL_CONTENT_CENTER_X,
            );
        }
        checks.hold(
            &format!("{} project glyphs", surfaces.rail_icons.len()),
            surfaces.rail_icons.len() == groups.min(1) + ungrouped,
        );
        let add = check_rail_box(&mut checks, &output, "sidebar.addProjectMenu", button, top);
        let settings = check_rail_box(
            &mut checks,
            &output,
            "sidebar.settingsAriaLabel",
            button,
            body.bottom() - RAIL_PADDING_Y - RAIL_BUTTON_SIDE,
        );
        for (name, icon, size, owner) in [
            ("Plus", Lucide::Plus, RAIL_ADD_ICON_PX, add),
            (
                "Settings",
                Lucide::Settings,
                RAIL_SETTINGS_ICON_PX,
                settings,
            ),
        ] {
            let glyphs = lucide_rects(&context, &output, icon, size)
                .into_iter()
                .filter(|glyph| glyph.right() <= PROJECT_RAIL_WIDTH)
                .collect::<Vec<_>>();
            checks.hold(
                &format!("one size-5 lucide {name}: {glyphs:?}"),
                glyphs.len() == 1,
            );
            for glyph in glyphs {
                checks.near(
                    &format!("{name} center x"),
                    glyph.center().x,
                    owner.center().x,
                );
                checks.near(
                    &format!("{name} center y"),
                    glyph.center().y,
                    owner.center().y,
                );
            }
        }
        for failure in &mut checks.failures[before..] {
            *failure = format!("{groups} groups, {ungrouped} ungrouped: {failure}");
        }
    }
    checks.finish(80);
}

#[test]
fn rail_추가메뉴는_원본_side_right_align_start_p_1처럼_버튼_오른쪽_4px_위끝에서_열려_모든_항목_글자가_같은_왼쪽에서_시작한다()
 {
    let snapshot = rail_scene(2, 1);
    let recent = vec![
        WelcomeRecent {
            id: ProjectId::new(),
            name: "gamma".into(),
            root: "/work/gamma".into(),
            root_missing: false,
        },
        WelcomeRecent {
            id: ProjectId::new(),
            name: "delta".into(),
            root: "/work/delta".into(),
            root_missing: true,
        },
    ];
    let context = sweep_context();
    let mut time = 0.0;
    let mut step = |seconds: f64, events: Vec<egui::Event>| {
        time += seconds;
        let surfaces = Surfaces {
            rail: recent.clone(),
            ..Default::default()
        };
        sweep_frame(&context, &snapshot, surfaces, WINDOW_SIZE, time, events).1
    };
    step(FRAME_SECONDS, Vec::new());
    let output = step(FRAME_SECONDS, Vec::new());
    let add = access_node(&output, "sidebar.addProjectMenu")
        .expect("the add menu button")
        .0;
    step(
        FRAME_SECONDS,
        pointer(add.center(), egui::PointerButton::Primary),
    );
    step(FRAME_SECONDS, Vec::new());
    let output = step(MENU_FADE_SECONDS, Vec::new());
    let background = taide_native_ui::ui_tokens::Tokens::resolve(&context).menu_background;
    let item = welcome_text_rect(&output, "sidebar.openByPath").expect("the first item");
    let menu = smallest_around(filled(&output, background), item.center()).expect("the menu box");
    let mut checks = Checks::new();
    checks.near("sideOffset 4", menu.left(), add.right() + MENU_SIDE_OFFSET);
    checks.near("align start", menu.top(), add.top());
    let text_left = menu.left() + MENU_CHROME + MENU_ITEM_PADDING.x;
    let mut top = menu.top() + MENU_CHROME;
    let everywhere = Rect::EVERYTHING;
    for (text, height) in [
        ("sidebar.openByPath", MENU_ITEM_HEIGHT),
        ("sidebar.openViaFinder", MENU_ITEM_HEIGHT),
        ("app.recentItems", MENU_LABEL_HEIGHT),
    ] {
        if text == "app.recentItems" {
            top += MENU_SEPARATOR_HEIGHT;
        }
        let (rect, _) = text_box(&output, text, everywhere).unwrap_or_else(|| panic!("{text}"));
        checks.near(&format!("{text} left"), rect.left(), text_left);
        checks.near(
            &format!("{text} center y"),
            rect.center().y,
            top + height / 2.0,
        );
        top += height;
    }
    for project in &recent {
        let (name, _) = text_box(&output, &project.name, everywhere)
            .unwrap_or_else(|| panic!("{}", project.name));
        checks.near(&format!("{} left", project.name), name.left(), text_left);
        checks.near(
            &format!("{} top", project.name),
            name.top(),
            top + MENU_ITEM_PADDING.y,
        );
        let detail = if project.root_missing {
            format!("app.recentProjectRootMissing {}", project.root)
        } else {
            project.root.clone()
        };
        let (path, _) =
            text_box(&output, &detail, everywhere).unwrap_or_else(|| panic!("{detail}"));
        checks.near(
            &format!("{detail} top"),
            path.top(),
            top + MENU_ITEM_PADDING.y + MENU_NAME_LINE,
        );
        if project.root_missing {
            let icons = lucide_rects(&context, &output, Lucide::TriangleAlert, TEXT_XS);
            checks.hold(&format!("one warning: {icons:?}"), icons.len() == 1);
            for icon in icons {
                checks.near("warning left", icon.left(), text_left);
                checks.near("warning center y", icon.center().y, path.center().y);
                checks.near("gap-1", path.left() - icon.right(), RAIL_GAP);
            }
        } else {
            checks.near(&format!("{detail} left"), path.left(), text_left);
        }
        top += MENU_RECENT_HEIGHT;
    }
    checks.near("p-1 below the last item", menu.bottom(), top + MENU_CHROME);
    checks.finish(18);
}

fn primary(position: egui::Pos2, pressed: bool) -> egui::Event {
    egui::Event::PointerButton {
        pos: position,
        button: egui::PointerButton::Primary,
        pressed,
        modifiers: egui::Modifiers::NONE,
    }
}

const HELD_FRAMES: usize = 20;

#[test]
fn rail과_탭_줄의_더하기_메뉴는_원본_dropdown_menu_trigger처럼_누르는_순간_열리고_누른_채_항목에서_놓으면_그_항목을_고른다()
 {
    let (snapshot, _, _) = single_slot_snapshot(vec![synthetic_tab("only.rs", TabKind::Settings)]);
    for (trigger, item) in [
        ("sidebar.addProjectMenu", "sidebar.openByPath"),
        ("tab.newTabMenu", "tab.newTerminal"),
    ] {
        let context = egui::Context::default();
        context.enable_accesskit();
        let mut time = 0.0;
        let mut intents = Vec::new();
        let mut step = |events: Vec<egui::Event>, intents: &mut Vec<ShellIntent>| {
            rail_step(&context, &snapshot, &mut time, events, intents).1
        };
        step(Vec::new(), &mut intents);
        let output = step(Vec::new(), &mut intents);
        let at = access_node(&output, trigger).expect(trigger).0.center();
        step(
            vec![egui::Event::PointerMoved(at), primary(at, true)],
            &mut intents,
        );
        let mut held = step(Vec::new(), &mut intents);
        assert!(
            has_text(&held, item),
            "{trigger}: the press did not open it"
        );
        for _ in 0..HELD_FRAMES {
            held = step(Vec::new(), &mut intents);
        }
        let released = step(vec![primary(at, false)], &mut intents);
        assert!(
            has_text(&released, item),
            "{trigger}: the release closed it"
        );
        assert!(has_text(&step(Vec::new(), &mut intents), item), "{trigger}");
        step(vec![primary(at, true)], &mut intents);
        step(vec![primary(at, false)], &mut intents);
        for _ in 0..HELD_FRAMES {
            held = step(Vec::new(), &mut intents);
        }
        assert!(
            !has_text(&held, item),
            "{trigger}: a press on the trigger of an open menu closes it"
        );

        step(vec![primary(at, true)], &mut intents);
        for _ in 0..HELD_FRAMES {
            held = step(Vec::new(), &mut intents);
        }
        let row = welcome_text_rect(&held, item).expect(item).center();
        step(vec![egui::Event::PointerMoved(row)], &mut intents);
        step(Vec::new(), &mut intents);
        assert!(intents.is_empty(), "{trigger}: {intents:?}");
        step(vec![primary(row, false)], &mut intents);
        let is_chosen = |intent: &ShellIntent| {
            matches!(
                intent,
                ShellIntent::OpenProjectByPath
                    | ShellIntent::TerminalAgent(
                        taide_native_ui::intents::terminal_agent::Intent::NewTerminal { .. }
                    )
            )
        };
        assert_eq!(
            intents.iter().filter(|intent| is_chosen(intent)).count(),
            1,
            "{trigger}: {intents:?}"
        );
        for _ in 0..HELD_FRAMES {
            held = step(Vec::new(), &mut intents);
        }
        assert!(!has_text(&held, item), "{trigger}: the menu stayed open");
    }
}

#[test]
fn 탭_줄의_더하기를_우클릭하면_원본처럼_탭_줄_메뉴만_열리고_더하기_메뉴는_열리지_않는다() {
    let (snapshot, _, _) = single_slot_snapshot(vec![synthetic_tab("only.rs", TabKind::Settings)]);
    let context = egui::Context::default();
    context.enable_accesskit();
    let mut time = 0.0;
    let mut intents = Vec::new();
    let mut step = |events: Vec<egui::Event>| {
        rail_step(&context, &snapshot, &mut time, events, &mut intents).1
    };
    step(Vec::new());
    let at = access_node(&step(Vec::new()), "tab.newTabMenu")
        .expect("the add button")
        .0
        .center();
    step(pointer(at, egui::PointerButton::Secondary));
    let mut output = step(Vec::new());
    for _ in 0..HELD_FRAMES {
        output = step(Vec::new());
    }
    let texts = texts_of(&output);
    for text in ["tab.openWelcome", "tab.newUntitledFile"] {
        assert_eq!(
            texts.iter().filter(|shown| *shown == text).count(),
            1,
            "{text}: {texts:?}"
        );
    }
}
