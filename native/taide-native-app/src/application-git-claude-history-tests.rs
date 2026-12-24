use std::sync::Arc;

use eframe::egui;
use serde_json::{Value, json};
use taide_ide::protocol::{diff_outcome_text, text_content};
use taide_model::ide::IdeDiffOutcome;
use taide_model::ids::{ProjectId, TabId};
use taide_model::layout::{PaneNode, Tab, TabKind};
use taide_native_editor::document::{DocumentKey, VirtualKey, VirtualSide};
use taide_native_ui::diff_view::Hunk;
use taide_native_ui::shell::{TAB_HEIGHT, TITLE_HEIGHT};
use taide_native_ui::toast::Kind;
use taide_runtime::layout_actions;

use super::base_tests::{
    Workspace, frame, has_text, node, nodes, settle, text, text_shapes, until,
};
use super::diff_tests::overview_ruler;
use super::{Command, fixture};
use crate::application::NativeApplication;
use crate::application::inlay_hints_tests::key;
use crate::application::project_rail_tests::{isolated_state, launch, pointer};
use crate::host::HostCommand;

const HISTORY_EDGE_TOLERANCE: f32 = 2.0;
const COMMITTED: &str = "alpha\nbeta\n";
const EDITED: &str = "alpha\nBETA\n";
const THIRD: &str = "alpha\nBETA\ngamma\n";
const ADDED: &str = "added\n";
const GONE: &str = "removed\n";
const DISK: &str = "alpha\nbeta\ngamma\n";
const PROPOSED: &str = "alpha  \nbeta\nGAMMA\n";
const TITLE: &str = "synthetic claude diff";
const MISSING_REV: &str = "0123456789abcdef0123456789abcdef01234567";
const CARET_INSET: f32 = 1.0;
const SAME_RECT: f32 = 1.0;
const TEXT_XS: f32 = 12.0;
const MONACO_FONT_SIZE: f32 = 12.0;
const IDE_CONNECTION_TASK: &str = "native-ide-connection";
const EXIT_DEADLINE: std::time::Duration = std::time::Duration::from_secs(10);

pub(super) fn real(path: &std::path::Path) -> String {
    path.parent()
        .unwrap()
        .canonicalize()
        .unwrap()
        .join(path.file_name().unwrap())
        .to_str()
        .unwrap()
        .into()
}

pub(super) fn launch_git(workspace: &mut Workspace) -> egui::Context {
    let state = workspace.state(isolated_state(workspace.data.clone()));
    let context = launch(&mut workspace.fixture, state);
    settle(workspace.fixture.application.as_mut().unwrap(), &context);
    context
}

fn all_tabs(application: &NativeApplication, project: &ProjectId) -> Vec<Tab> {
    let layouts = application.services.state.layouts.read();
    let mut stack = vec![&layouts[project].root];
    let mut tabs = Vec::new();
    while let Some(pane) = stack.pop() {
        match pane {
            PaneNode::Split { children, .. } => stack.extend(children),
            PaneNode::Leaf { tabs: leaf, .. } => tabs.extend(leaf.iter().cloned()),
        }
    }
    tabs
}

fn active(application: &NativeApplication, project: &ProjectId) -> Option<Tab> {
    let layouts = application.services.state.layouts.read();
    taide_native_ui::snapshot::active_tab(&layouts[project].root, &layouts[project].focused_pane)
        .cloned()
}

pub(super) fn virtual_text(
    application: &NativeApplication,
    owner: &TabId,
    side: VirtualSide,
) -> Option<String> {
    let documents = application.store.documents();
    let document = documents.find(&DocumentKey::Virtual(VirtualKey {
        owner: owner.clone(),
        side,
    }))?;
    Some(documents.snapshot(document).ok()?.rope.to_string())
}

pub(super) fn open(
    application: &mut NativeApplication,
    context: &egui::Context,
    project: &ProjectId,
    kind: TabKind,
) -> Tab {
    assert!(application.submit(HostCommand::Git(Command::OpenTab {
        project: project.clone(),
        kind: kind.clone(),
        title: "commit diff".into(),
        target: None,
        preview: false,
    })));
    until(application, context, "tab active", |application, _| {
        active(application, project).is_some_and(|tab| tab.kind == kind)
    });
    active(application, project).unwrap()
}

pub(super) fn commit_kind(path: &str, rev: &str, parent: Option<&str>) -> TabKind {
    TabKind::Diff {
        path: path.into(),
        staged: false,
        compare_with: None,
        rev: Some(rev.into()),
        parent_rev: parent.map(Into::into),
        before_path: Some(path.into()),
    }
}

pub(super) struct IdeCall {
    task: tokio::task::JoinHandle<()>,
    answer: tokio::sync::oneshot::Receiver<Value>,
}

impl IdeCall {
    fn is_finished(&self) -> bool {
        self.task.is_finished()
    }
}

/// Runs the IDE `openDiff` tool the way an agent does, answering with its outcome text.
pub(super) fn open_diff(application: &NativeApplication, path: &str) -> IdeCall {
    ide_tool(
        application,
        "openDiff",
        json!({"new_file_path": path, "new_file_contents": PROPOSED, "tab_name": TITLE}),
    )
}

