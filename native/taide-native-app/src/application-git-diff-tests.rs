use eframe::egui;
use taide_model::app_event::AppEvent;
use taide_model::file::{FsChange, FsChangeKind};
use taide_model::git::GitChangeKind;
use taide_model::ids::ProjectId;
use taide_model::layout::{PaneNode, Tab, TabKind};
use taide_native_editor::document::DocumentKey;
use taide_native_ui::shell::{TAB_HEIGHT, TITLE_HEIGHT};

use super::base_tests::{
    Workspace, frame, has_text, node, nodes, settle, text, text_shapes, until,
};
use super::fixture;
use super::{Command, Key};
use crate::application::NativeApplication;
use crate::application::inlay_hints_tests::key;
use crate::application::project_rail_tests::{isolated_state, launch, pointer};
use crate::host::HostCommand;

const COMMITTED: &str = "alpha\nbeta\ngamma\ndelta\nepsilon\nzeta\neta\ntheta\n";
const EDITED: &str = "alpha\nBETA\ngamma\ndelta\nepsilon\nzeta\nETA\ntheta\n";
const REFRESHED: &str = "alpha\nBETA\ngamma\ndelta\nepsilon\nzeta\nETA\nTHETA\n";
const OTHER: &str = "first\nsecond\n";
const LANE_INSET: f32 = 2.0;
const SAME_ROW: f32 = 4.0;
const NUMBERED_LINES: usize = 40;
const NUMBERED_CHANGED_LINE: usize = 20;
const JSON_COMMITTED: &str = "{\n\"name\": \"beta\",\n\"version\": 1\n}\n";
const JSON_EDITED: &str = "{\n\"name\": \"BETA\",\n\"version\": 1\n}\n";
const JSON_UNCHANGED_LINE: &str = "\"version\": 1";
const JSON_EDITED_LINE: &str = "\"name\": \"BETA\",";
const JSON_SERVICE_WAIT: std::time::Duration = std::time::Duration::from_secs(1);
const RENAME_COMMITTED: &str = "kappa\nlambda\nmu\n";
const RENAME_EDITED: &str = "kappa\nLAMBDA\nmu\n";
const MARKUP_DIFFS: [(&str, &str, &str, &str); 2] = [
    (
        "style.css",
        "a {\ncolor: red;\n}\n",
        "a {\ncolor: blue;\n}\n",
        "color: blue;",
    ),
    (
        "index.html",
        "<div>\n<p>beta</p>\n</div>\n",
        "<div>\n<p>BETA</p>\n</div>\n",
        "<p>BETA</p>",
    ),
];

fn real(path: &std::path::Path) -> String {
    path.parent()
        .unwrap()
        .canonicalize()
        .unwrap()
        .join(path.file_name().unwrap())
        .to_str()
        .unwrap()
        .into()
}

fn diff_kind(path: String, staged: bool, compare_with: Option<String>) -> TabKind {
    TabKind::Diff {
        path,
        staged,
        compare_with,
        rev: None,
        parent_rev: None,
        before_path: None,
    }
}

fn tabs(application: &NativeApplication, project: &ProjectId) -> (Vec<Tab>, Option<Tab>) {
    let layouts = application.services.state.layouts.read();
    let layout = &layouts[project];
    let mut stack = vec![&layout.root];
    let (mut tabs, mut active) = (Vec::new(), None);
    while let Some(pane) = stack.pop() {
        match pane {
            PaneNode::Split { children, .. } => stack.extend(children),
            PaneNode::Leaf {
                id,
                tabs: leaf,
                active: current,
            } => {
                tabs.extend(leaf.iter().cloned());
                if *id == layout.focused_pane {
                    active = leaf
                        .iter()
                        .find(|tab| Some(&tab.id) == current.as_ref())
                        .cloned();
                }
            }
        }
    }
    (tabs, active)
}

fn open(
    application: &mut NativeApplication,
    context: &egui::Context,
    project: &ProjectId,
    kind: TabKind,
) -> egui::FullOutput {
    assert!(application.submit(HostCommand::Git(Command::OpenTab {
        project: project.clone(),
        kind: kind.clone(),
        title: "diff".into(),
        target: None,
        preview: false,
    })));
    until(application, context, "diff tab active", |application, _| {
        tabs(application, project).1.map(|tab| tab.kind) == Some(kind.clone())
    })
}

fn status(
    application: &NativeApplication,
    project: &ProjectId,
    path: &str,
) -> Option<(Option<GitChangeKind>, Option<GitChangeKind>)> {
    let status = application.git_state.cache.status_result(project)?.ok()?;
    status
        .rows
        .iter()
        .find(|row| row.path == path)
        .map(|row| (row.staged, row.unstaged))
}

/// The gutter lane of the right-most editor at the row drawing `word`: line numbers are drawn
/// right-aligned against the lane column.
fn lane_at(output: &egui::FullOutput, word: &str, line: usize) -> egui::Pos2 {
    let row = text_shapes(output, word)
        .max_by(|left, right| left.pos.x.total_cmp(&right.pos.x))
        .unwrap_or_else(|| panic!("{word} 를 그리지 않았습니다"));
    let line = line.to_string();
    let number = text_shapes(output, &line)
        .filter(|shape| (shape.pos.y - row.pos.y).abs() < SAME_ROW && shape.pos.x < row.pos.x)
        .max_by(|left, right| left.pos.x.total_cmp(&right.pos.x))
        .expect("수정 쪽 줄 번호");
    egui::pos2(
        number.pos.x + number.galley.size().x + LANE_INSET,
        row.pos.y + row.galley.size().y / 2.0,
    )
}

fn stage_bars(application: &NativeApplication, output: &egui::FullOutput) -> usize {
    let color = application
        .git_state
        .diff_appearance
        .expect("diff 외형")
        .colors
        .stage;
    output
        .shapes
        .iter()
        .filter(|shape| matches!(&shape.shape, egui::Shape::Rect(rect) if rect.fill == color))
        .count()
}

fn virtual_documents(application: &NativeApplication) -> usize {
    application
        .store
        .documents()
        .snapshots()
        .filter(|snapshot| matches!(snapshot.key, DocumentKey::Virtual(_)))
        .count()
}

fn launch_diff(workspace: &mut Workspace) -> egui::Context {
    let state = workspace.state(isolated_state(workspace.data.clone()));
    let context = launch(&mut workspace.fixture, state);
    settle(workspace.fixture.application.as_mut().unwrap(), &context);
    context
}

#[test]
fn 실제_app_작업트리와_staged_diff_탭은_두_편집기로_그리고_lane_누름으로_hunk를_stage_unstage한다()
{
    let mut workspace = Workspace::new("diff-stage", &["diff-project"]);
    let (root, empty) = (workspace.roots[0].clone(), workspace.empty.clone());
    fixture::repository(&root, &empty, &[("a.txt", COMMITTED)]);
    std::fs::write(root.join("a.txt"), EDITED).unwrap();
    let context = launch_diff(&mut workspace);
    let project = workspace.projects[0].clone();
    let application = workspace.fixture.application.as_mut().unwrap();
    let path = real(&root.join("a.txt"));

    open(
        application,
        &context,
        &project,
        diff_kind(path.clone(), false, None),
    );
    let output = until(application, &context, "workdir diff", |_, output| {
        has_text(output, "BETA") && has_text(output, "beta") && has_text(output, "ETA")
    });
    let key = Key::Diff {
        path: path.clone(),
        staged: false,
        before_path: None,
    };
    let hunks = application
        .git_state
        .cache
        .diff(&project, &key)
        .unwrap()
        .unwrap()
        .hunks
        .len();
    assert_eq!(hunks, 2);
    assert_eq!(virtual_documents(application), 2);
    assert_eq!(text_shapes(&output, "alpha").count(), 2, "좌우 두 편집기");
    assert_eq!(stage_bars(application, &output), 2);

    frame(
        application,
        &context,
        pointer(lane_at(&output, "gamma", 3), egui::PointerButton::Primary),
    );
    settle(application, &context);
    assert_eq!(
        status(application, &project, "a.txt"),
        Some((None, Some(GitChangeKind::Modified))),
        "hunk 밖 줄은 무시합니다"
    );

    frame(
        application,
        &context,
        pointer(lane_at(&output, "BETA", 2), egui::PointerButton::Primary),
    );
    until(
        application,
        &context,
        "first hunk staged",
        |application, _| {
            status(application, &project, "a.txt")
                == Some((Some(GitChangeKind::Modified), Some(GitChangeKind::Modified)))
        },
    );
    let output = until(
        application,
        &context,
        "workdir diff refreshed",
        |application, _| {
            application
                .git_state
                .cache
                .diff(&project, &key)
                .and_then(Result::ok)
                .is_some_and(|diff| diff.hunks.len() == 1)
        },
    );
    assert!(has_text(&output, "ETA"));

    open(
        application,
        &context,
        &project,
        diff_kind(path.clone(), true, None),
    );
    let output = until(application, &context, "staged diff", |_, output| {
        has_text(output, "BETA") && !has_text(output, "ETA")
    });
    assert_eq!(stage_bars(application, &output), 1);
    frame(
        application,
        &context,
        pointer(lane_at(&output, "BETA", 2), egui::PointerButton::Primary),
    );
    until(application, &context, "hunk unstaged", |application, _| {
        status(application, &project, "a.txt") == Some((None, Some(GitChangeKind::Modified)))
    });
    settle(application, &context);
    assert_eq!(
        virtual_documents(application),
        2,
        "보이지 않는 diff 탭의 문서는 해제됩니다"
    );
}

