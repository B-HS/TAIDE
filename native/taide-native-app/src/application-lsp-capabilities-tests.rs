use super::code_lenses_tests::{click, diagnostic, lenses, point};
use super::inlay_hints_tests::{
    Fixture, body_view, fixture_in_package, fixture_with_provider, key, paint,
    quiesce_file_observations, wait,
};
use super::*;
use taide_native_editor::view::{Selection, SelectionSet};

const TEXT: &str = "class\n  \u{1f600}method\nend";
const DRAFT: &str = "draft ";
const NAME: &str = "renamed";
const REPLY_DEADLINE: Duration = Duration::from_secs(10);
const LENS_TITLES: [&str; 3] = ["1 implementation", "2 references", "Go to parent"];

fn counts(application: &NativeApplication) -> [usize; 4] {
    *application.editor_state.lsp_diagnostics.counts()
}

fn body(application: &NativeApplication, document: DocumentId) -> String {
    application
        .store
        .documents()
        .snapshot(document)
        .unwrap()
        .rope
        .to_string()
}

fn place(application: &mut NativeApplication, context: &egui::Context, view: ViewId, head: usize) {
    application
        .store
        .set_view_state(
            view,
            SelectionSet {
                primary: 0,
                selections: vec![Selection { anchor: head, head }],
            },
            Default::default(),
            Vec::new(),
        )
        .unwrap();
    paint(application, context, Vec::new());
    let id = application
        .editor_state
        .editor_keymap_targets
        .iter()
        .find_map(|((viewport, id), (target, _))| {
            (*viewport == context.viewport_id() && *target == view).then_some(*id)
        })
        .unwrap();
    context.memory_mut(|memory| memory.request_focus(id));
}

fn rename_ready(
    application: &NativeApplication,
    project: &ProjectId,
    document: DocumentId,
) -> bool {
    !application
        .editor_state
        .lsp
        .as_ref()
        .unwrap()
        .rename_providers(
            project,
            &application.store.documents().snapshot(document).unwrap(),
        )
        .is_empty()
}

fn rename_method(
    application: &mut NativeApplication,
    context: &egui::Context,
    document: DocumentId,
    view: ViewId,
) {
    let head = body(application, document).find("method").unwrap() + 1;
    place(application, context, view, head);
    paint(
        application,
        context,
        key(egui::Key::F2, egui::Modifiers::NONE),
    );
    wait(application, context, "rename prepared", |application| {
        application
            .editor_state
            .editor_rename
            .state
            .prepared()
            .is_some_and(|(_, prepared)| prepared.name == "method")
    });
    paint(application, context, Vec::new());
    let mut events = vec![egui::Event::Text(NAME.into())];
    events.extend(key(egui::Key::Enter, egui::Modifiers::NONE));
    paint(application, context, events);
}

fn notices(application: &NativeApplication) -> Vec<String> {
    application
        .toasts
        .inspection()
        .into_iter()
        .map(|toast| toast.title)
        .collect()
}

fn hold_reply(application: &NativeApplication, context: &egui::Context, phase: &str) {
    let lsp = application.editor_state.lsp.as_ref().unwrap();
    application
        .runtime
        .block_on(async {
            tokio::time::timeout(REPLY_DEADLINE, async {
                while lsp.pending_replies() == 0 {
                    crate::idle_step::idle_async(context).await;
                }
            })
            .await
        })
        .expect(phase);
}

fn type_at_start(
    application: &mut NativeApplication,
    context: &egui::Context,
    view: ViewId,
    text: &str,
) {
    place(application, context, view, 0);
    paint(application, context, vec![egui::Event::Text(text.into())]);
}

fn finish(fixture: &mut Fixture) {
    let application = fixture.application.as_mut().unwrap();
    assert!(
        application.failure_log.logged.is_empty(),
        "{:?}",
        application.failure_log.logged
    );
    eframe::App::on_exit(application);
    assert_eq!(application.services.tasks.tracked_count(), 0);
}

#[test]
fn 실제_app의_서버_진단은_버전_관련위치_빈목록_느슨한_필드를_원본처럼_반영한다() {
    let mut fixture = fixture_with_provider("--native-diagnostics", false, |application, _, _| {
        counts(application) == [1, 0, 0, 1]
    });
    let application = fixture.application.as_mut().unwrap();
    let context = &fixture.context;
    let view = body_view(application, &fixture.path, &fixture.tab);
    assert!(diagnostic(application, "synthetic typed error"));
    assert!(diagnostic(application, "synthetic unused hint"));
    for (prefix, expected) in [
        ("current ", [0, 0, 1, 0]),
        ("late ", [0, 1, 0, 0]),
        ("fixed ", [0, 0, 0, 0]),
        ("loose ", [1, 1, 1, 0]),
    ] {
        type_at_start(application, context, view, prefix);
        wait(application, context, prefix, |application| {
            counts(application) == expected
        });
    }
    for message in [
        "synthetic nullable error",
        "synthetic reversed warning",
        "synthetic line information",
    ] {
        assert!(diagnostic(application, message), "{message}");
    }
    finish(&mut fixture);
}

