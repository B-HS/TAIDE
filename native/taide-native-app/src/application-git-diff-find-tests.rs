use eframe::egui;
use taide_model::ids::TabId;
use taide_model::layout::TabKind;
use taide_native_editor::document::VirtualSide;
use taide_native_editor::view::{ViewId, ViewKey};
use taide_native_ui::intents::git::{ConflictAction, Intent};

use super::base_tests::{Workspace, frame, has_text, settle, sidebar_view, text_shapes, until};
use super::claude_history_tests::{
    claude_tab, click, commit_kind, launch_git, leftmost, open, open_diff, real, rightmost,
    type_text, virtual_text,
};
use super::editor_tests::{active as active_editor, merge_conflict, open_file};
use super::fixture;
use crate::application::NativeApplication;
use crate::application::inlay_hints_tests::key;
use crate::symbol_sidebar::View;

const COMMITTED: &str = "alpha one\nbeta\nalpha two\ngamma\nalpha three\n";
const EDITED: &str = "alpha one\nBETA\nalpha two\ngamma\nalpha three\n";
const CLAUDE_DISK: &str = "alpha\nbeta\ngamma\n";
const QUERY: &str = "alpha";
const LEVEL_ROW: &str = "alpha two";
const FOUND: &str = " of 3";
const CLOSE_GLYPH: &str = "\u{ea76}";
const CASE_GLYPH: &str = "\u{eab1}";
const WORD_GLYPH: &str = "\u{eb7e}";
const REGEX_GLYPH: &str = "\u{eb38}";
const PREVIOUS_GLYPH: &str = "\u{eaa1}";
const NEXT_GLYPH: &str = "\u{ea9a}";
const FAR_LINES: usize = 200;
const FAR_LINE: usize = 150;
const FAR_WORD: &str = "needle";
const FAR_NEIGHBOR: &str = "line 149";
const WIDGET_MAX_HEIGHT: f32 = 63.0;
const REST_FRAMES: usize = 20;
const LEVEL_TOLERANCE: f32 = 0.5;
const SECOND_SUMMARY: &str = "test(fixture): second";
const COMMAND: egui::Modifiers = egui::Modifiers {
    mac_cmd: true,
    command: true,
    ..egui::Modifiers::NONE
};
const OPTION_COMMAND: egui::Modifiers = egui::Modifiers {
    alt: true,
    ..COMMAND
};

fn view(application: &NativeApplication, owner: &TabId, side: VirtualSide) -> ViewId {
    application
        .store
        .documents()
        .versions()
        .flat_map(|version| application.store.views().for_document(version.id))
        .find(|view| {
            let ViewKey { window, tab, .. } = &view.key;
            tab == owner && window == crate::git_diff::window(side)
        })
        .expect("diff 한쪽의 보기")
        .id
}

fn selected(application: &NativeApplication, view: ViewId) -> (usize, String) {
    let view = application.store.views().get(view).unwrap();
    let text = application
        .store
        .documents()
        .snapshot(view.document)
        .unwrap()
        .rope
        .to_string();
    let selection = view.selection.selections[view.selection.primary];
    let bytes = selection.anchor.min(selection.head)..selection.anchor.max(selection.head);
    (bytes.start, text[bytes].to_owned())
}

fn is_finding(application: &NativeApplication, view: ViewId) -> bool {
    application
        .editor_state
        .editor_find
        .get(&view)
        .is_some_and(|find| find.visible)
}

fn button(output: &egui::FullOutput, glyph: &str) -> Option<egui::Pos2> {
    output
        .shapes
        .iter()
        .find_map(|clipped| match &clipped.shape {
            egui::Shape::Text(text)
                if text.galley.text() == glyph
                    && clipped.clip_rect.is_positive()
                    && clipped.clip_rect.height() < WIDGET_MAX_HEIGHT =>
            {
                Some(text.pos + text.galley.size() / 2.0)
            }
            _ => None,
        })
}

fn press(
    application: &mut NativeApplication,
    context: &egui::Context,
    pressed: egui::Key,
    modifiers: egui::Modifiers,
) -> egui::FullOutput {
    frame(application, context, key(pressed, modifiers));
    rest(application, context)
}

fn close_button(output: &egui::FullOutput) -> Option<egui::Pos2> {
    button(output, CLOSE_GLYPH)
}