#[test]
fn 실제_app_diff_탭은_파일_저장_이벤트로_다시_읽고_alt_백슬래시로_inline을_왕복하며_다시_보면_좌우로_돌아온다()
 {
    let mut workspace = Workspace::new("diff-inline", &["diff-project"]);
    let (root, empty) = (workspace.roots[0].clone(), workspace.empty.clone());
    fixture::repository(&root, &empty, &[("a.txt", COMMITTED), ("b.txt", OTHER)]);
    std::fs::write(root.join("a.txt"), EDITED).unwrap();
    let context = launch_diff(&mut workspace);
    let project = workspace.projects[0].clone();
    let application = workspace.fixture.application.as_mut().unwrap();
    let path = real(&root.join("a.txt"));

    let kind = diff_kind(path.clone(), false, None);
    open(application, &context, &project, kind.clone());
    until(application, &context, "diff", |_, output| {
        text_shapes(output, "alpha").count() == 2
    });

    frame(
        application,
        &context,
        key(egui::Key::Backslash, egui::Modifiers::ALT),
    );
    until(application, &context, "inline", |_, output| {
        text_shapes(output, "alpha").count() == 1 && has_text(output, "beta")
    });
    frame(
        application,
        &context,
        key(egui::Key::Backslash, egui::Modifiers::ALT),
    );
    until(application, &context, "side by side", |_, output| {
        text_shapes(output, "alpha").count() == 2
    });
    frame(
        application,
        &context,
        key(egui::Key::Backslash, egui::Modifiers::ALT),
    );
    until(application, &context, "inline again", |_, output| {
        text_shapes(output, "alpha").count() == 1
    });

    open(
        application,
        &context,
        &project,
        diff_kind(real(&root.join("b.txt")), false, None),
    );
    settle(application, &context);
    open(application, &context, &project, kind);
    until(
        application,
        &context,
        "remounted side by side",
        |_, output| text_shapes(output, "alpha").count() == 2,
    );

    std::fs::write(root.join("a.txt"), REFRESHED).unwrap();
    application.services.events.publish(AppEvent::FsChanged {
        project_id: project.clone(),
        change: FsChange {
            kind: FsChangeKind::Modified,
            paths: vec![path],
            from_app: false,
        },
    });
    until(application, &context, "refreshed", |_, output| {
        has_text(output, "THETA")
    });
}

#[test]
fn 실제_app_파일_비교_탭은_두_파일을_stage_막대_없이_보이고_읽기_실패는_오류_문구를_보인다() {
    let mut workspace = Workspace::new("diff-compare", &["diff-project"]);
    let (root, empty) = (workspace.roots[0].clone(), workspace.empty.clone());
    fixture::repository(&root, &empty, &[("a.txt", COMMITTED), ("b.txt", OTHER)]);
    let context = launch_diff(&mut workspace);
    let project = workspace.projects[0].clone();
    let application = workspace.fixture.application.as_mut().unwrap();
    let (a, b) = (real(&root.join("a.txt")), real(&root.join("b.txt")));

    open(
        application,
        &context,
        &project,
        diff_kind(b.clone(), false, Some(a.clone())),
    );
    let output = until(application, &context, "compare", |_, output| {
        has_text(output, "alpha") && has_text(output, "second")
    });
    assert_eq!(
        stage_bars(application, &output),
        0,
        "파일 비교는 stage 막대가 없습니다"
    );
    assert!(!has_text(
        &output,
        &text(application, "editor.diffLoadFailed")
    ));

    let missing = real(&root.join("a.txt")).replace("a.txt", "missing.txt");
    open(
        application,
        &context,
        &project,
        diff_kind(b, false, Some(missing)),
    );
    until(application, &context, "failed", |application, output| {
        has_text(output, &text(application, "editor.diffLoadFailed"))
    });
}

#[test]
fn 실제_app_탐색기_비교_메뉴는_선택한_파일과_대상_파일의_preview_비교_탭을_연다() {
    let mut workspace = Workspace::new("diff-explorer", &["diff-project"]);
    let (root, empty) = (workspace.roots[0].clone(), workspace.empty.clone());
    fixture::repository(&root, &empty, &[("a.txt", COMMITTED), ("b.txt", OTHER)]);
    let context = launch_diff(&mut workspace);
    let project = workspace.projects[0].clone();
    let application = workspace.fixture.application.as_mut().unwrap();
    let (select, compare) = (
        text(application, "explorer.selectForCompare"),
        text(application, "explorer.compareWithSelected"),
    );
    let sidebar_row = |output: &egui::FullOutput, row: &str| {
        nodes(output, row)
            .map(|(rect, _)| rect)
            .min_by(|left, right| left.left().total_cmp(&right.left()))
    };
    let choose = |application: &mut NativeApplication, row: &str, item: &str| {
        let output = until(application, &context, row, |_, output| {
            sidebar_row(output, row).is_some()
        });
        let rect = sidebar_row(&output, row).unwrap();
        frame(
            application,
            &context,
            pointer(rect.center(), egui::PointerButton::Secondary),
        );
        let output = until(application, &context, item, |_, output| {
            node(output, item).is_some()
        });
        let (rect, menu_item) = node(&output, item).unwrap();
        frame(
            application,
            &context,
            pointer(rect.center(), egui::PointerButton::Primary),
        );
        settle(application, &context);
        menu_item.is_disabled()
    };

    let has_diff_tab = |application: &NativeApplication| {
        tabs(application, &project)
            .0
            .iter()
            .any(|tab| matches!(tab.kind, TabKind::Diff { .. }))
    };
    assert!(
        choose(application, "b.txt", &compare),
        "선택 전에는 비활성입니다"
    );
    assert!(!has_diff_tab(application));
    assert!(!choose(application, "a.txt", &select));
    assert!(!choose(application, "b.txt", &compare));
    let output = until(application, &context, "compare tab", |_, output| {
        has_text(output, "alpha") && has_text(output, "second")
    });
    let active = tabs(application, &project).1.expect("비교 탭");
    assert_eq!(active.title, "a.txt vs b.txt");
    assert!(active.preview);
    let TabKind::Diff {
        path, compare_with, ..
    } = &active.kind
    else {
        panic!("{:?}", active.kind);
    };
    assert!(path.ends_with("b.txt"));
    assert!(
        compare_with
            .as_deref()
            .is_some_and(|source| source.ends_with("a.txt"))
    );
    assert_eq!(stage_bars(application, &output), 0);
    let sources = application
        .explorer_search_state
        .explorers
        .of_project(&project)
        .map(|explorer| explorer.compare_source.clone())
        .collect::<Vec<_>>();
    assert_eq!(sources, vec![None], "비교 뒤 선택은 지워집니다");
}

