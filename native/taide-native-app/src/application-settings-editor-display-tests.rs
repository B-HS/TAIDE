use super::settings_sections_tests::{Scene, update};
use super::*;
use taide_model::settings::EditorRenderWhitespace;
use taide_native_ui::settings_code_controls::{
    Change as CodeChange, Selection as CodeSelection, Switch as CodeSwitch,
};
use taide_native_ui::settings_controls::Change;

const SCREEN: egui::Vec2 = egui::vec2(1400.0, 900.0);
const WRAP_WORD: &str = "wrapword";
const WRAP_WORDS: usize = 120;
const RULER_COLUMN: u32 = 20;
const RULER_WIDTH: f32 = 1.0;
const NUMBERED_LINES: usize = 12;
const WHITESPACE_TEXT: &str = "a b c d";
const WHITESPACE_COUNT: usize = 3;

fn shapes(output: &egui::FullOutput) -> Vec<&egui::Shape> {
    let mut pending = output
        .shapes
        .iter()
        .map(|clipped| &clipped.shape)
        .collect::<Vec<_>>();
    let mut flat = Vec::new();
    while let Some(shape) = pending.pop() {
        match shape {
            egui::Shape::Vec(shapes) => pending.extend(shapes),
            shape => flat.push(shape),
        }
    }
    flat
}

fn texts(output: &egui::FullOutput) -> Vec<String> {
    shapes(output)
        .into_iter()
        .filter_map(|shape| match shape {
            egui::Shape::Text(text) => Some(text.galley.text().to_owned()),
            _ => None,
        })
        .collect()
}

fn open_file(scene: &mut Scene, name: &str, text: &str) {
    let state = &scene.application().services.state;
    let project = state.session.read().active_project.clone().unwrap();
    let pane = state.layouts.read()[&project].focused_pane.clone();
    let root = state.projects.read()[&project].root.clone();
    let path = std::path::Path::new(&root).join(name);
    std::fs::write(&path, text).unwrap();
    let path = path.to_str().unwrap().to_owned();
    assert!(scene.application().submit(HostCommand::Editor(
        crate::domains::editor::Command::OpenFileTab {
            project,
            pane: Some(pane),
            path: path.clone(),
            preview: false,
        }
    )));
    scene.until("file view", |application, _| {
        application.files.get(&path).is_some_and(|document| {
            application
                .store
                .views()
                .for_document(document.id)
                .next()
                .is_some()
        })
    });
}

fn launch() -> Scene {
    let mut scene = Scene::launch_empty_pane(|_| {});
    scene.resize(SCREEN);
    scene
}

fn wrapped_rows(output: &egui::FullOutput) -> usize {
    texts(output)
        .iter()
        .filter(|text| text.contains(WRAP_WORD))
        .count()
}

#[test]
fn 실제_편집기_word_wrap은_settings_경로로_켜면_한_줄을_여러_화면_행으로_그리고_끄면_되돌린다() {
    let mut scene = launch();
    let line = (0..WRAP_WORDS)
        .map(|index| format!("{WRAP_WORD}{index:03}"))
        .collect::<Vec<_>>()
        .join(" ");
    open_file(&mut scene, "wrap.txt", &line);
    scene.until("한 행", |application, output| {
        !application.services.state.settings.read().editor_word_wrap && wrapped_rows(output) == 1
    });
    update(
        &mut scene,
        Change::Code(CodeChange::Switch(CodeSwitch::EditorWordWrap, true)),
    );
    scene.until("여러 행", |application, output| {
        application.services.state.settings.read().editor_word_wrap && wrapped_rows(output) >= 2
    });
    update(
        &mut scene,
        Change::Code(CodeChange::Switch(CodeSwitch::EditorWordWrap, false)),
    );
    scene.until("다시 한 행", |application, output| {
        !application.services.state.settings.read().editor_word_wrap && wrapped_rows(output) == 1
    });
}

#[test]
fn 실제_편집기_rulers는_settings_경로로_지정한_열에_1px_선을_그리고_비우면_지운다() {
    let mut scene = launch();
    open_file(&mut scene, "rulers.txt", "ruler fixture line\n");
    let rulers = |application: &NativeApplication, output: &egui::FullOutput| {
        let color = application.editor_display_colors.ruler;
        shapes(output)
            .into_iter()
            .filter(|shape| {
                matches!(shape, egui::Shape::Rect(rect)
                    if rect.fill == color && (rect.rect.width() - RULER_WIDTH).abs() < f32::EPSILON)
            })
            .count()
    };
    scene.until("ruler 없음", |application, output| {
        rulers(application, output) == 0
    });
    update(
        &mut scene,
        Change::Code(CodeChange::Rulers(vec![RULER_COLUMN])),
    );
    scene.until("ruler 하나", |application, output| {
        application.services.state.settings.read().editor_rulers == vec![RULER_COLUMN]
            && rulers(application, output) == 1
    });
    update(&mut scene, Change::Code(CodeChange::Rulers(Vec::new())));
    scene.until("ruler 회수", |application, output| {
        application
            .services
            .state
            .settings
            .read()
            .editor_rulers
            .is_empty()
            && rulers(application, output) == 0
    });
}

