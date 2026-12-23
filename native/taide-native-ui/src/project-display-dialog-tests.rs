use egui::{Key, Modifiers};

use super::*;
use crate::project_rail::RailColors;

const SCREEN: [f32; 2] = [1024.0, 900.0];
const FRAME_SECONDS: f64 = 1.0 / 60.0;
const COLOR: Color32 = Color32::GRAY;
const SIDEBAR: Color32 = Color32::from_rgb(11, 12, 13);
const MUTED: Color32 = Color32::from_rgb(21, 22, 23);
const LANE_RED: u8 = 240;
const LANE_THREE: usize = 2;
const SETTLE_FRAMES: usize = 30;
const EXIT_FRAMES: usize = 15;

type Painted = Vec<(String, Rect, Color32)>;

fn colors() -> ShellColors {
    ShellColors {
        background: COLOR,
        foreground: COLOR,
        sidebar: SIDEBAR,
        explorer: COLOR,
        muted: MUTED,
        section_header: COLOR,
        border: COLOR,
        focus_border: COLOR,
        tab_border: COLOR,
        tab_bar: COLOR,
        active_tab: COLOR,
        inactive_tab: COLOR,
        active_indicator: COLOR,
        active_tab_foreground: COLOR,
        inactive_tab_foreground: COLOR,
        preview_tab_foreground: COLOR,
        dirty_dot: COLOR,
        list_hover: COLOR,
        editor_background: COLOR,
        editor_foreground: COLOR,
        drop_target: COLOR,
        rail: RailColors {
            item_hover: COLOR,
            item_active: COLOR,
            accent: COLOR,
            agent_working: COLOR,
            agent_awaiting: COLOR,
            agent_idle: COLOR,
            agent_unknown: COLOR,
            lanes: std::array::from_fn(|lane| Color32::from_rgb(LANE_RED, lane as u8, 0)),
        },
    }
}

struct Harness {
    context: egui::Context,
    dialog: ProjectDisplayDialog,
    time: f64,
}

impl Harness {
    fn new() -> Self {
        let context = egui::Context::default();
        context.enable_accesskit();
        Self {
            context,
            dialog: ProjectDisplayDialog::default(),
            time: 0.0,
        }
    }

    fn frame(
        &mut self,
        events: Vec<egui::Event>,
    ) -> (
        Option<(ProjectId, ProjectDisplayPatch)>,
        egui::FullOutput,
        Painted,
    ) {
        self.time += FRAME_SECONDS;
        let colors = colors();
        let mut result = None;
        let mut painted = Vec::new();
        let dialog = &mut self.dialog;
        let mut output = self.context.run_ui(
            egui::RawInput {
                screen_rect: Some(Rect::from_min_size(
                    egui::Pos2::ZERO,
                    vec2(SCREEN[0], SCREEN[1]),
                )),
                time: Some(self.time),
                events,
                ..Default::default()
            },
            |ui| {
                result = dialog.show(
                    ui.ctx(),
                    &colors,
                    &|key| key.to_owned(),
                    &mut |_, rect, icon, color| painted.push((format!("{icon:?}"), rect, color)),
                );
            },
        );
        output.textures_delta.clear();
        (result, output, painted)
    }

    /// Opens the dialog and lets the modal area finish its invisible sizing pass.
    fn open(&mut self, project: &ProjectRef) {
        self.dialog.open(project);
        let _ = self.settle();
    }

    /// Repaints until the centered modal area keeps the same rect, as a content height change
    /// re-centers it on the next frame, and its opening zoom has finished.
    fn settle(&mut self) -> egui::FullOutput {
        let mut previous = None;
        for _ in 0..SETTLE_FRAMES {
            let (_, output, _) = self.frame(Vec::new());
            let rect = self
                .context
                .memory(|memory| memory.area_rect(Id::new(DIALOG_ID)));
            let is_zooming = self
                .context
                .layer_transform_to_global(crate::modal::layer_id(Id::new(DIALOG_ID)))
                .is_some();
            if rect.is_some() && rect == previous && !is_zooming {
                return output;
            }
            previous = rect;
        }
        panic!("project display dialog layout did not settle");
    }