#[test]
fn 실제_app_파일_탭_메뉴의_변경_열기는_focus_pane에_preview_diff_탭을_연다() {
    let mut workspace = Workspace::new("diff-menu", &["alpha"]);
    let (root, empty) = (workspace.roots[0].clone(), workspace.empty.clone());
    fixture::repository(&root, &empty, &[("a.txt", COMMITTED)]);
    std::fs::write(root.join("a.txt"), EDITED).unwrap();
    let context = launch_diff(&mut workspace);
    let project = workspace.projects[0].clone();
    let application = workspace.fixture.application.as_mut().unwrap();
    let path = real(&root.join("a.txt"));
    assert!(application.submit(HostCommand::Editor(
        crate::domains::editor::Command::OpenFileTab {
            project: project.clone(),
            pane: None,
            path: path.clone(),
            preview: false,
        }
    )));
    let tab_bar = |output: &egui::FullOutput| {
        nodes(output, "a.txt")
            .map(|(rect, _)| rect)
            .find(|rect| rect.bottom() <= TITLE_HEIGHT + TAB_HEIGHT)
    };
    let output = until(application, &context, "file tab", |_, output| {
        tab_bar(output).is_some() && has_text(output, "BETA")
    });
    let tab = tab_bar(&output).unwrap();
    frame(
        application,
        &context,
        pointer(tab.center(), egui::PointerButton::Secondary),
    );
    let label = text(application, "tab.openChanges");
    let output = until(application, &context, "menu", |_, output| {
        node(output, &label).is_some() && !taide_native_ui::ui_menu::is_moving(&context)
    });
    let (item, _) = node(&output, &label).unwrap();
    frame(
        application,
        &context,
        pointer(item.center(), egui::PointerButton::Primary),
    );
    let expected = diff_kind(path, false, None);
    until(application, &context, "diff tab", |application, _| {
        tabs(application, &project)
            .1
            .is_some_and(|tab| tab.kind == expected)
    });
    let (all, active) = tabs(application, &project);
    let active = active.unwrap();
    assert_eq!(active.title, "a.txt (diff)");
    assert!(active.preview);
    assert_eq!(all.iter().filter(|tab| tab.kind == expected).count(), 1);
}

#[test]
fn 실제_app_diff_탭은_응답_전_첫_그림에서_내용과_오류_없이_빈_배경만_그린다() {
    let mut workspace = Workspace::new("diff-loading", &["diff-project"]);
    let (root, empty) = (workspace.roots[0].clone(), workspace.empty.clone());
    fixture::repository(&root, &empty, &[("a.txt", COMMITTED)]);
    std::fs::write(root.join("a.txt"), EDITED).unwrap();
    let context = launch_diff(&mut workspace);
    let project = workspace.projects[0].clone();
    let application = workspace.fixture.application.as_mut().unwrap();
    let path = real(&root.join("a.txt"));
    let title = "loading diff";

    assert!(application.submit(HostCommand::Git(Command::OpenTab {
        project: project.clone(),
        kind: diff_kind(path.clone(), false, None),
        title: title.into(),
        target: None,
        preview: false,
    })));
    let first = until(application, &context, "first draw", |_, output| {
        has_text(output, title)
    });
    let key = Key::Diff {
        path,
        staged: false,
        before_path: None,
    };
    assert!(
        application.git_state.cache.diff(&project, &key).is_none(),
        "첫 그림은 응답 전입니다"
    );
    assert!(!has_text(&first, "alpha"), "응답 전에는 내용이 없습니다");
    assert!(!has_text(
        &first,
        &text(application, "editor.diffLoadFailed")
    ));
    assert_eq!(virtual_documents(application), 0);
    until(application, &context, "loaded", |_, output| {
        text_shapes(output, "alpha").count() == 2
    });
}

#[test]
fn 실제_app_json_파일_diff_탭은_구문_강조를_그리고_내장_json_서비스_오류_toast를_띄우지_않는다() {
    let mut workspace = Workspace::new("diff-json", &["alpha"]);
    let (root, empty) = (workspace.roots[0].clone(), workspace.empty.clone());
    fixture::repository(&root, &empty, &[("package.json", JSON_COMMITTED)]);
    std::fs::write(root.join("package.json"), JSON_EDITED).unwrap();
    let context = launch_diff(&mut workspace);
    let project = workspace.projects[0].clone();
    let application = workspace.fixture.application.as_mut().unwrap();

    open(
        application,
        &context,
        &project,
        diff_kind(real(&root.join("package.json")), false, None),
    );
    until(application, &context, "json diff colors", |_, output| {
        let colored = text_shapes(output, JSON_UNCHANGED_LINE)
            .filter(|shape| {
                shape
                    .galley
                    .job
                    .sections
                    .iter()
                    .map(|section| section.format.color)
                    .collect::<std::collections::HashSet<_>>()
                    .len()
                    > 1
            })
            .count();
        colored == 2 && has_text(output, JSON_EDITED_LINE)
    });
    let virtual_ids = application
        .store
        .documents()
        .snapshots()
        .filter(|snapshot| matches!(snapshot.key, DocumentKey::Virtual(_)))
        .map(|snapshot| snapshot.id)
        .collect::<Vec<_>>();
    assert_eq!(virtual_ids.len(), 2);
    until(
        application,
        &context,
        "virtual json symbols",
        |application, _| has_builtin_symbols(application, &virtual_ids),
    );
    let deadline = std::time::Instant::now() + JSON_SERVICE_WAIT;
    until(application, &context, "json services idle", |_, _| {
        std::time::Instant::now() >= deadline
    });
    let errors = application
        .toasts
        .inspection()
        .into_iter()
        .filter(|toast| toast.kind == taide_native_ui::toast::Kind::Error)
        .map(|toast| toast.title)
        .collect::<Vec<_>>();
    assert!(errors.is_empty(), "오류 toast: {errors:?}");
    let (structure, validation) = (
        application.editor_state.editor_json.documents(),
        application.editor_state.editor_json_validation.documents(),
    );
    assert!(
        virtual_ids
            .iter()
            .all(|id| structure.contains(id) && !validation.contains(id)),
        "가상 문서는 내장 json 구조(심볼) 공급만 받고 검증 대상은 아닙니다"
    );
}

pub(super) fn has_builtin_symbols(
    application: &NativeApplication,
    documents: &[taide_native_editor::document::DocumentId],
) -> bool {
    documents.iter().all(|document| {
        application
            .store
            .documents()
            .snapshot(*document)
            .is_ok_and(|snapshot| {
                application
                    .editor_state
                    .editor_symbols
                    .builtin_model(&snapshot)
                    .is_some()
            })
    })
}

#[test]
fn 실제_app_css와_html_파일_diff_탭의_가상_문서는_내장_심볼을_받고_오류_toast가_없다() {
    let mut workspace = Workspace::new("diff-markup", &["alpha"]);
    let (root, empty) = (workspace.roots[0].clone(), workspace.empty.clone());
    let committed = MARKUP_DIFFS.map(|(name, committed, ..)| (name, committed));
    fixture::repository(&root, &empty, &committed);
    for (name, _, edited, _) in MARKUP_DIFFS {
        std::fs::write(root.join(name), edited).unwrap();
    }
    let context = launch_diff(&mut workspace);
    let project = workspace.projects[0].clone();
    let application = workspace.fixture.application.as_mut().unwrap();

    for (name, _, _, edited_line) in MARKUP_DIFFS {
        open(
            application,
            &context,
            &project,
            diff_kind(real(&root.join(name)), false, None),
        );
        until(application, &context, name, |_, output| {
            has_text(output, edited_line)
        });
        let virtual_ids = application
            .store
            .documents()
            .snapshots()
            .filter(|snapshot| matches!(snapshot.key, DocumentKey::Virtual(_)))
            .map(|snapshot| snapshot.id)
            .collect::<Vec<_>>();
        assert_eq!(virtual_ids.len(), 2, "{name}");
        until(application, &context, name, |application, _| {
            has_builtin_symbols(application, &virtual_ids)
        });
        let deadline = std::time::Instant::now() + JSON_SERVICE_WAIT;
        until(application, &context, "structure service idle", |_, _| {
            std::time::Instant::now() >= deadline
        });
        let errors = application
            .toasts
            .inspection()
            .into_iter()
            .filter(|toast| toast.kind == taide_native_ui::toast::Kind::Error)
            .map(|toast| toast.title)
            .collect::<Vec<_>>();
        assert!(errors.is_empty(), "{name} 오류 toast: {errors:?}");
        let structure = application.editor_state.editor_json.documents();
        assert!(
            virtual_ids.iter().all(|id| structure.contains(id)),
            "{name}: 가상 문서는 내장 구조(심볼) 공급 대상입니다"
        );
    }
}

fn numbered(changed: Option<&str>) -> String {
    (1..=NUMBERED_LINES)
        .map(|line| match changed {
            Some(text) if line == NUMBERED_CHANGED_LINE => format!("{text}\n"),
            _ => format!("line {line:02}\n"),
        })
        .collect()
}

