use std::path::Path;
use std::sync::Arc;
use std::time::{Duration, Instant};

use eframe::egui;
use taide_model::agent::ExternalOpenRequest;
use taide_model::app_event::AppEvent;
use taide_model::ids::ProjectId;
use taide_model::layout::{Tab, TabKind, TabWindowTarget};
use taide_native_editor::document::{DocumentId, Edit, UndoGroup};
use taide_native_editor::store::Transaction;
use taide_native_editor::view::{Selection, SelectionSet, ViewId};
use taide_native_ui::commands::ShellIntent;
use taide_native_ui::toast::Kind;

use super::layout_autosave_tests::{MAIN_FILE, Opened, open_file, open_project};
use super::lifecycle_parity_tests::close_frame;
use super::notifications_tests::{frame, frame_until};
use crate::application::auxiliary_window_tests::install_viewports;
use crate::application::inlay_hints_tests::key;
use crate::application::project_rail_tests::{click_label, node_rect, step};
use crate::application::selection_ranges_tests::run_palette;
use crate::application::{MAX_DOCUMENTS, NativeApplication, presentation};
use crate::host::{HOST_COMMAND_CAPACITY, HostCommand};

const EXIT_ONLY_FLUSH_INTERVAL: Duration = Duration::from_secs(3_600);
const DEADLINE: Duration = Duration::from_secs(10);
const QUIET_FRAMES: usize = 8;
const OUTSIDE_FILE: &str = "outside.txt";
const OUTSIDE_TEXT: &str = "outside\n";
const MAIN_TEXT: &str = "synthetic\n";
const FIRST_FILE: &str = "first.txt";
const SECOND_FILE: &str = "second.txt";
const STYLE_FILE: &str = "style.css";
const STYLE: &str = ".card { color: red; }\n";
const RENAMED_STYLE: &str = ".box { color: red; }\n";
const UNFORMATTED_STYLE: &str = ".card{color:red}\n";
const TYPED: &str = "unsaved ";
const CHANGED_TEXT: &str = "changed by another program\n";
const CHANGED_AT_ONCE: usize = HOST_COMMAND_CAPACITY + HOST_COMMAND_CAPACITY / 2;
const AUTO_SAVE_DELAY_MS: u32 = 1;
const SAVE: &str = "tab.confirmCloseDirtySave";
const DISCARD: &str = "tab.confirmCloseDirtyDiscard";
const CANCEL: &str = "common.cancel";
const COMMAND: egui::Modifiers = egui::Modifiers::MAC_CMD.plus(egui::Modifiers::COMMAND);

fn text(path: &Path) -> String {
    path.to_str().unwrap().to_owned()
}

fn document(application: &NativeApplication, path: &Path) -> DocumentId {
    application.files[path.to_str().unwrap()].id
}

fn body_text(application: &NativeApplication, path: &Path) -> String {
    application
        .store
        .documents()
        .snapshot(document(application, path))
        .unwrap()
        .rope
        .to_string()
}

fn is_unsaved(application: &NativeApplication, path: &Path) -> bool {
    application
        .store
        .documents()
        .snapshot(document(application, path))
        .unwrap()
        .dirty
}

fn file_tab(application: &NativeApplication, project: &ProjectId, path: &Path) -> Option<Tab> {
    let layouts = application.services.state.layouts.read();
    taide_layout::service::all_roots(&layouts[project])
        .flat_map(crate::tabs::tabs_in)
        .find(|tab| matches!(&tab.kind, TabKind::File { path: open } if Path::new(open) == path))
        .cloned()
}

fn error_toasts(application: &NativeApplication) -> Vec<String> {
    application
        .toasts
        .inspection()
        .iter()
        .filter(|toast| toast.kind == Kind::Error)
        .map(|toast| toast.title.clone())
        .collect()
}

fn quiet_frames(application: &mut NativeApplication, context: &egui::Context) {
    for _ in 0..QUIET_FRAMES {
        frame(application, context, true);
        crate::idle_step::idle(context);
    }
}

fn open_outside(application: &mut NativeApplication, context: &egui::Context, path: &Path) {
    open_outside_with(application, context, path, OUTSIDE_TEXT);
}

fn open_outside_with(
    application: &mut NativeApplication,
    context: &egui::Context,
    path: &Path,
    content: &str,
) {
    std::fs::write(path, content).unwrap();
    let request = ExternalOpenRequest {
        path: text(path),
        wait_marker: None,
    };
    crate::external_open::queue(&application.services, request.clone());
    application
        .services
        .events
        .publish(AppEvent::AgentExternalOpen { request });
    frame_until(application, context, true, "outside file", |application| {
        application.files.contains_key(path.to_str().unwrap())
    });
    assert!(application.files[path.to_str().unwrap()].project.is_none());
}

fn preview(
    application: &mut NativeApplication,
    context: &egui::Context,
    project: &ProjectId,
    path: &Path,
) {
    assert!(application.submit(HostCommand::Editor(
        crate::domains::editor::Command::OpenFileTab {
            project: project.clone(),
            pane: None,
            path: text(path),
            preview: true,
        }
    )));
    frame_until(application, context, true, "preview tab", |application| {
        shown_view(application, project, path).is_some()
    });
}

fn shown_view(application: &NativeApplication, project: &ProjectId, path: &Path) -> Option<ViewId> {
    let tab = file_tab(application, project, path)?;
    let file = application.files.get(path.to_str().unwrap())?;
    application
        .store
        .views()
        .for_document(file.id)
        .find(|view| view.key.tab == tab.id)
        .map(|view| view.id)
}

fn focus(
    application: &mut NativeApplication,
    context: &egui::Context,
    project: &ProjectId,
    path: &Path,
) {
    frame_until(application, context, true, "editor body", |application| {
        shown_view(application, project, path)
            .is_some_and(|view| crate::editor_context_menu::body(context, view).is_some())
    });
    let view = shown_view(application, project, path).unwrap();
    let body = crate::editor_context_menu::body(context, view).unwrap();
    context.memory_mut(|memory| memory.request_focus(body));
    step(application, context, Vec::new());
}