    fn click(&mut self, label: &str) -> Option<(ProjectId, ProjectDisplayPatch)> {
        let output = self.settle();
        let (rect, _, _) = node(&output, label).unwrap_or_else(|| panic!("{label}"));
        self.frame(click(rect.center())).0
    }
}

fn node(
    output: &egui::FullOutput,
    label: &str,
) -> Option<(Rect, Option<egui::accesskit::Toggled>, bool)> {
    output
        .platform_output
        .accesskit_update
        .as_ref()?
        .nodes
        .iter()
        .find_map(|(_, node)| {
            (node.label() == Some(label)).then(|| {
                node.bounds().map(|bounds| {
                    (
                        Rect::from_min_max(
                            egui::pos2(bounds.x0 as f32, bounds.y0 as f32),
                            egui::pos2(bounds.x1 as f32, bounds.y1 as f32),
                        ),
                        node.toggled(),
                        node.is_disabled(),
                    )
                })
            })?
        })
}

fn has_text(output: &egui::FullOutput, needle: &str) -> bool {
    output.shapes.iter().any(
        |clipped| matches!(&clipped.shape, egui::Shape::Text(text) if text.galley.text() == needle),
    )
}

fn click(position: egui::Pos2) -> Vec<egui::Event> {
    [true, false]
        .into_iter()
        .map(|pressed| egui::Event::PointerButton {
            pos: position,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        })
        .fold(
            vec![egui::Event::PointerMoved(position)],
            |mut events, event| {
                events.push(event);
                events
            },
        )
}

fn key(key: Key) -> Vec<egui::Event> {
    [true, false]
        .into_iter()
        .map(|pressed| egui::Event::Key {
            key,
            physical_key: None,
            pressed,
            repeat: false,
            modifiers: Modifiers::NONE,
        })
        .collect()
}

fn project(display: ProjectDisplay) -> ProjectRef {
    ProjectRef {
        id: ProjectId::new(),
        root: "/synthetic/alpha".into(),
        name: "alpha".into(),
        display,
        root_missing: false,
    }
}

fn axes(patch: &ProjectDisplayPatch) -> [Option<&str>; 3] {
    [
        patch.icon.as_deref(),
        patch.label.as_deref(),
        patch.color.as_deref(),
    ]
}