pub(super) fn hide_unchanged(application: &mut NativeApplication, enabled: bool) {
    assert!(
        application.submit(HostCommand::Git(Command::PatchSettings(Box::new(
            taide_model::settings::SettingsPatch {
                editor_diff_hide_unchanged_regions: Some(enabled),
                ..Default::default()
            }
        ))))
    );
}

#[test]
fn 실제_app_미변경_영역_숨김_설정은_열린_diff_탭에_바로_반영되고_끄면_모두_보인다() {
    let mut workspace = Workspace::new("diff-hide", &["alpha"]);
    let (root, empty) = (workspace.roots[0].clone(), workspace.empty.clone());
    let committed = numbered(None);
    fixture::repository(&root, &empty, &[("long.txt", committed.as_str())]);
    std::fs::write(root.join("long.txt"), numbered(Some("LINE 20"))).unwrap();
    let context = launch_diff(&mut workspace);
    let project = workspace.projects[0].clone();
    let application = workspace.fixture.application.as_mut().unwrap();

    open(
        application,
        &context,
        &project,
        diff_kind(real(&root.join("long.txt")), false, None),
    );
    let output = until(application, &context, "diff", |_, output| {
        has_text(output, "LINE 20") && text_shapes(output, "line 05").count() == 2
    });
    assert!(!has_text(&output, "15 hidden lines"));

    hide_unchanged(application, true);
    until(application, &context, "collapsed", |_, output| {
        text_shapes(output, "15 hidden lines").count() == 2
            && text_shapes(output, "18 hidden lines").count() == 2
            && !has_text(output, "line 05")
            && text_shapes(output, "line 17").count() == 2
    });

    hide_unchanged(application, false);
    until(application, &context, "expanded", |_, output| {
        !has_text(output, "15 hidden lines") && text_shapes(output, "line 05").count() == 2
    });
}

const MOVE_COMMITTED: &str = "start\nfunction moved() {\n  const total = compute(1, 2);\n  return total * 2;\n}\nmiddle1\nmiddle2\nmiddle3\nmiddle4\nmiddle5\nmiddle6\nend\n";
const MOVE_EDITED: &str = "start\nmiddle1\nmiddle2\nmiddle3\nmiddle4\nmiddle5\nmiddle6\nfunction moved() {\n  const total = compute(1, 2);\n  return total * 2;\n}\nend\n";
const MOVED_TO: &str = "Code moved to line 8-11";
const MOVED_FROM: &str = "Code moved from line 2-5";
const COMPARE_INSET: f32 = 2.0;

fn show_moves(application: &mut NativeApplication, enabled: bool) {
    assert!(
        application.submit(HostCommand::Git(Command::PatchSettings(Box::new(
            taide_model::settings::SettingsPatch {
                editor_diff_show_moves: Some(enabled),
                ..Default::default()
            }
        ))))
    );
}

#[test]
fn 실제_app_이동_표시_설정은_열린_diff_탭에_바로_반영되고_inline이면_보이지_않는다() {
    #[cfg(target_os = "macos")]
    let _turn = crate::editor_typescript::tests::exclusive_engine_test();
    let mut workspace = Workspace::new("diff-moves", &["alpha"]);
    let (root, empty) = (workspace.roots[0].clone(), workspace.empty.clone());
    fixture::repository(&root, &empty, &[("moved.js", MOVE_COMMITTED)]);
    std::fs::write(root.join("moved.js"), MOVE_EDITED).unwrap();
    let context = launch_diff(&mut workspace);
    let project = workspace.projects[0].clone();
    let application = workspace.fixture.application.as_mut().unwrap();
    let path = real(&root.join("moved.js"));

    open(
        application,
        &context,
        &project,
        diff_kind(path.clone(), false, None),
    );
    let output = until(application, &context, "moved diff", |_, output| {
        text_shapes(output, "middle2").count() == 2
    });
    assert!(!has_text(&output, MOVED_TO), "설정 기본값은 꺼짐입니다");
    let diff_key = Key::Diff {
        path,
        staged: false,
        before_path: None,
    };
    let diff = application
        .git_state
        .cache
        .diff(&project, &diff_key)
        .unwrap()
        .unwrap();
    assert_eq!(diff.moves.len(), 1, "설정과 무관하게 이동을 계산해 둡니다");
    assert_eq!(
        (diff.moves[0].original.start, diff.moves[0].modified.start),
        (2, 8)
    );

    show_moves(application, true);
    let output = until(application, &context, "moves shown", |_, output| {
        has_text(output, MOVED_TO)
            && has_text(output, MOVED_FROM)
            && text_shapes(output, taide_native_ui::diff_view::COMPARE_LABEL).count() == 2
    });
    let ends = text_shapes(&output, "end")
        .map(|shape| shape.pos.y)
        .collect::<Vec<_>>();
    assert_eq!(ends.len(), 2);
    assert!(
        (ends[0] - ends[1]).abs() < 1.0,
        "이동 zone 뒤에도 바뀌지 않은 줄은 같은 높이입니다: {ends:?}"
    );
    assert!(
        output.shapes.iter().any(|shape| matches!(
            &shape.shape,
            egui::Shape::Path(path) if path.fill == taide_native_ui::diff_view::MOVE_BORDER
        )),
        "연결선 화살표"
    );

    let toggled = crate::presentation::color(
        &application.settings_state.resolved_theme,
        "button.primaryBackground",
    )
    .unwrap();
    assert_eq!(
        application
            .git_state
            .diff_appearance
            .expect("diff 외형")
            .colors
            .toggled_background,
        toggled,
        "monaco actionBar.toggledBackground = TAIDE inputOption.activeBackground"
    );
    let untoggled = filled(&output, toggled).len();
    let compare = text_shapes(&output, taide_native_ui::diff_view::COMPARE_LABEL)
        .last()
        .unwrap()
        .pos
        + egui::vec2(COMPARE_INSET, COMPARE_INSET);
    frame(
        application,
        &context,
        pointer(compare, egui::PointerButton::Primary),
    );
    until(application, &context, "compare toggled", |_, output| {
        let rects = filled(output, toggled);
        rects.len() == untoggled + 2 && rects.iter().any(|rect| rect.contains(compare))
    });

    frame(
        application,
        &context,
        key(egui::Key::Backslash, egui::Modifiers::ALT),
    );
    until(
        application,
        &context,
        "inline without moves",
        |_, output| text_shapes(output, "middle2").count() == 1 && !has_text(output, MOVED_TO),
    );
    frame(
        application,
        &context,
        key(egui::Key::Backslash, egui::Modifiers::ALT),
    );
    until(application, &context, "side by side moves", |_, output| {
        has_text(output, MOVED_TO)
    });

    show_moves(application, false);
    until(application, &context, "moves hidden", |_, output| {
        !has_text(output, MOVED_TO) && text_shapes(output, "middle2").count() == 2
    });
}

const REFINE_COMMITTED: &str = "value alpha\nkeep\n";
const REFINE_EDITED: &str = "value omega\nkeep\nadded\n";
const INSERT_SIGN: &str = "\u{ea60}";
const REMOVE_SIGN: &str = "\u{eb3b}";

fn filled(output: &egui::FullOutput, color: egui::Color32) -> Vec<egui::Rect> {
    output
        .shapes
        .iter()
        .filter_map(|shape| match &shape.shape {
            egui::Shape::Rect(rect) if rect.fill == color => Some(rect.rect),
            _ => None,
        })
        .collect()
}