fn type_into(
    application: &mut NativeApplication,
    context: &egui::Context,
    project: &ProjectId,
    path: &Path,
) {
    focus(application, context, project, path);
    step(
        application,
        context,
        vec![egui::Event::Text(TYPED.to_owned())],
    );
    assert!(is_unsaved(application, path), "{}", path.display());
}

fn choose(application: &mut NativeApplication, context: &egui::Context, key: &str) {
    let label = presentation::message(&application.locale, key, &[]);
    click_label(application, context, &label, |_| egui::Rect::EVERYTHING);
}

fn is_asking(application: &mut NativeApplication, context: &egui::Context) -> bool {
    let discard = presentation::message(&application.locale, DISCARD, &[]);
    let output = step(application, context, Vec::new());
    node_rect(&output, &discard, egui::Rect::EVERYTHING).is_some()
}

fn until_asked(application: &mut NativeApplication, context: &egui::Context) {
    let deadline = Instant::now() + DEADLINE;
    while !is_asking(application, context) {
        assert!(Instant::now() < deadline, "phase=exit question");
        crate::idle_step::idle(context);
    }
    assert!(application.closing.is_none());
    assert!(!application.is_exit_ready);
}

fn ask_to_exit(application: &mut NativeApplication, context: &egui::Context) {
    close_frame(application, context);
    until_asked(application, context);
}

fn mirrored(application: &NativeApplication, project: &ProjectId, path: &Path) -> Option<String> {
    taide_file::service::list_mirrors(&application.services.state.paths, project)
        .unwrap()
        .into_iter()
        .find(|mirror| Path::new(&mirror.path) == path)
        .map(|mirror| mirror.content)
}

struct Edited {
    opened: Opened,
    main: std::path::PathBuf,
    outside: std::path::PathBuf,
}

fn edit_inside_and_outside(name: &str) -> Edited {
    let mut opened = open_project(name, EXIT_ONLY_FLUSH_INTERVAL);
    opened.context.enable_accesskit();
    let main = opened.root.join(MAIN_FILE);
    let outside = opened.fixture.directory.join(OUTSIDE_FILE);
    let (context, project) = (opened.context.clone(), opened.project.clone());
    let application = opened.fixture.application.as_mut().unwrap();
    open_outside(application, &context, &outside);
    type_into(application, &context, &project, &outside);
    open_file(application, &context, &project, &main);
    type_into(application, &context, &project, &main);
    Edited {
        opened,
        main,
        outside,
    }
}

#[test]
fn 실제_app_직접_종료는_프로젝트_밖_파일이_저장되지_않아도_다른_초안의_마지막_입력을_저장한다() {
    let Edited {
        mut opened,
        main,
        outside,
    } = edit_inside_and_outside("exit-outside-direct");
    let mut application = opened.fixture.application.take().unwrap();
    let services = application.services.clone();

    eframe::App::on_exit(&mut application);

    assert_eq!(
        mirrored(&application, &opened.project, &main).as_deref(),
        Some(format!("{TYPED}{MAIN_TEXT}").as_str())
    );
    assert_eq!(std::fs::read_to_string(&outside).unwrap(), OUTSIDE_TEXT);
    assert!(services.state.is_shutting_down());
    assert_eq!(services.tasks.tracked_count(), 0);
}

#[test]
fn 실제_app_창_닫기는_프로젝트_밖_파일의_저장을_묻고_취소하면_그대로_두며_저장_안_함이면_다른_초안을_저장하고_끝낸다()
 {
    let Edited {
        mut opened,
        main,
        outside,
    } = edit_inside_and_outside("exit-outside-discard");
    let context = opened.context.clone();
    let application = opened.fixture.application.as_mut().unwrap();

    ask_to_exit(application, &context);
    choose(application, &context, CANCEL);
    quiet_frames(application, &context);
    assert!(!is_asking(application, &context));
    assert!(application.closing.is_none());
    assert!(!application.is_exit_ready);
    assert!(is_unsaved(application, &outside));
    assert!(is_unsaved(application, &main));

    ask_to_exit(application, &context);
    choose(application, &context, DISCARD);
    frame_until(application, &context, true, "exit", |application| {
        application.is_exit_ready
    });
    assert_eq!(error_toasts(application), Vec::<String>::new());
    assert_eq!(
        mirrored(application, &opened.project, &main).as_deref(),
        Some(format!("{TYPED}{MAIN_TEXT}").as_str())
    );
    assert_eq!(std::fs::read_to_string(&outside).unwrap(), OUTSIDE_TEXT);
    assert!(
        !file_tab(application, &opened.project, &outside)
            .unwrap()
            .dirty,
        "버린 파일의 탭은 다음 실행에 저장 안 됨 점으로 돌아오지 않습니다"
    );
}

#[test]
fn 실제_app_창_닫기에서_저장을_고르면_프로젝트_밖_파일을_디스크에_쓴_뒤_끝낸다() {
    let Edited {
        mut opened,
        main,
        outside,
    } = edit_inside_and_outside("exit-outside-save");
    let context = opened.context.clone();
    let application = opened.fixture.application.as_mut().unwrap();

    ask_to_exit(application, &context);
    choose(application, &context, SAVE);
    frame_until(application, &context, true, "exit", |application| {
        application.is_exit_ready
    });

    assert_eq!(
        std::fs::read_to_string(&outside).unwrap(),
        format!("{TYPED}{OUTSIDE_TEXT}")
    );
    assert_eq!(std::fs::read_to_string(&main).unwrap(), MAIN_TEXT);
    assert_eq!(
        mirrored(application, &opened.project, &main).as_deref(),
        Some(format!("{TYPED}{MAIN_TEXT}").as_str())
    );
}

#[test]
fn 실제_app_창_닫기의_저장이_실패하면_끝내지_않고_오류를_알린_뒤_다시_묻는다() {
    let Edited {
        mut opened,
        outside,
        ..
    } = edit_inside_and_outside("exit-outside-save-failure");
    let context = opened.context.clone();
    let application = opened.fixture.application.as_mut().unwrap();
    ask_to_exit(application, &context);
    std::fs::remove_file(&outside).unwrap();
    std::fs::create_dir(&outside).unwrap();

    choose(application, &context, SAVE);
    frame_until(application, &context, true, "save failure", |application| {
        !error_toasts(application).is_empty()
    });

    until_asked(application, &context);
    assert!(is_unsaved(application, &outside));
    choose(application, &context, CANCEL);
    quiet_frames(application, &context);
    assert!(!is_asking(application, &context));
    assert!(application.closing.is_none());
    assert!(!application.is_exit_ready);
}

