use crate::application::inlay_hints_tests::{
    fixture_with_view_state, paint, quiesce_file_observations, wait,
};
use crate::application::project_rail_tests::{
    Fixture as RailFixture, insert_project, isolated_state, launch, node_rect, project_ref, step,
};
use crate::application::*;
use taide_model::app::{AppFileTarget, PromptTemplateId};
use taide_model::layout::PaneNode;
use taide_model::project::ShellSlotTree;
use taide_native_ui::button_audit;
use taide_native_ui::shell::{STATUS_HEIGHT, TAB_HEIGHT};

const TEXT: &str = "synthetic\n";
const BINARY: &[u8] = b"synthetic\0binary";
const WINDOW_WIDTH: f32 = 1000.0;
const WINDOW_HEIGHT: f32 = 700.0;
const DEADLINE: Duration = Duration::from_secs(10);
const LOADING_FILE: &str = "loading.txt";
const BROKEN_IMAGE: &str = "broken.png";
const BROKEN_IMAGE_BYTES: &[u8] = b"\x89PNG\r\n\x1a\nsynthetic broken image";
const ORIGINAL_TEXT_SM: f32 = 14.0;
const ORIGINAL_TEXT_SM_LINE: f32 = 20.0;
const ORIGINAL_BODY_TEXT: f32 = 13.0;
const ORIGINAL_DROP_ICON: f32 = 40.0;
const ORIGINAL_DROP_GAP: f32 = 12.0;
const ORIGINAL_DROP_OPACITY: f32 = 0.85;
const TAB_BAR_BORDER_PROBE: f32 = 1.0;
const TAB_BAR_BORDER_WIDTH: f32 = 1.0;
const STACK_GAP: f32 = 8.0;
const TOLERANCE: f32 = 0.5;

fn pane(output: &egui::FullOutput, new_tab: &str) -> Option<egui::Rect> {
    let add = node_rect(output, new_tab, egui::Rect::EVERYTHING)?;
    let border = add.center().y + TAB_HEIGHT / 2.0;
    output
        .shapes
        .iter()
        .find_map(|clipped| match &clipped.shape {
            egui::Shape::LineSegment { points, .. }
                if points[0].y == points[1].y
                    && (points[0].y - border).abs() <= TAB_BAR_BORDER_PROBE
                    && points[0].x.min(points[1].x) < add.center().x
                    && points[0].x.max(points[1].x) > add.center().x =>
            {
                Some(egui::Rect::from_min_max(
                    egui::pos2(
                        points[0].x.min(points[1].x),
                        points[0].y + TAB_BAR_BORDER_WIDTH / 2.0,
                    ),
                    egui::pos2(points[0].x.max(points[1].x), WINDOW_HEIGHT - STATUS_HEIGHT),
                ))
            }
            _ => None,
        })
}

fn text_rect(output: &egui::FullOutput, text: &str) -> Option<egui::Rect> {
    output
        .shapes
        .iter()
        .find_map(|clipped| match &clipped.shape {
            egui::Shape::Text(shape) if shape.galley.text() == text => {
                Some(shape.galley.rect.translate(shape.pos.to_vec2()))
            }
            _ => None,
        })
}