#[test]
fn 실제_app은_프로젝트_전체_진단이_한꺼번에_와도_세션을_유지한다() {
    let mut fixture =
        fixture_with_provider("--native-diagnostics-burst", false, |application, _, _| {
            diagnostic(application, "synthetic burst finished")
        });
    let application = fixture.application.as_mut().unwrap();
    assert_eq!(counts(application), [1, 0, 0, 0]);
    finish(&mut fixture);
}

#[test]
fn 실제_app의_심볼_이름변경은_저장하지_않은_열린_파일의_이름까지_바꾼다() {
    let mut fixture = fixture_with_provider("--native-rename-file", false, rename_ready);
    let application = fixture.application.as_mut().unwrap();
    let context = &fixture.context;
    let document = application.files[&fixture.path].id;
    let view = body_view(application, &fixture.path, &fixture.tab);
    let renamed = std::path::Path::new(&fixture.path).with_file_name(format!("{NAME}.rs"));
    let renamed_path = renamed.to_str().unwrap();
    type_at_start(application, context, view, DRAFT);
    let draft = format!("{DRAFT}{TEXT}");
    assert_eq!(body(application, document), draft);
    rename_method(application, context, document, view);
    wait(application, context, "file renamed", |application| {
        !application.editor_state.editor_rename.is_applying()
            && application.files.contains_key(renamed_path)
    });
    assert_eq!(application.files[renamed_path].id, document);
    assert!(!application.files.contains_key(&fixture.path));
    assert_eq!(
        body(application, document),
        draft.replace("method", NAME),
        "the unsaved draft must follow the renamed file"
    );
    assert!(
        application
            .store
            .documents()
            .snapshot(document)
            .unwrap()
            .dirty
    );
    assert!(!std::path::Path::new(&fixture.path).exists());
    assert_eq!(std::fs::read_to_string(&renamed).unwrap(), TEXT);
    assert_eq!(
        std::fs::read_to_string(&fixture.peek_path).unwrap(),
        TEXT.replace("method", NAME)
    );
    let tab =
        crate::tabs::tabs_in(&application.services.state.layouts.read()[&fixture.project].root)
            .into_iter()
            .find(|tab| tab.id == fixture.tab)
            .unwrap()
            .kind
            .clone();
    assert!(matches!(tab, TabKind::File { path } if path == renamed_path));
    wait(
        application,
        context,
        "server reopened the renamed file",
        |application| rename_ready(application, &fixture.project, document),
    );
    finish(&mut fixture);
}

#[test]
fn 실제_app의_rust_analyzer_렌즈는_참조_peek과_이동을_열고_실행_렌즈는_만들지_않는다() {
    let mut fixture = fixture_with_provider(
        "--native-code-lenses-rust-analyzer",
        false,
        |application, project, document| {
            !application
                .editor_state
                .lsp
                .as_ref()
                .unwrap()
                .code_lens_providers(
                    project,
                    &application.store.documents().snapshot(document).unwrap(),
                )
                .is_empty()
        },
    );
    let application = fixture.application.as_mut().unwrap();
    let context = &fixture.context;
    let view = body_view(application, &fixture.path, &fixture.tab);
    let has_titles = |application: &NativeApplication| {
        lenses(application, context, view).is_some_and(|shown| {
            let titles = shown
                .items
                .iter()
                .filter_map(|item| item.title.as_deref())
                .collect::<Vec<_>>();
            titles == LENS_TITLES
        })
    };
    for (title, targets) in [(LENS_TITLES[0], 1), (LENS_TITLES[1], 2)] {
        wait(application, context, title, has_titles);
        let output = paint(application, context, Vec::new());
        click(application, context, point(&output, title));
        wait(application, context, "references peek", |application| {
            application
                .editor_state
                .editor_locations
                .current(view)
                .is_some_and(|session| session.preview.is_some())
        });
        let session = application
            .editor_state
            .editor_locations
            .current(view)
            .unwrap();
        assert!(session.shown);
        assert_eq!(session.model.as_ref().unwrap().targets().len(), targets);
        assert_eq!(
            session.request.position,
            taide_lsp::native::protocol::lsp_types::Position::new(1, 4)
        );
        application.editor_state.document_edits.push((
            fixture.tab.clone(),
            DocumentEdit::Location(taide_native_editor::symbol_locations::Command::Close),
        ));
        wait(
            application,
            context,
            "references peek closed",
            |application| {
                application
                    .editor_state
                    .editor_locations
                    .current(view)
                    .is_none()
            },
        );
    }
    wait(application, context, LENS_TITLES[2], has_titles);
    let output = paint(application, context, Vec::new());
    click(application, context, point(&output, LENS_TITLES[2]));
    wait(application, context, "lens navigation", |application| {
        application
            .files
            .get(&fixture.peek_path)
            .is_some_and(|file| {
                application.store.views().for_document(file.id).any(|view| {
                    view.selection.selections[view.selection.primary].head
                        == TEXT.find("method").unwrap()
                })
            })
    });
    assert_eq!(std::fs::read_to_string(&fixture.path).unwrap(), TEXT);
    finish(&mut fixture);
}