#[test]
fn 실제_app은_다른_저장을_기다리는_동안_온_창_닫기를_버리지_않고_이어서_끝낸다() {
    let mut opened = open_project("exit-deferred", EXIT_ONLY_FLUSH_INTERVAL);
    let context = opened.context.clone();
    let main = opened.root.join(MAIN_FILE);
    let project = opened.project.clone();
    let application = opened.fixture.application.as_mut().unwrap();
    open_file(application, &context, &project, &main);
    let tab = file_tab(application, &project, &main).unwrap().id;
    application.editor_state.saving_untitled = Some(tab);

    close_frame(application, &context);
    quiet_frames(application, &context);
    assert!(application.closing.is_none());
    assert!(!application.is_exit_ready);

    application.editor_state.saving_untitled = None;
    frame_until(application, &context, true, "exit", |application| {
        application.is_exit_ready
    });
}

fn hold_saves(application: &NativeApplication) -> impl Drop + use<> {
    let state = application.services.state.clone();
    application
        .runtime
        .handle()
        .clone()
        .block_on(state.begin_owned_mutation())
}

fn assert_waits_without_asking(application: &mut NativeApplication, context: &egui::Context) {
    quiet_frames(application, context);
    assert!(!is_asking(application, context));
    assert!(!application.is_close_question_open());
    assert!(application.closing.is_none());
    assert!(!application.is_exit_ready);
}

#[test]
fn 실제_app은_저장을_쓰는_중에_온_창_닫기를_묻지_않고_저장이_끝난_뒤_끝낸다() {
    for is_outside in [false, true] {
        let mut opened = open_project("exit-while-saving", EXIT_ONLY_FLUSH_INTERVAL);
        opened.context.enable_accesskit();
        let (context, project) = (opened.context.clone(), opened.project.clone());
        let main = opened.root.join(MAIN_FILE);
        let outside = opened.fixture.directory.join(OUTSIDE_FILE);
        let application = opened.fixture.application.as_mut().unwrap();
        let (path, saved) = if is_outside {
            open_outside(application, &context, &outside);
            (&outside, format!("{TYPED}{OUTSIDE_TEXT}"))
        } else {
            open_file(application, &context, &project, &main);
            (&main, format!("{TYPED}{MAIN_TEXT}"))
        };
        type_into(application, &context, &project, path);
        let writing = hold_saves(application);
        step(application, &context, key(egui::Key::S, COMMAND));
        assert!(application.is_document_saving(document(application, path)));

        close_frame(application, &context);
        assert_waits_without_asking(application, &context);

        drop(writing);
        frame_until(application, &context, true, "exit", |application| {
            application.is_exit_ready
        });
        assert_eq!(std::fs::read_to_string(path).unwrap(), saved);
        assert_eq!(mirrored(application, &project, path), None);
        assert_eq!(error_toasts(application), Vec::<String>::new());
    }
}

#[test]
fn 실제_app은_밖_파일의_형식을_맞춰_저장하는_중에_온_창_닫기를_묻지_않고_저장이_끝난_뒤_끝낸다() {
    let mut opened = open_project("exit-while-formatting", EXIT_ONLY_FLUSH_INTERVAL);
    opened.context.enable_accesskit();
    let (context, project) = (opened.context.clone(), opened.project.clone());
    let style = opened.fixture.directory.join(STYLE_FILE);
    let application = opened.fixture.application.as_mut().unwrap();
    open_outside_with(application, &context, &style, UNFORMATTED_STYLE);
    type_into(application, &context, &project, &style);
    application.services.state.settings.write().format_on_save = true;
    let edited = body_text(application, &style);
    let writing = hold_saves(application);
    step(application, &context, key(egui::Key::S, COMMAND));
    let saved = document(application, &style);
    assert!(
        application
            .editor_state
            .pending_format_saves
            .contains_key(&saved)
    );

    close_frame(application, &context);
    frame_until(application, &context, true, "formatted", |application| {
        application.editor_state.pending_format_saves.is_empty()
    });
    assert!(application.is_document_saving(saved));
    assert_waits_without_asking(application, &context);

    drop(writing);
    frame_until(application, &context, true, "exit", |application| {
        application.is_exit_ready
    });
    let written = std::fs::read_to_string(&style).unwrap();
    assert_ne!(written, edited);
    assert_eq!(written, body_text(application, &style));
}

#[test]
fn 실제_app은_새_파일을_형식_맞춰_저장하다_실패해도_다시_저장하거나_초안을_남기고_끝낸다() {
    for is_retried in [true, false] {
        let mut opened = open_project("exit-untitled-save-failure", EXIT_ONLY_FLUSH_INTERVAL);
        let (context, project) = (opened.context.clone(), opened.project.clone());
        let taken = opened.root.join(STYLE_FILE);
        std::fs::create_dir(&taken).unwrap();
        let application = opened.fixture.application.as_mut().unwrap();
        let pane = application.services.state.layouts.read()[&project]
            .focused_pane
            .clone();
        let (tab, untitled, _) = crate::application::json_tests::new_untitled(
            application,
            &context,
            &project,
            &pane,
            UNFORMATTED_STYLE,
            "css",
        );
        application.services.state.settings.write().format_on_save = true;
        application.editor_state.save_picker = Arc::new(move |_, _| Some(taken.clone()));
        application.save_untitled(&tab, &eframe::Frame::_new_kittest());
        assert!(application.is_document_saving(untitled));
        frame_until(application, &context, true, "save failure", |application| {
            !error_toasts(application).is_empty()
        });
        assert!(application.editor_state.saving_untitled.is_none());

        if is_retried {
            let free = opened.root.join("free.css");
            let destination = free.clone();
            application.editor_state.save_picker = Arc::new(move |_, _| Some(destination.clone()));
            application.save_untitled(&tab, &eframe::Frame::_new_kittest());
            frame_until(application, &context, true, "saved", |application| {
                !application.untitled.contains_key(&tab)
            });
            assert!(free.is_file());
        }
        close_frame(application, &context);
        frame_until(application, &context, true, "exit", |application| {
            application.is_exit_ready
        });
        let drafts =
            taide_file::service::list_untitled_mirrors(&application.services.state.paths, &project)
                .unwrap();
        assert_eq!(drafts.is_empty(), is_retried);
    }
}