#[test]
fn 실제_app_바이너리_파일_탭은_원본_editor_pane처럼_안내_두_줄과_외부_열기_버튼을_탭_줄_아래_pane_가로세로_가운데에_8px_간격으로_그린다()
 {
    let mut fixture =
        fixture_with_view_state("--native-inlay-hints", false, |_, _, _| true, None, TEXT);
    let application = fixture.application.as_mut().unwrap();
    let context = &fixture.context;
    context.enable_accesskit();
    quiesce_file_observations(application, context, &fixture.project);
    std::fs::write(&fixture.peek_path, BINARY).unwrap();
    assert!(application.submit(HostCommand::Editor(
        crate::domains::editor::Command::OpenFileTab {
            project: fixture.project.clone(),
            pane: None,
            path: fixture.peek_path.clone(),
            preview: false
        }
    )));
    wait(application, context, "refused", |application| {
        application
            .editor_state
            .refused
            .contains(&fixture.peek_path)
    });
    let message = |key: &str| presentation::message(&application.locale, key, &[]);
    let (cannot_open, detail, open_externally, new_tab) = (
        message("editor.cannotOpen"),
        message("editor.binaryOrTooLarge"),
        message("editor.openExternally"),
        message("tab.newTabMenu"),
    );
    paint(application, context, Vec::new());
    let output = paint(application, context, Vec::new());
    let area = pane(&output, &new_tab).expect("the pane below the tab bar");
    let findings = button_audit::empty_state_findings(&output, area);
    assert!(findings.is_empty(), "{area:?}: {findings:#?}");
    let button = button_audit::buttons(&output, area)
        .into_iter()
        .find(|button| button.label == open_externally)
        .expect("the Open Externally button inside the pane");
    let (Some(title), Some(detail)) = (
        text_rect(&output, &cannot_open),
        text_rect(&output, &detail),
    ) else {
        panic!("the two notice lines are drawn");
    };
    assert!(
        (detail.top() - title.bottom() - STACK_GAP).abs() <= TOLERANCE
            && (button.rect.top() - detail.bottom() - STACK_GAP).abs() <= TOLERANCE,
        "gap-2: {title:?} {detail:?} {:?}",
        button.rect
    );
    let block = title.union(detail).union(button.rect);
    assert!(
        (block.center() - area.center()).length() <= TOLERANCE,
        "{block:?} in {area:?}"
    );
}

fn frame_with(
    application: &mut NativeApplication,
    context: &egui::Context,
    input: egui::RawInput,
) -> egui::FullOutput {
    eframe::App::logic(application, context, &mut eframe::Frame::_new_kittest());
    let mut output = context.run_ui(input, |ui| {
        eframe::App::ui(application, ui, &mut eframe::Frame::_new_kittest())
    });
    output.textures_delta.clear();
    output
}

fn window() -> egui::RawInput {
    egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(
            egui::Pos2::ZERO,
            egui::vec2(WINDOW_WIDTH, WINDOW_HEIGHT),
        )),
        ..Default::default()
    }
}

fn frame_until(
    application: &mut NativeApplication,
    context: &egui::Context,
    phase: &str,
    ready: impl Fn(&NativeApplication, &egui::FullOutput) -> bool,
) -> egui::FullOutput {
    let deadline = Instant::now() + DEADLINE;
    loop {
        let output = frame_with(application, context, window());
        if ready(application, &output) {
            return output;
        }
        assert!(Instant::now() < deadline, "phase={phase}");
        crate::idle_step::idle(context);
    }
}

fn text_in(
    output: &egui::FullOutput,
    text: &str,
    area: egui::Rect,
) -> Option<(egui::Rect, egui::epaint::text::TextFormat, usize)> {
    output
        .shapes
        .iter()
        .find_map(|clipped| match &clipped.shape {
            egui::Shape::Text(shape) if shape.galley.text() == text => {
                let rect = shape.galley.rect.translate(shape.pos.to_vec2());
                area.contains(rect.center()).then(|| {
                    (
                        rect,
                        shape.galley.job.sections[0].format.clone(),
                        shape.galley.rows.len(),
                    )
                })
            }
            _ => None,
        })
}

fn project_file(peek_path: &str, name: &str, contents: &[u8]) -> String {
    let path = std::path::Path::new(peek_path).with_file_name(name);
    std::fs::write(&path, contents).unwrap();
    path.to_str().unwrap().to_owned()
}

fn open_file_tab(application: &mut NativeApplication, project: &ProjectId, path: &str) {
    assert!(application.submit(HostCommand::Editor(
        crate::domains::editor::Command::OpenFileTab {
            project: project.clone(),
            pane: None,
            path: path.to_owned(),
            preview: false
        }
    )));
}

fn new_tab_label(application: &NativeApplication) -> String {
    presentation::message(&application.locale, "tab.newTabMenu", &[])
}