fn ide_tool(application: &NativeApplication, name: &'static str, arguments: Value) -> IdeCall {
    let services = application.services.clone();
    let (sender, answer) = tokio::sync::oneshot::channel();
    let task = application
        .services
        .tasks
        .spawn_transient_handle(IDE_CONNECTION_TASK, async move {
            let actions = crate::ide_tools::LayoutActions {
                view_states: Arc::default(),
                wait_markers: Arc::default(),
                open_file_tab: |services, project, path, title, preview| {
                    Box::pin(async move {
                        layout_actions::layout_open_tab(
                            services.events.as_ref(),
                            &services.state,
                            project,
                            TabKind::File { path },
                            title,
                            None,
                            preview,
                        )
                        .await
                        .map(|_| ())
                    })
                },
                close_tab: Arc::new(|services, tab| {
                    Box::pin(async move {
                        layout_actions::close_tab_and_finish(
                            services.events.as_ref(),
                            &services.state,
                            &tab,
                            |tab| services.ide.reconcile_closed_tab(tab),
                        )
                        .await
                        .map(|(_, closed, _)| closed.tab)
                    })
                }),
            };
            let value = match crate::ide_tools::dispatch(services, &actions, name, &arguments).await
            {
                Ok(value) => value,
                Err(error) => panic!("{}", error.message),
            };
            sender.send(value).ok();
        });
    IdeCall {
        task: task.unwrap(),
        answer,
    }
}

fn answered(
    application: &mut NativeApplication,
    context: &egui::Context,
    pending: IdeCall,
) -> Value {
    until(application, context, "ide answer", |_, _| {
        pending.is_finished()
    });
    let IdeCall { task, mut answer } = pending;
    application.runtime.block_on(task).unwrap();
    answer.try_recv().unwrap()
}

pub(super) fn claude_tab(application: &NativeApplication, project: &ProjectId) -> Option<Tab> {
    active(application, project)
        .filter(|tab| matches!(tab.kind, TabKind::ClaudeDiff { .. }) && tab.title == TITLE)
}

pub(super) fn rightmost(output: &egui::FullOutput, word: &str) -> egui::Pos2 {
    let shape = text_shapes(output, word)
        .max_by(|left, right| left.pos.x.total_cmp(&right.pos.x))
        .unwrap_or_else(|| panic!("{word}"));
    egui::pos2(
        shape.pos.x + CARET_INSET,
        shape.pos.y + shape.galley.size().y / 2.0,
    )
}

pub(super) fn leftmost(output: &egui::FullOutput, word: &str) -> egui::Pos2 {
    let shape = text_shapes(output, word)
        .min_by(|left, right| left.pos.x.total_cmp(&right.pos.x))
        .unwrap_or_else(|| panic!("{word}"));
    egui::pos2(
        shape.pos.x + CARET_INSET,
        shape.pos.y + shape.galley.size().y / 2.0,
    )
}

pub(super) fn click(application: &mut NativeApplication, context: &egui::Context, at: egui::Pos2) {
    frame(
        application,
        context,
        pointer(at, egui::PointerButton::Primary),
    );
}

pub(super) fn type_text(application: &mut NativeApplication, context: &egui::Context, typed: &str) {
    frame(application, context, vec![egui::Event::Text(typed.into())]);
}

#[test]
fn 실제_app_커밋_diff_탭은_수정_추가_삭제_최초_커밋을_그리고_rev_오류는_실패_문구를_그린다() {
    let mut workspace = Workspace::new("commit-diff", &["alpha"]);
    let (root, empty) = (workspace.roots[0].clone(), workspace.empty.clone());
    fixture::repository(&root, &empty, &[("a.txt", COMMITTED), ("c.txt", GONE)]);
    let first = workspace.git(0, &["rev-parse", "HEAD"]);
    std::fs::write(root.join("a.txt"), EDITED).unwrap();
    std::fs::write(root.join("b.txt"), ADDED).unwrap();
    workspace.git(0, &["rm", "-q", "--", "c.txt"]);
    workspace.git(0, &["add", "--", "a.txt", "b.txt"]);
    workspace.git(0, &["commit", "-q", "-m", "test(fixture): second"]);
    let second = workspace.git(0, &["rev-parse", "HEAD"]);
    let context = launch_git(&mut workspace);
    let project = workspace.projects[0].clone();
    let application = workspace.fixture.application.as_mut().unwrap();
    let [a, b, c] = ["a.txt", "b.txt", "c.txt"].map(|name| real(&root.join(name)));

    for (path, rev, parent, original, modified) in [
        (&a, &second, Some(first.as_str()), COMMITTED, EDITED),
        (&b, &second, Some(first.as_str()), "", ADDED),
        (&c, &second, Some(first.as_str()), GONE, ""),
        (&a, &first, None, "", COMMITTED),
    ] {
        let tab = open(
            application,
            &context,
            &project,
            commit_kind(path, rev, parent),
        );
        until(
            application,
            &context,
            "commit diff sides",
            |application, _| {
                virtual_text(application, &tab.id, VirtualSide::Original).as_deref()
                    == Some(original)
                    && virtual_text(application, &tab.id, VirtualSide::Modified).as_deref()
                        == Some(modified)
            },
        );
        let key = super::Key::CommitDiff {
            rev: rev.clone(),
            parent: parent.map(Into::into),
            path: path.clone(),
            before_path: path.clone(),
        };
        let fetched = application.git_state.cache.fetched_at(&project, &key);
        application
            .git_state
            .cache
            .invalidate(&project, &crate::git_cache::Invalidation::repository());
        settle(application, &context);
        assert_eq!(
            application.git_state.cache.fetched_at(&project, &key),
            fetched,
            "불변 범위는 저장소 변경에 다시 읽지 않음"
        );
    }

    let failed = text(application, "editor.diffLoadFailed");
    open(
        application,
        &context,
        &project,
        commit_kind(&a, MISSING_REV, Some(&first)),
    );
    until(application, &context, "missing rev", |_, output| {
        has_text(output, &failed)
    });
}