#[test]
fn 실제_app은_종료를_묻는_동안_다른_길로_저장이_끝나면_멈추지_않고_이어서_끝낸다() {
    let mut opened = open_project("exit-saved-while-asking", EXIT_ONLY_FLUSH_INTERVAL);
    opened.context.enable_accesskit();
    let (context, project) = (opened.context.clone(), opened.project.clone());
    let outside = opened.fixture.directory.join(OUTSIDE_FILE);
    let application = opened.fixture.application.as_mut().unwrap();
    open_outside(application, &context, &outside);
    type_into(application, &context, &project, &outside);
    ask_to_exit(application, &context);

    application
        .services
        .events
        .publish(AppEvent::IdeSaveRequested {
            request_id: "synthetic-save".into(),
            project_id: project,
            path: text(&outside),
        });
    frame_until(application, &context, true, "exit", |application| {
        application.is_exit_ready
    });
    assert_eq!(
        std::fs::read_to_string(&outside).unwrap(),
        format!("{TYPED}{OUTSIDE_TEXT}")
    );
}

#[test]
fn 실제_app은_종료하며_버린_밖_파일을_예약된_자동_저장으로_쓰지_않는다() {
    let Edited {
        mut opened,
        outside,
        ..
    } = edit_inside_and_outside("exit-discard-auto-save");
    let context = opened.context.clone();
    let application = opened.fixture.application.as_mut().unwrap();
    ask_to_exit(application, &context);
    application
        .services
        .state
        .settings
        .write()
        .auto_save_delay_ms = AUTO_SAVE_DELAY_MS;
    let discarded = application
        .store
        .documents()
        .snapshot(document(application, &outside))
        .unwrap();
    application.editor_state.persistence.changed(
        discarded.id,
        discarded.revision,
        Instant::now(),
        false,
        Duration::from_millis(u64::from(AUTO_SAVE_DELAY_MS)),
    );
    quiet_frames(application, &context);
    assert_eq!(std::fs::read_to_string(&outside).unwrap(), OUTSIDE_TEXT);

    choose(application, &context, DISCARD);
    frame_until(application, &context, true, "exit", |application| {
        application.is_exit_ready
    });
    assert_eq!(std::fs::read_to_string(&outside).unwrap(), OUTSIDE_TEXT);
}

#[test]
fn 실제_app은_탭_닫기를_묻는_중에_온_창_닫기를_초안을_남기고_끝낸다() {
    let mut opened = open_project("exit-over-tab-question", EXIT_ONLY_FLUSH_INTERVAL);
    opened.context.enable_accesskit();
    let context = opened.context.clone();
    let main = opened.root.join(MAIN_FILE);
    let project = opened.project.clone();
    let application = opened.fixture.application.as_mut().unwrap();
    open_file(application, &context, &project, &main);
    type_into(application, &context, &project, &main);
    let tab = file_tab(application, &project, &main).unwrap().id;
    application.request_tab_close(tab);
    quiet_frames(application, &context);
    assert!(application.editor_state.pending_tab_close.is_some());

    close_frame(application, &context);
    frame_until(application, &context, true, "exit", |application| {
        application.is_exit_ready
    });

    assert!(file_tab(application, &project, &main).is_some());
    assert_eq!(
        mirrored(application, &project, &main).as_deref(),
        Some(format!("{TYPED}{MAIN_TEXT}").as_str())
    );
}

#[test]
fn 실제_app_보조_창을_닫아도_프로젝트_밖_파일의_저장_안_됨이_메인_창에_남고_앱을_닫을_때_묻는다() {
    let mut opened = open_project("exit-outside-auxiliary", EXIT_ONLY_FLUSH_INTERVAL);
    opened.context.enable_accesskit();
    let outside = opened.fixture.directory.join(OUTSIDE_FILE);
    let (context, project) = (opened.context.clone(), opened.project.clone());
    let viewports = install_viewports(&context);
    let application = opened.fixture.application.as_mut().unwrap();
    open_outside(application, &context, &outside);
    type_into(application, &context, &project, &outside);
    let tab = file_tab(application, &project, &outside).unwrap().id;
    let snapshot = application.controller.snapshot();
    application.apply_shell_intent(
        ShellIntent::MoveTabToWindow {
            tab,
            target: TabWindowTarget::NewAuxiliary,
        },
        &eframe::Frame::_new_kittest(),
        &snapshot,
    );
    let auxiliary = |application: &NativeApplication| {
        application
            .shell_state
            .auxiliary_windows
            .windows()
            .first()
            .map(|window| window.viewport)
    };
    frame_until(
        application,
        &context,
        true,
        "auxiliary window",
        |application| {
            auxiliary(application)
                .is_some_and(|viewport| viewports.borrow().outputs.contains_key(&viewport))
        },
    );

    let viewport = auxiliary(application).unwrap();
    viewports.borrow_mut().close.insert(viewport);
    frame_until(application, &context, true, "tab return", |application| {
        auxiliary(application).is_none()
            && application.services.state.layouts.read()[&project]
                .auxiliary_windows
                .is_empty()
    });
    frame_until(application, &context, true, "unsaved tab", |application| {
        file_tab(application, &project, &outside).is_some_and(|tab| tab.dirty)
    });
    assert!(application.closing.is_none());

    ask_to_exit(application, &context);
    choose(application, &context, CANCEL);
    quiet_frames(application, &context);
    assert!(is_unsaved(application, &outside));
}

