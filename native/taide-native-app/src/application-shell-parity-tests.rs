use crate::application::NativeApplication;
use crate::application::project_rail_tests::{
    Fixture, insert_project, isolated_state, launch, project_ref,
};
use eframe::egui;
use std::time::{Duration, Instant};
use taide_model::ids::{ProjectId, ShellSlotId};
use taide_model::project::ShellSlotTree;
use taide_native_ui::presentation;
use taide_native_ui::shell::{PROJECT_RAIL_WIDTH, STATUS_HEIGHT, TAB_HEIGHT, TITLE_HEIGHT};

const DEADLINE: Duration = Duration::from_secs(10);
const SCREEN: egui::Vec2 = egui::vec2(1400.0, 900.0);
const WIDER_SCREEN: egui::Vec2 = egui::vec2(1900.0, 900.0);
const NARROW_SCREEN: egui::Vec2 = egui::vec2(800.0, 900.0);
const THEME: &str = "dracula";
const PROJECT_FILE: &str = "alpha-file.txt";
const SEPARATOR: f32 = 1.0;
const ORIGINAL_SIDEBAR: f32 = 240.0;
const ADD_CELL_PROBE: f32 = 2.0;
const PIXEL: f32 = 1.0;

fn draw(
    application: &mut NativeApplication,
    context: &egui::Context,
    screen: egui::Vec2,
) -> egui::FullOutput {
    draw_after(application, context, screen, Vec::new())
}

fn draw_after(
    application: &mut NativeApplication,
    context: &egui::Context,
    screen: egui::Vec2,
    events: Vec<egui::Event>,
) -> egui::FullOutput {
    eframe::App::logic(application, context, &mut eframe::Frame::_new_kittest());
    let mut output = context.run_ui(
        egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, screen)),
            events,
            ..Default::default()
        },
        |ui| eframe::App::ui(application, ui, &mut eframe::Frame::_new_kittest()),
    );
    output.textures_delta.clear();
    output
}

fn fill_at(output: &egui::FullOutput, point: egui::Pos2) -> Option<egui::Color32> {
    output
        .shapes
        .iter()
        .filter(|clipped| clipped.clip_rect.contains(point))
        .filter_map(|clipped| match &clipped.shape {
            egui::Shape::Rect(rect)
                if rect.brush.is_none() && rect.fill.a() > 0 && rect.rect.contains(point) =>
            {
                Some(rect.fill)
            }
            _ => None,
        })
        .next_back()
}

fn has_text(output: &egui::FullOutput, text: &str) -> bool {
    output.shapes.iter().any(
        |clipped| matches!(&clipped.shape, egui::Shape::Text(shape) if shape.galley.text() == text),
    )
}

struct Opened {
    fixture: Fixture,
    context: egui::Context,
    project: ProjectId,
    slot: ShellSlotId,
}

fn sidebar_width(context: &egui::Context, slot: &ShellSlotId) -> f32 {
    context
        .read_response(egui::Id::new(("explorer-separator", slot)))
        .expect("the explorer separator")
        .rect
        .center()
        .x
        - SEPARATOR / 2.0
        - PROJECT_RAIL_WIDTH
}

fn opened_project() -> Opened {
    let mut fixture = Fixture {
        directory: std::env::temp_dir()
            .join(format!("taide-native-shell-parity-{}", ProjectId::new())),
        application: None,
    };
    let data = fixture.directory.join("data");
    let root = fixture.directory.join("alpha");
    for directory in [&data, &root] {
        std::fs::create_dir_all(directory).unwrap();
    }
    std::fs::write(root.join(PROJECT_FILE), "").unwrap();
    let (project, slot) = (ProjectId::new(), ShellSlotId::new());
    let state = isolated_state(data);
    insert_project(&state, &project, &root, "alpha", false);
    state.settings.write().theme_id = THEME.into();
    {
        let mut session = state.session.write();
        session.projects = vec![project_ref(&project, &root, "alpha")];
        session.active_project = Some(project.clone());
        session.shell_slots = Some(ShellSlotTree::Leaf {
            slot_id: slot.clone(),
            project_id: project.clone(),
        });
        session.focused_shell_slot = Some(slot.clone());
    }
    let context = launch(&mut fixture, state);
    let application = fixture.application.as_mut().unwrap();
    let deadline = Instant::now() + DEADLINE;
    while !(has_text(&draw(application, &context, SCREEN), PROJECT_FILE)
        && application.settings_state.resolved_theme.id == THEME)
    {
        assert!(Instant::now() < deadline, "the themed file tree");
        crate::idle_step::idle(&context);
    }
    Opened {
        fixture,
        context,
        project,
        slot,
    }
}