#[test]
fn 실제_app_ide_open_diff는_claude_diff_탭을_열고_수정_쪽_편집_뒤_accept로_저장한다() {
    let mut workspace = Workspace::new("claude-accept", &["alpha"]);
    let root = workspace.roots[0].clone();
    std::fs::write(root.join("a.txt"), DISK).unwrap();
    let context = launch_git(&mut workspace);
    let project = workspace.projects[0].clone();
    let application = workspace.fixture.application.as_mut().unwrap();
    let path = real(&root.join("a.txt"));

    let pending = open_diff(application, &path);
    let output = until(
        application,
        &context,
        "claude diff tab",
        |application, output| {
            claude_tab(application, &project).is_some()
                && has_text(output, "GAMMA")
                && has_text(output, "gamma")
        },
    );
    let tab = claude_tab(application, &project).unwrap();
    assert!(!tab.preview);
    let TabKind::ClaudeDiff { request_id, .. } = &tab.kind else {
        unreachable!();
    };
    assert_eq!(application.git_state.claude.contents(request_id), PROPOSED);
    until(
        application,
        &context,
        "whitespace ignored",
        |application, _| {
            application.git_state.claude.hunks(&tab.id)
                == [Hunk {
                    old_start: 3,
                    old_lines: 1,
                    new_start: 3,
                    new_lines: 1,
                }]
        },
    );

    click(application, &context, leftmost(&output, "beta"));
    type_text(application, &context, "Q");
    click(application, &context, rightmost(&output, "beta"));
    type_text(application, &context, "Z");
    let edited = "alpha  \nZbeta\nGAMMA\n";
    until(application, &context, "edited", |application, _| {
        virtual_text(application, &tab.id, VirtualSide::Modified).as_deref() == Some(edited)
    });
    assert_eq!(
        virtual_text(application, &tab.id, VirtualSide::Original).as_deref(),
        Some(DISK),
        "원본 쪽은 읽기 전용"
    );
    let output = until(application, &context, "recomputed", |application, _| {
        application.git_state.claude.hunks(&tab.id)
            == [Hunk {
                old_start: 2,
                old_lines: 2,
                new_start: 2,
                new_lines: 2,
            }]
    });

    let accept = text(application, "ide.acceptChanges");
    let (button, _) = node(&output, &accept).expect("accept 버튼");
    let reject = text(application, "ide.rejectChanges");
    let (rejecting, _) = node(&output, &reject).expect("reject 버튼");
    let xs = taide_native_ui::ui_button::Size::Xs.height();
    assert_eq!((button.height(), rejecting.height()), (xs, xs));
    assert!(
        rejecting.right() < button.left()
            && (rejecting.center().y - button.center().y).abs() < SAME_RECT,
        "claude-diff-pane.tsx 144-149: Reject then Accept on one row {rejecting:?} {button:?}"
    );
    let tokens = taide_native_ui::ui_tokens::Tokens::resolve(&context);
    let near = |rect: egui::Rect, target: egui::Rect| {
        (rect.min - target.min).length() + (rect.max - target.max).length() < SAME_RECT
    };
    let shapes = || output.shapes.iter().map(|clipped| &clipped.shape);
    assert!(shapes().any(|shape| matches!(shape,
        egui::Shape::Rect(rect) if near(rect.rect, button) && rect.fill == tokens.primary)));
    assert!(shapes().any(|shape| matches!(shape,
        egui::Shape::Rect(rect) if near(rect.rect, rejecting) && rect.fill == tokens.background)));
    assert!(shapes().any(|shape| matches!(shape,
        egui::Shape::Rect(rect) if near(rect.rect, rejecting)
            && rect.stroke == egui::Stroke::new(taide_native_ui::ui_tokens::BORDER_WIDTH, tokens.border))));
    for label in [&accept, &reject] {
        let shape = text_shapes(&output, label).next().unwrap();
        assert_eq!(shape.galley.job.sections[0].format.font_id.size, TEXT_XS);
    }
    click(application, &context, button.center());
    assert_eq!(
        answered(application, &context, pending),
        text_content(diff_outcome_text(IdeDiffOutcome::Saved))
    );
    assert_eq!(std::fs::read_to_string(root.join("a.txt")).unwrap(), edited);
    let accepted = text(application, "ide.diffAccepted");
    until(application, &context, "accepted", |application, _| {
        application.toasts.is_showing(Kind::Success, &accepted)
            && !all_tabs(application, &project)
                .iter()
                .any(|tab| matches!(tab.kind, TabKind::ClaudeDiff { .. }))
    });
    assert_eq!(application.git_state.claude.contents(request_id), "");
}

#[test]
fn 실제_app_claude_diff의_수정_쪽은_원본_monaco_기본값처럼_언어의_괄호를_자동으로_닫는다() {
    const PAST_LINE_END: f32 = 200.0;
    let mut workspace = Workspace::new("claude-brackets", &["alpha"]);
    let root = workspace.roots[0].clone();
    std::fs::write(root.join("a.rs"), DISK).unwrap();
    let context = launch_git(&mut workspace);
    let project = workspace.projects[0].clone();
    let application = workspace.fixture.application.as_mut().unwrap();
    let pending = open_diff(application, &real(&root.join("a.rs")));
    let output = until(
        application,
        &context,
        "claude diff",
        |application, output| {
            claude_tab(application, &project).is_some()
                && has_text(output, "GAMMA")
                && has_text(output, "gamma")
        },
    );
    let tab = claude_tab(application, &project).unwrap();
    let line_end = rightmost(&output, "beta") + egui::vec2(PAST_LINE_END, 0.0);
    click(application, &context, line_end);
    type_text(application, &context, "(");
    until(application, &context, "closed bracket", |application, _| {
        virtual_text(application, &tab.id, VirtualSide::Modified).as_deref()
            == Some("alpha  \nbeta()\nGAMMA\n")
    });
    let output = settle(application, &context);
    let reject = text(application, "ide.rejectChanges");
    let (button, _) = node(&output, &reject).expect("reject 버튼");
    click(application, &context, button.center());
    answered(application, &context, pending);
}

