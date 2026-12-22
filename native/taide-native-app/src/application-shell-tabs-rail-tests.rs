use crate::application::NativeApplication;
use crate::application::project_rail_tests::{
    Fixture, insert_project, isolated_state, launch, node_rect, project_ref,
};
use eframe::egui;
use std::path::PathBuf;
use std::time::{Duration, Instant};
use taide_model::ids::{ProjectGroupId, ProjectId, ShellSlotId, TabId};
use taide_model::layout::{PaneNode, Tab, TabKind};
use taide_model::project::{ProjectGroup, ShellSlotTree};
use taide_native_ui::button_audit::{self, Kind};
use taide_native_ui::presentation;
use taide_native_ui::shell::{PROJECT_RAIL_WIDTH, STATUS_HEIGHT, TAB_HEIGHT, TITLE_HEIGHT};

const DEADLINE: Duration = Duration::from_secs(10);
const WINDOW: egui::Vec2 = egui::vec2(1200.0, 800.0);
const SCALE: f32 = 2.0;
const TOLERANCE: f32 = 0.3;
const BORDER_WIDTH: f32 = 1.0;
const GROUP_NAME: &str = "group";
const PROJECT_NAMES: [&str; 3] = ["alpha", "beta", "gamma"];
const FILE_TITLES: [&str; 3] = ["pinned-main.rs", "preview-notes.md", "third-file.json"];
const ORIGINAL_TAB_PADDING_X: f32 = 12.0;
const ORIGINAL_TAB_GAP: f32 = 6.0;
const ORIGINAL_TAB_ICON: f32 = 14.0;
const ORIGINAL_TAB_ACTION: f32 = 16.0;
const ORIGINAL_TAB_ACTION_ICON: f32 = 12.0;
const ORIGINAL_TEXT_XS: f32 = 12.0;
const ORIGINAL_ADD_BUTTON: f32 = 24.0;
const ORIGINAL_ADD_ICON: f32 = 14.0;
const ORIGINAL_ADD_PADDING_X: f32 = 4.0;
const ORIGINAL_RAIL_BUTTON: f32 = 40.0;
const ORIGINAL_RAIL_ICON: f32 = 20.0;
const ORIGINAL_RAIL_PADDING_Y: f32 = 8.0;
const ORIGINAL_RAIL_GAP: f32 = 4.0;
const ORIGINAL_GROUP_HEADER: egui::Vec2 = egui::vec2(44.0, 17.5);
const ORIGINAL_UNGROUPED_BORDER_AND_PADDING: f32 = 5.0;
const MIN_MEASURED: usize = 60;

#[derive(Default)]
struct Checks {
    measured: usize,
    failures: Vec<String>,
}

impl Checks {
    fn near(&mut self, name: &str, actual: f32, expected: f32) {
        self.measured += 1;
        if (actual - expected).abs() > TOLERANCE {
            self.failures
                .push(format!("{name}: {actual} instead of {expected}"));
        }
    }
}

fn paint(application: &mut NativeApplication, context: &egui::Context) -> egui::FullOutput {
    eframe::App::logic(application, context, &mut eframe::Frame::_new_kittest());
    let mut input = egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, WINDOW)),
        ..Default::default()
    };
    input
        .viewports
        .entry(egui::ViewportId::ROOT)
        .or_default()
        .native_pixels_per_point = Some(SCALE);
    let mut output = context.run_ui(input, |ui| {
        eframe::App::ui(application, ui, &mut eframe::Frame::_new_kittest())
    });
    output.textures_delta.clear();
    output
}