fn open_previews(name: &str) -> (Opened, std::path::PathBuf, std::path::PathBuf) {
    let opened = open_project(name, EXIT_ONLY_FLUSH_INTERVAL);
    opened.context.enable_accesskit();
    let first = opened.root.join(FIRST_FILE);
    let second = opened.root.join(SECOND_FILE);
    for path in [&first, &second] {
        std::fs::write(path, MAIN_TEXT).unwrap();
    }
    (opened, first, second)
}

fn close_shown_tab(
    application: &mut NativeApplication,
    context: &egui::Context,
    project: &ProjectId,
    path: &Path,
) {
    focus(application, context, project, path);
    step(application, context, key(egui::Key::W, COMMAND));
}

#[test]
fn 실제_app은_미리보기로_갔다가_돌아온_파일을_닫을_때_오류_없이_문서를_놓는다() {
    let (mut opened, first, second) = open_previews("preview-return-close");
    let (context, project) = (opened.context.clone(), opened.project.clone());
    let application = opened.fixture.application.as_mut().unwrap();
    preview(application, &context, &project, &first);
    preview(application, &context, &project, &second);
    assert!(file_tab(application, &project, &first).is_none());
    frame_until(
        application,
        &context,
        true,
        "replaced view",
        |application| {
            application
                .store
                .views()
                .for_document(document(application, &first))
                .next()
                .is_none()
        },
    );
    preview(application, &context, &project, &first);

    close_shown_tab(application, &context, &project, &first);
    frame_until(application, &context, true, "tab closed", |application| {
        file_tab(application, &project, &first).is_none()
    });
    quiet_frames(application, &context);

    assert_eq!(error_toasts(application), Vec::<String>::new());
    assert!(!application.files.contains_key(first.to_str().unwrap()));
    assert!(
        application
            .failure_log
            .logged
            .iter()
            .all(|message| !message.contains("release")),
        "{:?}",
        application.failure_log.logged
    );
}

#[test]
fn 실제_app은_미리보기로_돌아온_파일에서_버린_내용을_다시_열어도_보이지_않는다() {
    let (mut opened, first, second) = open_previews("preview-return-discard");
    let (context, project) = (opened.context.clone(), opened.project.clone());
    let application = opened.fixture.application.as_mut().unwrap();
    preview(application, &context, &project, &first);
    preview(application, &context, &project, &second);
    preview(application, &context, &project, &first);
    type_into(application, &context, &project, &first);
    frame_until(application, &context, true, "unsaved tab", |application| {
        file_tab(application, &project, &first).is_some_and(|tab| tab.dirty && !tab.preview)
    });

    close_shown_tab(application, &context, &project, &first);
    frame_until(
        application,
        &context,
        true,
        "close question",
        |application| application.editor_state.pending_tab_close.is_some(),
    );
    quiet_frames(application, &context);
    choose(application, &context, DISCARD);
    frame_until(application, &context, true, "tab closed", |application| {
        file_tab(application, &project, &first).is_none()
            && application.editor_state.pending_tab_close.is_none()
    });
    quiet_frames(application, &context);
    assert_eq!(error_toasts(application), Vec::<String>::new());

    preview(application, &context, &project, &first);
    assert_eq!(body_text(application, &first), MAIN_TEXT);
    assert!(!is_unsaved(application, &first));
}

fn rename_style(
    application: &mut NativeApplication,
    context: &egui::Context,
    project: &ProjectId,
    style: &Path,
) {
    preview(application, context, project, style);
    focus(application, context, project, style);
    let view = shown_view(application, project, style).unwrap();
    let caret = STYLE.find("card").unwrap() + 1;
    let current = application.store.views().get(view).unwrap().clone();
    application
        .store
        .set_view_state(
            view,
            SelectionSet {
                primary: 0,
                selections: vec![Selection {
                    anchor: caret,
                    head: caret,
                }],
            },
            current.scroll,
            current.folds,
        )
        .unwrap();
    step(
        application,
        context,
        key(egui::Key::F2, egui::Modifiers::NONE),
    );
    frame_until(
        application,
        context,
        true,
        "rename prepared",
        |application| {
            application
                .editor_state
                .editor_rename
                .state
                .prepared()
                .is_some()
        },
    );
    step(application, context, Vec::new());
    let mut events = vec![egui::Event::Text(".box".into())];
    events.extend(key(egui::Key::Enter, egui::Modifiers::NONE));
    step(application, context, events);
    frame_until(application, context, true, "renamed", |application| {
        body_text(application, style) == RENAMED_STYLE
    });
}

#[test]
fn 실제_app의_내장_이름_바꾸기는_미리보기_탭을_저장_안_됨으로_바꿔_다음_파일에_밀리지_않고_초안을_남긴다()
 {
    let (mut opened, first, _) = open_previews("builtin-rename-dirty");
    let style = opened.root.join(STYLE_FILE);
    std::fs::write(&style, STYLE).unwrap();
    let (context, project) = (opened.context.clone(), opened.project.clone());
    let application = opened.fixture.application.as_mut().unwrap();
    rename_style(application, &context, &project, &style);

    frame_until(application, &context, true, "unsaved tab", |application| {
        file_tab(application, &project, &style).is_some_and(|tab| tab.dirty && !tab.preview)
    });
    preview(application, &context, &project, &first);
    assert!(file_tab(application, &project, &style).is_some());
    frame_until(application, &context, true, "draft", |application| {
        mirrored(application, &project, &style).as_deref() == Some(RENAMED_STYLE)
    });
    assert_eq!(std::fs::read_to_string(&style).unwrap(), STYLE);
}

#[test]
fn 실제_app의_내장_이름_바꾸기는_입력과_같이_자동_저장을_예약한다() {
    let (mut opened, _, _) = open_previews("builtin-rename-auto-save");
    let style = opened.root.join(STYLE_FILE);
    std::fs::write(&style, STYLE).unwrap();
    let (context, project) = (opened.context.clone(), opened.project.clone());
    let application = opened.fixture.application.as_mut().unwrap();
    application
        .services
        .state
        .settings
        .write()
        .auto_save_delay_ms = AUTO_SAVE_DELAY_MS;
    rename_style(application, &context, &project, &style);

    frame_until(application, &context, true, "auto save", |_| {
        std::fs::read_to_string(&style).unwrap() == RENAMED_STYLE
    });
    frame_until(application, &context, true, "saved tab", |application| {
        file_tab(application, &project, &style).is_some_and(|tab| !tab.dirty)
            && !is_unsaved(application, &style)
    });
}