#[test]
fn 실제_편집기_line_numbers는_settings_경로로_끄면_줄번호를_지우고_켜면_되돌린다() {
    let mut scene = launch();
    let text = (1..=NUMBERED_LINES)
        .map(|line| format!("row{line:02}"))
        .collect::<Vec<_>>()
        .join("\n");
    open_file(&mut scene, "lines.txt", &text);
    let last = NUMBERED_LINES.to_string();
    let numbered = |output: &egui::FullOutput| texts(output).contains(&last);
    scene.until("줄번호", |_, output| numbered(output));
    update(
        &mut scene,
        Change::Code(CodeChange::Switch(CodeSwitch::EditorLineNumbers, false)),
    );
    scene.until("줄번호 끔", |application, output| {
        !application.editor.appearance.line_numbers && !numbered(output)
    });
    update(
        &mut scene,
        Change::Code(CodeChange::Switch(CodeSwitch::EditorLineNumbers, true)),
    );
    scene.until("줄번호 켬", |application, output| {
        application.editor.appearance.line_numbers && numbered(output)
    });
}

#[test]
fn 실제_편집기_render_whitespace는_settings_경로의_all과_none을_공백_점으로_반영한다() {
    let mut scene = launch();
    open_file(&mut scene, "spaces.txt", WHITESPACE_TEXT);
    let dots = |application: &NativeApplication, output: &egui::FullOutput| {
        let color = application.editor_display_colors.whitespace;
        shapes(output)
            .into_iter()
            .filter(|shape| matches!(shape, egui::Shape::Circle(circle) if circle.fill == color))
            .count()
    };
    scene.until("기본 selection", |application, output| {
        application
            .services
            .state
            .settings
            .read()
            .editor_render_whitespace
            == EditorRenderWhitespace::Selection
            && dots(application, output) == 0
    });
    update(
        &mut scene,
        Change::Code(CodeChange::Selection(CodeSelection::Whitespace(
            EditorRenderWhitespace::All,
        ))),
    );
    scene.until("all", |application, output| {
        dots(application, output) == WHITESPACE_COUNT
    });
    update(
        &mut scene,
        Change::Code(CodeChange::Selection(CodeSelection::Whitespace(
            EditorRenderWhitespace::None,
        ))),
    );
    scene.until("none", |application, output| {
        application
            .services
            .state
            .settings
            .read()
            .editor_render_whitespace
            == EditorRenderWhitespace::None
            && dots(application, output) == 0
    });
}

const MOVE_COMMITTED: &str = "start\nfunction moved() {\n  const total = compute(1, 2);\n  return total * 2;\n}\nmiddle1\nmiddle2\nmiddle3\nmiddle4\nmiddle5\nmiddle6\nend\n";
const MOVE_EDITED: &str = "start\nmiddle1\nmiddle2\nmiddle3\nmiddle4\nmiddle5\nmiddle6\nfunction moved() {\n  const total = compute(1, 2);\n  return total * 2;\n}\nend\n";
const MOVED_TO: &str = "Code moved to line 8-11";
const UNCHANGED_LINE: &str = "middle2";
const SIDE_BY_SIDE_COPIES: usize = 2;

fn shows(output: &egui::FullOutput, text: &str) -> usize {
    texts(output)
        .iter()
        .filter(|painted| painted.contains(text))
        .count()
}

#[test]
fn 실제_diff_이동_표시는_settings_경로로_켜면_열린_diff_탭에_그리고_끄면_지운다() {
    #[cfg(target_os = "macos")]
    let _turn = crate::editor_typescript::tests::exclusive_engine_test();
    let mut scene = launch();
    let (project, root) = {
        let state = &scene.application().services.state;
        let project = state.session.read().active_project.clone().unwrap();
        let root = state.projects.read()[&project].root.clone();
        (project, std::path::PathBuf::from(root))
    };
    let empty = root.with_file_name("git-template");
    crate::domains::git::fixture::repository(&root, &empty, &[("moved.js", MOVE_COMMITTED)]);
    std::fs::write(root.join("moved.js"), MOVE_EDITED).unwrap();
    let path = root
        .join("moved.js")
        .canonicalize()
        .unwrap()
        .to_str()
        .unwrap()
        .to_owned();
    assert!(
        scene
            .application()
            .submit(HostCommand::Git(crate::domains::git::Command::OpenTab {
                project,
                kind: taide_model::layout::TabKind::Diff {
                    path,
                    staged: false,
                    compare_with: None,
                    rev: None,
                    parent_rev: None,
                    before_path: None,
                },
                title: "diff".into(),
                target: None,
                preview: false,
            }))
    );
    let output = scene.until("moved diff", |_, output| {
        shows(output, UNCHANGED_LINE) == SIDE_BY_SIDE_COPIES
    });
    assert_eq!(shows(&output, MOVED_TO), 0);
    update(
        &mut scene,
        Change::Code(CodeChange::Switch(CodeSwitch::EditorDiffShowMoves, true)),
    );
    scene.until("moves shown", |application, output| {
        application
            .services
            .state
            .settings
            .read()
            .editor_diff_show_moves
            && shows(output, MOVED_TO) == 1
    });
    update(
        &mut scene,
        Change::Code(CodeChange::Switch(CodeSwitch::EditorDiffShowMoves, false)),
    );
    scene.until("moves hidden", |application, output| {
        !application
            .services
            .state
            .settings
            .read()
            .editor_diff_show_moves
            && shows(output, MOVED_TO) == 0
            && shows(output, UNCHANGED_LINE) == SIDE_BY_SIDE_COPIES
    });
}
