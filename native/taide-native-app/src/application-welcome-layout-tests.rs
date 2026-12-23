use crate::application::NativeApplication;
use crate::application::project_rail_tests::{
    Fixture, insert_project, isolated_state, launch, node_rect, pointer, project_ref,
};
use crate::file_dialogs::ProjectPathRequest;
use eframe::egui;
use std::collections::VecDeque;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use taide_model::ids::{ProjectId, ShellSlotId};
use taide_model::layout::TabKind;
use taide_model::project::ShellSlotTree;
use taide_native_ui::font_families::SEMIBOLD_FAMILY;
use taide_native_ui::presentation;
use taide_native_ui::shell::{STATUS_HEIGHT, TAB_HEIGHT, TITLE_HEIGHT};

const DEADLINE: Duration = Duration::from_secs(10);
const WINDOW: egui::Vec2 = egui::vec2(1100.0, 800.0);
const COLUMN_WIDTH: f32 = 384.0;
const BUTTON_GAP: f32 = 8.0;
const BUTTON_HEIGHT: f32 = 36.0;
const TITLE_FONT_SIZE: f32 = 24.0;
const TITLE_LETTER_SPACING: f32 = -1.62;
const CARD_RADIUS: u8 = 8;
const TOLERANCE: f32 = 0.5;
const CENTER_TOLERANCE: f32 = 1.0;
const TAB_BAR_BORDER_PROBE: f32 = 1.0;
const TAB_BAR_BORDER_WIDTH: f32 = 1.0;
const TITLE: &str = "TAIDE";
const BUTTON_KEYS: [&str; 3] = ["app.openFolder", "app.openFile", "keymap.newTerminal"];
const PICKED_FILE: &str = "notes.txt";

type Requests = Arc<Mutex<Vec<ProjectPathRequest>>>;

#[derive(Debug)]
struct Column {
    area: egui::Rect,
    title: egui::Rect,
    title_font: egui::FontId,
    title_spacing: f32,
    buttons: [egui::Rect; 3],
    card: egui::Rect,
}

fn label(application: &NativeApplication, key: &str) -> String {
    presentation::message(&application.locale, key, &[])
}

fn paint(
    application: &mut NativeApplication,
    context: &egui::Context,
    events: Vec<egui::Event>,
) -> egui::FullOutput {
    eframe::App::logic(application, context, &mut eframe::Frame::_new_kittest());
    let mut output = context.run_ui(
        egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, WINDOW)),
            events,
            ..Default::default()
        },
        |ui| eframe::App::ui(application, ui, &mut eframe::Frame::_new_kittest()),
    );
    output.textures_delta.clear();
    output
}

fn paint_until(
    application: &mut NativeApplication,
    context: &egui::Context,
    phase: &str,
    ready: impl Fn(&NativeApplication, &egui::FullOutput) -> bool,
) -> egui::FullOutput {
    let deadline = Instant::now() + DEADLINE;
    loop {
        let output = paint(application, context, Vec::new());
        if ready(application, &output) {
            return output;
        }
        assert!(Instant::now() < deadline, "phase={phase}");
        crate::idle_step::idle(context);
    }
}

fn shapes(output: &egui::FullOutput) -> Vec<&egui::Shape> {
    output
        .shapes
        .iter()
        .flat_map(|clipped| match &clipped.shape {
            egui::Shape::Vec(shapes) => shapes.iter().collect::<Vec<_>>(),
            shape => vec![shape],
        })
        .collect()
}

fn text(
    output: &egui::FullOutput,
    text: &str,
    area: egui::Rect,
) -> Option<(egui::Rect, Arc<egui::Galley>)> {
    shapes(output).into_iter().find_map(|shape| match shape {
        egui::Shape::Text(shape) if shape.galley.text() == text => {
            let rect = shape.galley.rect.translate(shape.pos.to_vec2());
            area.contains_rect(rect)
                .then(|| (rect, shape.galley.clone()))
        }
        _ => None,
    })
}

fn column(
    application: &NativeApplication,
    output: &egui::FullOutput,
    area: egui::Rect,
) -> Option<Column> {
    let (title, galley) = text(output, TITLE, area)?;
    let format = &galley.job.sections[0].format;
    let mut buttons = [egui::Rect::NOTHING; 3];
    for (button, key) in buttons.iter_mut().zip(BUTTON_KEYS) {
        *button = node_rect(output, &label(application, key), area)?;
    }
    let (card_title, _) = text(
        output,
        &label(application, "app.keyboardShortcutsTitle"),
        area,
    )?;
    let card = shapes(output).into_iter().find_map(|shape| match shape {
        egui::Shape::Rect(rect)
            if rect.corner_radius == egui::CornerRadius::same(CARD_RADIUS)
                && rect.blur_width == 0.0
                && rect.stroke.width > 0.0
                && rect.rect.contains(card_title.center()) =>
        {
            Some(rect.rect)
        }
        _ => None,
    })?;
    Some(Column {
        area,
        title,
        title_font: format.font_id.clone(),
        title_spacing: format.extra_letter_spacing,
        buttons,
        card,
    })
}