fn press_button(
    application: &mut NativeApplication,
    context: &egui::Context,
    glyph: &str,
) -> egui::FullOutput {
    let output = frame(application, context, Vec::new());
    let at = button(&output, glyph).unwrap_or_else(|| panic!("{glyph:?}"));
    click(application, context, at);
    rest(application, context)
}

fn rest(application: &mut NativeApplication, context: &egui::Context) -> egui::FullOutput {
    for _ in 1..REST_FRAMES {
        frame(application, context, Vec::new());
    }
    frame(application, context, Vec::new())
}

fn is_level(output: &egui::FullOutput, word: &str) -> bool {
    let tops = text_shapes(output, word)
        .map(|shape| shape.pos.y)
        .collect::<Vec<_>>();
    tops.len() == 2 && (tops[0] - tops[1]).abs() < LEVEL_TOLERANCE
}

fn assert_moves_and_closes(
    application: &mut NativeApplication,
    context: &egui::Context,
    view: ViewId,
    query: &str,
) {
    let mut last = selected(application, view);
    assert!(last.1.eq_ignore_ascii_case(query), "{last:?}");
    for modifiers in [COMMAND, COMMAND | egui::Modifiers::SHIFT] {
        press(application, context, egui::Key::G, modifiers);
        let next = selected(application, view);
        assert!(next.1.eq_ignore_ascii_case(query), "{next:?}");
        assert_ne!(next.0, last.0, "{modifiers:?}");
        last = next;
    }
    let output = press(
        application,
        context,
        egui::Key::Escape,
        egui::Modifiers::NONE,
    );
    assert!(!is_finding(application, view));
    assert_eq!(close_button(&output), None);
}

fn assert_no_search(workspace: &mut Workspace) {
    let (project, slot) = (workspace.projects[0].clone(), workspace.slots[0].clone());
    let application = workspace.fixture.application.as_mut().unwrap();
    assert!(
        sidebar_view(application, &project, &slot) != View::Search,
        "프로젝트 검색으로 바뀌지 않습니다"
    );
}