#[test]
fn 열기는_저장된_표시로_필드를_다시_채우고_저장은_세_축과_대기_실패유지_성공닫힘을_지킨다() {
    let mut harness = Harness::new();
    let alpha = project(ProjectDisplay {
        icon: Some("rocket".into()),
        label: Some("  가나다라마".into()),
        color: Some("lane3".into()),
    });
    harness.open(&alpha);
    assert_eq!(harness.dialog.mode, DisplayMode::Label);
    assert_eq!(harness.dialog.label, "  가나");
    assert_eq!(harness.dialog.icon, "rocket");
    assert_eq!(harness.dialog.lane, Some(LANE_THREE));
    let (_, output, painted) = harness.frame(Vec::new());
    assert!(has_text(&output, "project.displayDialogTitle"));
    assert!(has_text(&output, "가나"));
    assert!(painted.is_empty(), "label preview draws text: {painted:?}");
    assert_eq!(
        node(&output, "project.displayModeLabel").unwrap().1,
        Some(egui::accesskit::Toggled::True)
    );
    assert_eq!(
        node(&output, "project.displayColor 3").unwrap().1,
        Some(egui::accesskit::Toggled::True)
    );
    let _ = harness.frame(Vec::new());
    assert!(
        harness
            .context
            .memory(|memory| memory.has_focus(Id::new(LABEL_ID)))
    );
    let (id, patch) = harness.click("common.save").expect("save submits");
    assert_eq!(id, alpha.id);
    assert_eq!(axes(&patch), [Some(""), Some("가나"), Some("lane3")]);
    let (_, output, _) = harness.frame(Vec::new());
    assert!(
        node(&output, "common.save").unwrap().2,
        "pending disables save"
    );
    assert!(harness.click("common.save").is_none());
    harness.dialog.finish(false);
    assert!(harness.dialog.is_open());
    assert_eq!(harness.dialog.label, "  가나");
    harness.dialog.finish(true);
    assert!(harness.dialog.is_open(), "only a pending save settles");
    assert!(harness.click("common.save").is_some());
    harness.dialog.finish(true);
    assert!(!harness.dialog.is_open());
    let (result, output, _) = harness.frame(Vec::new());
    assert!(result.is_none());
    assert!(
        has_text(&output, "project.displayDialogTitle"),
        "the closed dialog fades out"
    );
    let (_, output, _) =
        (0..EXIT_FRAMES).fold(harness.frame(Vec::new()), |_, _| harness.frame(Vec::new()));
    assert!(!has_text(&output, "project.displayDialogTitle"));

    harness.open(&project(ProjectDisplay {
        icon: Some("constructor".into()),
        label: Some(" ".into()),
        color: Some("lane13".into()),
    }));
    assert_eq!(harness.dialog.mode, DisplayMode::Icon);
    assert_eq!(harness.dialog.icon, "folder");
    assert_eq!(harness.dialog.lane, None);
    let _ = harness.frame(Vec::new());
    let _ = harness.frame(key(Key::Escape));
    assert!(!harness.dialog.is_open());
}

#[test]
fn 라벨_모드는_제어문자와_4코드포인트를_자르고_빈_라벨이면_저장을_막으며_미리보기는_폴더로_돌아간다()
 {
    let mut harness = Harness::new();
    harness.open(&project(ProjectDisplay::default()));
    assert_eq!(harness.dialog.mode, DisplayMode::Default);
    let (_, output, painted) = harness.frame(Vec::new());
    assert!(!node(&output, "common.save").unwrap().2);
    assert!(
        painted
            .iter()
            .any(|(icon, rect, color)| icon == "Project(None)"
                && rect.width() == crate::project_rail::PROJECT_GLYPH_ICON_SIZE
                && *color == MUTED)
    );
    assert!(harness.click("project.displayModeLabel").is_none());
    let (_, output, painted) = harness.frame(Vec::new());
    assert!(node(&output, "common.save").unwrap().2, "empty label");
    assert!(
        painted.iter().any(|(icon, _, _)| icon == "Project(None)"),
        "empty label previews the folder"
    );
    assert!(
        harness
            .context
            .memory(|memory| memory.has_focus(Id::new(LABEL_ID)))
    );
    let _ = harness.frame(vec![egui::Event::Text("\u{7}A".into())]);
    assert_eq!(harness.dialog.label, "A");
    let _ = harness.frame(vec![egui::Event::Text(" B C".into())]);
    assert_eq!(harness.dialog.label, "A B ");
    let _ = harness.frame(vec![egui::Event::Text("D".into())]);
    assert_eq!(harness.dialog.label, "A B ");
    let (_, output, _) = harness.frame(Vec::new());
    assert!(has_text(&output, "A B"));
    assert!(!node(&output, "common.save").unwrap().2);
    let (_, patch) = harness.click("common.save").unwrap();
    assert_eq!(axes(&patch), [Some(""), Some("A B"), Some("")]);
    harness.dialog.finish(false);
    assert!(harness.click("project.displayModeDefault").is_none());
    let (_, patch) = harness.click("common.save").unwrap();
    assert_eq!(axes(&patch), [Some(""), Some(""), Some("")]);
}