#[test]
fn 실제_app의_문서_포맷은_예약된_자동_저장을_취소하지_않는다() {
    let (mut opened, _, _) = open_previews("format-auto-save");
    let style = opened.root.join(STYLE_FILE);
    std::fs::write(&style, UNFORMATTED_STYLE).unwrap();
    let (context, project) = (opened.context.clone(), opened.project.clone());
    let application = opened.fixture.application.as_mut().unwrap();
    preview(application, &context, &project, &style);
    focus(application, &context, &project, &style);
    application
        .services
        .state
        .settings
        .write()
        .auto_save_delay_ms = AUTO_SAVE_DELAY_MS;
    run_palette(application, &context, "monaco.editor.action.formatDocument");
    frame_until(application, &context, true, "formatted", |application| {
        body_text(application, &style) != UNFORMATTED_STYLE
    });

    frame_until(application, &context, true, "auto save", |application| {
        std::fs::read_to_string(&style).unwrap() == body_text(application, &style)
    });
}

fn retain_file(application: &mut NativeApplication, project: &ProjectId, path: &Path) {
    std::fs::write(path, MAIN_TEXT).unwrap();
    let id = application
        .store
        .open_file(
            path.to_owned(),
            taide_file::service::open_file(path, &[], false).unwrap(),
        )
        .unwrap();
    application.files.insert(
        text(path),
        crate::application::FileDocument {
            id,
            project: Some(project.clone()),
        },
    );
}

#[test]
fn 실제_app은_열린_파일이_한꺼번에_많이_바뀌어도_오류_없이_모두_다시_읽는다() {
    let (mut opened, first, _) = open_previews("changed-at-once");
    let (context, project) = (opened.context.clone(), opened.project.clone());
    let paths: Vec<_> = (0..CHANGED_AT_ONCE)
        .map(|index| opened.root.join(format!("changed-{index}.txt")))
        .collect();
    let application = opened.fixture.application.as_mut().unwrap();
    preview(application, &context, &project, &first);
    for path in &paths {
        retain_file(application, &project, path);
        std::fs::write(path, CHANGED_TEXT).unwrap();
    }
    application.queue_project_observations(&project);

    frame_until(application, &context, true, "all reread", |application| {
        paths
            .iter()
            .all(|path| body_text(application, path) == CHANGED_TEXT)
    });
    assert_eq!(error_toasts(application), Vec::<String>::new());
}

#[test]
fn 실제_app은_미리_본_파일이_문서_한도를_채워도_새_파일을_열고_저장하지_않은_문서는_놓지_않는다() {
    let (mut opened, first, second) = open_previews("retained-documents");
    let (context, project) = (opened.context.clone(), opened.project.clone());
    let application = opened.fixture.application.as_mut().unwrap();
    preview(application, &context, &project, &first);
    type_into(application, &context, &project, &first);
    let hidden = opened.root.join("hidden.txt");
    for index in application.store.documents().len()..MAX_DOCUMENTS {
        let path = if index + 1 == MAX_DOCUMENTS {
            hidden.clone()
        } else {
            opened.root.join(format!("retired-{index}.txt"))
        };
        retain_file(application, &project, &path);
    }
    let hidden_document = application
        .store
        .documents()
        .snapshot(document(application, &hidden))
        .unwrap();
    application
        .store
        .apply(
            hidden_document.id,
            Transaction {
                revision: hidden_document.revision,
                edits: vec![Edit {
                    bytes: 0..0,
                    text: TYPED.into(),
                }],
                group: UndoGroup(hidden_document.revision),
                origin: None,
                selection_after: None,
            },
        )
        .unwrap();
    assert_eq!(application.store.documents().len(), MAX_DOCUMENTS);

    preview(application, &context, &project, &second);

    assert_eq!(error_toasts(application), Vec::<String>::new());
    assert_eq!(body_text(application, &second), MAIN_TEXT);
    assert!(is_unsaved(application, &first));
    assert_eq!(
        body_text(application, &hidden),
        format!("{TYPED}{MAIN_TEXT}")
    );
    assert!(
        application.files.values().all(|file| application
            .store
            .documents()
            .snapshot(file.id)
            .is_ok())
    );
}

const SAVE_FAILED_TEXT: &str = "disk is a directory";
const LONG_FILE_LINES: usize = 120;
const INSERTED_LINES: usize = 20;
const CARET_LINE: usize = 60;
const CARET_COLUMN: usize = 3;
const BYTE_ORDER_MARK: &str = "\u{feff}";

fn numbered(prefix: &str, count: usize) -> String {
    (1..=count)
        .map(|line| format!("{prefix} {line} text\n"))
        .collect()
}

fn shown_state(
    application: &NativeApplication,
    project: &ProjectId,
    path: &Path,
) -> taide_native_editor::view::ViewState {
    let view = shown_view(application, project, path).unwrap();
    application.store.views().get(view).unwrap().clone()
}