#[test]
fn 실제_app_dracula_테마의_탐색기와_탭_줄은_원본_색_키로_칠하고_사이드바는_창_폭에_비례한다() {
    let Opened {
        mut fixture,
        context,
        slot,
        ..
    } = opened_project();
    let application = fixture.application.as_mut().unwrap();
    let output = draw(application, &context, SCREEN);
    let theme = &application.settings_state.resolved_theme;
    let color = |key: &str| presentation::color(theme, key).unwrap();
    let (explorer, rail) = (color("explorer.background"), color("appSidebar.background"));
    assert_ne!(explorer, rail, "{THEME} tells the two apart");
    let bottom = SCREEN.y - STATUS_HEIGHT - TAB_HEIGHT;
    assert_eq!(
        fill_at(&output, egui::pos2(PROJECT_RAIL_WIDTH * 2.0, bottom)),
        Some(explorer)
    );
    assert_eq!(
        fill_at(
            &output,
            egui::pos2(PROJECT_RAIL_WIDTH / 2.0, bottom - TAB_HEIGHT)
        ),
        Some(rail)
    );
    assert_eq!(
        fill_at(
            &output,
            egui::pos2(SCREEN.x - ADD_CELL_PROBE, TITLE_HEIGHT + TAB_HEIGHT / 2.0)
        ),
        Some(color("tabBar.background"))
    );
    let width = sidebar_width(&context, &slot);
    assert!((width - ORIGINAL_SIDEBAR).abs() <= PIXEL, "{width}");
    draw(application, &context, WIDER_SCREEN);
    draw(application, &context, WIDER_SCREEN);
    let wider = sidebar_width(&context, &slot);
    let extent = |screen: egui::Vec2| screen.x - PROJECT_RAIL_WIDTH - SEPARATOR;
    let expected = ORIGINAL_SIDEBAR / extent(SCREEN) * extent(WIDER_SCREEN);
    assert!(
        (wider - expected).abs() <= PIXEL,
        "{wider} instead of {expected}"
    );
}

#[test]
fn 실제_app_단축키로_접은_사이드바는_창이_좁아졌다_넓어져도_접기_전_폭으로_펼쳐진다() {
    let Opened {
        mut fixture,
        context,
        project,
        slot,
    } = opened_project();
    let application = fixture.application.as_mut().unwrap();
    let toggle = |application: &mut NativeApplication, is_collapsed: bool| {
        let modifiers = egui::Modifiers::MAC_CMD | egui::Modifiers::COMMAND;
        let events = [true, false]
            .map(|pressed| egui::Event::Key {
                key: egui::Key::B,
                physical_key: None,
                pressed,
                repeat: false,
                modifiers,
            })
            .to_vec();
        draw_after(application, &context, SCREEN, events);
        let deadline = Instant::now() + DEADLINE;
        while (sidebar_width(&context, &slot) > PIXEL) == is_collapsed {
            assert!(Instant::now() < deadline, "collapsed: {is_collapsed}");
            crate::idle_step::idle(&context);
            draw(application, &context, SCREEN);
        }
        assert_eq!(
            application.services.state.layouts.read()[&project]
                .shell_view
                .sidebar_collapsed,
            is_collapsed
        );
    };
    let width = sidebar_width(&context, &slot);
    assert!((width - ORIGINAL_SIDEBAR).abs() <= PIXEL, "{width}");
    toggle(application, true);
    for screen in [NARROW_SCREEN, SCREEN] {
        draw(application, &context, screen);
        draw(application, &context, screen);
    }
    toggle(application, false);
    let expanded = sidebar_width(&context, &slot);
    assert!(
        (expanded - ORIGINAL_SIDEBAR).abs() <= PIXEL,
        "{expanded} instead of {ORIGINAL_SIDEBAR}"
    );
}