#[test]
fn 아이콘_모드는_cmdk처럼_검색_정렬_첫항목_선택과_화살표_enter_클릭으로_고른다() {
    let mut harness = Harness::new();
    harness.open(&project(ProjectDisplay {
        icon: Some("rocket".into()),
        ..Default::default()
    }));
    let (_, output, painted) = harness.frame(Vec::new());
    let catalog = painted
        .iter()
        .filter(|(icon, rect, color)| {
            icon.starts_with("Project(Some") && rect.width() == ICON_GLYPH_SIZE && *color == COLOR
        })
        .count();
    assert_eq!(catalog, PROJECT_ICONS.len());
    assert_eq!(
        node(&output, "rocket").map(|(_, toggled, _)| toggled),
        Some(Some(egui::accesskit::Toggled::True))
    );
    assert_eq!(
        node(&output, "code").map(|(_, toggled, _)| toggled),
        Some(Some(egui::accesskit::Toggled::False))
    );
    assert_eq!(harness.dialog.cursor, 0, "cmdk selects the first item");
    let _ = harness.settle();
    let search = harness
        .context
        .read_response(Id::new(SEARCH_ID))
        .expect("icon search is rendered")
        .rect;
    let _ = harness.frame(click(search.center()));
    assert!(
        harness
            .context
            .memory(|memory| memory.has_focus(Id::new(SEARCH_ID)))
    );
    let _ = harness.frame(vec![egui::Event::Text("git".into())]);
    assert_eq!(icon_matches("git"), ["git-branch", "git-fork"]);
    assert_eq!(icon_matches("XML"), ["code-xml"]);
    assert_eq!(harness.dialog.cursor, 0);
    let _ = harness.frame(key(Key::ArrowDown));
    assert_eq!(harness.dialog.cursor, 1);
    let _ = harness.frame(key(Key::ArrowDown));
    assert_eq!(harness.dialog.cursor, 1, "cmdk does not loop by default");
    let _ = harness.frame(key(Key::Home));
    assert_eq!(harness.dialog.cursor, 0);
    let _ = harness.frame(key(Key::End));
    let _ = harness.frame(key(Key::Enter));
    assert_eq!(harness.dialog.icon, "git-fork");
    assert_eq!(harness.dialog.search, "git");
    assert!(harness.dialog.is_open(), "Enter chooses instead of saving");
    let _ = harness.frame(vec![egui::Event::Text("zzz".into())]);
    let (_, output, _) = harness.frame(Vec::new());
    assert!(has_text(&output, "palette.noResults"));
    let _ = harness.frame(key(Key::Enter));
    assert_eq!(harness.dialog.icon, "git-fork");
    assert!(harness.click("project.displayModeDefault").is_none());
    assert!(harness.click("project.displayModeIcon").is_none());
    assert!(
        harness.dialog.search.is_empty(),
        "remounted search is empty"
    );
    assert!(harness.click("globe").is_none());
    assert_eq!(harness.dialog.icon, "globe");
    assert!(harness.click("project.displayColor 12").is_none());
    let (_, output, painted) = harness.frame(Vec::new());
    assert_eq!(
        node(&output, "project.displayColor 12").unwrap().1,
        Some(egui::accesskit::Toggled::True)
    );
    let lane = Color32::from_rgb(LANE_RED, (PROJECT_COLOR_TOKENS.len() - 1) as u8, 0);
    assert!(
        painted
            .iter()
            .any(|(icon, rect, color)| icon == "Project(Some(\"globe\"))"
                && rect.width() == crate::project_rail::PROJECT_GLYPH_ICON_SIZE
                && *color == lane),
        "preview uses the chosen icon and lane: {painted:?}"
    );
    let (_, patch) = harness.click("common.save").unwrap();
    assert_eq!(axes(&patch), [Some("globe"), Some(""), Some("lane12")]);
    harness.dialog.finish(false);
    assert!(harness.click("project.displayColor 12").is_none());
    assert_eq!(harness.dialog.lane, None);
    assert!(harness.click("common.cancel").is_none());
    assert!(!harness.dialog.is_open());
}

