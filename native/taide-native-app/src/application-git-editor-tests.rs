use std::path::Path;

use eframe::egui;
use taide_model::app_event::AppEvent;
use taide_model::file::{FsChange, FsChangeKind};
use taide_model::git::HunkKind;
use taide_model::ids::{PaneId, ProjectId, TabId};
use taide_model::layout::PaneNode;
use taide_native_editor::document::{DocumentKey, Edit, UndoGroup};
use taide_native_editor::store::Transaction;
use taide_native_editor::view::{Selection, SelectionSet, ViewId, ViewKey};
use taide_native_ui::intents::git::{ConflictAction, Intent};
use taide_native_ui::toast::Kind;

use super::Key;
use super::base_tests::{
    Workspace, frame, has_text, node, settle, text, text_shapes, until, until_dialog_exited,
};
use super::fixture;
use crate::application::NativeApplication;
use crate::application::inlay_hints_tests::key;
use crate::application::project_rail_tests::{isolated_state, launch, pointer};
use crate::host::HostCommand;

const COMMITTED: &str = "a1\na2\na3\na4\na5\na6\na7\n";
const EDITED: &str = "a1\nA2\na3\na5\na6\na7\na8\n";
const BLAME_SECOND: &str = "a1\na2\nb3\na4\na5\na6\na7\n";
const BLAME_EDITED: &str = "a1\nA2\nb3\na5\na6\na7\na8\n";
const BLAME_REWRITTEN: &str = "a1\nA2\nb3\na4\na5\na6\na7\n";
const SECOND_SUMMARY: &str = "test(fixture): second";
const OURS_SUMMARY: &str = "test(fixture): ours";
const EXECUTABLE: u32 = 0o755;
const OTHER: &str = "b1\nb2\n";
const STAGE_COMMITTED: &str = "c1\nc2\nc3\nc4\nc5\nc6\n";
const STAGE_EDITED: &str = "c1\nC2\nC3\nc4\nc5\nC6\n";
const BASE: &str = "head\nshared\nk1\nk2\nk3\nk4\nk5\nother\ntail\n";
const OURS: &str = "head\nours1\nk1\nk2\nk3\nk4\nk5\nours2\ntail\n";
const THEIRS: &str = "head\ntheirs1\nk1\nk2\nk3\nk4\nk5\ntheirs2\ntail\n";
const MERGED: &str = "head\n<<<<<<< HEAD\nours1\n=======\ntheirs1\n>>>>>>> feature\nk1\nk2\nk3\nk4\nk5\n<<<<<<< HEAD\nours2\n=======\ntheirs2\n>>>>>>> feature\ntail\n";
const FIRST_RESOLVED: &str = "head\nours1\nk1\nk2\nk3\nk4\nk5\n<<<<<<< HEAD\nours2\n=======\ntheirs2\n>>>>>>> feature\ntail\n";
const RESOLVED: &str = "head\nours1\nk1\nk2\nk3\nk4\nk5\ntheirs2\ntail\n";
const SHORTENED: &str = "head\ntail\n";
const SUMMARY: &str = "test(fixture): initial";
const OVERLAY_PREFIX: &str = "    ";
const OVERLAY_UNCOMMITTED: &str = "    You, now - Uncommitted changes";
const LANE_INSET: f32 = 2.0;
const LANE_BAR_WIDTH: f32 = 3.0;
const SAME_ROW: f32 = 4.0;
const FEATURE: &str = "feature";
const STABLE_FRAMES: usize = 12;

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

fn launch_editor(workspace: &mut Workspace) -> egui::Context {
    let state = workspace.state(isolated_state(workspace.data.clone()));
    let context = launch(&mut workspace.fixture, state);
    settle(workspace.fixture.application.as_mut().unwrap(), &context);
    context
}

pub(super) fn open_file(
    application: &mut NativeApplication,
    context: &egui::Context,
    project: &ProjectId,
    path: &str,
    shown: &str,
) -> egui::FullOutput {
    assert!(application.submit(HostCommand::Editor(
        crate::domains::editor::Command::OpenFileTab {
            project: project.clone(),
            pane: None,
            path: path.into(),
            preview: false,
        }
    )));
    until(application, context, path, |_, output| {
        has(output, |text| text == shown)
    })
}

fn has(output: &egui::FullOutput, matches: impl Fn(&str) -> bool) -> bool {
    output.shapes.iter().any(|clipped| {
        matches!(&clipped.shape, egui::Shape::Text(shape) if matches(shape.galley.text()))
    })
}

fn footer_blame(text: &str) -> bool {
    text.starts_with("You, ") && text.ends_with(SUMMARY)
}

fn footer_second(text: &str) -> bool {
    text.starts_with("You, ") && text.ends_with(SECOND_SUMMARY)
}

fn overlay_blame(text: &str) -> bool {
    text.starts_with(OVERLAY_PREFIX) && text.ends_with(SUMMARY)
}

fn overlay_second(text: &str) -> bool {
    text.starts_with(OVERLAY_PREFIX) && text.ends_with(SECOND_SUMMARY)
}

fn overlay_on(output: &egui::FullOutput, line: &str) -> Vec<String> {
    text_shapes(output, line)
        .map(|row| {
            output
                .shapes
                .iter()
                .filter_map(|clipped| match &clipped.shape {
                    egui::Shape::Text(shape)
                        if shape.galley.text().starts_with(OVERLAY_PREFIX)
                            && (shape.pos.y - row.pos.y).abs() < SAME_ROW =>
                    {
                        Some(shape.galley.text().to_owned())
                    }
                    _ => None,
                })
                .collect::<String>()
        })
        .collect()
}