fn launch_scene() -> (Fixture, egui::Context) {
    let mut fixture = Fixture {
        directory: std::env::temp_dir()
            .join(format!("taide-native-shell-tabs-rail-{}", ProjectId::new())),
        application: None,
    };
    std::fs::create_dir_all(fixture.directory.join("data")).unwrap();
    let state = isolated_state(fixture.directory.join("data"));
    let projects = PROJECT_NAMES.map(|name| {
        let root = fixture.directory.join(name);
        std::fs::create_dir_all(&root).unwrap();
        (ProjectId::new(), root.canonicalize().unwrap(), name)
    });
    for (id, root, name) in &projects {
        insert_project(&state, id, root, name, false);
    }
    let (alpha, root, _) = &projects[0];
    set_tabs(&state, alpha, root);
    {
        let slot = ShellSlotId::new();
        let mut session = state.session.write();
        session.projects = projects
            .iter()
            .map(|(id, root, name)| project_ref(id, root, name))
            .collect();
        session.groups = vec![ProjectGroup {
            id: ProjectGroupId::new(),
            name: GROUP_NAME.into(),
            color: Some("lane3".into()),
            members: vec![alpha.clone()],
            collapsed: false,
        }];
        session.active_project = Some(alpha.clone());
        session.shell_slots = Some(ShellSlotTree::Leaf {
            slot_id: slot.clone(),
            project_id: alpha.clone(),
        });
        session.focused_shell_slot = Some(slot);
    }
    let context = launch(&mut fixture, state);
    (fixture, context)
}

fn set_tabs(state: &taide_runtime::AppState, project: &ProjectId, root: &std::path::Path) {
    let files = FILE_TITLES.map(|title| {
        let path: PathBuf = root.join(title);
        std::fs::write(&path, "{}\n").unwrap();
        Tab {
            id: TabId::new(),
            kind: TabKind::File {
                path: path.to_str().unwrap().into(),
            },
            title: title.into(),
            pinned: title == FILE_TITLES[0],
            preview: title == FILE_TITLES[1],
            dirty: false,
            view_state: None,
        }
    });
    let mut layouts = state.layouts.write();
    let PaneNode::Leaf { tabs, active, .. } = &mut layouts.get_mut(project).unwrap().root else {
        panic!("the default layout is one pane")
    };
    let welcome = tabs
        .iter()
        .find(|tab| matches!(tab.kind, TabKind::Welcome))
        .cloned()
        .expect("the default welcome tab");
    *active = Some(welcome.id.clone());
    *tabs = files.into_iter().chain([welcome]).collect();
}

fn message(application: &NativeApplication, key: &str, arguments: &[(&str, &str)]) -> String {
    presentation::message(&application.locale, key, arguments)
}

fn trailing_label(application: &NativeApplication, title: &str) -> String {
    let key = if title == FILE_TITLES[0] {
        "tab.unpinAriaLabel"
    } else {
        "tab.closeAriaLabel"
    };
    message(application, key, &[("title", title)])
}

struct Scene {
    output: egui::FullOutput,
    trailing: Vec<egui::Rect>,
    add: egui::Rect,
}

fn scene(application: &mut NativeApplication, context: &egui::Context) -> Option<Scene> {
    let output = paint(application, context);
    let trailing = FILE_TITLES
        .iter()
        .map(|title| {
            node_rect(
                &output,
                &trailing_label(application, title),
                egui::Rect::EVERYTHING,
            )
        })
        .collect::<Option<Vec<_>>>()?;
    let add = node_rect(
        &output,
        &message(application, "tab.newTabMenu", &[]),
        egui::Rect::EVERYTHING,
    )?;
    let bar = egui::Rect::from_x_y_ranges(
        PROJECT_RAIL_WIDTH..=WINDOW.x,
        TITLE_HEIGHT..=TITLE_HEIGHT + TAB_HEIGHT,
    );
    let icons = button_audit::content(&output, bar)
        .into_iter()
        .filter(|content| content.kind == Kind::Icon)
        .filter(|content| content.rect.right() <= trailing[2].right())
        .count();
    let is_rail_drawn = PROJECT_NAMES
        .iter()
        .all(|name| node_rect(&output, name, rail()).is_some());
    (context.pixels_per_point() == SCALE && icons >= FILE_TITLES.len() * 2 && is_rail_drawn)
        .then_some(Scene {
            output,
            trailing,
            add,
        })
}