#[test]
fn 아이콘_검색은_빈_검색어면_카탈로그_전체를_보이고_같은_점수는_카탈로그_순서를_지킨다() {
    let catalog = PROJECT_ICONS.iter().map(|(id, _)| *id).collect::<Vec<_>>();
    assert_eq!(icon_matches(""), catalog);
    let position = |id: &str| catalog.iter().position(|candidate| *candidate == id);
    for search in ["c", "git", "s"] {
        let matches = icon_matches(search);
        let mut ties = 0;
        for pair in matches.windows(2) {
            let left = crate::command_score::score(pair[0], search);
            let right = crate::command_score::score(pair[1], search);
            assert!(left >= right, "{search:?}: {pair:?}");
            if left == right {
                ties += 1;
                assert!(
                    position(pair[0]) < position(pair[1]),
                    "{search:?}: {pair:?}"
                );
            }
        }
        assert!(ties > 0, "{search:?}: {matches:?}");
        assert!(
            matches
                .iter()
                .all(|id| crate::command_score::score(id, search) > 0.0)
        );
    }
}

#[test]
fn 아이콘_목록은_카탈로그가_넘쳐도_원본_command_list처럼_scrollbar를_숨긴다() {
    let mut harness = Harness::new();
    harness.open(&project(ProjectDisplay {
        icon: Some("rocket".into()),
        ..Default::default()
    }));
    let output = harness.settle();
    let (first, _, _) = node(&output, PROJECT_ICONS[0].0).unwrap();
    let (last, _, _) = node(&output, PROJECT_ICONS[PROJECT_ICONS.len() - 1].0).unwrap();
    assert!(
        last.bottom() - first.top() > ICON_LIST_MAX_HEIGHT,
        "the catalog overflows the list: {first:?} {last:?}"
    );
    assert!(
        !output
            .platform_output
            .accesskit_update
            .as_ref()
            .unwrap()
            .nodes
            .iter()
            .any(|(_, node)| node.role() == egui::accesskit::Role::ScrollBar),
        "command.tsx CommandList scrollbar-hidden"
    );
}

#[test]
fn 표시_대화상자는_공용_dialog로_x와_바깥_클릭에_닫히고_tab은_라디오부터_버튼까지_돈다() {
    let mut harness = Harness::new();
    let alpha = project(ProjectDisplay::default());
    harness.open(&alpha);
    let output = harness.settle();
    assert!(
        output
            .platform_output
            .accesskit_update
            .as_ref()
            .unwrap()
            .nodes
            .iter()
            .any(|(_, node)| node.role() == egui::accesskit::Role::Dialog)
    );
    let focused = |harness: &Harness| harness.context.memory(|memory| memory.focused());
    let first = focused(&harness);
    let tabbable = DISPLAY_MODES.len() + colors().rail.lanes.len() + 3;
    for _ in 0..tabbable {
        harness.frame(key(Key::Tab));
    }
    harness.frame(Vec::new());
    assert_eq!(focused(&harness), first, "Tab stays inside and wraps");
    assert!(harness.click("common.close").is_none());
    assert!(!harness.dialog.is_open(), "the corner X closes");

    harness.open(&alpha);
    let _ = harness.settle();
    harness.frame(click(egui::pos2(2.0, 2.0)));
    assert!(!harness.dialog.is_open(), "a click outside closes");
}

#[test]
fn 표시_대화상자의_버튼은_원본_items_center_justify_center처럼_내용이_상자_가운데이고_나란한_버튼은_가운데와_높이가_같다()
 {
    let mut harness = Harness::new();
    harness.open(&project(ProjectDisplay::default()));
    let output = harness.settle();
    let screen = Rect::from_min_size(egui::Pos2::ZERO, vec2(SCREEN[0], SCREEN[1]));
    let buttons = crate::button_audit::buttons(&output, screen);
    let measured = buttons
        .iter()
        .filter(|button| button.block().is_some())
        .count();
    let findings = crate::button_audit::findings(&buttons, |_| true);
    assert!(
        measured >= DISPLAY_FOOTER_BUTTONS && findings.is_empty(),
        "{measured} of {} buttons measured: {buttons:#?} {findings:#?}",
        buttons.len()
    );
}