pub(super) fn active(application: &NativeApplication, project: &ProjectId) -> (PaneId, TabId) {
    let layouts = application.services.state.layouts.read();
    let layout = &layouts[project];
    let mut stack = vec![&layout.root];
    while let Some(node) = stack.pop() {
        match node {
            PaneNode::Split { children, .. } => stack.extend(children),
            PaneNode::Leaf { id, active, .. } if *id == layout.focused_pane => {
                return (id.clone(), active.clone().unwrap());
            }
            PaneNode::Leaf { .. } => {}
        }
    }
    panic!("focused pane")
}

fn view(application: &NativeApplication, project: &ProjectId) -> ViewId {
    let (pane, tab) = active(application, project);
    application
        .store
        .views()
        .find(&ViewKey {
            window: crate::application::WINDOW_LABEL.into(),
            pane,
            tab,
        })
        .unwrap()
}

fn document_text(application: &NativeApplication, view: ViewId) -> String {
    let document = application.store.views().get(view).unwrap().document;
    application
        .store
        .documents()
        .snapshot(document)
        .unwrap()
        .rope
        .to_string()
}

fn select(application: &mut NativeApplication, view: ViewId, anchor: usize, head: usize) {
    let current = application.store.views().get(view).unwrap();
    let (scroll, folds) = (current.scroll.clone(), current.folds.clone());
    application
        .store
        .set_view_state(
            view,
            SelectionSet {
                primary: 0,
                selections: vec![Selection { anchor, head }],
            },
            scroll,
            folds,
        )
        .unwrap();
}

/// The gutter lane on the row drawing `word` next to line number `line`.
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

fn click_label(application: &mut NativeApplication, context: &egui::Context, label: &str) {
    let output = until(application, context, label, |_, output| {
        node(output, label).is_some()
    });
    let (rect, _) = node(&output, label).unwrap();
    frame(
        application,
        context,
        pointer(rect.center(), egui::PointerButton::Primary),
    );
}

fn run(application: &mut NativeApplication, context: &egui::Context, command: &str) {
    application
        .commands_state
        .palette_commands
        .push(command.into());
    frame(application, context, Vec::new());
}

fn menu_action(
    application: &mut NativeApplication,
    context: &egui::Context,
    view: ViewId,
    label: &str,
) {
    until_dialog_exited(application, context);
    let body = crate::editor_context_menu::body(context, view).unwrap();
    context.memory_mut(|memory| memory.request_focus(body));
    frame(application, context, Vec::new());
    let opened = frame(
        application,
        context,
        key(egui::Key::F10, egui::Modifiers::SHIFT),
    );
    assert!(
        has(&opened, |text| text == label),
        "편집기 메뉴에 {label} 항목이 없습니다"
    );
    let mut events = vec![egui::Event::Text(label.into())];
    events.extend(key(egui::Key::Enter, egui::Modifiers::NONE));
    frame(application, context, events);
}

fn lane_marks(application: &NativeApplication, output: &egui::FullOutput, kind: HunkKind) -> usize {
    let appearance = application.git_state.editors.appearance.unwrap();
    let color = match kind {
        HunkKind::Added => appearance.added,
        HunkKind::Modified => appearance.modified,
        HunkKind::Deleted => appearance.deleted,
    };
    output
        .shapes
        .iter()
        .filter(|clipped| match &clipped.shape {
            egui::Shape::Rect(rect) => rect.fill == color && rect.rect.width() == LANE_BAR_WIDTH,
            egui::Shape::Path(path) => kind == HunkKind::Deleted && path.fill == color,
            _ => false,
        })
        .count()
}

pub(super) fn merge_conflict(workspace: &Workspace) {
    conflict(workspace, "m.txt", [BASE, OURS, THEIRS]);
    assert_eq!(
        std::fs::read_to_string(workspace.roots[0].join("m.txt")).unwrap(),
        MERGED
    );
}

fn conflict(workspace: &Workspace, name: &str, [base, ours, theirs]: [&str; 3]) {
    let root = &workspace.roots[0];
    fixture::repository(root, &workspace.empty, &[(name, base)]);
    workspace.git(0, &["checkout", "-q", "-b", FEATURE]);
    std::fs::write(root.join(name), theirs).unwrap();
    workspace.git(0, &["commit", "-q", "-am", "test(fixture): theirs"]);
    workspace.git(0, &["checkout", "-q", "main"]);
    std::fs::write(root.join(name), ours).unwrap();
    workspace.git(0, &["commit", "-q", "-am", OURS_SUMMARY]);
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
}

