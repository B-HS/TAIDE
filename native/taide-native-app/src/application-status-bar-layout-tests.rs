use crate::application::NativeApplication;
use crate::application::project_rail_tests::{
    Fixture, insert_project, isolated_state, launch, project_ref,
};
use eframe::egui;
use std::time::{Duration, Instant};
use taide_model::ids::{ProjectId, ShellSlotId};
use taide_model::project::ShellSlotTree;
use taide_native_ui::button_audit;
use taide_native_ui::shell::STATUS_HEIGHT;

const DEADLINE: Duration = Duration::from_secs(10);
const WINDOW: egui::Vec2 = egui::vec2(1100.0, 800.0);
const ORIGINAL_BORDER_WIDTH: f32 = 1.0;
const STATUS_MIN_BUTTONS: usize = 4;
const STATUS_MIN_ICONS: usize = 2;

fn paint(application: &mut NativeApplication, context: &egui::Context) -> egui::FullOutput {
    eframe::App::logic(application, context, &mut eframe::Frame::_new_kittest());
    let mut output = context.run_ui(
        egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, WINDOW)),
            ..Default::default()
        },
        |ui| eframe::App::ui(application, ui, &mut eframe::Frame::_new_kittest()),
    );
    output.textures_delta.clear();
    output
}

fn status_bar() -> egui::Rect {
    egui::Rect::from_min_max(egui::pos2(0.0, WINDOW.y - STATUS_HEIGHT), WINDOW.to_pos2())
}

fn is_drawn(output: &egui::FullOutput) -> bool {
    let bar = status_bar();
    button_audit::buttons(output, bar).len() >= STATUS_MIN_BUTTONS
        && button_audit::content(output, bar)
            .iter()
            .filter(|content| content.kind == button_audit::Kind::Icon)
            .count()
            >= STATUS_MIN_ICONS
}

#[test]
fn 실제_app_상태_표시줄_항목은_원본_status_bar_h_6_border_t_items_center처럼_아이콘과_글자와_버튼을_한_줄_세로_가운데에_둔다()
 {
    let mut fixture = Fixture {
        directory: std::env::temp_dir().join(format!(
            "taide-native-status-bar-layout-{}",
            ProjectId::new()
        )),
        application: None,
    };
    std::fs::create_dir_all(fixture.directory.join("data")).unwrap();
    let root = fixture.directory.join("alpha");
    std::fs::create_dir_all(&root).unwrap();
    let root = root.canonicalize().unwrap();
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
    let deadline = Instant::now() + DEADLINE;
    let output = loop {
        let output = paint(application, &context);
        if is_drawn(&output) {
            break output;
        }
        assert!(Instant::now() < deadline, "status bar items drawn");
        crate::idle_step::idle(&context);
    };
    let bar = status_bar();
    let line = bar.top() + ORIGINAL_BORDER_WIDTH + (STATUS_HEIGHT - ORIGINAL_BORDER_WIDTH) / 2.0;
    let buttons = button_audit::buttons(&output, bar);
    let mut failures = button_audit::findings(&buttons, |_| true);
    for button in &buttons {
        if (button.rect.center().y - line).abs() > button_audit::TOLERANCE {
            failures.push(format!(
                "button {} {:?} is off the items-center line {line}",
                button.label, button.rect
            ));
        }
    }
    for content in button_audit::content(&output, bar) {
        if (content.rect.center().y - line).abs() > button_audit::TOLERANCE {
            failures.push(format!(
                "{:?} {:?} is off the items-center line {line}",
                content.kind, content.rect
            ));
        }
    }
    assert!(failures.is_empty(), "{buttons:#?} {failures:#?}");
}