const DISPLAY_FOOTER_BUTTONS: usize = 2;

fn painted_text(
    output: &egui::FullOutput,
    value: &str,
) -> (egui::Pos2, std::sync::Arc<egui::Galley>) {
    output
        .shapes
        .iter()
        .find_map(|clipped| match &clipped.shape {
            egui::Shape::Text(text) if text.galley.text() == value => {
                Some((text.pos, text.galley.clone()))
            }
            _ => None,
        })
        .unwrap_or_else(|| panic!("{value} is painted"))
}

#[test]
fn 아이콘_검색은_공용_cmdk_입력줄과_좁은_빈_상태로_원본_text_xs와_muted_색을_쓴다() {
    let mut harness = Harness::new();
    harness.open(&project(ProjectDisplay {
        icon: Some("rocket".into()),
        ..Default::default()
    }));
    let output = harness.settle();
    let field = harness
        .context
        .read_response(Id::new(SEARCH_ID))
        .expect("icon search is rendered")
        .rect;
    assert_eq!(
        field.height(),
        crate::ui_command_list::INPUT_HEIGHT - BORDER_WIDTH
    );
    assert!(output.shapes.iter().any(|clipped| matches!(
        &clipped.shape,
        egui::Shape::LineSegment { points, stroke }
            if points[0].y == field.bottom() + BORDER_WIDTH / 2.0
                && *stroke == Stroke::new(BORDER_WIDTH, COLOR)
    )));
    let search = crate::lucide_icons::texture(
        &harness.context,
        crate::lucide_icons::Lucide::Search,
        ICON_GLYPH_SIZE,
    );
    assert!(output.shapes.iter().any(|clipped| matches!(
        &clipped.shape,
        egui::Shape::Mesh(mesh) if Some(mesh.texture_id) == search
            && mesh.calc_bounds().right() <= field.left()
            && mesh.vertices.iter().all(|vertex| {
                vertex.color == COLOR.gamma_multiply(crate::ui_command_list::INPUT_ICON_OPACITY)
            })
    )));
    let (_, placeholder) = painted_text(&output, "project.displayIconSearch");
    let format = &placeholder.job.sections[0].format;
    assert_eq!(format.font_id.size, TextSize::Xs.font_size());
    assert_eq!(format.color, MUTED);

    let _ = harness.frame(click(field.center()));
    let _ = harness.frame(vec![egui::Event::Text("zzz".into())]);
    let (_, output, _) = harness.frame(Vec::new());
    let (position, empty) = painted_text(&output, "palette.noResults");
    let row_left = field.left()
        - crate::ui_command_list::INPUT_GAP
        - crate::ui_command_list::INPUT_ICON_SIZE
        - crate::ui_command_list::INPUT_PADDING_X;
    let row_right = field.right() + crate::ui_command_list::INPUT_PADDING_X;
    assert!((position.x - (row_left + row_right) / 2.0).abs() <= f32::EPSILON * row_right);
    assert_eq!(empty.job.halign, egui::Align::Center);
    let format = &empty.job.sections[0].format;
    assert_eq!(format.font_id.size, TextSize::Xs.font_size());
    assert_eq!(format.color, MUTED);
}

const RADIO_BOX: f32 = 12.0;
const RADIO_GAP: f32 = 6.0;
const LAYOUT_TOLERANCE: f32 = 0.51;
const RADIO_KEYS: [&str; 3] = [
    "project.displayModeIcon",
    "project.displayModeLabel",
    "project.displayModeDefault",
];

#[derive(Clone, Copy, Debug)]
struct Disc {
    center: egui::Pos2,
    radius: f32,
    fill: Color32,
}