#[test]
fn 실제_app은_바깥에서_바뀐_파일을_다시_읽어도_커서와_스크롤을_같은_줄과_열에_둔다() {
    let (mut opened, first, _) = open_previews("reload-caret");
    let original = numbered("line", LONG_FILE_LINES);
    std::fs::write(&first, &original).unwrap();
    let (context, project) = (opened.context.clone(), opened.project.clone());
    let application = opened.fixture.application.as_mut().unwrap();
    open_file(application, &context, &project, &first);
    focus(application, &context, &project, &first);
    let view = shown_view(application, &project, &first).unwrap();
    let rope = application
        .store
        .documents()
        .snapshot(document(application, &first))
        .unwrap()
        .rope;
    let caret = rope.line_to_byte(CARET_LINE) + CARET_COLUMN;
    let current = application.store.views().get(view).unwrap().clone();
    application
        .store
        .set_view_state(
            view,
            SelectionSet {
                primary: 0,
                selections: vec![Selection {
                    anchor: caret,
                    head: caret,
                }],
            },
            current.scroll,
            current.folds,
        )
        .unwrap();
    application
        .store
        .request_selection_reveal(view, caret..caret, true)
        .unwrap();
    quiet_frames(application, &context);
    let scroll = shown_state(application, &project, &first).scroll;
    assert!(scroll.y > 0.0);

    let changed = format!("{}{original}", numbered("inserted", INSERTED_LINES));
    std::fs::write(&first, &changed).unwrap();
    frame_until(application, &context, true, "reloaded", |application| {
        body_text(application, &first) == changed
    });
    quiet_frames(application, &context);
    let kept = shown_state(application, &project, &first);
    let rope = application
        .store
        .documents()
        .snapshot(document(application, &first))
        .unwrap()
        .rope;
    let expected = rope.line_to_byte(CARET_LINE) + CARET_COLUMN;
    assert_eq!(
        kept.selection.selections,
        vec![Selection {
            anchor: expected,
            head: expected,
        }]
    );
    assert_eq!(kept.scroll, scroll);

    step(
        application,
        &context,
        vec![egui::Event::Text("@".to_owned())],
    );
    let line = body_text(application, &first)
        .lines()
        .nth(CARET_LINE)
        .unwrap()
        .to_owned();
    assert_eq!(line.find('@'), Some(CARET_COLUMN), "{line}");
}

#[test]
fn 실제_app은_bom을_본문에_보이지_않고_저장과_초안의_맨_앞에_되돌려_둔다() {
    for line_ending in ["\n", "\r\n"] {
        let (mut opened, first, _) = open_previews("byte-order-mark");
        let body = format!("# title{line_ending}text{line_ending}");
        std::fs::write(&first, format!("{BYTE_ORDER_MARK}{body}")).unwrap();
        let (context, project) = (opened.context.clone(), opened.project.clone());
        let application = opened.fixture.application.as_mut().unwrap();
        open_file(application, &context, &project, &first);
        assert_eq!(body_text(application, &first), body);
        assert!(!is_unsaved(application, &first));

        type_into(application, &context, &project, &first);
        let edited = format!("{BYTE_ORDER_MARK}{TYPED}{body}");
        frame_until(application, &context, true, "draft", |application| {
            mirrored(application, &project, &first).as_deref() == Some(edited.as_str())
        });
        step(application, &context, key(egui::Key::S, COMMAND));
        frame_until(application, &context, true, "saved", |application| {
            !is_unsaved(application, &first)
        });
        quiet_frames(application, &context);
        assert_eq!(std::fs::read_to_string(&first).unwrap(), edited);
        assert_eq!(
            body_text(application, &first),
            format!("{TYPED}{body}"),
            "저장한 뒤 다시 읽은 본문에도 BOM이 들어오지 않습니다"
        );
        assert_eq!(error_toasts(application), Vec::<String>::new());
    }
}

#[test]
fn 실제_app의_검색은_bom이_있는_파일의_첫_줄을_줄_머리로_찾아_본문의_같은_자리를_연다() {
    let (mut opened, first, _) = open_previews("byte-order-mark-search");
    std::fs::write(
        &first,
        format!("{BYTE_ORDER_MARK}needle first\nneedle second\n"),
    )
    .unwrap();
    let (context, project) = (opened.context.clone(), opened.project.clone());
    let application = opened.fixture.application.as_mut().unwrap();
    application.services.state.settings.write().search_on_type = false;
    step(
        application,
        &context,
        key(egui::Key::F, COMMAND.plus(egui::Modifiers::SHIFT)),
    );
    frame_until(application, &context, true, "search input", |_| {
        context.text_edit_focused()
    });
    let query = context.memory(|memory| memory.focused()).unwrap();
    choose(application, &context, "search.regex");
    context.memory_mut(|memory| memory.request_focus(query));
    step(
        application,
        &context,
        vec![egui::Event::Text("^needle".into())],
    );
    step(
        application,
        &context,
        key(egui::Key::Enter, egui::Modifiers::NONE),
    );
    let row = "1 needle first";
    let deadline = Instant::now() + DEADLINE;
    while node_rect(
        &step(application, &context, Vec::new()),
        row,
        egui::Rect::EVERYTHING,
    )
    .is_none()
    {
        assert!(Instant::now() < deadline, "phase=search result");
        crate::idle_step::idle(&context);
    }
    click_label(application, &context, row, |_| egui::Rect::EVERYTHING);
    frame_until(application, &context, true, "opened match", |application| {
        shown_view(application, &project, &first).is_some()
    });
    quiet_frames(application, &context);
    let selection = shown_state(application, &project, &first).selection;
    assert_eq!(selection.selections[selection.primary].head, 0);
}

fn paints_breadcrumbs(application: &mut NativeApplication, context: &egui::Context) -> bool {
    let title = presentation::message(&application.locale, "breadcrumbs.title", &[]);
    let output = step(application, context, Vec::new());
    node_rect(&output, &title, egui::Rect::EVERYTHING).is_some()
}

#[test]
fn 실제_app은_파일_탭에만_경로_줄을_그리고_새_파일과_설정_파일_탭에는_자리도_잡지_않는다() {
    let (mut opened, first, _) = open_previews("breadcrumb-kinds");
    let (context, project) = (opened.context.clone(), opened.project.clone());
    let application = opened.fixture.application.as_mut().unwrap();
    open_file(application, &context, &project, &first);
    focus(application, &context, &project, &first);
    assert!(paints_breadcrumbs(application, &context));

    step(application, &context, key(egui::Key::N, COMMAND));
    frame_until(application, &context, true, "untitled", |application| {
        !application.untitled.is_empty()
    });
    quiet_frames(application, &context);
    assert!(!paints_breadcrumbs(application, &context));

    let pane = application.services.state.layouts.read()[&project]
        .focused_pane
        .clone();
    let target = taide_model::app::AppFileTarget::Settings;
    assert!(application.submit(HostCommand::Settings(
        crate::domains::settings::Command::OpenAppFile {
            project,
            pane,
            target,
            title: "settings.json".into(),
        }
    )));
    frame_until(application, &context, true, "app file", |application| {
        application
            .store
            .documents()
            .find(&taide_native_editor::document::DocumentKey::AppFile(target))
            .is_some_and(|document| {
                application
                    .store
                    .views()
                    .for_document(document)
                    .any(|view| crate::editor_context_menu::body(&context, view.id).is_some())
            })
    });
    quiet_frames(application, &context);
    assert!(!paints_breadcrumbs(application, &context));
}