fn centered_text_findings(
    output: &egui::FullOutput,
    area: egui::Rect,
    text: &str,
    font_size: f32,
    line_height: Option<f32>,
) -> Vec<String> {
    let mut findings = button_audit::empty_state_findings(output, area);
    match text_in(output, text, area) {
        Some((rect, format, rows))
            if format.font_id.size == font_size
                && line_height.is_none_or(|line_height| {
                    (rect.height() - line_height * rows as f32).abs() <= TOLERANCE
                }) =>
        {
            if (rect.center() - area.center()).length() > TOLERANCE {
                findings.push(format!("{text} {rect:?} is off the center of {area:?}"));
            }
        }
        line => findings.push(format!("{text} in {area:?}: {line:?}")),
    }
    findings
}

#[test]
fn 실제_app_파일을_적재하는_동안의_탭은_원본_editor_pane처럼_편집기_배경만_두고_spinner를_그리지_않으며_적재가_끝나면_본문을_그린다()
 {
    let mut fixture =
        fixture_with_view_state("--native-inlay-hints", false, |_, _, _| true, None, TEXT);
    let application = fixture.application.as_mut().unwrap();
    let context = &fixture.context;
    context.enable_accesskit();
    quiesce_file_observations(application, context, &fixture.project);
    let path = project_file(&fixture.peek_path, LOADING_FILE, TEXT.as_bytes());
    open_file_tab(application, &fixture.project, &path);
    let output = frame_until(application, context, "loading", |application, _| {
        application.editor_state.loading.contains(&path)
    });
    assert!(!application.files.contains_key(&path));
    let new_tab = new_tab_label(application);
    let area = pane(&output, &new_tab).expect("the pane below the tab bar");
    let drawn = output
        .shapes
        .iter()
        .filter(|clipped| !matches!(clipped.shape, egui::Shape::Rect(_) | egui::Shape::Noop))
        .filter(|clipped| area.contains_rect(clipped.shape.visual_bounding_rect()))
        .map(|clipped| clipped.shape.clone())
        .collect::<Vec<_>>();
    assert!(
        drawn.is_empty(),
        "bg-editor-background only while loading in {area:?}: {drawn:#?}"
    );
    frame_until(application, context, "document", |application, output| {
        application.files.contains_key(&path)
            && pane(output, &new_tab).is_some_and(|area| {
                output.shapes.iter().any(|clipped| {
                    matches!(clipped.shape, egui::Shape::Text(_))
                        && area.contains_rect(clipped.shape.visual_bounding_rect())
                })
            })
    });
}

#[test]
fn 실제_app_새_파일_탭은_적재하는_동안_편집기_배경만_두고_실패하면_파일_탭과_같은_오류_글을_가운데에_그린다()
 {
    let mut fixture =
        fixture_with_view_state("--native-inlay-hints", false, |_, _, _| true, None, TEXT);
    let application = fixture.application.as_mut().unwrap();
    let context = &fixture.context;
    context.enable_accesskit();
    quiesce_file_observations(application, context, &fixture.project);
    let project = fixture.project.clone();
    let pane_id = application.services.state.layouts.read()[&project]
        .focused_pane
        .clone();
    assert!(application.submit(HostCommand::Editor(
        crate::domains::editor::Command::NewUntitled {
            project,
            pane: pane_id,
        }
    )));
    let output = frame_until(
        application,
        context,
        "untitled loading",
        |application, _| !application.editor_state.untitled_loading.is_empty(),
    );
    let tab = application
        .editor_state
        .untitled_loading
        .iter()
        .next()
        .unwrap()
        .clone();
    assert!(!application.untitled.contains_key(&tab));
    let new_tab = new_tab_label(application);
    let area = pane(&output, &new_tab).expect("the pane below the tab bar");
    let drawn = output
        .shapes
        .iter()
        .filter(|clipped| !matches!(clipped.shape, egui::Shape::Rect(_) | egui::Shape::Noop))
        .filter(|clipped| area.contains_rect(clipped.shape.visual_bounding_rect()))
        .map(|clipped| clipped.shape.clone())
        .collect::<Vec<_>>();
    assert!(
        drawn.is_empty(),
        "bg-editor-background only while loading in {area:?}: {drawn:#?}"
    );
    frame_until(
        application,
        context,
        "untitled document",
        |application, _| application.untitled.contains_key(&tab),
    );
    let error = AppError::Internal("synthetic untitled failure".into());
    let message = crate::toast::describe_error(&application.locale, &error);
    application.editor_state.untitled_failed.insert(tab, error);
    paint(application, context, Vec::new());
    let output = frame_until(application, context, "untitled failure", |_, output| {
        pane(output, &new_tab).is_some_and(|area| text_in(output, &message, area).is_some())
    });
    let area = pane(&output, &new_tab).unwrap();
    let findings = centered_text_findings(
        &output,
        area,
        &message,
        ORIGINAL_TEXT_SM,
        Some(ORIGINAL_TEXT_SM_LINE),
    );
    assert!(findings.is_empty(), "{findings:#?}");
    let (_, format, _) = text_in(&output, &message, area).unwrap();
    assert_eq!(format.color, context.global_style().visuals.error_fg_color);
}