#[test]
fn 실제_app_파일_편집기는_gutter_막대와_blame_footer_overlay를_원본대로_그린다() {
    let mut workspace = Workspace::new("editor-blame", &["alpha"]);
    let (root, empty) = (workspace.roots[0].clone(), workspace.empty.clone());
    fixture::repository(&root, &empty, &[("a.txt", COMMITTED), ("b.txt", OTHER)]);
    std::fs::write(root.join("a.txt"), BLAME_SECOND).unwrap();
    workspace.git(0, &["commit", "-q", "-am", SECOND_SUMMARY]);
    std::fs::write(root.join("a.txt"), BLAME_EDITED).unwrap();
    let context = launch_editor(&mut workspace);
    let project = workspace.projects[0].clone();
    let application = workspace.fixture.application.as_mut().unwrap();
    let [a, b] = ["a.txt", "b.txt"].map(|name| real(&root.join(name)));

    open_file(application, &context, &project, &a, "A2");
    let output = until(application, &context, "gutter", |application, output| {
        application.git_state.cache.gutter(&project, &a).len() == 3
            && lane_marks(application, output, HunkKind::Deleted) == 1
    });
    assert_eq!(lane_marks(application, &output, HunkKind::Modified), 1);
    assert_eq!(lane_marks(application, &output, HunkKind::Added), 1);
    let modified = output
        .shapes
        .iter()
        .find_map(|clipped| match &clipped.shape {
            egui::Shape::Rect(rect)
                if rect.fill == application.git_state.editors.appearance.unwrap().modified
                    && rect.rect.width() == LANE_BAR_WIDTH =>
            {
                Some(rect.rect)
            }
            _ => None,
        })
        .unwrap();
    let row = text_shapes(&output, "A2").next().unwrap();
    assert!(
        (modified.center().y - (row.pos.y + row.galley.size().y / 2.0)).abs() < SAME_ROW,
        "수정 막대는 2행에 있습니다"
    );

    std::fs::write(root.join("a.txt"), BLAME_REWRITTEN).unwrap();
    application.services.events.publish(AppEvent::FsChanged {
        project_id: project.clone(),
        change: FsChange {
            kind: FsChangeKind::Modified,
            paths: vec![a.clone()],
            from_app: false,
        },
    });
    until(
        application,
        &context,
        "gutter refreshed",
        |application, _| application.git_state.cache.gutter(&project, &a).len() == 1,
    );

    let output = until(application, &context, "footer", |_, output| {
        has(output, footer_blame)
    });
    assert!(!has(&output, footer_second));
    let view = view(application, &project);
    let second = document_text(application, view).find("b3").unwrap();
    select(application, view, second, second);
    let output = frame(application, &context, Vec::new());
    assert!(
        has(&output, footer_blame),
        "새 줄을 읽는 동안 이전 문구를 유지합니다"
    );
    until(application, &context, "second footer", |_, output| {
        has(output, footer_second) && !has(output, footer_blame)
    });

    run(application, &context, "git.toggleBlame");
    let output = until(application, &context, "overlay", |_, output| {
        has(output, overlay_blame) && has(output, overlay_second)
    });
    assert_eq!(
        text_shapes(&output, OVERLAY_UNCOMMITTED).count(),
        1,
        "커밋하지 않은 줄은 A2 하나입니다"
    );
    let a1 = text_shapes(&output, "a1").next().unwrap().pos;
    let overlay = output
        .shapes
        .iter()
        .find_map(|clipped| match &clipped.shape {
            egui::Shape::Text(shape) if overlay_blame(shape.galley.text()) => Some(shape),
            _ => None,
        })
        .unwrap();
    assert!(overlay.pos.x > a1.x, "줄 끝 뒤에 그립니다");
    let visible = taide_native_ui::button_audit::visible_texts(
        &output.shapes,
        application
            .editor_state
            .surface
            .links
            .geometry(view)
            .unwrap()
            .rect,
    );
    assert!(
        visible.iter().any(|text| overlay_blame(text)),
        "overlay가 다른 도형에 덮이지 않습니다: {visible:?}"
    );
    assert!(
        overlay.galley.job.sections[0].format.italics,
        "overlay는 기울임입니다"
    );
    assert_eq!(
        text_shapes(&output, "a1").next().unwrap().pos,
        a1,
        "overlay는 줄 글자 위치를 바꾸지 않습니다"
    );
    assert_eq!(
        application
            .store
            .views()
            .get(view)
            .unwrap()
            .selection
            .selections[0]
            .head,
        second,
        "overlay는 커서를 옮기지 않습니다"
    );

    let label = text(application, "git.toggleBlame");
    menu_action(application, &context, view, &label);
    let output = settle(application, &context);
    assert!(!has(&output, overlay_blame), "메뉴로 다시 누르면 꺼집니다");

    run(application, &context, "git.toggleBlame");
    until(application, &context, "overlay again", |_, output| {
        has(output, overlay_blame)
    });
    assert!(application.submit(HostCommand::Editor(
        crate::domains::editor::Command::OpenFileTab {
            project: project.clone(),
            pane: None,
            path: b.clone(),
            preview: false,
        }
    )));
    let output = until(application, &context, "other file", |_, output| {
        has(output, |text| text == "b1")
    });
    assert!(
        !has(&output, |text| text.starts_with("You, ")),
        "파일을 바꾸면 footer를 즉시 비웁니다"
    );
    assert!(!has(&output, |text| text.starts_with(OVERLAY_PREFIX)));
    let output = until(application, &context, "other footer", |_, output| {
        has(output, footer_blame)
    });
    assert!(
        !has(&output, overlay_blame),
        "경로가 바뀌면 overlay가 꺼집니다"
    );
}