#[test]
fn 실제_app은_서버_요청에_원본처럼_답하고_선언하지_않은_등록은_무시한다() {
    let mut fixture =
        fixture_with_provider("--native-server-requests", false, |application, _, _| {
            diagnostic(application, "synthetic requests answered")
        });
    let application = fixture.application.as_mut().unwrap();
    let document = application.files[&fixture.path].id;
    assert_eq!(body(application, document), format!("probed:{TEXT}"));
    let context = &fixture.context;
    wait(
        application,
        context,
        "declared completion registration",
        |application| {
            !application
                .editor_state
                .lsp
                .as_ref()
                .unwrap()
                .completion_providers(
                    &fixture.project,
                    &application.store.documents().snapshot(document).unwrap(),
                )
                .is_empty()
        },
    );
    finish(&mut fixture);
}

#[test]
fn 실제_app은_이름이_바뀌기_전_uri의_진단을_새_파일에_붙이지_않는다() {
    let mut fixture = fixture_with_provider("--native-diagnostics", false, |application, _, _| {
        counts(application) == [1, 0, 0, 1]
    });
    let application = fixture.application.as_mut().unwrap();
    let context = &fixture.context;
    quiesce_file_observations(application, context, &fixture.project);
    let document = application.files[&fixture.path].id;
    let view = body_view(application, &fixture.path, &fixture.tab);
    type_at_start(application, context, view, "current ");
    eframe::App::logic(application, context, &mut eframe::Frame::_new_kittest());
    hold_reply(application, context, "the edit reaches the server");
    assert!(matches!(
        application.editor_state.lsp.as_mut().unwrap().poll(),
        Some(crate::lsp::Reply::Synced { .. })
    ));
    hold_reply(application, context, "the server publishes for the old URI");
    let before = application.store.documents().snapshot(document).unwrap();
    let renamed = std::path::Path::new(&fixture.path).with_file_name(format!("{NAME}.rs"));
    std::fs::rename(&fixture.path, &renamed).unwrap();
    application
        .store
        .retarget_file(&before, renamed.clone(), before.metadata.clone())
        .unwrap();
    eframe::App::logic(application, context, &mut eframe::Frame::_new_kittest());
    assert_eq!(
        application
            .store
            .documents()
            .snapshot(document)
            .unwrap()
            .key,
        taide_native_editor::document::DocumentKey::File(renamed)
    );
    assert!(!diagnostic(application, "synthetic current information"));
    assert_eq!(counts(application)[crate::diagnostics::INFO], 0);
    finish(&mut fixture);
}

#[test]
fn 실제_app의_심볼_이름변경은_서버_root_밖의_같은_프로젝트_파일도_바꾼다() {
    let mut fixture = fixture_in_package("--native-rename-package", rename_ready);
    let application = fixture.application.as_mut().unwrap();
    let context = &fixture.context;
    let document = application.files[&fixture.path].id;
    let view = body_view(application, &fixture.path, &fixture.tab);
    rename_method(application, context, document, view);
    wait(application, context, "rename applied", |application| {
        body(application, document) != TEXT && !application.editor_state.editor_rename.is_applying()
    });
    assert_eq!(body(application, document), TEXT.replace("method", NAME));
    assert_eq!(
        std::fs::read_to_string(&fixture.peek_path).unwrap(),
        TEXT.replace("method", NAME)
    );
    assert_eq!(notices(application), Vec::<String>::new());
    finish(&mut fixture);
}

#[test]
fn 실제_app의_심볼_이름변경은_프로젝트_밖_파일이_있으면_아무것도_바꾸지_않고_알린다() {
    for (mode, is_linked) in [
        ("--native-rename-outside", false),
        ("--native-rename-package", true),
    ] {
        let mut fixture = fixture_in_package(mode, rename_ready);
        let outside = fixture.directory.join("outside.rs");
        std::fs::write(&outside, TEXT).unwrap();
        if is_linked {
            std::fs::remove_file(&fixture.peek_path).unwrap();
            std::os::unix::fs::symlink(&outside, &fixture.peek_path).unwrap();
        }
        let application = fixture.application.as_mut().unwrap();
        let context = &fixture.context;
        let document = application.files[&fixture.path].id;
        let view = body_view(application, &fixture.path, &fixture.tab);
        rename_method(application, context, document, view);
        wait(application, context, mode, |application| {
            !application.toasts.inspection().is_empty()
        });
        let failed = taide_native_ui::presentation::message(
            &application.locale,
            "editor.workspaceEditApplyFailed",
            &[],
        );
        assert_eq!(notices(application), [failed], "{mode}");
        assert_eq!(body(application, document), TEXT, "{mode}");
        for path in [&fixture.path, &fixture.peek_path] {
            assert_eq!(std::fs::read_to_string(path).unwrap(), TEXT, "{mode}");
        }
        assert_eq!(std::fs::read_to_string(&outside).unwrap(), TEXT, "{mode}");
        finish(&mut fixture);
    }
}