#[test]
fn 실제_app_diff_탭의_찾기_창은_누른_쪽에_열려_본문과_같은_키를_받고_닫으면_그_쪽으로_초점을_돌려준다()
 {
    let mut workspace = Workspace::new("diff-find", &["alpha"]);
    let (root, empty) = (workspace.roots[0].clone(), workspace.empty.clone());
    fixture::repository(&root, &empty, &[("a.txt", COMMITTED)]);
    let first = workspace.git(0, &["rev-parse", "HEAD"]);
    std::fs::write(root.join("a.txt"), EDITED).unwrap();
    workspace.git(0, &["commit", "-q", "-am", SECOND_SUMMARY]);
    let second = workspace.git(0, &["rev-parse", "HEAD"]);
    std::fs::write(root.join("a.txt"), COMMITTED).unwrap();
    let context = launch_git(&mut workspace);
    let project = workspace.projects[0].clone();
    let path = real(&root.join("a.txt"));
    for kind in [
        TabKind::Diff {
            path: path.clone(),
            staged: false,
            compare_with: None,
            rev: None,
            parent_rev: None,
            before_path: None,
        },
        commit_kind(&path, &second, Some(&first)),
    ] {
        let application = workspace.fixture.application.as_mut().unwrap();
        let owner = open(application, &context, &project, kind).id;
        until(application, &context, "diff sides", |_, output| {
            text_shapes(output, "gamma").count() == 2
        });
        for (side, other) in [
            (VirtualSide::Modified, VirtualSide::Original),
            (VirtualSide::Original, VirtualSide::Modified),
        ] {
            let application = workspace.fixture.application.as_mut().unwrap();
            let output = settle(application, &context);
            let at = match side {
                VirtualSide::Modified => rightmost(&output, "gamma"),
                VirtualSide::Original => leftmost(&output, "gamma"),
            };
            let row = text_shapes(&output, LEVEL_ROW).next().unwrap().pos.y;
            click(application, &context, at);
            settle(application, &context);
            let [view, other] = [side, other].map(|side| view(application, &owner, side));
            let opened = frame(application, &context, key(egui::Key::F, COMMAND));
            assert!(is_level(&opened, LEVEL_ROW), "{side:?}");
            for _ in 0..REST_FRAMES {
                let output = frame(application, &context, Vec::new());
                assert!(is_level(&output, LEVEL_ROW), "{side:?}");
            }
            assert!(is_finding(application, view), "{side:?}");
            let output = rest(application, &context);
            assert!(!is_finding(application, other), "{side:?}");
            assert_eq!(
                text_shapes(&output, LEVEL_ROW).next().unwrap().pos.y,
                row,
                "찾기 창이 열려도 줄이 제자리입니다"
            );
            let close = close_button(&output).unwrap();
            assert_eq!(
                close.x > rightmost(&output, LEVEL_ROW).x,
                side == VirtualSide::Modified,
                "{close:?}"
            );
            type_text(application, &context, QUERY);
            let output = settle(application, &context);
            assert!(
                output.shapes.iter().any(|clipped| matches!(
                    &clipped.shape,
                    egui::Shape::Text(text) if text.galley.text().ends_with(FOUND)
                )),
                "{side:?}"
            );
            assert_no_search(&mut workspace);
            let application = workspace.fixture.application.as_mut().unwrap();
            let mut last = selected(application, view);
            assert_eq!(last.1, QUERY);
            for (pressed, modifiers) in [
                (egui::Key::G, COMMAND),
                (egui::Key::G, COMMAND | egui::Modifiers::SHIFT),
                (egui::Key::F3, egui::Modifiers::NONE),
                (egui::Key::Enter, egui::Modifiers::NONE),
            ] {
                press(application, &context, pressed, modifiers);
                let next = selected(application, view);
                assert_eq!(next.1, QUERY, "{side:?} {pressed:?}");
                assert_ne!(next.0, last.0, "{side:?} {pressed:?}");
                last = next;
            }
            press(application, &context, egui::Key::C, OPTION_COMMAND);
            assert!(
                application.editor_state.editor_find[&view]
                    .options
                    .match_case
            );
            press(application, &context, egui::Key::C, OPTION_COMMAND);

            press(
                application,
                &context,
                egui::Key::Escape,
                egui::Modifiers::NONE,
            );
            assert!(!is_finding(application, view), "{side:?}");
            let output = settle(application, &context);
            assert_eq!(close_button(&output), None, "{side:?}");
            press(application, &context, egui::Key::G, COMMAND);
            assert!(is_finding(application, view), "{side:?}");
            assert_ne!(selected(application, view).0, last.0, "{side:?}");
            press(application, &context, egui::Key::C, OPTION_COMMAND);
            assert!(
                application.editor_state.editor_find[&view]
                    .options
                    .match_case
            );
            press(application, &context, egui::Key::C, OPTION_COMMAND);
            press(application, &context, egui::Key::F, OPTION_COMMAND);
            assert!(
                !application.editor_state.editor_find[&view].replace_visible,
                "읽기 전용은 바꾸기를 열지 않습니다"
            );
            press(
                application,
                &context,
                egui::Key::Escape,
                egui::Modifiers::NONE,
            );
            assert!(!is_finding(application, view), "본문에서 누른 Escape");
        }
        assert_no_search(&mut workspace);
    }
}