#[test]
fn 실제_app_해독할_수_없는_이미지_탭은_원본_image_preview처럼_파일_이름을_pane_가로세로_가운데에_본문_글꼴로_그린다()
 {
    let mut fixture =
        fixture_with_view_state("--native-inlay-hints", false, |_, _, _| true, None, TEXT);
    let application = fixture.application.as_mut().unwrap();
    let context = &fixture.context;
    context.enable_accesskit();
    quiesce_file_observations(application, context, &fixture.project);
    let path = project_file(&fixture.peek_path, BROKEN_IMAGE, BROKEN_IMAGE_BYTES);
    open_file_tab(application, &fixture.project, &path);
    let new_tab = new_tab_label(application);
    let output = frame_until(application, context, "decode failure", |_, output| {
        pane(output, &new_tab).is_some_and(|area| text_in(output, BROKEN_IMAGE, area).is_some())
    });
    let area = pane(&output, &new_tab).unwrap();
    let findings = centered_text_findings(&output, area, BROKEN_IMAGE, ORIGINAL_BODY_TEXT, None);
    assert!(findings.is_empty(), "{findings:#?}");
}

#[test]
fn 실제_app_diff를_읽지_못한_diff_탭은_원본_diff_pane처럼_오류_글을_pane_가로세로_가운데에_text_sm으로_그린다()
 {
    let mut fixture =
        fixture_with_view_state("--native-inlay-hints", false, |_, _, _| true, None, TEXT);
    let application = fixture.application.as_mut().unwrap();
    let context = &fixture.context;
    context.enable_accesskit();
    quiesce_file_observations(application, context, &fixture.project);
    assert!(
        application.submit(HostCommand::Git(crate::domains::git::Command::OpenTab {
            project: fixture.project.clone(),
            kind: TabKind::Diff {
                path: fixture.peek_path.clone(),
                staged: false,
                compare_with: None,
                rev: None,
                parent_rev: None,
                before_path: None,
            },
            title: "peek.rs".into(),
            target: None,
            preview: false,
        }))
    );
    let new_tab = new_tab_label(application);
    let failed = presentation::message(&application.locale, "editor.diffLoadFailed", &[]);
    let output = frame_until(application, context, "diff failure", |_, output| {
        pane(output, &new_tab).is_some_and(|area| text_in(output, &failed, area).is_some())
    });
    let area = pane(&output, &new_tab).unwrap();
    let findings = centered_text_findings(&output, area, &failed, ORIGINAL_TEXT_SM, None);
    assert!(findings.is_empty(), "{findings:#?}");
}