#[test]
fn 실제_app에서_줄을_더해_저장하면_한_줄_표시와_전체_표시가_깜빡이지_않고_바로_새로_읽힌다() {
    const ADDED: &str = "n1";
    const REST: [&str; 2] = ["n2", "n3"];
    const COMMAND: egui::Modifiers = egui::Modifiers {
        mac_cmd: true,
        command: true,
        ..egui::Modifiers::NONE
    };
    let mut workspace = Workspace::new("editor-blame-save", &["alpha"]);
    let (root, empty) = (workspace.roots[0].clone(), workspace.empty.clone());
    fixture::repository(&root, &empty, &[("a.txt", COMMITTED), ("b.txt", OTHER)]);
    let context = launch_editor(&mut workspace);
    let project = workspace.projects[0].clone();
    let application = workspace.fixture.application.as_mut().unwrap();
    application.services.state.stop_watchers();
    let [a, b] = ["a.txt", "b.txt"].map(|name| real(&root.join(name)));

    open_file(application, &context, &project, &a, "a3");
    run(application, &context, "git.toggleBlame");
    let view = view(application, &project);
    let end = document_text(application, view).find("a3").unwrap() + "a3".len();
    select(application, view, end, end);
    let body = crate::editor_context_menu::body(&context, view).unwrap();
    context.memory_mut(|memory| memory.request_focus(body));
    frame(application, &context, Vec::new());
    for line in [ADDED].iter().chain(&REST) {
        let mut events = key(egui::Key::Enter, egui::Modifiers::NONE);
        events.push(egui::Event::Text((*line).into()));
        frame(application, &context, events);
    }
    let added = document_text(application, view).find(ADDED).unwrap();
    select(application, view, added, added);
    let added_line = Key::BlameLine {
        path: a.clone(),
        line: 4,
    };
    let overlay = Key::BlameOverlay { path: a.clone() };
    let read_at = |application: &NativeApplication, key: &Key| {
        application.git_state.cache.fetched_at(&project, key)
    };
    until(
        application,
        &context,
        "stale blame",
        |application, output| {
            read_at(application, &added_line).is_some()
                && has(output, footer_blame)
                && has(output, overlay_blame)
        },
    );

    frame(application, &context, key(egui::Key::S, COMMAND));
    let uncommitted = OVERLAY_UNCOMMITTED.trim_start();
    let output = until(application, &context, "blame after save", |_, output| {
        assert!(
            has(output, footer_blame) || has_text(output, uncommitted),
            "새 답이 올 때까지 한 줄 표시를 비우지 않습니다"
        );
        assert!(
            has(output, overlay_blame),
            "새 답이 올 때까지 전체 표시를 비우지 않습니다"
        );
        has_text(output, uncommitted) && overlay_on(output, ADDED) == [OVERLAY_UNCOMMITTED]
    });
    for line in REST {
        assert_eq!(overlay_on(&output, line), [OVERLAY_UNCOMMITTED], "{line}");
    }
    for line in ["a1", "a3", "a4", "a7"] {
        assert!(overlay_on(&output, line)[0].ends_with(SUMMARY), "{line}");
    }

    let changed = |path: &str| AppEvent::FsChanged {
        project_id: project.clone(),
        change: FsChange {
            kind: FsChangeKind::Modified,
            paths: vec![path.into()],
            from_app: false,
        },
    };
    settle(application, &context);
    let reads = [&added_line, &overlay].map(|key| read_at(application, key));
    let status = read_at(application, &Key::Status);
    application.services.events.publish(changed(&b));
    until(application, &context, "status re-read", |application, _| {
        read_at(application, &Key::Status) != status
    });
    settle(application, &context);
    assert_eq!(
        [&added_line, &overlay].map(|key| read_at(application, key)),
        reads,
        "다른 파일의 변경에는 blame을 다시 읽지 않습니다"
    );

    std::fs::write(root.join("a.txt"), COMMITTED).unwrap();
    application.services.events.publish(changed(&a));
    until(application, &context, "outside change", |_, output| {
        !has_text(output, ADDED)
            && has(output, footer_blame)
            && !has_text(output, OVERLAY_UNCOMMITTED)
    });
}

#[test]
fn 실제_app_gutter_누름은_hunk_discard_대화상자를_열고_편집기_메뉴는_선택_줄과_커서_hunk를_stage한다()
 {
    let mut workspace = Workspace::new("editor-gutter", &["alpha"]);
    let (root, empty) = (workspace.roots[0].clone(), workspace.empty.clone());
    fixture::repository(
        &root,
        &empty,
        &[("a.txt", COMMITTED), ("c.txt", STAGE_COMMITTED)],
    );
    std::fs::write(root.join("a.txt"), EDITED).unwrap();
    std::fs::write(root.join("c.txt"), STAGE_EDITED).unwrap();
    let context = launch_editor(&mut workspace);
    let project = workspace.projects[0].clone();
    let application = workspace.fixture.application.as_mut().unwrap();
    let [a, c] = ["a.txt", "c.txt"].map(|name| real(&root.join(name)));

    open_file(application, &context, &project, &a, "A2");
    let output = until(application, &context, "gutter", |application, _| {
        application.git_state.cache.gutter(&project, &a).len() == 3
    });
    let (pane, _) = active(application, &project);
    frame(
        application,
        &context,
        pointer(lane_at(&output, "a1", 1), egui::PointerButton::Primary),
    );
    settle(application, &context);
    assert_eq!(
        application
            .git_state
            .editors
            .get(&pane)
            .unwrap()
            .pending_hunk,
        None,
        "hunk 밖 줄은 무시합니다"
    );

    frame(
        application,
        &context,
        pointer(lane_at(&output, "a8", 7), egui::PointerButton::Primary),
    );
    let title = text(application, "git.discardHunkTitle");
    until(application, &context, "discard dialog", |_, output| {
        has(output, |text| text == title)
    });
    click_label(application, &context, &text(application, "common.cancel"));
    settle(application, &context);
    assert_eq!(
        std::fs::read_to_string(root.join("a.txt")).unwrap(),
        EDITED,
        "취소하면 디스크는 그대로입니다"
    );

    until_dialog_exited(application, &context);
    let output = settle(application, &context);
    frame(
        application,
        &context,
        pointer(lane_at(&output, "A2", 2), egui::PointerButton::Primary),
    );
    let description = crate::presentation::message(
        &application.locale,
        "git.discardHunkDescription",
        &[("start", "2"), ("end", "2")],
    );
    until(application, &context, "discard range", |_, output| {
        has(output, |text| text == description)
    });
    click_label(
        application,
        &context,
        &text(application, "git.discardConfirm"),
    );
    until(application, &context, "hunk discarded", |_, _| {
        std::fs::read_to_string(root.join("a.txt")).unwrap() == "a1\na2\na3\na5\na6\na7\na8\n"
    });

    open_file(application, &context, &project, &c, "C2");
    until(application, &context, "stage gutter", |application, _| {
        application.git_state.cache.gutter(&project, &c).len() == 2
    });
    let view = view(application, &project);
    let text_c = document_text(application, view);
    let (second, third) = (text_c.find("C2").unwrap(), text_c.find("C3").unwrap());
    select(application, view, second, third);
    let stage = text(application, "git.stageChanges");
    menu_action(application, &context, view, &stage);
    until(application, &context, "line staged", |_, _| {
        let staged = workspace_diff(&root, &empty);
        staged.contains("+C2") && !staged.contains("+C3")
    });
    let indexed = || fixture::git(&root, &empty, &["show", ":c.txt"]);
    assert_eq!(
        indexed(),
        "c1\nC2\nc3\nc4\nc5\nc6",
        "고른 줄이 바꾼 줄만 바뀝니다"
    );
    let sixth = text_c.find("C6").unwrap();
    select(application, view, sixth, sixth);
    run(application, &context, "monaco.taide.gitStageSelection");
    until(application, &context, "hunk staged", |_, _| {
        let staged = workspace_diff(&root, &empty);
        staged.contains("+C2") && staged.contains("+C6") && !staged.contains("+C3")
    });
    assert_eq!(indexed(), "c1\nC2\nc3\nc4\nc5\nC6");
}