fn discs(output: &egui::FullOutput) -> Vec<Disc> {
    output
        .shapes
        .iter()
        .filter_map(|clipped| match &clipped.shape {
            egui::Shape::Rect(rect)
                if rect.stroke.is_empty()
                    && rect.rect.width() == rect.rect.height()
                    && rect.corner_radius == egui::CornerRadius::from(rect.rect.width() / 2.0) =>
            {
                Some(Disc {
                    center: rect.rect.center(),
                    radius: rect.rect.width() / 2.0,
                    fill: rect.fill,
                })
            }
            _ => None,
        })
        .collect()
}

fn text_box(output: &egui::FullOutput, needle: &str) -> Rect {
    output
        .shapes
        .iter()
        .find_map(|clipped| match &clipped.shape {
            egui::Shape::Text(text) if text.galley.text() == needle => {
                Some(text.galley.rect.translate(text.pos.to_vec2()))
            }
            _ => None,
        })
        .unwrap_or_else(|| panic!("missing text {needle}"))
}

fn open_with_pointer(harness: &mut Harness, project: &ProjectRef) -> egui::FullOutput {
    crate::ui_focus::install(&harness.context);
    let _ = harness.frame(click(egui::pos2(1.0, 1.0)));
    harness.open(project);
    harness.settle()
}

#[test]
fn 표시_방식_라디오는_원본_캡처처럼_12px_흰_원이고_고른_것만_가운데에_어두운_점이_있으며_글은_6px_뒤다()
 {
    const CHECKED_DOT: Color32 = Color32::from_rgb(0x25, 0x25, 0x25);
    const UNCHECKED_FACE: Color32 = Color32::WHITE;
    const CHECKED_FACE: Color32 = Color32::from_rgb(0xf3, 0xf3, 0xf3);
    let mut harness = Harness::new();
    let output = open_with_pointer(&mut harness, &project(ProjectDisplay::default()));
    let discs = discs(&output);
    let mut previous_right: Option<f32> = None;
    for (index, key) in RADIO_KEYS.into_iter().enumerate() {
        let is_checked = index + 1 == RADIO_KEYS.len();
        let text = text_box(&output, key);
        let center = egui::pos2(text.left() - RADIO_GAP - RADIO_BOX / 2.0, text.center().y);
        let around: Vec<_> = discs
            .iter()
            .filter(|disc| (disc.center - center).length() <= LAYOUT_TOLERANCE)
            .collect();
        let face = if is_checked {
            CHECKED_FACE
        } else {
            UNCHECKED_FACE
        };
        assert!(
            around.iter().any(|disc| disc.fill == face),
            "{key}: no face at {center:?} in {discs:?}"
        );
        assert_eq!(
            around.iter().any(|disc| disc.fill == CHECKED_DOT),
            is_checked,
            "{key}: {around:?}"
        );
        assert!(
            around.iter().all(|disc| disc.radius <= RADIO_BOX / 2.0),
            "{key}: {around:?}"
        );
        if let Some(right) = previous_right {
            let left = center.x - RADIO_BOX / 2.0;
            assert!((left - right - MODE_GAP).abs() <= LAYOUT_TOLERANCE, "{key}");
        }
        previous_right = Some(text.right());
    }
}

#[test]
fn 라디오의_초점_테두리는_원본_focus_visible처럼_키보드로_옮긴_초점에만_그린다() {
    let has_ring = |output: &egui::FullOutput| {
        output.shapes.iter().any(|clipped| {
            matches!(&clipped.shape, egui::Shape::Rect(rect)
                if rect.stroke.width > 0.0 && rect.rect.size() == Vec2::splat(RADIO_BOX))
        })
    };
    let mut harness = Harness::new();
    let output = open_with_pointer(&mut harness, &project(ProjectDisplay::default()));
    assert!(!has_ring(&output));
    harness.frame(key(Key::Tab));
    let output = harness.settle();
    assert!(has_ring(&output));
}