#[test]
fn 실제_app_끌어_놓기_덮개는_원본_drag_drop_overlay처럼_40px_아이콘과_text_sm_글을_12px_띄워_덮개_가로세로_가운데에_쌓는다()
 {
    let mut fixture =
        fixture_with_view_state("--native-inlay-hints", false, |_, _, _| true, None, TEXT);
    let application = fixture.application.as_mut().unwrap();
    let context = &fixture.context;
    context.enable_accesskit();
    let label = presentation::message(&application.locale, "app.dropToOpen", &[]);
    let background = application
        .shell_state
        .file_drop_colors
        .background
        .gamma_multiply(ORIGINAL_DROP_OPACITY);
    let hovering = || egui::RawInput {
        hovered_files: vec![egui::HoveredFile {
            path: Some(std::path::PathBuf::from(&fixture.peek_path)),
            ..Default::default()
        }],
        ..window()
    };
    frame_with(application, context, hovering());
    let output = frame_with(application, context, hovering());
    let overlay = output
        .shapes
        .iter()
        .find_map(|clipped| match &clipped.shape {
            egui::Shape::Rect(shape) if shape.fill == background => Some(shape.rect),
            _ => None,
        })
        .expect("the bg-app-background/85 overlay");
    let icon = button_audit::content(&output, overlay)
        .into_iter()
        .find(|content| {
            content.kind == button_audit::Kind::Icon
                && (content.rect.size() - egui::Vec2::splat(ORIGINAL_DROP_ICON)).length()
                    <= TOLERANCE
        })
        .map(|content| content.rect);
    match (icon, text_in(&output, &label, overlay)) {
        (Some(icon), Some((text, format, rows))) => {
            let block = icon.union(text);
            assert!(
                (block.center() - overlay.center()).length() <= TOLERANCE
                    && (text.top() - icon.bottom() - ORIGINAL_DROP_GAP).abs() <= TOLERANCE
                    && (icon.center().x - overlay.center().x).abs() <= TOLERANCE
                    && (text.center().x - overlay.center().x).abs() <= TOLERANCE
                    && format.font_id.size == ORIGINAL_TEXT_SM
                    && (text.height() - ORIGINAL_TEXT_SM_LINE * rows as f32).abs() <= TOLERANCE,
                "icon {icon:?} text {text:?} {format:?} in {overlay:?}"
            );
        }
        pieces => panic!("the FolderInput icon and the label: {pieces:?}"),
    }
}

#[test]
fn 실제_app_앱_파일을_열지_못한_탭은_원본_app_file_pane처럼_오류_글을_pane_가로세로_가운데에_text_sm_20px_줄로_그린다()
 {
    let mut fixture = RailFixture {
        directory: std::env::temp_dir()
            .join(format!("taide-app-file-failure-{}", ProjectId::new())),
        application: None,
    };
    let data = fixture.directory.join("data");
    let root = fixture.directory.join("project");
    for directory in [&data, &root] {
        std::fs::create_dir_all(directory).unwrap();
    }
    let project = ProjectId::new();
    let state = isolated_state(data);
    insert_project(&state, &project, &root, "alpha", false);
    let target = AppFileTarget::Prompt {
        id: PromptTemplateId::CommitMessageDefault,
    };
    std::fs::create_dir_all(state.paths.prompts_dir().join(format!(
        "{}.json",
        PromptTemplateId::CommitMessageDefault.as_str()
    )))
    .unwrap();
    let tab = Tab {
        id: TabId::new(),
        kind: TabKind::AppFile { target },
        title: "prompt".into(),
        pinned: false,
        preview: false,
        dirty: false,
        view_state: None,
    };
    {
        let mut layouts = state.layouts.write();
        let PaneNode::Leaf { tabs, active, .. } = &mut layouts.get_mut(&project).unwrap().root
        else {
            panic!("default layout is one pane");
        };
        *tabs = vec![tab.clone()];
        *active = Some(tab.id);
    }
    {
        let slot = ShellSlotId::new();
        let mut session = state.session.write();
        session.projects = vec![project_ref(&project, &root, "alpha")];
        session.active_project = Some(project.clone());
        session.shell_slots = Some(ShellSlotTree::Leaf {
            slot_id: slot.clone(),
            project_id: project.clone(),
        });
        session.focused_shell_slot = Some(slot);
    }
    let context = launch(&mut fixture, state);
    let application = fixture.application.as_mut().unwrap();
    let new_tab = new_tab_label(application);
    let failed = presentation::message(&application.locale, "editor.openFailed", &[]);
    let deadline = Instant::now() + DEADLINE;
    let output = loop {
        let output = step(application, &context, Vec::new());
        if pane(&output, &new_tab).is_some_and(|area| text_in(&output, &failed, area).is_some()) {
            break output;
        }
        assert!(Instant::now() < deadline, "app file failure");
        crate::idle_step::idle(&context);
    };
    let area = pane(&output, &new_tab).unwrap();
    let findings = centered_text_findings(
        &output,
        area,
        &failed,
        ORIGINAL_TEXT_SM,
        Some(ORIGINAL_TEXT_SM_LINE),
    );
    assert!(findings.is_empty(), "{findings:#?}");
}