fn near(actual: f32, expected: f32, tolerance: f32) -> bool {
    (actual - expected).abs() <= tolerance
}

fn assert_original_column(phase: &str, column: &Column) {
    let left = column.area.center().x - COLUMN_WIDTH / 2.0;
    assert!(
        near(column.title.left(), left, TOLERANCE)
            && near(column.card.left(), left, TOLERANCE)
            && near(column.card.width(), COLUMN_WIDTH, TOLERANCE),
        "{phase}: a 384px column centered at {}: {column:#?}",
        column.area.center().x
    );
    let center = (column.title.top() + column.card.bottom()) / 2.0;
    assert!(
        near(center, column.area.center().y, CENTER_TOLERANCE),
        "{phase}: my-auto centers the column at {}, drawn at {center}: {column:#?}",
        column.area.center().y
    );
    assert_eq!(
        column.title_font,
        egui::FontId::new(
            TITLE_FONT_SIZE,
            egui::FontFamily::Name(SEMIBOLD_FAMILY.into())
        ),
        "{phase}: text-2xl font-semibold"
    );
    assert!(
        near(column.title_spacing, TITLE_LETTER_SPACING, TOLERANCE),
        "{phase}: tracking-tight {}",
        column.title_spacing
    );
    let mut cursor = left;
    let mut row_top = column.buttons[0].top();
    let mut row_bottom = column.buttons[0].bottom();
    for (index, button) in column.buttons.iter().enumerate() {
        if index > 0 && cursor + button.width() > left + COLUMN_WIDTH + TOLERANCE {
            cursor = left;
            row_top = row_bottom + BUTTON_GAP;
        }
        assert!(
            near(button.left(), cursor, TOLERANCE) && near(button.top(), row_top, TOLERANCE),
            "{phase}: flex-wrap gap-2 puts button {index} at ({cursor}, {row_top}): {column:#?}"
        );
        cursor = button.right() + BUTTON_GAP;
        row_bottom = button.bottom();
    }
}

fn scripted_picker(application: &mut NativeApplication, answer: PathBuf) -> Requests {
    let requests = Requests::default();
    let recorded = requests.clone();
    let answers = Mutex::new(VecDeque::from([answer]));
    application.shell_state.project_path_picker = Arc::new(move |_, request| {
        recorded.lock().unwrap().push(request);
        answers.lock().unwrap().pop_front()
    });
    requests
}

fn fixture(name: &str) -> Fixture {
    let fixture = Fixture {
        directory: std::env::temp_dir().join(format!(
            "taide-native-welcome-layout-{name}-{}",
            ProjectId::new()
        )),
        application: None,
    };
    std::fs::create_dir_all(fixture.directory.join("data")).unwrap();
    fixture
}

#[test]
fn 실제_app_프로젝트가_없으면_welcome_열을_창_본문_가운데_384px로_그리고_폴더_열기는_고른_폴더를_연다()
 {
    let mut fixture = fixture("empty");
    let folder = fixture.directory.join("picked");
    std::fs::create_dir_all(&folder).unwrap();
    let folder = folder.canonicalize().unwrap();
    let state = isolated_state(fixture.directory.join("data"));
    let context = launch(&mut fixture, state);
    let application = fixture.application.as_mut().unwrap();
    let requests = scripted_picker(application, folder.clone());
    let body = egui::Rect::from_min_max(
        egui::pos2(0.0, TITLE_HEIGHT),
        egui::pos2(WINDOW.x, WINDOW.y - STATUS_HEIGHT),
    );
    let output = paint_until(application, &context, "welcome", |application, output| {
        column(application, output, body).is_some()
    });
    let measured = column(application, &output, body).unwrap();
    assert_original_column("no projects", &measured);

    paint(
        application,
        &context,
        pointer(measured.buttons[0].center(), egui::PointerButton::Primary),
    );
    paint_until(
        application,
        &context,
        "picked folder opens",
        |application, _| {
            application
                .services
                .state
                .projects
                .read()
                .values()
                .any(|project| std::path::Path::new(&project.root) == folder)
        },
    );
    assert_eq!(*requests.lock().unwrap(), vec![ProjectPathRequest::Folder]);
}