fn workspace_diff(root: &Path, empty: &Path) -> String {
    fixture::git(root, empty, &["diff", "--cached", "--", "c.txt"])
}

#[test]
fn 실제_app_충돌_파일은_영역_배경과_lane을_그리고_해결_비교_대화상자로_정리한다() {
    let mut workspace = Workspace::new("editor-conflict", &["alpha"]);
    merge_conflict(&workspace);
    let root = workspace.roots[0].clone();
    let context = launch_editor(&mut workspace);
    let project = workspace.projects[0].clone();
    let application = workspace.fixture.application.as_mut().unwrap();
    let path = real(&root.join("m.txt"));

    open_file(application, &context, &project, &path, "ours1");
    let (pane, _) = active(application, &project);
    let regions = |application: &NativeApplication| {
        application
            .git_state
            .editors
            .get(&pane)
            .map(|editor| {
                editor
                    .conflicts
                    .regions()
                    .iter()
                    .map(|region| region.start)
                    .collect::<Vec<_>>()
            })
            .unwrap_or_default()
    };
    until(application, &context, "regions", |application, _| {
        regions(application) == [2, 12]
    });
    let appearance = application.git_state.editors.appearance.unwrap();
    let output = until(application, &context, "region marks", |_, output| {
        fills(output, appearance.conflicted) == 2
    });
    let backgrounds = |color| {
        output
            .shapes
            .iter()
            .filter(|clipped| {
                matches!(&clipped.shape, egui::Shape::Rect(rect) if rect.fill == color && rect.rect.width() > LANE_BAR_WIDTH)
            })
            .count()
    };
    assert!(
        backgrounds(appearance.current) >= 2 && backgrounds(appearance.incoming) >= 2,
        "현재·수신 영역 줄 배경"
    );
    assert_eq!(
        lane_marks(application, &output, HunkKind::Modified),
        0,
        "충돌 파일은 hunk 막대 대신 영역을 그립니다"
    );

    let view = view(application, &project);
    frame(
        application,
        &context,
        pointer(
            lane_at(&output, "<<<<<<< HEAD", 2),
            egui::PointerButton::Primary,
        ),
    );
    let description = crate::presentation::message(
        &application.locale,
        "git.resolveConflictDescription",
        &[("start", "2"), ("end", "6")],
    );
    until(application, &context, "resolve dialog", |_, output| {
        has(output, |text| text == description)
    });
    click_label(
        application,
        &context,
        &text(application, "git.acceptCurrentChange"),
    );
    until(application, &context, "first resolved", |application, _| {
        document_text(application, view) == FIRST_RESOLVED
    });
    let document = application.store.views().get(view).unwrap().document;
    assert!(
        application
            .store
            .documents()
            .snapshot(document)
            .unwrap()
            .dirty
    );
    assert_eq!(
        std::fs::read_to_string(root.join("m.txt")).unwrap(),
        MERGED,
        "마커가 남으면 디스크에 쓰지 않습니다"
    );
    assert!(application.store.undo(document).unwrap());
    assert_eq!(document_text(application, view), MERGED, "undo 한 번");
    assert!(application.store.redo(document).unwrap());
    assert_eq!(document_text(application, view), FIRST_RESOLVED);
    until(application, &context, "reparsed", |application, _| {
        regions(application) == [8]
    });
    until_dialog_exited(application, &context);
    let output = until(application, &context, "one region mark", |_, output| {
        fills(output, appearance.conflicted) == 1
    });
    let second = lane_at(&output, "<<<<<<< HEAD", 8);
    frame(
        application,
        &context,
        pointer(second, egui::PointerButton::Primary),
    );
    click_label(
        application,
        &context,
        &text(application, "git.compareChanges"),
    );
    until(application, &context, "compare", |application, _| {
        let texts = virtual_texts(application);
        texts.contains(&OURS.to_owned()) && texts.contains(&THEIRS.to_owned())
    });
    frame(
        application,
        &context,
        key(egui::Key::Escape, egui::Modifiers::NONE),
    );
    until(application, &context, "compare closed", |application, _| {
        virtual_texts(application).is_empty()
    });
    until_dialog_exited(application, &context);

    let output = settle(application, &context);
    frame(
        application,
        &context,
        pointer(
            lane_at(&output, "<<<<<<< HEAD", 8),
            egui::PointerButton::Primary,
        ),
    );
    click_label(
        application,
        &context,
        &text(application, "git.acceptIncomingChange"),
    );
    let resolved = text(application, "git.conflictResolved");
    until(application, &context, "resolved", |application, _| {
        application.toasts.is_showing(Kind::Success, &resolved)
    });
    assert_eq!(
        std::fs::read_to_string(root.join("m.txt")).unwrap(),
        RESOLVED
    );
    until(application, &context, "settled", |application, _| {
        !application
            .store
            .documents()
            .snapshot(document)
            .unwrap()
            .dirty
            && application
                .git_state
                .cache
                .status_result(&project)
                .and_then(Result::ok)
                .is_some_and(|status| status.rows.iter().all(|row| !row.is_conflicted))
    });

    let errors = |application: &NativeApplication| {
        application
            .toasts
            .inspection()
            .iter()
            .filter(|toast| toast.kind == Kind::Error)
            .count()
    };
    let before = errors(application);
    application
        .git_state
        .editors
        .get_mut(&pane)
        .unwrap()
        .conflicts
        .pending = Some(crate::git_conflict::Region {
        start: 1,
        base: None,
        separator: 2,
        end: 3,
    });
    application.apply_git_editor_intent(
        Intent::ResolveConflict {
            pane: pane.clone(),
            action: ConflictAction::Compare,
        },
        &context,
    );
    until(application, &context, "compare failed", |application, _| {
        errors(application) == before + 1
    });
    until(
        application,
        &context,
        "실패 응답 뒤에는 비교 대화상자를 그리지 않습니다",
        |application, _| virtual_texts(application).is_empty(),
    );
    assert!(
        application
            .git_state
            .cache
            .get(&project, &Key::ConflictSides { path: path.clone() })
            .is_some_and(Result::is_err)
    );
}