#[test]
fn 실제_app_claude_diff의_수정_쪽은_파일_편집기처럼_주석_안에서는_따옴표를_자동으로_닫지_않는다() {
    const PAST_LINE_END: f32 = 200.0;
    const PROPOSED_CODE: &str = "alpha = \n# beta \nGAMMA = 1\n";
    let mut workspace = Workspace::new("claude-comment-quotes", &["alpha"]);
    let root = workspace.roots[0].clone();
    std::fs::write(root.join("a.py"), "alpha = \n# beta \n").unwrap();
    let context = launch_git(&mut workspace);
    let project = workspace.projects[0].clone();
    let application = workspace.fixture.application.as_mut().unwrap();
    let pending = ide_tool(
        application,
        "openDiff",
        json!({
            "new_file_path": real(&root.join("a.py")),
            "new_file_contents": PROPOSED_CODE,
            "tab_name": TITLE,
        }),
    );
    let output = until(
        application,
        &context,
        "colored claude diff",
        |application, output| {
            let colors = |word| {
                text_shapes(output, word)
                    .flat_map(|text| text.galley.job.sections.iter())
                    .map(|section| section.format.color.to_array())
                    .collect::<std::collections::BTreeSet<_>>()
            };
            claude_tab(application, &project).is_some() && colors("GAMMA = 1").len() > 1
        },
    );
    let tab = claude_tab(application, &project).unwrap();
    let line_end = |word| rightmost(&output, word) + egui::vec2(PAST_LINE_END, 0.0);
    for (word, expected) in [
        ("# beta ", "alpha = \n# beta '\nGAMMA = 1\n"),
        ("alpha = ", "alpha = ''\n# beta '\nGAMMA = 1\n"),
    ] {
        click(application, &context, line_end(word));
        type_text(application, &context, "'");
        settle(application, &context);
        assert_eq!(
            virtual_text(application, &tab.id, VirtualSide::Modified).as_deref(),
            Some(expected)
        );
    }
    let output = settle(application, &context);
    let reject = text(application, "ide.rejectChanges");
    let (button, _) = node(&output, &reject).expect("reject 버튼");
    click(application, &context, button.center());
    answered(application, &context, pending);
}

fn revert_block(output: &egui::FullOutput) -> Option<egui::Rect> {
    nodes(output, taide_native_ui::diff_view::REVERT_BLOCK_LABEL)
        .find(|(_, node)| node.role() == egui::accesskit::Role::Button)
        .map(|(rect, _)| rect)
}

#[test]
fn 실제_app_claude_diff_revert_block은_수정_쪽_hunk를_원본으로_되돌리고_다시_계산한다() {
    let mut workspace = Workspace::new("claude-revert", &["alpha"]);
    let root = workspace.roots[0].clone();
    std::fs::write(root.join("a.txt"), DISK).unwrap();
    let context = launch_git(&mut workspace);
    let project = workspace.projects[0].clone();
    let application = workspace.fixture.application.as_mut().unwrap();
    let path = real(&root.join("a.txt"));
    let reverted = "alpha  \nbeta\ngamma\n";
    let hunk = [Hunk {
        old_start: 3,
        old_lines: 1,
        new_start: 3,
        new_lines: 1,
    }];

    let pending = open_diff(application, &path);
    until(
        application,
        &context,
        "claude diff tab",
        |application, _| claude_tab(application, &project).is_some(),
    );
    let tab = claude_tab(application, &project).unwrap();
    let modified = |application: &NativeApplication| {
        application
            .store
            .documents()
            .find(&DocumentKey::Virtual(VirtualKey {
                owner: tab.id.clone(),
                side: VirtualSide::Modified,
            }))
            .unwrap()
    };
    let double_click_delay =
        context.options(|options| options.input_options.max_double_click_delay);
    let revert = |application: &mut NativeApplication| {
        until(application, &context, "hunk", |application, output| {
            application.git_state.claude.hunks(&tab.id) == hunk && has_text(output, "GAMMA")
        });
        let output = until(application, &context, "double click window", |_, output| {
            has_text(output, "GAMMA")
                && f64::from(context.input(|input| input.pointer.time_since_last_click()))
                    >= double_click_delay
        });
        click(application, &context, rightmost(&output, "GAMMA"));
        let output = until(application, &context, "cursor hunk button", |_, output| {
            revert_block(output).is_some()
        });
        click(
            application,
            &context,
            revert_block(&output).unwrap().center(),
        );
        until(application, &context, "reverted", |application, _| {
            virtual_text(application, &tab.id, VirtualSide::Modified).as_deref() == Some(reverted)
        });
    };

    revert(application);
    assert_eq!(
        virtual_text(application, &tab.id, VirtualSide::Original).as_deref(),
        Some(DISK)
    );
    until(application, &context, "recomputed", |application, _| {
        application.git_state.claude.hunks(&tab.id).is_empty()
    });
    let document = modified(application);
    assert!(application.store.undo(document).unwrap());
    assert_eq!(
        virtual_text(application, &tab.id, VirtualSide::Modified).as_deref(),
        Some(PROPOSED),
        "되돌리기는 undo 한 번으로 돌아갑니다"
    );

    revert(application);
    let accept = text(application, "ide.acceptChanges");
    let output = until(application, &context, "accept", |_, output| {
        node(output, &accept).is_some()
    });
    let (button, _) = node(&output, &accept).unwrap();
    click(application, &context, button.center());
    assert_eq!(
        answered(application, &context, pending),
        text_content(diff_outcome_text(IdeDiffOutcome::Saved))
    );
    assert_eq!(
        std::fs::read_to_string(root.join("a.txt")).unwrap(),
        reverted
    );
}