#[test]
fn 실제_app_프로젝트_안_welcome_탭은_탭_줄_바로_아래_pane_가운데에_같은_열을_그리고_파일_열기는_그_pane에_연다()
 {
    let mut fixture = fixture("tab");
    let root = fixture.directory.join("alpha");
    std::fs::create_dir_all(&root).unwrap();
    let root = root.canonicalize().unwrap();
    let picked = root.join(PICKED_FILE);
    std::fs::write(&picked, "synthetic\n").unwrap();
    let alpha = ProjectId::new();
    let state = isolated_state(fixture.directory.join("data"));
    insert_project(&state, &alpha, &root, "alpha", false);
    {
        let slot = ShellSlotId::new();
        let mut session = state.session.write();
        session.projects = vec![project_ref(&alpha, &root, "alpha")];
        session.active_project = Some(alpha.clone());
        session.shell_slots = Some(ShellSlotTree::Leaf {
            slot_id: slot.clone(),
            project_id: alpha.clone(),
        });
        session.focused_shell_slot = Some(slot);
    }
    let context = launch(&mut fixture, state);
    let application = fixture.application.as_mut().unwrap();
    let requests = scripted_picker(application, picked.clone());
    let new_tab = label(application, "tab.newTabMenu");
    let pane = |output: &egui::FullOutput| {
        let add = node_rect(output, &new_tab, egui::Rect::EVERYTHING)?;
        let border = add.center().y + TAB_HEIGHT / 2.0;
        let (left, right, line) = shapes(output).into_iter().find_map(|shape| match shape {
            egui::Shape::LineSegment { points, .. }
                if near(points[0].y, points[1].y, f32::EPSILON)
                    && near(points[0].y, border, TAB_BAR_BORDER_PROBE)
                    && points[0].x.min(points[1].x) < add.center().x
                    && points[0].x.max(points[1].x) > add.center().x =>
            {
                Some((
                    points[0].x.min(points[1].x),
                    points[0].x.max(points[1].x),
                    points[0].y,
                ))
            }
            _ => None,
        })?;
        Some(egui::Rect::from_min_max(
            egui::pos2(left, line + TAB_BAR_BORDER_WIDTH / 2.0),
            egui::pos2(right, WINDOW.y - STATUS_HEIGHT),
        ))
    };
    let output = paint_until(
        application,
        &context,
        "welcome tab",
        |application, output| {
            pane(output).is_some_and(|area| column(application, output, area).is_some())
        },
    );
    let area = pane(&output).unwrap();
    let measured = column(application, &output, area).unwrap();
    assert_original_column("welcome tab", &measured);

    paint(
        application,
        &context,
        pointer(measured.buttons[1].center(), egui::PointerButton::Primary),
    );
    paint_until(
        application,
        &context,
        "picked file opens",
        |application, _| {
            let layouts = application.services.state.layouts.read();
            crate::tabs::tabs_in(&layouts[&alpha].root)
            .into_iter()
            .any(|tab| matches!(&tab.kind, TabKind::File { path } if std::path::Path::new(path) == picked))
        },
    );
    assert_eq!(
        *requests.lock().unwrap(),
        vec![ProjectPathRequest::File {
            directory: root.to_str().unwrap().to_owned()
        }]
    );
}

#[test]
fn 실제_app_welcome_버튼_세_개는_원본_button_items_center처럼_아이콘과_글자를_36px_상자_세로_가운데에_글자색으로_그린다()
 {
    let mut fixture = fixture("buttons");
    let state = isolated_state(fixture.directory.join("data"));
    let context = launch(&mut fixture, state);
    let application = fixture.application.as_mut().unwrap();
    let body = egui::Rect::from_min_max(
        egui::pos2(0.0, TITLE_HEIGHT),
        egui::pos2(WINDOW.x, WINDOW.y - STATUS_HEIGHT),
    );
    let output = paint_until(application, &context, "welcome", |application, output| {
        column(application, output, body).is_some()
    });
    let buttons = taide_native_ui::button_audit::buttons(&output, body);
    let mut failures = taide_native_ui::button_audit::findings(&buttons, |_| true);
    for key in BUTTON_KEYS {
        let name = label(application, key);
        let Some(button) = buttons.iter().find(|button| button.label == name) else {
            failures.push(format!("{key}: no button in {buttons:#?}"));
            continue;
        };
        let kinds = [
            taide_native_ui::button_audit::Kind::Icon,
            taide_native_ui::button_audit::Kind::Text,
        ];
        for kind in kinds {
            match button.of_kind(kind).next() {
                Some(content)
                    if near(button.rect.height(), BUTTON_HEIGHT, TOLERANCE)
                        && near(content.rect.center().y, button.rect.center().y, TOLERANCE) => {}
                content => failures.push(format!("{key} {kind:?}: {content:?} in {button:?}")),
            }
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}