#[test]
fn 실제_app_충돌_파일의_blame은_표시_줄과_상대_줄을_미커밋으로_나머지를_자기_커밋으로_보인다() {
    let mut workspace = Workspace::new("editor-conflict-blame", &["alpha"]);
    merge_conflict(&workspace);
    let root = workspace.roots[0].clone();
    let context = launch_editor(&mut workspace);
    let project = workspace.projects[0].clone();
    let application = workspace.fixture.application.as_mut().unwrap();
    let path = real(&root.join("m.txt"));

    open_file(application, &context, &project, &path, "ours1");
    run(application, &context, "git.toggleBlame");
    let output = until(application, &context, "overlay", |_, output| {
        has(output, overlay_blame)
    });
    for line in ["head", "k1", "k5", "tail"] {
        assert!(overlay_on(&output, line)[0].ends_with(SUMMARY), "{line}");
    }
    for line in ["ours1", "ours2"] {
        assert!(
            overlay_on(&output, line)[0].ends_with(OURS_SUMMARY),
            "{line}"
        );
    }
    for (line, count) in [
        ("<<<<<<< HEAD", 2),
        ("=======", 2),
        (">>>>>>> feature", 2),
        ("theirs1", 1),
        ("theirs2", 1),
    ] {
        assert_eq!(
            overlay_on(&output, line),
            vec![OVERLAY_UNCOMMITTED.to_owned(); count],
            "{line}"
        );
    }

    let view = view(application, &project);
    for (line, footer) in [
        ("theirs1", OVERLAY_UNCOMMITTED.trim_start()),
        ("ours2", OURS_SUMMARY),
        ("tail", SUMMARY),
    ] {
        let head = document_text(application, view).find(line).unwrap();
        select(application, view, head, head);
        until(application, &context, line, |_, output| {
            has(output, |text| {
                text.starts_with("You, ") && text.ends_with(footer)
            })
        });
    }
}

#[cfg(unix)]
#[test]
fn 실제_app_추적하지_않는_폴더의_새_파일은_막대를_그리고_고른_줄만_실행_권한과_함께_스테이지한다() {
    use std::os::unix::fs::PermissionsExt;

    let mut workspace = Workspace::new("editor-untracked", &["alpha"]);
    let (root, empty) = (workspace.roots[0].clone(), workspace.empty.clone());
    fixture::repository(&root, &empty, &[("a.txt", COMMITTED)]);
    let folder = root.join("새 폴더/안쪽");
    std::fs::create_dir_all(&folder).unwrap();
    std::fs::write(folder.join("n.sh"), "n1\nn2\nn3").unwrap();
    std::fs::set_permissions(
        folder.join("n.sh"),
        std::fs::Permissions::from_mode(EXECUTABLE),
    )
    .unwrap();
    let context = launch_editor(&mut workspace);
    let project = workspace.projects[0].clone();
    let application = workspace.fixture.application.as_mut().unwrap();

    open_file(
        application,
        &context,
        &project,
        &real(&folder.join("n.sh")),
        "n2",
    );
    until(
        application,
        &context,
        "added bars",
        |application, output| {
            application.git_state.editors.appearance.is_some()
                && lane_marks(application, output, HunkKind::Added) > 0
        },
    );
    let view = view(application, &project);
    let second = document_text(application, view).find("n2").unwrap();
    select(application, view, second, second + "n2".len());
    let stage = text(application, "git.stageChanges");
    menu_action(application, &context, view, &stage);
    let indexed = || fixture::git(&root, &empty, &["ls-files", "--stage"]);
    until(application, &context, "line staged", |_, _| {
        indexed().contains("n.sh")
    });
    assert!(
        indexed().lines().any(|entry| entry.starts_with("100755")),
        "실행 권한이 색인에 들어갑니다"
    );
    assert_eq!(
        fixture::git(&root, &empty, &["show", ":새 폴더/안쪽/n.sh"]),
        "n2"
    );
}