fn rail() -> egui::Rect {
    egui::Rect::from_min_max(
        egui::pos2(0.0, TITLE_HEIGHT),
        egui::pos2(PROJECT_RAIL_WIDTH, WINDOW.y - STATUS_HEIGHT),
    )
}

fn title_font_size(output: &egui::FullOutput, title: &str) -> Option<f32> {
    output
        .shapes
        .iter()
        .find_map(|clipped| match &clipped.shape {
            egui::Shape::Text(text)
                if text.galley.text() == title
                    && text.pos.y > TITLE_HEIGHT
                    && text.pos.y < TITLE_HEIGHT + TAB_HEIGHT =>
            {
                Some(text.galley.job.sections[0].format.font_id.size)
            }
            _ => None,
        })
}

fn check_tabs(checks: &mut Checks, scene: &Scene) {
    let center = TITLE_HEIGHT + TAB_HEIGHT / 2.0;
    let mut left = None;
    for (title, trailing) in FILE_TITLES.iter().zip(&scene.trailing) {
        let right = trailing.right() + ORIGINAL_TAB_PADDING_X + BORDER_WIDTH;
        let start = left.unwrap_or(f32::NEG_INFINITY);
        let area = egui::Rect::from_x_y_ranges(
            start.max(PROJECT_RAIL_WIDTH)..=right,
            TITLE_HEIGHT..=TITLE_HEIGHT + TAB_HEIGHT,
        );
        let content = button_audit::content(&scene.output, area);
        let text = content
            .iter()
            .filter(|content| content.kind == Kind::Text)
            .max_by(|a, b| a.rect.right().total_cmp(&b.rect.right()))
            .unwrap_or_else(|| panic!("{title}: no title in {content:?}"))
            .rect;
        let mut icons = content
            .iter()
            .filter(|content| content.kind == Kind::Icon)
            .map(|content| content.rect)
            .collect::<Vec<_>>();
        icons.sort_by(|a, b| a.left().total_cmp(&b.left()));
        let [.., icon, glyph] = icons.as_slice() else {
            panic!("{title}: no icon and trailing glyph in {content:?}")
        };
        if let Some(left) = left {
            checks.near(
                &format!("{title} px-3 left"),
                icon.left() - left,
                ORIGINAL_TAB_PADDING_X,
            );
        }
        checks.near(
            &format!("{title} size-3.5"),
            icon.width(),
            ORIGINAL_TAB_ICON,
        );
        checks.near(&format!("{title} icon center y"), icon.center().y, center);
        checks.near(
            &format!("{title} gap-1.5 after the icon"),
            text.left() - icon.right(),
            ORIGINAL_TAB_GAP,
        );
        checks.near(&format!("{title} title center y"), text.center().y, center);
        checks.near(
            &format!("{title} text-xs"),
            title_font_size(&scene.output, title).unwrap_or_default(),
            ORIGINAL_TEXT_XS,
        );
        checks.near(
            &format!("{title} gap-1.5 before the trailing button"),
            trailing.left() - text.right(),
            ORIGINAL_TAB_GAP,
        );
        checks.near(
            &format!("{title} size-4"),
            trailing.width(),
            ORIGINAL_TAB_ACTION,
        );
        checks.near(
            &format!("{title} trailing center y"),
            trailing.center().y,
            center,
        );
        checks.near(
            &format!("{title} size-3"),
            glyph.width(),
            ORIGINAL_TAB_ACTION_ICON,
        );
        checks.near(
            &format!("{title} glyph center x"),
            glyph.center().x,
            trailing.center().x,
        );
        checks.near(&format!("{title} glyph center y"), glyph.center().y, center);
        left = Some(right);
    }
}