#[test]
fn 실제_app_diff의_찾기_창_단추는_누른_쪽의_옵션과_일치를_바꾸고_닫기는_그_쪽의_창만_닫는다() {
    const UPPER: &str = "ALPHA";
    let mut workspace = Workspace::new("diff-find-buttons", &["alpha"]);
    let (root, empty) = (workspace.roots[0].clone(), workspace.empty.clone());
    fixture::repository(&root, &empty, &[("a.txt", COMMITTED)]);
    std::fs::write(root.join("a.txt"), EDITED).unwrap();
    let context = launch_git(&mut workspace);
    let project = workspace.projects[0].clone();
    let application = workspace.fixture.application.as_mut().unwrap();
    let owner = open(
        application,
        &context,
        &project,
        TabKind::Diff {
            path: real(&root.join("a.txt")),
            staged: false,
            compare_with: None,
            rev: None,
            parent_rev: None,
            before_path: None,
        },
    )
    .id;
    let output = until(application, &context, "diff sides", |_, output| {
        text_shapes(output, "gamma").count() == 2
    });
    for (side, at) in [
        (VirtualSide::Modified, rightmost(&output, "gamma")),
        (VirtualSide::Original, leftmost(&output, "gamma")),
    ] {
        let view = view(application, &owner, side);
        click(application, &context, at);
        settle(application, &context);
        press(application, &context, egui::Key::F, COMMAND);
        type_text(application, &context, UPPER);
        settle(application, &context);
        let first = selected(application, view);
        assert_eq!(first.1, QUERY, "{side:?}");

        press_button(application, &context, NEXT_GLYPH);
        let next = selected(application, view);
        assert_eq!(next.1, QUERY, "{side:?}");
        assert_ne!(next.0, first.0, "{side:?}");
        press_button(application, &context, PREVIOUS_GLYPH);
        assert_eq!(selected(application, view), first, "{side:?}");

        let options = |application: &NativeApplication| {
            let options = &application.editor_state.editor_find[&view].options;
            [options.match_case, options.whole_word, options.is_regex]
        };
        for (index, glyph) in [CASE_GLYPH, WORD_GLYPH, REGEX_GLYPH]
            .into_iter()
            .enumerate()
        {
            let output = press_button(application, &context, glyph);
            let mut expected = [false; 3];
            expected[index] = true;
            assert_eq!(options(application), expected, "{side:?}");
            assert_eq!(
                has_text(&output, "No results"),
                glyph == CASE_GLYPH,
                "{side:?} {glyph:?}"
            );
            press_button(application, &context, glyph);
            assert_eq!(options(application), [false; 3], "{side:?}");
        }

        let output = press_button(application, &context, CLOSE_GLYPH);
        assert!(!is_finding(application, view), "{side:?}");
        assert_eq!(close_button(&output), None, "{side:?}");
    }
    assert_no_search(&mut workspace);
}

#[test]
fn 실제_app_diff에서_먼_일치로_가면_양쪽이_함께_스크롤해_그_줄을_같은_높이에_보인다() {
    let lines = |first: &str| {
        (0..FAR_LINES)
            .map(|line| match line {
                0 => format!("{first}\n"),
                FAR_LINE => format!("{FAR_WORD}\n"),
                _ => format!("line {line:03}\n"),
            })
            .collect::<String>()
    };
    let mut workspace = Workspace::new("diff-find-far", &["alpha"]);
    let (root, empty) = (workspace.roots[0].clone(), workspace.empty.clone());
    fixture::repository(&root, &empty, &[("a.txt", &lines("before"))]);
    std::fs::write(root.join("a.txt"), lines("after")).unwrap();
    let context = launch_git(&mut workspace);
    let project = workspace.projects[0].clone();
    let application = workspace.fixture.application.as_mut().unwrap();
    let owner = open(
        application,
        &context,
        &project,
        TabKind::Diff {
            path: real(&root.join("a.txt")),
            staged: false,
            compare_with: None,
            rev: None,
            parent_rev: None,
            before_path: None,
        },
    )
    .id;
    for side in [VirtualSide::Modified, VirtualSide::Original] {
        let output = until(application, &context, "diff top", |_, output| {
            text_shapes(output, "line 001").count() == 2
        });
        assert!(!has_text(&output, FAR_NEIGHBOR), "{side:?}");
        let at = match side {
            VirtualSide::Modified => rightmost(&output, "line 001"),
            VirtualSide::Original => leftmost(&output, "line 001"),
        };
        click(application, &context, at);
        settle(application, &context);
        press(application, &context, egui::Key::F, COMMAND);
        type_text(application, &context, FAR_WORD);
        rest(application, &context);
        press(
            application,
            &context,
            egui::Key::Enter,
            egui::Modifiers::NONE,
        );
        let output = press(application, &context, egui::Key::G, COMMAND);
        let drawn = view(application, &owner, side);
        assert_eq!(selected(application, drawn).1, FAR_WORD, "{side:?}");
        assert!(is_level(&output, FAR_NEIGHBOR), "{side:?}");
        let visible = output.shapes.iter().filter(|clipped| {
            matches!(
                &clipped.shape,
                egui::Shape::Text(text)
                    if text.galley.text() == FAR_NEIGHBOR && clipped.clip_rect.contains(text.pos)
            )
        });
        assert_eq!(visible.count(), 2, "{side:?}");

        press(
            application,
            &context,
            egui::Key::Escape,
            egui::Modifiers::NONE,
        );
        press(application, &context, egui::Key::ArrowUp, COMMAND);
        rest(application, &context);
    }
}