#[test]
fn 실제_app은_저장하지_않은_파일을_다른_칸에_더_열면_새_탭에도_저장_안_됨을_표시한다() {
    let (mut opened, first, second) = open_previews("dirty-second-pane");
    let (context, project) = (opened.context.clone(), opened.project.clone());
    let application = opened.fixture.application.as_mut().unwrap();
    open_file(application, &context, &project, &first);
    type_into(application, &context, &project, &first);
    frame_until(application, &context, true, "unsaved tab", |application| {
        file_tab(application, &project, &first).is_some_and(|tab| tab.dirty)
    });
    let first_pane = application.services.state.layouts.read()[&project]
        .focused_pane
        .clone();
    assert!(application.submit(HostCommand::Editor(
        crate::domains::editor::Command::OpenFileToSide(
            taide_model::layout::OpenTabInSplitRequest {
                project_id: project.clone(),
                target_pane: first_pane.clone(),
                edge: taide_model::layout::DropEdge::Right,
                kind: TabKind::File {
                    path: text(&second),
                },
                title: SECOND_FILE.into(),
                preview: false,
            }
        )
    )));
    frame_until(application, &context, true, "other pane", |application| {
        shown_view(application, &project, &second).is_some()
    });
    let pane = application.services.state.layouts.read()[&project]
        .focused_pane
        .clone();
    assert_ne!(pane, first_pane);
    assert!(application.submit(HostCommand::Editor(
        crate::domains::editor::Command::OpenFileTab {
            project: project.clone(),
            pane: Some(pane),
            path: text(&first),
            preview: true,
        }
    )));
    let dirty_tabs = |application: &NativeApplication| {
        let layouts = application.services.state.layouts.read();
        taide_layout::service::all_roots(&layouts[&project])
            .flat_map(crate::tabs::tabs_in)
            .filter(|tab| matches!(&tab.kind, TabKind::File { path } if Path::new(path) == first))
            .map(|tab| tab.dirty)
            .collect::<Vec<_>>()
    };
    frame_until(application, &context, true, "second tab", |application| {
        dirty_tabs(application).len() == 2
    });
    frame_until(application, &context, true, "both unsaved", |application| {
        dirty_tabs(application) == [true, true]
    });

    step(application, &context, key(egui::Key::S, COMMAND));
    frame_until(application, &context, true, "both saved", |application| {
        dirty_tabs(application) == [false, false]
    });
}

#[test]
fn 실제_app은_탭을_닫으며_저장이_실패하면_질문을_닫고_탭과_변경을_남긴_채_알린다() {
    let mut opened = open_project("close-save-failure", EXIT_ONLY_FLUSH_INTERVAL);
    opened.context.enable_accesskit();
    let outside = opened.fixture.directory.join(OUTSIDE_FILE);
    let (context, project) = (opened.context.clone(), opened.project.clone());
    let application = opened.fixture.application.as_mut().unwrap();
    open_outside(application, &context, &outside);
    type_into(application, &context, &project, &outside);
    step(application, &context, key(egui::Key::W, COMMAND));
    until_asked(application, &context);
    std::fs::remove_file(&outside).unwrap();
    std::fs::create_dir(&outside).unwrap();
    std::fs::write(outside.join(SAVE_FAILED_TEXT), "").unwrap();

    choose(application, &context, SAVE);
    frame_until(application, &context, true, "save failure", |application| {
        !error_toasts(application).is_empty()
    });
    quiet_frames(application, &context);
    assert!(!is_asking(application, &context));
    assert!(application.editor_state.pending_tab_close.is_none());
    assert!(file_tab(application, &project, &outside).is_some());
    assert_eq!(
        body_text(application, &outside),
        format!("{TYPED}{OUTSIDE_TEXT}")
    );
    assert!(is_unsaved(application, &outside));
}

const WRAPPED_LINE_CHARACTERS: usize = 2_000;

fn first_shown_line(application: &NativeApplication, path: &Path, view: ViewId) -> (usize, f32) {
    let rope = application
        .store
        .documents()
        .snapshot(document(application, path))
        .unwrap()
        .rope;
    let (byte, delta) = application
        .editor_state
        .surface
        .links
        .geometry(view)
        .unwrap()
        .scroll_anchor()
        .unwrap();
    (rope.byte_to_line(byte), delta)
}

#[test]
fn 실제_app은_바깥에서_위쪽_줄이_길게_바뀌어도_보던_첫_줄을_그대로_둔다() {
    let (mut opened, first, _) = open_previews("reload-wrapped-scroll");
    let original = numbered("line", LONG_FILE_LINES);
    std::fs::write(&first, &original).unwrap();
    let (context, project) = (opened.context.clone(), opened.project.clone());
    let application = opened.fixture.application.as_mut().unwrap();
    application.services.state.settings.write().editor_word_wrap = true;
    open_file(application, &context, &project, &first);
    focus(application, &context, &project, &first);
    let view = shown_view(application, &project, &first).unwrap();
    let caret = original
        .match_indices('\n')
        .nth(CARET_LINE)
        .map(|(byte, _)| byte + 1)
        .unwrap();
    application
        .store
        .request_selection_reveal(view, caret..caret, true)
        .unwrap();
    quiet_frames(application, &context);
    let shown = first_shown_line(application, &first, view);
    assert!(shown.0 > 0);

    let changed = original.replacen("line 1 ", &"x".repeat(WRAPPED_LINE_CHARACTERS), 1);
    std::fs::write(&first, &changed).unwrap();
    frame_until(application, &context, true, "reloaded", |application| {
        body_text(application, &first) == changed
    });
    quiet_frames(application, &context);
    assert_eq!(first_shown_line(application, &first, view), shown);
}