#[test]
fn 실제_app_종료는_답하지_않은_claude_diff_도구_요청을_취소하고_끝난다() {
    let mut workspace = Workspace::new("claude-pending-exit", &["alpha"]);
    let root = workspace.roots[0].clone();
    std::fs::write(root.join("a.txt"), DISK).unwrap();
    let context = launch_git(&mut workspace);
    let project = workspace.projects[0].clone();
    let application = workspace.fixture.application.as_mut().unwrap();
    let path = real(&root.join("a.txt"));
    let pending = open_diff(application, &path);
    until(
        application,
        &context,
        "claude diff tab",
        |application, _| claude_tab(application, &project).is_some(),
    );
    assert!(!pending.is_finished());
    let services = application.services.clone();
    let (exited, exit_signal) = std::sync::mpsc::channel::<()>();
    let watchdog = std::thread::spawn(move || {
        let is_stuck = exit_signal.recv_timeout(EXIT_DEADLINE).is_err();
        if is_stuck {
            services
                .ide
                .resolve_pending_for_missing_projects(&std::collections::HashSet::new());
        }
        is_stuck
    });
    eframe::App::on_exit(application);
    exited.send(()).ok();
    assert!(
        !watchdog.join().unwrap(),
        "앱 종료는 답하지 않은 IDE diff 요청을 기다리지 않습니다"
    );
    assert!(
        application
            .runtime
            .block_on(pending.task)
            .unwrap_err()
            .is_cancelled()
    );
    drop(workspace.fixture.application.take());
}

#[test]
fn 실제_app_claude_diff는_오른쪽_overview_ruler의_두_칸에_원본_삭제와_수정_삽입_위치를_그린다() {
    let mut workspace = Workspace::new("claude-overview", &["alpha"]);
    let root = workspace.roots[0].clone();
    std::fs::write(root.join("a.txt"), DISK).unwrap();
    let context = launch_git(&mut workspace);
    let project = workspace.projects[0].clone();
    let application = workspace.fixture.application.as_mut().unwrap();
    let path = real(&root.join("a.txt"));

    let hunk = [Hunk {
        old_start: 3,
        old_lines: 1,
        new_start: 3,
        new_lines: 1,
    }];

    let pending = open_diff(application, &path);
    until(
        application,
        &context,
        "claude hunk",
        |application, output| {
            claude_tab(application, &project)
                .is_some_and(|tab| application.git_state.claude.hunks(&tab.id) == hunk)
                && has_text(output, "GAMMA")
        },
    );
    let output = frame(application, &context, Vec::new());
    let colors = application
        .git_state
        .diff_appearance
        .expect("diff 외형")
        .colors;
    let reject = text(application, "ide.rejectChanges");
    let (button, _) = node(&output, &reject).expect("reject 버튼");
    click(application, &context, button.center());
    assert_eq!(
        answered(application, &context, pending),
        text_content(diff_outcome_text(IdeDiffOutcome::Rejected))
    );

    let (column, removed, inserted, viewport) = overview_ruler(&output, colors);
    let gamma = text_shapes(&output, "GAMMA").next().unwrap();
    assert_eq!(
        gamma.galley.job.sections[0].format.font_id.size, MONACO_FONT_SIZE,
        "파일 편집기 글꼴 크기를 따르지 않습니다"
    );
    assert!(
        gamma.pos.x < column.left(),
        "ruler 는 수정 편집기 오른쪽입니다"
    );
    assert_eq!(
        (removed.len(), inserted.len()),
        (1, 1),
        "원본 3번째 줄 삭제와 수정 3번째 줄 삽입: {column:?} {removed:?} {inserted:?}"
    );
    assert_eq!(removed[0].y_range(), inserted[0].y_range());
    assert!(column.y_range().contains(removed[0].center().y));
    assert_eq!(viewport.top(), column.top(), "맨 위를 보는 viewport");
    assert!(viewport.height() > 0.0 && viewport.height() <= column.height());
}

#[test]
fn 실제_app_커밋_diff_탭도_오른쪽_overview_ruler의_두_칸에_원본_삭제와_수정_삽입_위치를_그린다() {
    let mut workspace = Workspace::new("commit-overview", &["alpha"]);
    let (root, empty) = (workspace.roots[0].clone(), workspace.empty.clone());
    fixture::repository(&root, &empty, &[("a.txt", COMMITTED)]);
    let first = workspace.git(0, &["rev-parse", "HEAD"]);
    std::fs::write(root.join("a.txt"), EDITED).unwrap();
    workspace.git(0, &["add", "--", "a.txt"]);
    workspace.git(0, &["commit", "-q", "-m", "test(fixture): second"]);
    let second = workspace.git(0, &["rev-parse", "HEAD"]);
    let context = launch_git(&mut workspace);
    let project = workspace.projects[0].clone();
    let application = workspace.fixture.application.as_mut().unwrap();
    let path = real(&root.join("a.txt"));

    open(
        application,
        &context,
        &project,
        commit_kind(&path, &second, Some(&first)),
    );
    let output = until(
        application,
        &context,
        "commit diff ruler",
        |application, output| {
            has_text(output, "BETA")
                && application
                    .git_state
                    .diff_appearance
                    .is_some_and(|appearance| {
                        let (_, removed, inserted, _) = overview_ruler(output, appearance.colors);
                        !removed.is_empty() && !inserted.is_empty()
                    })
        },
    );
    let colors = application
        .git_state
        .diff_appearance
        .expect("diff 외형")
        .colors;

    let (column, removed, inserted, viewport) = overview_ruler(&output, colors);
    let edited = text_shapes(&output, "BETA").next().unwrap();
    assert!(
        edited.pos.x < column.left(),
        "ruler 는 수정 편집기 오른쪽입니다"
    );
    assert_eq!(
        (removed.len(), inserted.len()),
        (1, 1),
        "원본 2번째 줄 삭제와 수정 2번째 줄 삽입: {column:?} {removed:?} {inserted:?}"
    );
    assert_eq!(removed[0].y_range(), inserted[0].y_range());
    assert!(column.y_range().contains(removed[0].center().y));
    assert_eq!(viewport.top(), column.top(), "맨 위를 보는 viewport");
    assert!(viewport.height() > 0.0 && viewport.height() <= column.height());
}