#[test]
fn 실제_app_diff_탭은_바뀐_글자만_문자_배경으로_칠하고_바뀐_줄에_더하기_빼기_표시를_그린다() {
    let mut workspace = Workspace::new("diff-refine", &["alpha"]);
    let (root, empty) = (workspace.roots[0].clone(), workspace.empty.clone());
    fixture::repository(&root, &empty, &[("a.txt", REFINE_COMMITTED)]);
    std::fs::write(root.join("a.txt"), REFINE_EDITED).unwrap();
    let context = launch_diff(&mut workspace);
    let project = workspace.projects[0].clone();
    let application = workspace.fixture.application.as_mut().unwrap();
    let path = real(&root.join("a.txt"));

    open(
        application,
        &context,
        &project,
        diff_kind(path.clone(), false, None),
    );
    let output = until(application, &context, "refined diff", |_, output| {
        has_text(output, "value omega") && has_text(output, "added")
    });
    let key = Key::Diff {
        path,
        staged: false,
        before_path: None,
    };
    let diff = application
        .git_state
        .cache
        .diff(&project, &key)
        .unwrap()
        .unwrap();
    assert_eq!(diff.hunks.len(), 2);
    assert_eq!(diff.inner.len(), 1, "alpha → omega 한 곳");
    let change = diff.inner[0];
    assert_eq!(
        (change.modified.start.column, change.modified.end.column),
        (7, 12)
    );
    let colors = application
        .git_state
        .diff_appearance
        .expect("diff 외형")
        .colors;

    let omega = text_shapes(&output, "value omega").next().unwrap();
    let inserted = filled(&output, colors.inserted_text);
    assert!(
        inserted.iter().any(|rect| rect.left() > omega.pos.x
            && rect.right() <= omega.pos.x + omega.galley.size().x + 1.0
            && rect
                .y_range()
                .contains(omega.pos.y + omega.galley.size().y / 2.0)),
        "omega 글자 범위만 칠합니다"
    );
    let added = text_shapes(&output, "added").next().unwrap();
    assert!(
        inserted.iter().any(|rect| rect.left() <= added.pos.x
            && rect.width() > added.galley.size().x
            && rect
                .y_range()
                .contains(added.pos.y + added.galley.size().y / 2.0)),
        "순수 삽입 줄은 줄 전체 문자 배경을 더합니다"
    );
    let alpha = text_shapes(&output, "value alpha").next().unwrap();
    assert!(
        filled(&output, colors.removed_text)
            .iter()
            .any(|rect| rect.left() > alpha.pos.x
                && rect
                    .y_range()
                    .contains(alpha.pos.y + alpha.galley.size().y / 2.0)),
        "alpha 글자 범위를 삭제 문자 배경으로 칠합니다"
    );
    assert_eq!(text_shapes(&output, INSERT_SIGN).count(), 2);
    assert_eq!(text_shapes(&output, REMOVE_SIGN).count(), 1);
}

const JSON_REMOVED_LINE: &str = "\"name\": \"beta\",";

#[test]
fn 실제_app_inline_diff의_삭제_줄은_원본_구문_색과_빼기_표시와_원본_줄_번호_열을_그린다() {
    let mut workspace = Workspace::new("diff-inline-syntax", &["alpha"]);
    let (root, empty) = (workspace.roots[0].clone(), workspace.empty.clone());
    fixture::repository(&root, &empty, &[("package.json", JSON_COMMITTED)]);
    std::fs::write(root.join("package.json"), JSON_EDITED).unwrap();
    let context = launch_diff(&mut workspace);
    let project = workspace.projects[0].clone();
    let application = workspace.fixture.application.as_mut().unwrap();

    open(
        application,
        &context,
        &project,
        diff_kind(real(&root.join("package.json")), false, None),
    );
    until(application, &context, "side by side json", |_, output| {
        text_shapes(output, JSON_UNCHANGED_LINE).count() == 2
    });
    frame(
        application,
        &context,
        key(egui::Key::Backslash, egui::Modifiers::ALT),
    );
    let output = until(
        application,
        &context,
        "inline colored removal",
        |_, output| {
            text_shapes(output, JSON_UNCHANGED_LINE).count() == 1
                && text_shapes(output, JSON_REMOVED_LINE).any(|shape| {
                    shape
                        .galley
                        .job
                        .sections
                        .iter()
                        .map(|section| section.format.color)
                        .collect::<std::collections::HashSet<_>>()
                        .len()
                        > 1
                })
        },
    );
    assert_eq!(text_shapes(&output, REMOVE_SIGN).count(), 1);
    assert_eq!(text_shapes(&output, INSERT_SIGN).count(), 1);
    let removed = text_shapes(&output, JSON_REMOVED_LINE).next().unwrap();
    assert!(
        text_shapes(&output, "2").any(|number| number.pos.x < removed.pos.x
            && (number.pos.y - removed.pos.y).abs() < SAME_ROW),
        "삭제 줄 행에 원본 줄 번호 2 를 그립니다"
    );
}

const RULER_ROWS: usize = 120;
const RULER_CHANGED_ROW: usize = 60;
const RULER_PRESS_FRACTION: f32 = 0.5;
const RULER_TOLERANCE: f32 = 0.01;
const SLIDER_ROUNDING: f32 = 1.0;

fn rows(changed: Option<&str>) -> String {
    (1..=RULER_ROWS)
        .map(|row| match changed {
            Some(text) if row == RULER_CHANGED_ROW => format!("{text}\n"),
            _ => format!("row {row:03}\n"),
        })
        .collect()
}

/// The diff overview ruler column, its left (original) and right (modified) halves and the
/// viewport drawn over it.
pub(super) fn overview_ruler(
    output: &egui::FullOutput,
    colors: taide_native_ui::diff_view::Colors,
) -> (egui::Rect, Vec<egui::Rect>, Vec<egui::Rect>, egui::Rect) {
    let column = filled(output, colors.overview_background)
        .into_iter()
        .find(|rect| {
            (rect.width() - taide_native_ui::diff_view::OVERVIEW_TOTAL_WIDTH).abs()
                < RULER_TOLERANCE
        })
        .expect("overview ruler 열");
    let middle = column.left() + taide_native_ui::diff_view::OVERVIEW_WIDTH;
    let lane = |color, left: f32, right: f32| {
        filled(output, color)
            .into_iter()
            .filter(|rect| {
                (left..right).contains(&rect.center().x)
                    && (rect.width() - taide_native_ui::diff_view::OVERVIEW_WIDTH).abs()
                        < RULER_TOLERANCE
            })
            .collect::<Vec<_>>()
    };
    let viewport = filled(output, colors.viewport)
        .into_iter()
        .chain(filled(output, colors.viewport_hover))
        .find(|rect| rect.x_range() == column.x_range())
        .expect("viewport");
    (
        column,
        lane(colors.removed_overview, column.left(), middle),
        lane(colors.inserted_overview, middle, column.right()),
        viewport,
    )
}

#[test]
fn 실제_app_diff_탭은_오른쪽_overview_ruler에_바뀐_줄과_viewport를_그리고_누르면_그_높이로_스크롤한다()
 {
    let mut workspace = Workspace::new("diff-overview", &["alpha"]);
    let (root, empty) = (workspace.roots[0].clone(), workspace.empty.clone());
    let committed = rows(None);
    fixture::repository(&root, &empty, &[("rows.txt", committed.as_str())]);
    std::fs::write(root.join("rows.txt"), rows(Some("ROW 060"))).unwrap();
    let context = launch_diff(&mut workspace);
    let project = workspace.projects[0].clone();
    let application = workspace.fixture.application.as_mut().unwrap();

    open(
        application,
        &context,
        &project,
        diff_kind(real(&root.join("rows.txt")), false, None),
    );
    until(application, &context, "diff", |_, output| {
        text_shapes(output, "row 001").count() == 2
    });
    let output = frame(application, &context, Vec::new());
    let colors = application
        .git_state
        .diff_appearance
        .expect("diff 외형")
        .colors;
    let (column, removed, inserted, viewport) = overview_ruler(&output, colors);
    let first = text_shapes(&output, "row 001")
        .map(|shape| shape.pos.x)
        .fold(f32::MIN, f32::max);
    assert!(first < column.left(), "ruler 는 두 편집기 오른쪽입니다");
    let middle_of = |rects: &[egui::Rect]| {
        assert_eq!(rects.len(), 1, "{rects:?}");
        (rects[0].center().y - column.top()) / column.height()
    };
    let (removed_at, inserted_at) = (middle_of(&removed), middle_of(&inserted));
    assert!(
        removed_at > 0.0 && removed_at < 1.0 && (removed_at - inserted_at).abs() < RULER_TOLERANCE,
        "60번째 줄의 삭제·삽입은 두 칸의 같은 높이입니다: {removed_at} {inserted_at}"
    );
    assert_eq!(viewport.top(), column.top());
    assert!(viewport.height() < column.height());

    frame(
        application,
        &context,
        pointer(
            egui::pos2(
                column.center().x,
                column.top() + column.height() * RULER_PRESS_FRACTION,
            ),
            egui::PointerButton::Primary,
        ),
    );
    let output = until(application, &context, "scrolled by ruler", |_, output| {
        !has_text(output, "row 001") && text_shapes(output, "row 070").count() == 2
    });
    let (_, _, _, viewport) = overview_ruler(&output, colors);
    assert!(
        (viewport.center().y - (column.top() + column.height() * RULER_PRESS_FRACTION)).abs()
            <= SLIDER_ROUNDING,
        "누른 높이가 viewport 가운데입니다"
    );
}