#[test]
fn 실제_app_diff_탭은_초점이_없으면_프로젝트_검색을_열고_팔레트의_찾기는_마지막에_누른_쪽에서_실행한다()
 {
    let mut workspace = Workspace::new("diff-find-palette", &["alpha"]);
    let (root, empty) = (workspace.roots[0].clone(), workspace.empty.clone());
    fixture::repository(&root, &empty, &[("a.txt", COMMITTED)]);
    std::fs::write(root.join("a.txt"), EDITED).unwrap();
    let context = launch_git(&mut workspace);
    let (project, slot) = (workspace.projects[0].clone(), workspace.slots[0].clone());
    let application = workspace.fixture.application.as_mut().unwrap();
    let owner = open(
        application,
        &context,
        &project,
        TabKind::Diff {
            path: real(&root.join("a.txt")),
            staged: false,
            compare_with: None,
            rev: None,
            parent_rev: None,
            before_path: None,
        },
    )
    .id;
    let output = until(application, &context, "diff sides", |_, output| {
        text_shapes(output, "gamma").count() == 2
    });
    let run = |application: &mut NativeApplication, id: &str| {
        application.commands_state.palette_commands.push(id.into());
        frame(application, &context, Vec::new());
        settle(application, &context);
    };
    let [original, modified] =
        [VirtualSide::Original, VirtualSide::Modified].map(|side| view(application, &owner, side));

    run(application, "editor.find");
    assert!(is_finding(application, modified), "처음에는 수정 쪽입니다");
    run(application, "monaco.closeFindWidget");
    press(
        application,
        &context,
        egui::Key::Escape,
        egui::Modifiers::NONE,
    );
    assert!(!is_finding(application, modified));

    click(application, &context, leftmost(&output, "gamma"));
    settle(application, &context);
    run(application, "editor.find");
    assert!(is_finding(application, original));
    assert!(!is_finding(application, modified));
    type_text(application, &context, QUERY);
    settle(application, &context);
    let before = selected(application, original);
    run(application, "monaco.editor.action.nextMatchFindAction");
    let after = selected(application, original);
    assert_eq!((before.1.as_str(), after.1.as_str()), (QUERY, QUERY));
    assert_ne!(before.0, after.0);
    press(
        application,
        &context,
        egui::Key::Escape,
        egui::Modifiers::NONE,
    );

    context.memory_mut(|memory| {
        if let Some(focused) = memory.focused() {
            memory.surrender_focus(focused);
        }
    });
    settle(application, &context);
    frame(application, &context, key(egui::Key::F, COMMAND));
    settle(application, &context);
    assert!(sidebar_view(application, &project, &slot) == View::Search);
    assert!(!is_finding(application, original) && !is_finding(application, modified));
}