fn check_square_icon(
    checks: &mut Checks,
    output: &egui::FullOutput,
    name: &str,
    button: egui::Rect,
    size: f32,
) {
    let icons = button_audit::content(output, button);
    let [icon] = icons.as_slice() else {
        checks
            .failures
            .push(format!("{name}: one icon in {button:?}, not {icons:?}"));
        return;
    };
    checks.near(&format!("{name} icon width"), icon.rect.width(), size);
    checks.near(
        &format!("{name} icon center x"),
        icon.rect.center().x,
        button.center().x,
    );
    checks.near(
        &format!("{name} icon center y"),
        icon.rect.center().y,
        button.center().y,
    );
}

fn check_rail_item(
    checks: &mut Checks,
    output: &egui::FullOutput,
    name: &str,
    size: egui::Vec2,
    top: f32,
) -> egui::Rect {
    let rect = node_rect(output, name, rail()).unwrap_or_else(|| panic!("{name} in the rail"));
    checks.near(&format!("{name} width"), rect.width(), size.x);
    checks.near(&format!("{name} height"), rect.height(), size.y);
    checks.near(
        &format!("{name} center x"),
        rect.center().x,
        (PROJECT_RAIL_WIDTH - BORDER_WIDTH) / 2.0,
    );
    checks.near(&format!("{name} top"), rect.top(), top);
    rect
}

#[test]
fn 실제_app_탭과_rail은_원본_tab_item과_app_sidebar처럼_파일_아이콘과_12px_제목과_끝_버튼을_한_줄에_두고_그룹_머리와_버튼을_4px_간격으로_쌓는다()
 {
    let (mut fixture, context) = launch_scene();
    let application = fixture.application.as_mut().unwrap();
    let deadline = Instant::now() + DEADLINE;
    let scene = loop {
        if let Some(scene) = scene(application, &context) {
            break scene;
        }
        assert!(Instant::now() < deadline, "tabs and rail drawn");
        crate::idle_step::idle(&context);
    };
    let mut checks = Checks::default();
    check_tabs(&mut checks, &scene);

    checks.near("add size-6", scene.add.width(), ORIGINAL_ADD_BUTTON);
    checks.near(
        "add px-1 right",
        WINDOW.x - scene.add.right(),
        ORIGINAL_ADD_PADDING_X,
    );
    checks.near(
        "add center y above border-b",
        scene.add.center().y,
        TITLE_HEIGHT + (TAB_HEIGHT - BORDER_WIDTH) / 2.0,
    );
    check_square_icon(
        &mut checks,
        &scene.output,
        "add",
        scene.add,
        ORIGINAL_ADD_ICON,
    );

    let button = egui::Vec2::splat(ORIGINAL_RAIL_BUTTON);
    let mut top = TITLE_HEIGHT + ORIGINAL_RAIL_PADDING_Y;
    for (name, size, gap) in [
        (GROUP_NAME, ORIGINAL_GROUP_HEADER, 0.0),
        (PROJECT_NAMES[0], button, 0.0),
        (
            PROJECT_NAMES[1],
            button,
            ORIGINAL_UNGROUPED_BORDER_AND_PADDING,
        ),
        (PROJECT_NAMES[2], button, 0.0),
    ] {
        let rect = check_rail_item(&mut checks, &scene.output, name, size, top + gap);
        if size == button {
            check_square_icon(&mut checks, &scene.output, name, rect, ORIGINAL_RAIL_ICON);
        }
        top = rect.bottom() + ORIGINAL_RAIL_GAP;
    }
    for (key, top) in [
        ("sidebar.addProjectMenu", top),
        (
            "sidebar.settingsAriaLabel",
            rail().bottom() - ORIGINAL_RAIL_PADDING_Y - ORIGINAL_RAIL_BUTTON,
        ),
    ] {
        let label = message(application, key, &[]);
        let rect = check_rail_item(&mut checks, &scene.output, &label, button, top);
        check_square_icon(&mut checks, &scene.output, &label, rect, ORIGINAL_RAIL_ICON);
    }
    assert!(
        checks.measured >= MIN_MEASURED,
        "{} measured",
        checks.measured
    );
    assert!(checks.failures.is_empty(), "{:#?}", checks.failures);
}