#[test]
fn 실제_app_숨김_diff에서_커서가_숨긴_줄로_가면_가까운_쪽부터_그_줄까지_펼친다() {
    let mut workspace = Workspace::new("diff-cursor-reveal", &["alpha"]);
    let (root, empty) = (workspace.roots[0].clone(), workspace.empty.clone());
    let committed = numbered(None);
    fixture::repository(&root, &empty, &[("long.txt", committed.as_str())]);
    std::fs::write(root.join("long.txt"), numbered(Some("LINE 20"))).unwrap();
    let context = launch_diff(&mut workspace);
    let project = workspace.projects[0].clone();
    let application = workspace.fixture.application.as_mut().unwrap();
    hide_unchanged(application, true);

    open(
        application,
        &context,
        &project,
        diff_kind(real(&root.join("long.txt")), false, None),
    );
    let output = until(application, &context, "collapsed", |_, output| {
        text_shapes(output, "15 hidden lines").count() == 2
            && text_shapes(output, "18 hidden lines").count() == 2
    });
    let changed = text_shapes(&output, "LINE 20").next().unwrap();
    frame(
        application,
        &context,
        pointer(
            changed.pos + changed.galley.size() / 2.0,
            egui::PointerButton::Primary,
        ),
    );
    settle(application, &context);
    assert!(
        has_text(&frame(application, &context, Vec::new()), "18 hidden lines"),
        "보이는 줄을 누르면 펼치지 않습니다"
    );

    frame(
        application,
        &context,
        key(egui::Key::End, egui::Modifiers::COMMAND),
    );
    until(application, &context, "revealed below", |_, output| {
        text_shapes(output, "17 hidden lines").count() == 2
            && !has_text(output, "18 hidden lines")
            && text_shapes(output, "15 hidden lines").count() == 2
    });
}

const LIGHTBULB: &str = "\u{ea61}";
const EDITOR_SHADOW_EDGE_OPACITY: f32 = 0.66;
const COPIED_LINE: &str = "\"name\": \"beta\",\n";

fn editor_shadows(application: &NativeApplication, output: &egui::FullOutput) -> usize {
    let shade = application
        .git_state
        .diff_appearance
        .expect("diff 외형")
        .colors
        .editor_shadow
        .gamma_multiply(EDITOR_SHADOW_EDGE_OPACITY);
    output
        .shapes
        .iter()
        .filter(|clipped| {
            matches!(&clipped.shape, egui::Shape::Mesh(mesh)
                if mesh.vertices.iter().any(|vertex| vertex.color == shade))
        })
        .count()
}

fn center(shape: &egui::epaint::TextShape) -> egui::Pos2 {
    shape.pos + shape.galley.size() / 2.0
}

#[test]
fn 실제_app_diff_탭은_좌우일_때_편집기_사이_그림자를_그리고_inline_삭제_줄_전구_메뉴로_바뀐_줄을_복사한다()
 {
    let mut workspace = Workspace::new("diff-lightbulb", &["alpha"]);
    let (root, empty) = (workspace.roots[0].clone(), workspace.empty.clone());
    fixture::repository(&root, &empty, &[("package.json", JSON_COMMITTED)]);
    std::fs::write(root.join("package.json"), JSON_EDITED).unwrap();
    let context = launch_diff(&mut workspace);
    let project = workspace.projects[0].clone();
    let application = workspace.fixture.application.as_mut().unwrap();

    open(
        application,
        &context,
        &project,
        diff_kind(real(&root.join("package.json")), false, None),
    );
    let output = until(application, &context, "side by side json", |_, output| {
        text_shapes(output, JSON_UNCHANGED_LINE).count() == 2
    });
    assert_eq!(
        editor_shadows(application, &output),
        1,
        "수정 편집기가 원본 쪽 가장자리에 그림자를 드리웁니다"
    );
    frame(
        application,
        &context,
        key(egui::Key::Backslash, egui::Modifiers::ALT),
    );
    let output = until(application, &context, "inline", |_, output| {
        text_shapes(output, JSON_UNCHANGED_LINE).count() == 1 && has_text(output, JSON_REMOVED_LINE)
    });
    assert_eq!(editor_shadows(application, &output), 0);
    assert!(!has_text(&output, LIGHTBULB));

    let removed = center(text_shapes(&output, JSON_REMOVED_LINE).next().unwrap());
    frame(
        application,
        &context,
        vec![egui::Event::PointerMoved(removed)],
    );
    let output = until(application, &context, "lightbulb", |_, output| {
        has_text(output, LIGHTBULB)
    });
    let glyph = center(text_shapes(&output, LIGHTBULB).next().unwrap());
    assert!(glyph.x < removed.x, "전구는 삭제 줄 왼쪽 gutter에 있습니다");
    frame(
        application,
        &context,
        vec![egui::Event::PointerMoved(glyph)],
    );
    frame(
        application,
        &context,
        pointer(glyph, egui::PointerButton::Primary),
    );
    let label = taide_native_ui::diff_view::COPY_CHANGED_LINE_LABEL;
    let output = until(application, &context, "lightbulb menu", |_, output| {
        node(output, label).is_some()
    });
    assert!(
        node(&output, taide_native_ui::diff_view::REVERT_CHANGE_LABEL).is_none(),
        "읽기 전용 diff 탭에는 되돌리기가 없습니다"
    );
    let (item, _) = node(&output, label).unwrap();
    let output = frame(
        application,
        &context,
        pointer(item.center(), egui::PointerButton::Primary),
    );
    assert!(
        output
            .platform_output
            .commands
            .contains(&egui::OutputCommand::CopyText(COPIED_LINE.into())),
        "바뀐 원본 줄을 clipboard 명령으로 냅니다"
    );
}

const OUTLINE_ROWS: usize = 30;
const OUTLINE_SCROLL_ROWS: f32 = 5.0;
pub(super) const OUTLINE_BREADCRUMB: &str = "\u{a0}outer";
const OUTLINE_STICKY_LINE: &str = "\"outer\": {";

pub(super) fn outline_json(rows: usize, changed: u32) -> String {
    let rows = (1..=rows)
        .map(|row| format!("\"a{row:02}\": {row},\n"))
        .collect::<String>();
    format!("{{\n\"outer\": {{\n{rows}\"last\": 0\n}},\n\"changed\": {changed}\n}}\n")
}

fn launch_outline_diff(workspace: &mut Workspace) -> egui::Context {
    let (root, empty) = (workspace.roots[0].clone(), workspace.empty.clone());
    let committed = outline_json(OUTLINE_ROWS, 1);
    fixture::repository(&root, &empty, &[("data.json", committed.as_str())]);
    std::fs::write(root.join("data.json"), outline_json(OUTLINE_ROWS, 2)).unwrap();
    launch_diff(workspace)
}

fn virtual_ids(application: &NativeApplication) -> Vec<taide_native_editor::document::DocumentId> {
    application
        .store
        .documents()
        .snapshots()
        .filter(|snapshot| matches!(snapshot.key, DocumentKey::Virtual(_)))
        .map(|snapshot| snapshot.id)
        .collect()
}

#[test]
fn 실제_app_json_diff_탭의_숨긴_영역_막대는_가상_문서의_내장_json_심볼로_breadcrumb를_그린다() {
    let mut workspace = Workspace::new("diff-breadcrumb", &["alpha"]);
    let context = launch_outline_diff(&mut workspace);
    let root = workspace.roots[0].clone();
    let project = workspace.projects[0].clone();
    let application = workspace.fixture.application.as_mut().unwrap();
    hide_unchanged(application, true);

    open(
        application,
        &context,
        &project,
        diff_kind(real(&root.join("data.json")), false, None),
    );
    let output = until(application, &context, "breadcrumb", |_, output| {
        text_shapes(output, "30 hidden lines").count() == 2
            && text_shapes(output, OUTLINE_BREADCRUMB).count() == 2
    });
    assert!(
        !has_text(&output, "\u{a0}a01"),
        "숨긴 줄 안에서 끝나는 심볼은 잇지 않습니다"
    );
}

