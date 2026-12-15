use std::path::Path;

use eframe::egui;
use taide_model::ids::ProjectId;

use super::base_tests::{Workspace, frame, settle, text_shapes, until};
use super::fixture;
use crate::application::NativeApplication;
use crate::application::project_rail_tests::{isolated_state, launch};
use crate::host::HostCommand;

const CONFLICTED: &str = "m.txt";
const CLEAN: &str = "a.txt";
const BASE: &str = "head\nshared\ntail\n";
const OURS: &str = "head\nours\ntail\n";
const THEIRS: &str = "head\ntheirs\ntail\n";
const CLEAN_COMMITTED: &str = "a1\na2\na3\n";
const CLEAN_EDITED: &str = "a1\nA2\na3\n";
const FEATURE: &str = "feature";
const CONFLICT_MARKER: &str = "<<<<<<< HEAD";
const LANE_INSET: f32 = 2.0;
const LANE_BAR_WIDTH: f32 = 3.0;
const SAME_ROW: f32 = 4.0;

fn real(path: &Path) -> String {
    path.parent()
        .unwrap()
        .canonicalize()
        .unwrap()
        .join(path.file_name().unwrap())
        .to_str()
        .unwrap()
        .into()
}

fn open_file(
    application: &mut NativeApplication,
    context: &egui::Context,
    project: &ProjectId,
    path: &str,
    shown: &str,
) {
    assert!(application.submit(HostCommand::Editor(
        crate::domains::editor::Command::OpenFileTab {
            project: project.clone(),
            pane: None,
            path: path.into(),
            preview: false,
        }
    )));
    until(application, context, path, |_, output| {
        text_shapes(output, shown).next().is_some()
    });
}

fn lane_at(output: &egui::FullOutput, word: &str, line: usize) -> egui::Pos2 {
    let line = line.to_string();
    text_shapes(output, word)
        .find_map(|row| {
            text_shapes(output, &line)
                .filter(|number| {
                    (number.pos.y - row.pos.y).abs() < SAME_ROW && number.pos.x < row.pos.x
                })
                .max_by(|left, right| left.pos.x.total_cmp(&right.pos.x))
                .map(|number| {
                    egui::pos2(
                        number.pos.x + number.galley.size().x + LANE_INSET,
                        row.pos.y + row.galley.size().y / 2.0,
                    )
                })
        })
        .unwrap_or_else(|| panic!("{word} 를 {line} 행에 그리지 않았습니다"))
}

fn lane_bars(output: &egui::FullOutput, color: egui::Color32) -> usize {
    output
        .shapes
        .iter()
        .filter(|clipped| {
            matches!(&clipped.shape, egui::Shape::Rect(rect) if rect.fill == color && rect.rect.width() == LANE_BAR_WIDTH)
        })
        .count()
}

fn hover_cursor(
    application: &mut NativeApplication,
    context: &egui::Context,
    position: egui::Pos2,
) -> egui::CursorIcon {
    frame(
        application,
        context,
        vec![egui::Event::PointerMoved(position)],
    );
    frame(application, context, Vec::new())
        .platform_output
        .cursor_icon
}

fn merge_conflict(workspace: &Workspace) {
    let root = &workspace.roots[0];
    fixture::repository(
        root,
        &workspace.empty,
        &[(CONFLICTED, BASE), (CLEAN, CLEAN_COMMITTED)],
    );
    workspace.git(0, &["checkout", "-q", "-b", FEATURE]);
    std::fs::write(root.join(CONFLICTED), THEIRS).unwrap();
    workspace.git(0, &["commit", "-q", "-am", "test(fixture): theirs"]);
    workspace.git(0, &["checkout", "-q", "main"]);
    std::fs::write(root.join(CONFLICTED), OURS).unwrap();
    workspace.git(0, &["commit", "-q", "-am", "test(fixture): ours"]);
    let merged = std::process::Command::new("git")
        .current_dir(root)
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env("GIT_TERMINAL_PROMPT", "0")
        .arg("-c")
        .arg(format!("core.hooksPath={}", workspace.empty.display()))
        .arg("-c")
        .arg("core.fsmonitor=false")
        .args(["merge", "--no-edit", FEATURE])
        .output()
        .unwrap();
    assert!(!merged.status.success(), "충돌 병합이어야 합니다");
    std::fs::write(root.join(CLEAN), CLEAN_EDITED).unwrap();
}

#[test]
fn 실제_app_충돌_시작_줄_lane은_손가락이고_충돌_안_다른_줄과_일반_hunk_lane은_화살표다() {
    let mut workspace = Workspace::new("editor-gutter-cursor", &["alpha"]);
    merge_conflict(&workspace);
    let root = workspace.roots[0].clone();
    let state = workspace.state(isolated_state(workspace.data.clone()));
    let context = launch(&mut workspace.fixture, state);
    settle(workspace.fixture.application.as_mut().unwrap(), &context);
    let project = workspace.projects[0].clone();
    let application = workspace.fixture.application.as_mut().unwrap();
    let [conflicted, clean] = [CONFLICTED, CLEAN].map(|name| real(&root.join(name)));

    open_file(application, &context, &project, &conflicted, "ours");
    let conflict_color = application.git_state.editors.appearance.unwrap().conflicted;
    let output = until(application, &context, "conflict lane", |_, output| {
        lane_bars(output, conflict_color) == 1
    });
    let start = lane_at(&output, CONFLICT_MARKER, 2);
    let inside = lane_at(&output, "ours", 3);
    assert_eq!(
        hover_cursor(application, &context, start),
        egui::CursorIcon::PointingHand
    );
    assert_eq!(
        hover_cursor(application, &context, inside),
        egui::CursorIcon::Default
    );

    open_file(application, &context, &project, &clean, "A2");
    let output = until(application, &context, "clean hunk", |application, _| {
        application.git_state.cache.gutter(&project, &clean).len() == 1
    });
    let modified = lane_at(&output, "A2", 2);
    assert_eq!(
        hover_cursor(application, &context, modified),
        egui::CursorIcon::Default
    );
}