#[test]
fn 실제_app_파일_끝에_줄바꿈이_없는_묶음도_커서만_두고_통째로_스테이지한다() {
    let mut workspace = Workspace::new("editor-no-newline", &["alpha"]);
    let (root, empty) = (workspace.roots[0].clone(), workspace.empty.clone());
    fixture::repository(&root, &empty, &[("e.txt", "e1\ne2")]);
    std::fs::write(root.join("e.txt"), "e1\nE2\ne3").unwrap();
    let context = launch_editor(&mut workspace);
    let project = workspace.projects[0].clone();
    let application = workspace.fixture.application.as_mut().unwrap();
    let path = real(&root.join("e.txt"));

    open_file(application, &context, &project, &path, "E2");
    until(application, &context, "gutter", |application, _| {
        application.git_state.cache.gutter(&project, &path).len() == 1
    });
    let view = view(application, &project);
    let last = document_text(application, view).find("e3").unwrap();
    select(application, view, last, last);
    run(application, &context, "monaco.taide.gitStageSelection");
    until(application, &context, "hunk staged", |_, _| {
        fixture::git(&root, &empty, &["status", "--porcelain"]) == "M  e.txt"
    });
}

#[test]
fn 실제_app_해결_대화상자가_열린_동안_문서가_짧아지면_수락은_패닉_없이_무동작으로_닫힌다() {
    let mut workspace = Workspace::new("editor-conflict-stale", &["alpha"]);
    merge_conflict(&workspace);
    let root = workspace.roots[0].clone();
    let context = launch_editor(&mut workspace);
    let project = workspace.projects[0].clone();
    let application = workspace.fixture.application.as_mut().unwrap();
    let path = real(&root.join("m.txt"));

    open_file(application, &context, &project, &path, "ours1");
    let (pane, _) = active(application, &project);
    until(application, &context, "regions", |application, _| {
        application
            .git_state
            .editors
            .get(&pane)
            .is_some_and(|editor| editor.conflicts.regions().len() == 2)
    });
    let appearance = application.git_state.editors.appearance.unwrap();
    let output = until(application, &context, "region marks", |_, output| {
        fills(output, appearance.conflicted) == 2
    });
    frame(
        application,
        &context,
        pointer(
            lane_at(&output, "<<<<<<< HEAD", 2),
            egui::PointerButton::Primary,
        ),
    );
    let description = crate::presentation::message(
        &application.locale,
        "git.resolveConflictDescription",
        &[("start", "2"), ("end", "6")],
    );
    until(application, &context, "resolve dialog", |_, output| {
        has(output, |text| text == description)
    });

    let view = view(application, &project);
    let document = application.store.views().get(view).unwrap().document;
    let snapshot = application.store.documents().snapshot(document).unwrap();
    application
        .store
        .apply_separate(
            document,
            Transaction {
                revision: snapshot.revision,
                edits: vec![Edit {
                    bytes: 0..snapshot.rope.len_bytes(),
                    text: SHORTENED.into(),
                }],
                group: UndoGroup(snapshot.revision),
                origin: None,
                selection_after: None,
            },
        )
        .unwrap();
    click_label(
        application,
        &context,
        &text(application, "git.acceptCurrentChange"),
    );
    let output = until(application, &context, "dialog closed", |_, output| {
        !has(output, |text| text == description)
    });
    assert!(
        application
            .git_state
            .editors
            .get(&pane)
            .is_some_and(|editor| editor.conflicts.pending.is_none())
    );
    assert_eq!(document_text(application, view), SHORTENED, "무동작");
    assert_eq!(
        std::fs::read_to_string(root.join("m.txt")).unwrap(),
        MERGED,
        "디스크에 쓰지 않습니다"
    );
    assert!(has(&output, |text| text == "tail"));
    assert!(
        application
            .toasts
            .inspection()
            .iter()
            .all(|toast| toast.kind != Kind::Error)
    );
}

#[test]
fn 실제_app_두_slot의_파일_편집기는_매_프레임_git_관찰을_해도_포커스_slot을_바꾸지_않는다() {
    let mut workspace = Workspace::new("editor-focus", &["alpha", "beta"]);
    let files = [("a.txt", COMMITTED, "a1"), ("b.txt", OTHER, "b1")];
    for (root, (name, text, _)) in workspace.roots.iter().zip(files) {
        fixture::repository(root, &workspace.empty, &[(name, text)]);
    }
    let context = launch_editor(&mut workspace);
    let projects = workspace.projects.clone();
    let application = workspace.fixture.application.as_mut().unwrap();
    for ((project, root), (name, _, first_line)) in projects.iter().zip(&workspace.roots).zip(files)
    {
        open_file(
            application,
            &context,
            project,
            &real(&root.join(name)),
            first_line,
        );
    }
    let panes = projects
        .iter()
        .map(|project| active(application, project).0)
        .collect::<Vec<_>>();
    until(
        application,
        &context,
        "both editors",
        |application, output| {
            files
                .iter()
                .all(|(_, _, first_line)| has(output, |text| text == *first_line))
                && panes
                    .iter()
                    .all(|pane| application.git_state.editors.get(pane).is_some())
        },
    );
    let focused = application.controller.snapshot().shell.focused.clone();
    assert!(focused.is_some());
    for _ in 0..STABLE_FRAMES {
        frame(application, &context, Vec::new());
        assert_eq!(application.controller.snapshot().shell.focused, focused);
    }
    assert!(
        panes
            .iter()
            .all(|pane| application.git_state.editors.get(pane).is_some()),
        "두 편집기 모두 git 관찰을 유지합니다"
    );
}