#[test]
fn 실제_app_claude_diff의_찾기_창은_수정_쪽에서만_바꾸고_바꾼_글이_남는다() {
    const REPLACED: &str = "omega";
    const LETTER: &str = "m";
    let mut workspace = Workspace::new("claude-find", &["alpha"]);
    let root = workspace.roots[0].clone();
    std::fs::write(root.join("a.txt"), CLAUDE_DISK).unwrap();
    let context = launch_git(&mut workspace);
    let project = workspace.projects[0].clone();
    let application = workspace.fixture.application.as_mut().unwrap();
    let _pending = open_diff(application, &real(&root.join("a.txt")));
    let output = until(
        application,
        &context,
        "claude diff",
        |application, output| {
            claude_tab(application, &project).is_some() && text_shapes(output, "beta").count() == 2
        },
    );
    let owner = claude_tab(application, &project).unwrap().id;
    let [original, modified] =
        [VirtualSide::Original, VirtualSide::Modified].map(|side| view(application, &owner, side));

    click(application, &context, leftmost(&output, "beta"));
    settle(application, &context);
    press(application, &context, egui::Key::F, OPTION_COMMAND);
    assert!(!is_finding(application, original), "읽기 전용 원본 쪽");
    click(application, &context, rightmost(&output, "beta"));
    settle(application, &context);
    press(application, &context, egui::Key::F, OPTION_COMMAND);
    assert!(is_finding(application, modified));
    let find = application
        .editor_state
        .editor_find
        .get_mut(&modified)
        .unwrap();
    assert!(find.replace_visible);
    find.search = QUERY.into();
    find.replacement = REPLACED.into();
    settle(application, &context);
    press(application, &context, egui::Key::Enter, OPTION_COMMAND);
    let text = virtual_text(application, &owner, VirtualSide::Modified).unwrap();
    assert!(text.starts_with(REPLACED), "{text}");
    assert_eq!(
        virtual_text(application, &owner, VirtualSide::Original).as_deref(),
        Some(CLAUDE_DISK)
    );
    press(
        application,
        &context,
        egui::Key::Escape,
        egui::Modifiers::NONE,
    );
    assert!(!is_finding(application, modified));

    for (view, at) in [
        (modified, rightmost(&output, "beta")),
        (original, leftmost(&output, "beta")),
    ] {
        click(application, &context, at);
        settle(application, &context);
        press(application, &context, egui::Key::F, COMMAND);
        type_text(application, &context, LETTER);
        settle(application, &context);
        assert_moves_and_closes(application, &context, view, LETTER);
        assert!(claude_tab(application, &project).is_some());
    }
    assert_no_search(&mut workspace);
}

#[test]
fn 실제_app_파일_이력_뒤의_편집기에서_연_찾기_창은_매_프레임_다시_그리지_않고_초점도_가져가지_않는다()
 {
    const IDLE_FRAMES: usize = 200;
    let mut workspace = Workspace::new("drawer-idle", &["alpha"]);
    let (root, empty) = (workspace.roots[0].clone(), workspace.empty.clone());
    fixture::repository(&root, &empty, &[("a.txt", COMMITTED)]);
    let context = launch_git(&mut workspace);
    let project = workspace.projects[0].clone();
    let application = workspace.fixture.application.as_mut().unwrap();
    open_file(
        application,
        &context,
        &project,
        &real(&root.join("a.txt")),
        "gamma",
    );
    let run = |application: &mut NativeApplication, id: &str| {
        application.commands_state.palette_commands.push(id.into());
        for _ in 0..IDLE_FRAMES {
            frame(application, &context, Vec::new());
        }
        frame(application, &context, Vec::new())
    };
    run(application, "git.openFileHistory");
    let is_open = |application: &NativeApplication| {
        application
            .git_state
            .histories
            .get(egui::ViewportId::ROOT)
            .is_some()
    };
    assert!(is_open(application));
    let output = run(application, "editor.find");
    let searches = |application: &NativeApplication| {
        application
            .editor_state
            .editor_find
            .values()
            .filter(|find| find.visible)
            .map(|find| find.search.clone())
            .collect::<Vec<_>>()
    };
    let searched = searches(application);
    assert_eq!(searched.len(), 1, "뒤의 편집기에 찾기 창이 열립니다");
    assert!(
        !output.viewport_output[&egui::ViewportId::ROOT]
            .repaint_delay
            .is_zero()
    );
    press(
        application,
        &context,
        egui::Key::Escape,
        egui::Modifiers::NONE,
    );
    assert!(!is_open(application));
    type_text(application, &context, QUERY);
    settle(application, &context);
    assert_eq!(searches(application), searched);
}