#[test]
fn 실제_app_claude_diff는_자동_열기_끄기_reject_탭_닫기_ide_close_tab을_원본대로_처리한다() {
    let mut workspace = Workspace::new("claude-reject", &["alpha"]);
    let root = workspace.roots[0].clone();
    std::fs::write(root.join("a.txt"), DISK).unwrap();
    let context = launch_git(&mut workspace);
    let project = workspace.projects[0].clone();
    let application = workspace.fixture.application.as_mut().unwrap();
    let path = real(&root.join("a.txt"));
    let rejected = text_content(diff_outcome_text(IdeDiffOutcome::Rejected));
    let has_claude_tab = |application: &NativeApplication| {
        all_tabs(application, &project)
            .iter()
            .any(|tab| matches!(tab.kind, TabKind::ClaudeDiff { .. }))
    };

    application
        .services
        .state
        .settings
        .write()
        .ide_auto_open_diff = false;
    let pending = open_diff(application, &path);
    assert_eq!(answered(application, &context, pending), rejected);
    settle(application, &context);
    assert!(
        !has_claude_tab(application),
        "자동 열기를 끄면 탭 없이 거절"
    );
    application
        .services
        .state
        .settings
        .write()
        .ide_auto_open_diff = true;

    let pending = open_diff(application, &path);
    let output = until(
        application,
        &context,
        "reject tab",
        |application, output| {
            claude_tab(application, &project).is_some() && has_text(output, "GAMMA")
        },
    );
    let reject = text(application, "ide.rejectChanges");
    let (button, _) = node(&output, &reject).expect("reject 버튼");
    click(application, &context, button.center());
    assert_eq!(answered(application, &context, pending), rejected);
    assert_eq!(std::fs::read_to_string(root.join("a.txt")).unwrap(), DISK);
    let message = text(application, "ide.diffRejected");
    until(application, &context, "rejected", |application, _| {
        application.toasts.is_showing(Kind::Info, &message) && !has_claude_tab(application)
    });

    let pending = open_diff(application, &path);
    until(application, &context, "close tab", |application, output| {
        claude_tab(application, &project).is_some() && has_text(output, "GAMMA")
    });
    let tab = claude_tab(application, &project).unwrap();
    application.request_tab_close(tab.id.clone());
    assert_eq!(
        answered(application, &context, pending),
        text_content(diff_outcome_text(IdeDiffOutcome::TabClosed))
    );

    let pending = open_diff(application, &path);
    until(
        application,
        &context,
        "ide close tab",
        |application, output| {
            claude_tab(application, &project).is_some() && has_text(output, "GAMMA")
        },
    );
    let tab = claude_tab(application, &project).unwrap();
    let TabKind::ClaudeDiff { request_id, .. } = &tab.kind else {
        unreachable!();
    };
    assert_eq!(application.git_state.claude.contents(request_id), PROPOSED);
    let closed = ide_tool(application, "close_tab", json!({"tab_name": TITLE}));
    assert_eq!(
        answered(application, &context, closed),
        text_content("TAB_CLOSED")
    );
    assert_eq!(
        answered(application, &context, pending),
        text_content(diff_outcome_text(IdeDiffOutcome::TabClosed))
    );
    settle(application, &context);
    assert_eq!(application.git_state.claude.contents(request_id), "");
    assert!(!has_claude_tab(application));
}