fn fills(output: &egui::FullOutput, color: egui::Color32) -> usize {
    output
        .shapes
        .iter()
        .filter(|clipped| {
            matches!(&clipped.shape, egui::Shape::Rect(rect) if rect.fill == color && rect.rect.width() == LANE_BAR_WIDTH)
        })
        .count()
}

fn virtual_texts(application: &NativeApplication) -> Vec<String> {
    application
        .store
        .documents()
        .snapshots()
        .filter(|snapshot| matches!(snapshot.key, DocumentKey::Virtual(_)))
        .map(|snapshot| snapshot.rope.to_string())
        .collect()
}

const CONFLICT_OUTLINE_ROWS: usize = 10;
const CONFLICT_OUTLINE_LINE: usize = 15;
const CONFLICT_OUTLINE_HIDDEN: &str = "10 hidden lines";

#[test]
fn 실제_app_충돌_비교_대화상자의_숨긴_영역_막대는_가상_문서의_내장_json_심볼로_breadcrumb를_그린다()
{
    let mut workspace = Workspace::new("editor-conflict-outline", &["alpha"]);
    let sides =
        [1, 2, 3].map(|changed| super::diff_tests::outline_json(CONFLICT_OUTLINE_ROWS, changed));
    conflict(
        &workspace,
        "data.json",
        [sides[0].as_str(), sides[1].as_str(), sides[2].as_str()],
    );
    let root = workspace.roots[0].clone();
    let context = launch_editor(&mut workspace);
    let project = workspace.projects[0].clone();
    let application = workspace.fixture.application.as_mut().unwrap();
    super::diff_tests::hide_unchanged(application, true);
    let path = real(&root.join("data.json"));

    open_file(application, &context, &project, &path, "<<<<<<< HEAD");
    let (pane, _) = active(application, &project);
    let output = until(
        application,
        &context,
        "conflict region",
        |application, _| {
            application
                .git_state
                .editors
                .get(&pane)
                .is_some_and(|editor| !editor.conflicts.regions().is_empty())
        },
    );
    frame(
        application,
        &context,
        pointer(
            lane_at(&output, "<<<<<<< HEAD", CONFLICT_OUTLINE_LINE),
            egui::PointerButton::Primary,
        ),
    );
    let title = text(application, "git.resolveConflictTitle");
    until(application, &context, "resolve dialog", |_, output| {
        has(output, |text| text == title)
    });
    settle(application, &context);
    click_label(
        application,
        &context,
        &text(application, "git.compareChanges"),
    );
    until(
        application,
        &context,
        "compare symbols",
        |application, _| {
            let documents = application
                .store
                .documents()
                .snapshots()
                .filter(|snapshot| matches!(snapshot.key, DocumentKey::Virtual(_)))
                .map(|snapshot| snapshot.id)
                .collect::<Vec<_>>();
            documents.len() == 2 && super::diff_tests::has_builtin_symbols(application, &documents)
        },
    );
    let output = settle(application, &context);
    let labels = output
        .shapes
        .iter()
        .filter_map(|clipped| match &clipped.shape {
            egui::Shape::Text(shape) => Some(shape.galley.text().to_owned()),
            _ => None,
        })
        .filter(|text| text.contains("hidden") || text.contains('\u{a0}'))
        .collect::<Vec<_>>();
    assert!(
        labels.iter().any(|text| text == CONFLICT_OUTLINE_HIDDEN)
            && labels
                .iter()
                .any(|text| text == super::diff_tests::OUTLINE_BREADCRUMB),
        "충돌 비교의 숨김 막대가 outer 심볼을 잇습니다: {labels:?}"
    );
}

#[test]
fn 실제_app_파일_편집기의_monaco_file_history_명령과_우클릭_file_history는_그_창에_그_파일의_이력을_연다()
 {
    let mut workspace = Workspace::new("editor-history", &["alpha"]);
    let (root, empty) = (workspace.roots[0].clone(), workspace.empty.clone());
    fixture::repository(&root, &empty, &[("a.txt", COMMITTED)]);
    std::fs::write(root.join("a.txt"), BLAME_SECOND).unwrap();
    workspace.git(0, &["commit", "-q", "-am", SECOND_SUMMARY]);
    let context = launch_editor(&mut workspace);
    let project = workspace.projects[0].clone();
    let application = workspace.fixture.application.as_mut().unwrap();
    let path = real(&root.join("a.txt"));
    let window = egui::ViewportId::ROOT;
    let is_history_of = |application: &NativeApplication, output: &egui::FullOutput| {
        application
            .git_state
            .histories
            .get(window)
            .is_some_and(|panel| panel.path == path)
            && has(output, |text| text == SECOND_SUMMARY)
            && has(output, |text| text == SUMMARY)
    };

    open_file(application, &context, &project, &path, "b3");
    let (pane, _) = active(application, &project);
    until(application, &context, "git editor", |application, _| {
        application.git_state.editors.get(&pane).is_some()
    });
    assert!(application.git_state.histories.get(window).is_none());
    run(application, &context, "monaco.taide.openFileHistory");
    until(application, &context, "command history", is_history_of);

    let close = text(application, "common.close");
    for phase in ["focus tooltip dismissed", "escape closes"] {
        if application.git_state.histories.get(window).is_none() {
            break;
        }
        frame(
            application,
            &context,
            key(egui::Key::Escape, egui::Modifiers::NONE),
        );
        until(application, &context, phase, |application, output| {
            application.git_state.histories.get(window).is_none()
                || !has(output, |text| text == close)
        });
    }
    until(application, &context, "history closed", |application, _| {
        application.git_state.histories.get(window).is_none()
    });
    let view = view(application, &project);
    let label = text(application, "git.fileHistory");
    menu_action(application, &context, view, &label);
    until(application, &context, "menu history", is_history_of);
}