#[test]
fn 실제_app_파일_이력과_충돌_비교의_diff도_찾기_키를_받아_그_안에서_찾고_escape는_창부터_닫는다() {
    const LETTER: &str = "k";
    let mut workspace = Workspace::new("drawer-find", &["alpha"]);
    let (root, empty) = (workspace.roots[0].clone(), workspace.empty.clone());
    fixture::repository(&root, &empty, &[("a.txt", COMMITTED)]);
    std::fs::write(root.join("a.txt"), EDITED).unwrap();
    workspace.git(0, &["commit", "-q", "-am", SECOND_SUMMARY]);
    let context = launch_git(&mut workspace);
    let project = workspace.projects[0].clone();
    let application = workspace.fixture.application.as_mut().unwrap();
    open_file(
        application,
        &context,
        &project,
        &real(&root.join("a.txt")),
        "gamma",
    );
    application
        .commands_state
        .palette_commands
        .push("git.openFileHistory".into());
    let output = until(application, &context, "history list", |_, output| {
        has_text(output, SECOND_SUMMARY)
    });
    click(application, &context, rightmost(&output, SECOND_SUMMARY));
    let owner = application
        .git_state
        .histories
        .get(egui::ViewportId::ROOT)
        .unwrap()
        .owner
        .clone();
    let output = until(
        application,
        &context,
        "inline diff",
        |application, output| {
            virtual_text(application, &owner, VirtualSide::Modified).as_deref() == Some(EDITED)
                && text_shapes(output, "gamma").count() == 2
        },
    );
    click(application, &context, rightmost(&output, "gamma"));
    settle(application, &context);
    let drawn = view(application, &owner, VirtualSide::Modified);
    press(application, &context, egui::Key::F, COMMAND);
    assert!(is_finding(application, drawn));
    type_text(application, &context, QUERY);
    let output = settle(application, &context);
    assert!(close_button(&output).is_some());
    assert_moves_and_closes(application, &context, drawn, QUERY);
    let is_open = |application: &NativeApplication| {
        application
            .git_state
            .histories
            .get(egui::ViewportId::ROOT)
            .is_some()
    };
    for (is_left_open, what) in [
        (true, "일치의 선택을 풉니다"),
        (false, "파일 이력을 닫습니다"),
    ] {
        assert!(is_open(application), "{what}");
        press(
            application,
            &context,
            egui::Key::Escape,
            egui::Modifiers::NONE,
        );
        assert_eq!(is_open(application), is_left_open, "{what}");
    }
    assert_no_search(&mut workspace);

    let mut workspace = Workspace::new("compare-find", &["alpha"]);
    merge_conflict(&workspace);
    let root = workspace.roots[0].clone();
    let context = launch_git(&mut workspace);
    let project = workspace.projects[0].clone();
    let application = workspace.fixture.application.as_mut().unwrap();
    open_file(
        application,
        &context,
        &project,
        &real(&root.join("m.txt")),
        "ours1",
    );
    let (pane, _) = active_editor(application, &project);
    until(application, &context, "regions", |application, _| {
        application
            .git_state
            .editors
            .get(&pane)
            .is_some_and(|editor| !editor.conflicts.regions().is_empty())
    });
    let editor = application.git_state.editors.get_mut(&pane).unwrap();
    editor.conflicts.pending = editor.conflicts.regions().first().copied();
    application.apply_git_editor_intent(
        Intent::ResolveConflict {
            pane: pane.clone(),
            action: ConflictAction::Compare,
        },
        &context,
    );
    let output = until(application, &context, "compare", |_, output| {
        text_shapes(output, "theirs2").count() == 2
    });
    let owner = application
        .git_state
        .editors
        .get(&pane)
        .unwrap()
        .conflicts
        .compare
        .as_ref()
        .unwrap()
        .owner
        .clone();
    rest(application, &context);
    click(application, &context, rightmost(&output, "theirs2"));
    settle(application, &context);
    let drawn = view(application, &owner, VirtualSide::Modified);
    press(application, &context, egui::Key::F, COMMAND);
    assert!(is_finding(application, drawn));
    type_text(application, &context, LETTER);
    settle(application, &context);
    assert_moves_and_closes(application, &context, drawn, LETTER);
    let is_open = |application: &NativeApplication| {
        application
            .git_state
            .editors
            .get(&pane)
            .is_some_and(|editor| editor.conflicts.compare.is_some())
    };
    assert!(is_open(application), "Escape는 찾기 창만 닫습니다");
    press(application, &context, egui::Key::F, COMMAND);
    assert!(is_finding(application, drawn));
    press_button(application, &context, CLOSE_GLYPH);
    assert!(!is_finding(application, drawn));
    assert!(is_open(application), "닫기 단추는 찾기 창만 닫습니다");
    click(application, &context, rightmost(&output, "theirs2"));
    settle(application, &context);
    press(
        application,
        &context,
        egui::Key::Escape,
        egui::Modifiers::NONE,
    );
    assert!(!is_open(application), "창이 없으면 비교가 닫힙니다");
    assert_no_search(&mut workspace);
}