#[test]
fn 실제_app_숨김_설정이_꺼진_diff_탭은_양쪽에_sticky_scroll을_그리고_json은_내장_심볼_모델을_쓴다()
{
    let mut workspace = Workspace::new("diff-sticky", &["alpha"]);
    let context = launch_outline_diff(&mut workspace);
    let root = workspace.roots[0].clone();
    let project = workspace.projects[0].clone();
    let application = workspace.fixture.application.as_mut().unwrap();

    open(
        application,
        &context,
        &project,
        diff_kind(real(&root.join("data.json")), false, None),
    );
    until(
        application,
        &context,
        "virtual symbols",
        |application, _| {
            let ids = virtual_ids(application);
            ids.len() == 2 && has_builtin_symbols(application, &ids)
        },
    );
    let modified = application
        .store
        .documents()
        .snapshots()
        .find(|snapshot| {
            matches!(&snapshot.key, DocumentKey::Virtual(key)
                if key.side == taide_native_editor::document::VirtualSide::Modified)
        })
        .map(|snapshot| snapshot.id)
        .unwrap();
    let view = application
        .store
        .views()
        .for_document(modified)
        .next()
        .unwrap()
        .clone();
    let line_height = application.editor.appearance.line_height;
    application
        .store
        .set_view_state(
            view.id,
            view.selection,
            taide_native_editor::view::ScrollPosition {
                x: 0.0,
                y: OUTLINE_SCROLL_ROWS * line_height,
            },
            view.folds,
        )
        .unwrap();
    let background = application.editor_sticky_colors.background;
    let stuck = |output: &egui::FullOutput| {
        let bands = output
            .shapes
            .iter()
            .filter_map(|clipped| match &clipped.shape {
                egui::Shape::Rect(rect) if rect.fill == background => Some(rect.rect),
                _ => None,
            })
            .collect::<Vec<_>>();
        text_shapes(output, OUTLINE_STICKY_LINE)
            .filter(|shape| bands.iter().any(|band| band.contains(center(shape))))
            .count()
    };
    until(application, &context, "sticky outline", |_, output| {
        stuck(output) == 2
    });

    hide_unchanged(application, true);
    until(application, &context, "sticky off", |_, output| {
        has_text(output, "30 hidden lines") && stuck(output) == 0
    });
}

#[cfg(target_os = "macos")]
const TYPESCRIPT_OUTLINE_BREADCRUMB: &str = "\u{a0}Outer";

#[cfg(target_os = "macos")]
fn outline_typescript(rows: usize, changed: u32) -> String {
    let rows = (1..=rows)
        .map(|row| format!("    a{row:02} = {row};\n"))
        .collect::<String>();
    format!(
        "const first = 0;\nclass Outer {{\n{rows}    last = 0;\n}}\nconst changed = {changed};\n"
    )
}

#[cfg(target_os = "macos")]
#[test]
fn 실제_app_ts_diff_탭의_숨긴_영역_막대는_가상_문서의_내장_ts_심볼로_breadcrumb를_그린다() {
    let _turn = crate::editor_typescript::tests::exclusive_engine_test();
    let mut workspace = Workspace::new("diff-typescript-breadcrumb", &["alpha"]);
    let (root, empty) = (workspace.roots[0].clone(), workspace.empty.clone());
    let committed = outline_typescript(OUTLINE_ROWS, 1);
    fixture::repository(&root, &empty, &[("data.ts", committed.as_str())]);
    std::fs::write(root.join("data.ts"), outline_typescript(OUTLINE_ROWS, 2)).unwrap();
    let context = launch_diff(&mut workspace);
    let project = workspace.projects[0].clone();
    let application = workspace.fixture.application.as_mut().unwrap();
    hide_unchanged(application, true);

    open(
        application,
        &context,
        &project,
        diff_kind(real(&root.join("data.ts")), false, None),
    );
    let output = until(
        application,
        &context,
        "typescript breadcrumb",
        |_, output| {
            text_shapes(output, "30 hidden lines").count() == 2
                && text_shapes(output, TYPESCRIPT_OUTLINE_BREADCRUMB).count() == 2
        },
    );
    assert!(
        !has_text(&output, "\u{a0}a01"),
        "숨긴 줄 안에서 끝나는 심볼은 잇지 않습니다"
    );
    until(
        application,
        &context,
        "typescript virtual symbols",
        |application, _| {
            let ids = virtual_ids(application);
            ids.len() == 2
                && has_builtin_symbols(application, &ids)
                && application.editor_state.typescript.symbol_documents()
                    == ids.iter().copied().collect()
        },
    );
    assert!(
        application
            .editor_state
            .typescript
            .diagnostic_documents()
            .is_empty(),
        "가상 문서는 내장 진단 대상이 아닙니다"
    );
}

#[test]
fn 실제_app_개명_diff_탭은_before_path의_원래_경로_blob을_원본으로_읽고_그_경로의_파일_변경에_다시_읽는다()
 {
    let mut workspace = Workspace::new("diff-rename", &["alpha"]);
    let (root, empty) = (workspace.roots[0].clone(), workspace.empty.clone());
    fixture::repository(&root, &empty, &[("old.txt", RENAME_COMMITTED)]);
    std::fs::rename(root.join("old.txt"), root.join("new.txt")).unwrap();
    std::fs::write(root.join("new.txt"), RENAME_EDITED).unwrap();
    let context = launch_diff(&mut workspace);
    let project = workspace.projects[0].clone();
    let application = workspace.fixture.application.as_mut().unwrap();
    let (path, before) = (real(&root.join("new.txt")), real(&root.join("old.txt")));
    let renamed = |staged: bool| TabKind::Diff {
        path: path.clone(),
        staged,
        compare_with: None,
        rev: None,
        parent_rev: None,
        before_path: Some(before.clone()),
    };
    let key = |staged: bool| Key::Diff {
        path: path.clone(),
        staged,
        before_path: Some(before.clone()),
    };
    let read = |application: &NativeApplication, staged: bool| {
        application
            .git_state
            .cache
            .diff(&project, &key(staged))
            .and_then(Result::ok)
            .map(|diff| {
                (
                    diff.sides.original.clone(),
                    diff.sides.modified.clone(),
                    diff.hunks.len(),
                )
            })
    };
    let expected = Some((RENAME_COMMITTED.to_owned(), RENAME_EDITED.to_owned(), 1));

    open(application, &context, &project, renamed(false));
    let output = until(application, &context, "workdir rename diff", |_, output| {
        has_text(output, "lambda") && has_text(output, "LAMBDA")
    });
    assert_eq!(
        read(application, false),
        expected,
        "작업 트리 쪽 원본은 원래 경로의 index blob입니다"
    );
    assert_eq!(text_shapes(&output, "kappa").count(), 2, "좌우 두 편집기");
    assert_eq!(virtual_documents(application), 2);

    let fetched = application
        .git_state
        .cache
        .fetched_at(&project, &key(false));
    application.services.events.publish(AppEvent::FsChanged {
        project_id: project.clone(),
        change: FsChange {
            kind: FsChangeKind::Removed,
            paths: vec![before.clone()],
            from_app: false,
        },
    });
    until(
        application,
        &context,
        "before path re-read",
        |application, _| {
            application
                .git_state
                .cache
                .fetched_at(&project, &key(false))
                .is_some_and(|at| Some(at) != fetched)
        },
    );

    workspace.git(0, &["add", "-A"]);
    let application = workspace.fixture.application.as_mut().unwrap();
    open(application, &context, &project, renamed(true));
    until(
        application,
        &context,
        "staged rename diff",
        |application, output| {
            read(application, true).is_some()
                && has_text(output, "lambda")
                && has_text(output, "LAMBDA")
        },
    );
    assert_eq!(
        read(application, true),
        expected,
        "staged 쪽 원본은 원래 경로의 HEAD blob입니다"
    );
}