#[test]
fn 실제_app_파일_이력은_명령_탭_메뉴로_열리고_항목을_inline_diff로_보여준다() {
    let mut workspace = Workspace::new("file-history", &["alpha"]);
    let (root, empty) = (workspace.roots[0].clone(), workspace.empty.clone());
    fixture::repository(&root, &empty, &[("a.txt", COMMITTED)]);
    for (text, message) in [
        (EDITED, "test(fixture): second"),
        (THIRD, "test(fixture): third"),
    ] {
        std::fs::write(root.join("a.txt"), text).unwrap();
        workspace.git(0, &["commit", "-q", "-am", message]);
    }
    std::fs::write(root.join("b.txt"), ADDED).unwrap();
    let context = launch_git(&mut workspace);
    let project = workspace.projects[0].clone();
    let application = workspace.fixture.application.as_mut().unwrap();
    let [a, b] = ["a.txt", "b.txt"].map(|name| real(&root.join(name)));
    let window = egui::ViewportId::ROOT;

    application
        .commands_state
        .palette_commands
        .push("git.openFileHistory".into());
    settle(application, &context);
    assert!(
        application.git_state.histories.get(window).is_none(),
        "편집기가 없으면 무동작"
    );

    assert!(application.submit(HostCommand::Editor(
        crate::domains::editor::Command::OpenFileTab {
            project: project.clone(),
            pane: None,
            path: a.clone(),
            preview: false,
        }
    )));
    until(application, &context, "file tab", |_, output| {
        has_text(output, "gamma")
    });
    application
        .commands_state
        .palette_commands
        .push("git.openFileHistory".into());
    let title = text(application, "git.fileHistory");
    let output = until(application, &context, "history list", |_, output| {
        has_text(output, "test(fixture): third")
            && has_text(output, "test(fixture): second")
            && has_text(output, "test(fixture): initial")
    });
    assert!(has_text(&output, &title));
    assert!(
        output
            .platform_output
            .accesskit_update
            .iter()
            .flat_map(|update| update.nodes.iter())
            .any(|(_, node)| node.role() == egui::accesskit::Role::Dialog
                && node.label() == Some(title.as_str())),
        "the panel is a dialog named by its screen-reader title"
    );
    let drawer = context
        .memory(|memory| memory.area_rect(egui::Id::new(("taide-file-history", window))))
        .expect("the panel area");
    let screen = context.content_rect();
    assert!(
        (drawer.right() - screen.right()).abs() <= HISTORY_EDGE_TOLERANCE
            && (drawer.top() - screen.top()).abs() <= HISTORY_EDGE_TOLERANCE
            && (drawer.height() - screen.height()).abs() <= HISTORY_EDGE_TOLERANCE,
        "top-0 right-0 h-full: {drawer:?}"
    );
    let close = text(application, "common.close");
    let update = output
        .platform_output
        .accesskit_update
        .as_ref()
        .expect("accesskit update");
    assert!(
        update.nodes.iter().any(|(id, node)| *id == update.focus
            && node.role() == egui::accesskit::Role::Button
            && node.label() == Some(close.as_str())),
        "Radix FocusScope focuses the first tabbable, the close button"
    );
    assert_eq!(
        application
            .git_state
            .histories
            .get(window)
            .map(|panel| panel.path.clone()),
        Some(a.clone())
    );

    let entry = text_shapes(&output, "test(fixture): second")
        .next()
        .unwrap()
        .pos;
    let (list, orientation) = taide_native_ui::ui_scroll::inspection_area_at(
        &context,
        entry + egui::vec2(CARET_INSET, CARET_INSET),
    )
    .expect("file-history-panel.tsx ScrollContainer");
    assert_eq!(
        orientation,
        taide_native_ui::ui_scroll::Orientation::Vertical
    );
    assert!(drawer.contains_rect(list), "{list:?} {drawer:?}");
    click(
        application,
        &context,
        entry + egui::vec2(CARET_INSET, CARET_INSET),
    );
    let owner = application
        .git_state
        .histories
        .get(window)
        .unwrap()
        .owner
        .clone();
    let output = until(
        application,
        &context,
        "inline diff",
        |application, output| {
            virtual_text(application, &owner, VirtualSide::Modified).as_deref() == Some(EDITED)
                && virtual_text(application, &owner, VirtualSide::Original).as_deref()
                    == Some(COMMITTED)
                && has_text(output, "a.txt")
        },
    );
    assert!(has_text(&output, "BETA"));
    let (back, _) = nodes(&output, &title)
        .find(|(_, node)| node.role() == egui::accesskit::Role::Button)
        .expect("뒤로 버튼");
    click(application, &context, back.center());
    until(
        application,
        &context,
        "list again",
        |application, output| {
            application
                .git_state
                .histories
                .get(window)
                .is_some_and(|panel| panel.selected.is_none())
                && has_text(output, "test(fixture): third")
        },
    );
    settle(application, &context);
    assert_eq!(
        virtual_text(application, &owner, VirtualSide::Modified),
        None,
        "목록으로 돌아가면 문서 해제"
    );
    frame(
        application,
        &context,
        key(egui::Key::Escape, egui::Modifiers::NONE),
    );
    until(application, &context, "escape closes", |application, _| {
        application.git_state.histories.get(window).is_none()
    });
    assert!(
        context.memory(|memory| memory.top_modal_layer()).is_some(),
        "the closing panel still covers the window"
    );
    until(application, &context, "panel exit", |_, _| {
        context.memory(|memory| memory.top_modal_layer()).is_none()
    });

    let tab_bar = |output: &egui::FullOutput| {
        nodes(output, "a.txt")
            .map(|(rect, _)| rect)
            .find(|rect| rect.bottom() <= TITLE_HEIGHT + TAB_HEIGHT)
    };
    let output = until(application, &context, "tab bar", |_, output| {
        tab_bar(output).is_some()
    });
    frame(
        application,
        &context,
        pointer(
            tab_bar(&output).unwrap().center(),
            egui::PointerButton::Secondary,
        ),
    );
    let output = until(application, &context, "tab menu", |_, output| {
        node(output, &title).is_some() && !taide_native_ui::ui_menu::is_moving(&context)
    });
    click(
        application,
        &context,
        node(&output, &title).unwrap().0.center(),
    );
    until(
        application,
        &context,
        "menu history",
        |application, output| {
            application
                .git_state
                .histories
                .get(window)
                .is_some_and(|panel| panel.path == a)
                && has_text(output, "test(fixture): third")
                && has_text(output, &close)
        },
    );
    frame(
        application,
        &context,
        key(egui::Key::Escape, egui::Modifiers::NONE),
    );
    until(
        application,
        &context,
        "focus tooltip dismissed",
        |_, output| !has_text(output, &close),
    );
    assert!(
        application.git_state.histories.get(window).is_some(),
        "the first Escape dismisses the tooltip the auto-focused close button opened, the top layer"
    );
    frame(
        application,
        &context,
        key(egui::Key::Escape, egui::Modifiers::NONE),
    );
    until(application, &context, "closed", |application, _| {
        application.git_state.histories.get(window).is_none()
    });
    until(application, &context, "menu panel exit", |_, _| {
        context.memory(|memory| memory.top_modal_layer()).is_none()
    });

    let sidebar_row = |output: &egui::FullOutput| {
        nodes(output, "b.txt")
            .map(|(rect, _)| rect)
            .min_by(|left, right| left.left().total_cmp(&right.left()))
    };
    let output = until(application, &context, "explorer row", |_, output| {
        sidebar_row(output).is_some()
    });
    frame(
        application,
        &context,
        pointer(
            sidebar_row(&output).unwrap().center(),
            egui::PointerButton::Secondary,
        ),
    );
    let output = until(application, &context, "explorer menu", |_, output| {
        node(output, &title).is_some()
    });
    click(
        application,
        &context,
        node(&output, &title).unwrap().0.center(),
    );
    until(
        application,
        &context,
        "explorer history",
        |application, _| {
            application
                .git_state
                .histories
                .get(window)
                .is_some_and(|panel| {
                    std::fs::canonicalize(&panel.path).ok() == Some(std::path::PathBuf::from(&b))
                })
        },
    );
    frame(
        application,
        &context,
        key(egui::Key::Escape, egui::Modifiers::NONE),
    );

    assert!(application.submit(HostCommand::Editor(
        crate::domains::editor::Command::OpenFileTab {
            project: project.clone(),
            pane: None,
            path: b.clone(),
            preview: false,
        }
    )));
    until(application, &context, "untracked tab", |_, output| {
        has_text(output, "added")
    });
    application
        .commands_state
        .palette_commands
        .push("git.openFileHistory".into());
    let empty_history = text(application, "git.noFileHistory");
    until(
        application,
        &context,
        "untracked file",
        |application, output| {
            application
                .git_state
                .histories
                .get(window)
                .is_some_and(|panel| panel.path == b)
                && has_text(output, &empty_history)
        },
    );
}