#[test]
fn 미리보기_이름과_프로젝트_이름은_원본_items_center처럼_40px_칸의_세로_가운데에_있다() {
    let mut harness = Harness::new();
    harness.open(&project(ProjectDisplay::default()));
    harness.settle();
    let (_, output, painted) = harness.frame(Vec::new());
    let preview = painted.last().expect("the preview glyph").1;
    for text in ["project.displayPreview", "alpha"] {
        let rect = text_box(&output, text);
        assert!(
            (rect.center().y - preview.center().y).abs() <= LAYOUT_TOLERANCE,
            "{text}: {rect:?} beside {preview:?}"
        );
        assert_eq!(rect.height(), TextSize::Xs.line_height(), "{text}");
    }
}

#[test]
fn 라벨_칸은_원본_label처럼_이름_글과_안내_글을_눌러도_입력에_초점을_준다() {
    for part in ["project.displayLabelField", "project.displayLabelHint"] {
        let mut harness = Harness::new();
        harness.open(&project(ProjectDisplay {
            label: Some("AB".into()),
            ..Default::default()
        }));
        let output = harness.settle();
        harness.context.memory_mut(|memory| {
            memory.surrender_focus(Id::new(LABEL_ID));
        });
        harness.frame(click(text_box(&output, part).center()));
        assert!(
            harness
                .context
                .memory(|memory| memory.has_focus(Id::new(LABEL_ID))),
            "{part}"
        );
    }
}

#[test]
fn 고른_색_단추는_원본_ring_offset_1처럼_강조색_고리_안쪽에_흰_1px_고리가_있다() {
    let mut harness = Harness::new();
    harness.open(&project(ProjectDisplay {
        color: Some("lane3".into()),
        ..Default::default()
    }));
    let output = harness.settle();
    let discs = discs(&output);
    let radius = SWATCH_SIZE / 2.0;
    let swatch = discs
        .iter()
        .find(|disc| disc.fill == Color32::from_rgb(LANE_RED, LANE_THREE as u8, 0))
        .expect("the chosen swatch");
    assert_eq!(swatch.radius, radius - BORDER_WIDTH, "border-box of size-6");
    let at = |wanted: f32, fill: Color32| {
        discs
            .iter()
            .position(|disc| {
                disc.center == swatch.center && disc.radius == wanted && disc.fill == fill
            })
            .unwrap_or_else(|| panic!("no {fill:?} disc of {wanted}: {discs:?}"))
    };
    let ring = at(
        radius + SWATCH_RING_OFFSET + SWATCH_RING_WIDTH,
        colors().rail.accent,
    );
    let gap = at(radius + SWATCH_RING_OFFSET, Color32::WHITE);
    let border = at(radius, colors().border);
    assert!(ring < gap && gap < border);
    assert_eq!(
        discs
            .iter()
            .filter(|disc| disc.fill == Color32::WHITE
                && disc.radius == radius + SWATCH_RING_OFFSET)
            .count(),
        1,
        "only the pressed swatch has the ring"
    );
}

#[test]
fn 줄어든_미리보기_이름에는_원본_truncate처럼_도움말이_뜨지_않는다() {
    const LONG_NAME_REPEAT: usize = 40;
    const HOVER_FRAMES: usize = 90;
    let mut harness = Harness::new();
    let mut alpha = project(ProjectDisplay::default());
    alpha.name = "long-name-".repeat(LONG_NAME_REPEAT);
    harness.open(&alpha);
    let shown = |output: &egui::FullOutput| {
        output
            .shapes
            .iter()
            .filter_map(|clipped| match &clipped.shape {
                egui::Shape::Text(text) if text.galley.text() == alpha.name => {
                    Some(text.galley.rect.translate(text.pos.to_vec2()))
                }
                _ => None,
            })
            .collect::<Vec<_>>()
    };
    let resting = shown(&harness.settle());
    assert_eq!(resting.len(), 1, "{resting:?}");
    harness.frame(vec![egui::Event::PointerMoved(resting[0].center())]);
    let hovered = (0..HOVER_FRAMES)
        .map(|_| harness.frame(Vec::new()).1)
        .last()
        .unwrap();
    assert_eq!(shown(&hovered).len(), resting.len());
}