#[test]
fn 실제_app_개명_diff_탭은_연_채로_묶음을_하나씩_스테이지하고_커밋하거나_해제해도_남은_차이만_보인다()
 {
    const EDITED_ROWS: [(&str, &str, usize); 2] =
        [("row 03", "ROW 03", 3), ("row 10", "ROW 10", 10)];
    const ROWS: usize = 12;
    let committed = (1..=ROWS)
        .map(|row| format!("row {row:02}\n"))
        .collect::<String>();
    let half = committed.replace(EDITED_ROWS[0].0, EDITED_ROWS[0].1);
    let edited = half.replace(EDITED_ROWS[1].0, EDITED_ROWS[1].1);
    let mut workspace = Workspace::new("diff-rename-stage", &["alpha"]);
    let (root, empty) = (workspace.roots[0].clone(), workspace.empty.clone());
    fixture::repository(&root, &empty, &[("old.txt", &committed)]);
    std::fs::rename(root.join("old.txt"), root.join("new.txt")).unwrap();
    std::fs::write(root.join("new.txt"), &edited).unwrap();
    let context = launch_diff(&mut workspace);
    let project = workspace.projects[0].clone();
    let (path, before) = (real(&root.join("new.txt")), real(&root.join("old.txt")));
    let kind = |staged: bool| TabKind::Diff {
        path: path.clone(),
        staged,
        compare_with: None,
        rev: None,
        parent_rev: None,
        before_path: Some(before.clone()),
    };
    let shows = |application: &NativeApplication, staged: bool, sides: [&str; 2], hunks: usize| {
        application
            .git_state
            .cache
            .diff(
                &project,
                &Key::Diff {
                    path: path.clone(),
                    staged,
                    before_path: Some(before.clone()),
                },
            )
            .and_then(Result::ok)
            .is_some_and(|diff| {
                [&diff.sides.original, &diff.sides.modified] == sides && diff.hunks.len() == hunks
            })
    };
    let refresh = |application: &NativeApplication| {
        application
            .services
            .events
            .publish(AppEvent::GitStatusChanged {
                project_id: project.clone(),
            });
    };
    let application = workspace.fixture.application.as_mut().unwrap();

    open(application, &context, &project, kind(false));
    let mut output = until(
        application,
        &context,
        "rename diff",
        |application, output| {
            shows(application, false, [&committed, &edited], 2)
                && has_text(output, EDITED_ROWS[1].1)
        },
    );
    for ((_, row, line), staged, hunks) in
        [(EDITED_ROWS[0], &half, 1), (EDITED_ROWS[1], &edited, 0)]
    {
        frame(
            application,
            &context,
            pointer(lane_at(&output, row, line), egui::PointerButton::Primary),
        );
        until(application, &context, row, |application, _| {
            shows(application, false, [staged, &edited], hunks)
        });
        output = settle(application, &context);
    }

    open(application, &context, &project, kind(true));
    until(
        application,
        &context,
        "staged rename diff",
        |application, _| shows(application, true, [&committed, &edited], 2),
    );
    workspace.git(0, &["reset", "-q"]);
    let application = workspace.fixture.application.as_mut().unwrap();
    refresh(application);
    until(application, &context, "unstaged", |application, _| {
        shows(application, true, ["", ""], 0)
    });
    workspace.git(0, &["add", "-A"]);
    workspace.git(0, &["commit", "-q", "-m", "test(fixture): rename"]);
    let application = workspace.fixture.application.as_mut().unwrap();
    refresh(application);
    until(application, &context, "committed", |application, _| {
        shows(application, true, [&edited, &edited], 0)
    });
}

const MONACO_FONT_SIZE: f32 = 12.0;
const MONACO_LINE_HEIGHT: f32 = 18.0;
const MONACO_DECORATIONS_WIDTH: f32 = 10.0;
const OVERVIEW_BORDER_COVERAGE: f32 = 0.5;
const OVERVIEW_BORDER_LINES: usize = 4;
const LARGE_EDITOR_FONT: u32 = 20;
const FIRST_BRACKET_COLOR: egui::Color32 = egui::Color32::from_rgb(255, 215, 0);
const BRACKETS_COMMITTED: &str = "fn alpha(first: u32) {}\n\nfn gamma() {}\n";
const BRACKETS_EDITED: &str = "fn alpha(first: u32) {}\n\nfn GAMMA() {}\n";
const BRACKETS_LINE: &str = "fn alpha(first: u32) {}";

#[test]
fn 실제_app_diff_탭은_파일_편집기_설정과_상관없이_원본_monaco_기본값인_12px_18px_줄과_줄_번호와_괄호_색과_overview_ruler로_그린다()
 {
    let mut workspace = Workspace::new("diff-defaults", &["alpha"]);
    let (root, empty) = (workspace.roots[0].clone(), workspace.empty.clone());
    let long = format!("{BRACKETS_EDITED}// {}\n", "word ".repeat(80));
    fixture::repository(&root, &empty, &[("a.rs", BRACKETS_COMMITTED)]);
    std::fs::write(root.join("a.rs"), &long).unwrap();
    let context = launch_diff(&mut workspace);
    let project = workspace.projects[0].clone();
    let application = workspace.fixture.application.as_mut().unwrap();
    assert!(
        application.submit(HostCommand::Git(Command::PatchSettings(Box::new(
            taide_model::settings::SettingsPatch {
                editor_font_size: Some(LARGE_EDITOR_FONT),
                editor_word_wrap: Some(true),
                editor_line_numbers: Some(false),
                editor_bracket_pair_colorization: Some(false),
                ..Default::default()
            }
        ))))
    );
    until(
        application,
        &context,
        "settings applied",
        |application, _| application.editor.appearance.font.size == LARGE_EDITOR_FONT as f32,
    );
    open(
        application,
        &context,
        &project,
        diff_kind(real(&root.join("a.rs")), false, None),
    );
    let output = until(application, &context, "colored diff", |_, output| {
        text_shapes(output, BRACKETS_LINE).count() == 2
            && text_shapes(output, BRACKETS_LINE).all(|shape| {
                shape
                    .galley
                    .job
                    .sections
                    .iter()
                    .any(|section| section.format.color == FIRST_BRACKET_COLOR)
            })
    });
    let first = text_shapes(&output, BRACKETS_LINE)
        .max_by(|left, right| left.pos.x.total_cmp(&right.pos.x))
        .unwrap();
    for section in &first.galley.job.sections {
        assert_eq!(section.format.font_id.size, MONACO_FONT_SIZE);
    }
    let changed = text_shapes(&output, "fn GAMMA() {}").next().unwrap();
    assert_eq!(changed.pos.y - first.pos.y, 2.0 * MONACO_LINE_HEIGHT);
    let number = text_shapes(&output, "1")
        .filter(|shape| shape.pos.x < first.pos.x)
        .max_by(|left, right| left.pos.x.total_cmp(&right.pos.x))
        .expect("diff 의 줄 번호");
    assert_eq!(
        first.pos.x - (number.pos.x + number.galley.size().x),
        MONACO_DECORATIONS_WIDTH
    );
    assert_eq!(
        text_shapes(&output, long.lines().last().unwrap()).count(),
        1,
        "줄바꿈 설정을 따르지 않습니다"
    );
    let border = application
        .editor_state
        .editor_overview_colors
        .border
        .gamma_multiply(OVERVIEW_BORDER_COVERAGE);
    let rulers = output
        .shapes
        .iter()
        .filter(|clipped| match &clipped.shape {
            egui::Shape::Rect(rect) => rect.fill == border || rect.stroke.color == border,
            egui::Shape::LineSegment { stroke, .. } => stroke.color == border,
            _ => false,
        })
        .count();
    assert_eq!(
        rulers, OVERVIEW_BORDER_LINES,
        "양쪽 편집기의 overview ruler 왼쪽과 위쪽 테두리"
    );
}

#[test]
fn 실제_app_diff_탭의_문서는_원본_monaco_모델처럼_내용에서_들여쓰기를_추정한다() {
    const NARROW_INDENT: u32 = 2;
    let source =
        |name: &str| format!("fn {name}() {{\n  if true {{\n    call();\n  }}\n  call();\n}}\n");
    let mut workspace = Workspace::new("diff-indent", &["alpha"]);
    let (root, empty) = (workspace.roots[0].clone(), workspace.empty.clone());
    fixture::repository(&root, &empty, &[("a.rs", source("alpha").as_str())]);
    std::fs::write(root.join("a.rs"), source("omega")).unwrap();
    let context = launch_diff(&mut workspace);
    let project = workspace.projects[0].clone();
    let application = workspace.fixture.application.as_mut().unwrap();
    open(
        application,
        &context,
        &project,
        diff_kind(real(&root.join("a.rs")), false, None),
    );
    until(application, &context, "diff", |_, output| {
        has_text(output, "fn omega() {")
    });
    let sizes = application
        .store
        .documents()
        .snapshots()
        .filter(|snapshot| matches!(snapshot.key, DocumentKey::Virtual(_)))
        .map(|snapshot| snapshot.indent_options.map(|options| options.tab_size))
        .collect::<Vec<_>>();
    assert_eq!(sizes, [Some(NARROW_INDENT); 2]);
}