fn claude_tabs_in(application: &NativeApplication, project: &ProjectId) -> Vec<TabId> {
    let layouts = application.services.state.layouts.read();
    taide_layout::service::all_roots(&layouts[project])
        .flat_map(taide_layout::service::collect_claude_diff_tab_ids)
        .collect()
}

#[test]
fn 실제_app_claude_diff_탭을_보조_창으로_옮기면_응답_없이_유지되고_그_창에서_accept한다() {
    use crate::application::auxiliary_window_tests::{
        choose_tab_menu, install_viewports, viewport_of,
    };
    let mut workspace = Workspace::new("claude-move", &["alpha"]);
    let root = workspace.roots[0].clone();
    std::fs::write(root.join("a.txt"), DISK).unwrap();
    let state = workspace.state(isolated_state(workspace.data.clone()));
    let context = launch(&mut workspace.fixture, state);
    let viewports = install_viewports(&context);
    let project = workspace.projects[0].clone();
    let application = workspace.fixture.application.as_mut().unwrap();
    settle(application, &context);
    let path = real(&root.join("a.txt"));

    let pending = open_diff(application, &path);
    let output = until(
        application,
        &context,
        "claude diff tab",
        |application, output| {
            claude_tab(application, &project).is_some() && has_text(output, "GAMMA")
        },
    );
    let tab = claude_tab(application, &project).unwrap();
    let TabKind::ClaudeDiff { request_id, .. } = &tab.kind else {
        unreachable!();
    };
    let request_id = request_id.clone();
    click(application, &context, leftmost(&output, "beta"));
    type_text(application, &context, "Q");
    let edited = "alpha  \nQbeta\nGAMMA\n";
    until(application, &context, "edited", |application, _| {
        virtual_text(application, &tab.id, VirtualSide::Modified).as_deref() == Some(edited)
    });

    let move_item = text(application, "tab.moveToNewWindow");
    choose_tab_menu(application, &context, &viewports, None, TITLE, &move_item);
    until(application, &context, "moved", |application, _| {
        let layouts = application.services.state.layouts.read();
        let layout = &layouts[&project];
        let main = taide_layout::service::collect_claude_diff_tab_ids(&layout.root);
        let auxiliary = layout
            .auxiliary_windows
            .first()
            .map(|window| taide_layout::service::collect_claude_diff_tab_ids(&window.root))
            .unwrap_or_default();
        !main.contains(&tab.id) && auxiliary.contains(&tab.id)
    });
    settle(application, &context);
    assert!(!pending.is_finished(), "다른 창 이동은 응답을 보내지 않음");
    assert_eq!(application.git_state.claude.contents(&request_id), PROPOSED);
    assert_eq!(
        virtual_text(application, &tab.id, VirtualSide::Modified).as_deref(),
        Some(edited),
        "native는 창 이동에도 가상 문서를 유지해 편집이 남습니다(원본은 model 재생성으로 잃음)"
    );

    let viewport = viewport_of(application, &project, 1);
    let accept = text(application, "ide.acceptChanges");
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(10);
    let button = loop {
        frame(application, &context, Vec::new());
        let found = viewports
            .borrow()
            .outputs
            .get(&viewport)
            .filter(|output| has_text(output, "GAMMA"))
            .and_then(|output| node(output, &accept))
            .map(|(button, _)| button.center());
        if let Some(center) = found {
            break center;
        }
        assert!(std::time::Instant::now() < deadline, "보조 창 accept 버튼");
        crate::idle_step::idle(&context);
    };
    viewports
        .borrow_mut()
        .events
        .insert(viewport, pointer(button, egui::PointerButton::Primary));
    frame(application, &context, Vec::new());
    assert_eq!(
        answered(application, &context, pending),
        text_content(diff_outcome_text(IdeDiffOutcome::Saved))
    );
    assert_eq!(std::fs::read_to_string(root.join("a.txt")).unwrap(), edited);
    settle(application, &context);
    assert!(claude_tabs_in(application, &project).is_empty());
}
