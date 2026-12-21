use super::inlay_hints_tests::{
    body_view, connect_lsp_mock, fixture_with_view_state, fixture_with_view_state_and_secrets,
    fixture_with_view_state_and_setup, key, paint, text_contains, wait,
};
use super::*;

const ORIGINAL: &str = "let value = ";
const WORDLESS: &str = "";
const GENERATED: &str = "native_generated\nnext_line";
const PAINT_DEADLINE: Duration = Duration::from_secs(10);
const LSP_MODE: &str = "--native-inlay-hints";

#[test]
fn 실제_ai_inline의_후보확장은_미리보기_설정과_독립적으로_표시하고_두번에_수락한다() {
    ai_inline_candidate_extension(false);
}

#[test]
fn 실제_ai_inline의_후보확장은_늦은_lsp준비에도_완성을_다시요청해_두번에_수락한다() {
    ai_inline_candidate_extension(true);
}

fn ai_inline_candidate_extension(is_provider_late: bool) {
    let mut fixture = fixture_with_view_state_and_setup(
        LSP_MODE,
        false,
        |application, project, document| {
            let snapshot = application.store.documents().snapshot(document).unwrap();
            application
                .editor_state
                .lsp
                .as_ref()
                .is_some_and(|lsp| !lsp.completion_providers(project, &snapshot).is_empty())
        },
        None,
        "con",
        |application, _, _, _| {
            taide_runtime::snippet_actions::snippet_save(
                &application.services.state,
                "rust.json".into(),
                r#"{"Console":{"prefix":"con","body":"console"}}"#.into(),
            )
            .unwrap();
            application.settings_state.settings_views.refresh_snippets();
        },
    );
    let application = fixture.application.as_mut().unwrap();
    let context = &fixture.context;
    let view = body_view(application, &fixture.path, &fixture.tab);
    let document = application.files[&fixture.path].id;
    wait(
        application,
        context,
        "AI candidate catalog",
        |application| {
            !application
                .settings_state
                .settings_views
                .snippet_catalog()
                .files()
                .is_empty()
        },
    );
    {
        let mut settings = application.services.state.settings.write();
        settings.ai_auto_tab_enabled = true;
        settings.ai_provider = Some(taide_model::ai::AiProviderId::Omlx);
        settings.ai_model = Some("fixture".into());
        settings.keymap_overrides = Some(r#"[{"actionId":"monaco.editor.action.inlineSuggest.trigger","key":"q","mods":["mod"]}]"#.into());
    }
    application.editor_state.editor_completion.inline =
        crate::editor_ai_completion::State::with_complete(Arc::new(|_, request, _| {
            Box::pin(async move {
                Ok(taide_model::ai::AiTextResponse {
                    request_id: request.request_id,
                    text: Some("sole.extra".into()),
                })
            })
        }));
    let body = crate::editor_context_menu::body(context, view).unwrap();
    context.memory_mut(|memory| memory.request_focus(body));
    paint(
        application,
        context,
        key(egui::Key::End, egui::Modifiers::COMMAND),
    );
    paint(
        application,
        context,
        key(
            egui::Key::Q,
            egui::Modifiers::MAC_CMD | egui::Modifiers::COMMAND,
        ),
    );
    let deadline = Instant::now() + PAINT_DEADLINE;
    loop {
        eframe::App::logic(application, context, &mut eframe::Frame::_new_kittest());
        let output = paint(application, context, Vec::new());
        if text_contains(&output, ".extra") {
            break;
        }
        assert!(Instant::now() < deadline);
        crate::idle_step::idle(context);
    }
    if is_provider_late {
        connect_lsp_mock(
            application,
            context,
            &fixture.directory.join("bin"),
            LSP_MODE,
        );
    }
    paint(
        application,
        context,
        key(egui::Key::Space, egui::Modifiers::CTRL),
    );
    assert_eq!(
        application
            .editor_state
            .editor_completion
            .request(&application.store, view)
            .map(|request| request.providers.is_empty()),
        Some(is_provider_late)
    );
    wait(application, context, "AI candidate list", |application| {
        let snapshot = application.store.documents().snapshot(document).unwrap();
        let providers = application
            .editor_state
            .lsp
            .as_ref()
            .map(|lsp| lsp.completion_providers(&fixture.project, &snapshot))
            .unwrap_or_default();
        !providers.is_empty()
            && application
                .editor_state
                .editor_completion
                .request(&application.store, view)
                .is_some_and(|request| request.providers == providers)
            && !application
                .editor_state
                .editor_completion
                .pending(&application.store, view)
            && application
                .editor_state
                .editor_completion
                .candidates(&application.store, view)
                .is_some_and(|candidates| {
                    candidates
                        .iter()
                        .any(|candidate| candidate.item.label == "con")
                })
    });
    let output = paint(application, context, Vec::new());
    assert!(text_contains(&output, ".extra"));
    assert_eq!(
        application
            .store
            .documents()
            .snapshot(document)
            .unwrap()
            .rope
            .to_string(),
        "con"
    );
    paint(
        application,
        context,
        key(egui::Key::Tab, egui::Modifiers::NONE),
    );
    assert_eq!(
        application
            .store
            .documents()
            .snapshot(document)
            .unwrap()
            .rope
            .to_string(),
        "console"
    );
    let ghosts = application
        .editor_state
        .editor_completion
        .inline
        .poll(&application.store, view);
    assert_eq!(ghosts[0].parts[0].text, ".extra");
    paint(
        application,
        context,
        key(egui::Key::Tab, egui::Modifiers::NONE),
    );
    assert_eq!(
        application
            .store
            .documents()
            .snapshot(document)
            .unwrap()
            .rope
            .to_string(),
        "console.extra"
    );
    assert_eq!(std::fs::read_to_string(&fixture.path).unwrap(), "con");
    application.store.undo(document).unwrap();
    assert_eq!(
        application
            .store
            .documents()
            .snapshot(document)
            .unwrap()
            .rope
            .to_string(),
        "console"
    );
    eframe::App::on_exit(application);
    assert_eq!(application.services.tasks.tracked_count(), 0);
}

#[test]
fn 실제_ai_inline은_수동완성의_loading_위젯이_보이면_tab을_편집기_기본_tab으로_보낸다() {
    ai_inline_tab_under_suggest_message("--native-completion-wait", ORIGINAL, "Loading...");
}

#[test]
fn 실제_ai_inline은_수동완성의_no_suggestions_위젯이_보이면_tab을_편집기_기본_tab으로_보낸다() {
    ai_inline_tab_under_suggest_message("--native-completion-empty", WORDLESS, "No suggestions.");
}

fn ai_inline_tab_under_suggest_message(mode: &str, original: &str, message: &str) {
    let mut fixture = fixture_with_view_state(
        mode,
        false,
        |application, project, document| {
            let snapshot = application.store.documents().snapshot(document).unwrap();
            application
                .editor_state
                .lsp
                .as_ref()
                .is_some_and(|lsp| !lsp.completion_providers(project, &snapshot).is_empty())
        },
        None,
        original,
    );
    let application = fixture.application.as_mut().unwrap();
    let context = &fixture.context;
    let view = body_view(application, &fixture.path, &fixture.tab);
    let document = application.files[&fixture.path].id;
    {
        let mut settings = application.services.state.settings.write();
        settings.ai_auto_tab_enabled = true;
        settings.ai_provider = Some(taide_model::ai::AiProviderId::Omlx);
        settings.ai_model = Some("fixture".into());
    }
    application.editor_state.editor_completion.inline =
        crate::editor_ai_completion::State::with_complete(Arc::new(|_, request, _| {
            Box::pin(async move {
                Ok(taide_model::ai::AiTextResponse {
                    request_id: request.request_id,
                    text: Some(GENERATED.into()),
                })
            })
        }));
    let body = crate::editor_context_menu::body(context, view).unwrap();
    context.memory_mut(|memory| memory.request_focus(body));
    paint(
        application,
        context,
        key(egui::Key::End, egui::Modifiers::COMMAND),
    );
    paint(application, context, vec![egui::Event::Text(";".into())]);
    let deadline = Instant::now() + PAINT_DEADLINE;
    loop {
        eframe::App::logic(application, context, &mut eframe::Frame::_new_kittest());
        let output = paint(application, context, Vec::new());
        if text_contains(&output, "native_generated") {
            break;
        }
        assert!(Instant::now() < deadline, "AI ghost was not painted");
        crate::idle_step::idle(context);
    }
    paint(
        application,
        context,
        key(egui::Key::Space, egui::Modifiers::CTRL),
    );
    let deadline = Instant::now() + PAINT_DEADLINE;
    loop {
        eframe::App::logic(application, context, &mut eframe::Frame::_new_kittest());
        let output = paint(application, context, Vec::new());
        if text_contains(&output, message) {
            break;
        }
        assert!(Instant::now() < deadline, "{message} was not painted");
        crate::idle_step::idle(context);
    }
    assert!(
        application
            .editor_state
            .editor_completion
            .candidates(&application.store, view)
            .is_none_or(|candidates| candidates.is_empty())
    );
    assert!(
        !application
            .editor_state
            .editor_completion
            .inline
            .poll(&application.store, view)
            .is_empty()
    );
    paint(
        application,
        context,
        key(egui::Key::Tab, egui::Modifiers::NONE),
    );
    let text = application
        .store
        .documents()
        .snapshot(document)
        .unwrap()
        .rope
        .to_string();
    let inserted = text
        .strip_prefix(&format!("{original};"))
        .unwrap_or_else(|| panic!("{text:?}"));
    assert!(
        !inserted.is_empty()
            && inserted
                .chars()
                .all(|character| character == ' ' || character == '\t'),
        "{text:?}"
    );
    assert_eq!(std::fs::read_to_string(&fixture.path).unwrap(), original);
    eframe::App::on_exit(application);
    assert_eq!(application.services.tasks.tracked_count(), 0);
}

#[test]
fn 실제_ai_inline의_split은_활성뷰만_표시하고_mirror_수락과_undo를_공유한다() {
    let mut fixture = fixture_with_view_state(
        "--native-inlay-hints",
        false,
        |_, _, _| true,
        None,
        ORIGINAL,
    );
    let application = fixture.application.as_mut().unwrap();
    let context = &fixture.context;
    let first = body_view(application, &fixture.path, &fixture.tab);
    let document = application.files[&fixture.path].id;
    let pane = application
        .store
        .views()
        .get(first)
        .unwrap()
        .key
        .pane
        .clone();
    assert!(application.submit(HostCommand::Editor(
        crate::domains::editor::Command::OpenFileToSide(
            taide_model::layout::OpenTabInSplitRequest {
                project_id: fixture.project.clone(),
                target_pane: pane,
                edge: taide_model::layout::DropEdge::Right,
                kind: TabKind::File {
                    path: fixture.path.clone()
                },
                title: "current.rs".into(),
                preview: false,
            }
        )
    )));
    wait(application, context, "AI split mirror", |application| {
        application.store.views().for_document(document).count() > 1
    });
    let second = application
        .store
        .views()
        .for_document(document)
        .find(|view| view.id != first)
        .unwrap()
        .id;
    {
        let mut settings = application.services.state.settings.write();
        settings.ai_auto_tab_enabled = true;
        settings.ai_provider = Some(taide_model::ai::AiProviderId::Omlx);
        settings.ai_model = Some("fixture".into());
        settings.keymap_overrides = Some(r#"[{"actionId":"monaco.editor.action.inlineSuggest.trigger","key":"q","mods":["mod"]}]"#.into());
    }
    application.editor_state.editor_completion.inline =
        crate::editor_ai_completion::State::with_complete(Arc::new(|_, request, _| {
            Box::pin(async move {
                Ok(taide_model::ai::AiTextResponse {
                    request_id: request.request_id,
                    text: Some(GENERATED.into()),
                })
            })
        }));
    for source in [first, second] {
        let pane = application
            .store
            .views()
            .get(source)
            .unwrap()
            .key
            .pane
            .clone();
        application
            .controller
            .submit(ShellMutation::FocusPane(pane.clone()))
            .unwrap();
        wait(application, context, "AI split focus", |application| {
            application
                .controller
                .snapshot()
                .layouts
                .get(&fixture.project)
                .is_some_and(|layout| layout.focused_pane == pane)
        });
        paint(application, context, Vec::new());
        let body = crate::editor_context_menu::body(context, source).unwrap();
        context.memory_mut(|memory| memory.request_focus(body));
        paint(
            application,
            context,
            key(egui::Key::End, egui::Modifiers::COMMAND),
        );
        paint(
            application,
            context,
            key(
                egui::Key::Q,
                egui::Modifiers::MAC_CMD | egui::Modifiers::COMMAND,
            ),
        );
        let deadline = Instant::now() + PAINT_DEADLINE;
        loop {
            eframe::App::logic(application, context, &mut eframe::Frame::_new_kittest());
            let output = paint(application, context, Vec::new());
            if text_contains(&output, "native_generated") {
                break;
            }
            assert!(Instant::now() < deadline, "split AI ghost was not painted");
            crate::idle_step::idle(context);
        }
        let other = if source == first { second } else { first };
        assert!(
            application
                .editor_state
                .editor_completion
                .inline
                .poll(&application.store, other)
                .is_empty()
        );
        assert!(
            !application
                .editor_state
                .editor_completion
                .inline
                .poll(&application.store, source)
                .is_empty()
        );
    }
    paint(
        application,
        context,
        key(egui::Key::Tab, egui::Modifiers::NONE),
    );
    assert_eq!(
        application
            .store
            .documents()
            .snapshot(document)
            .unwrap()
            .rope
            .to_string(),
        format!("{ORIGINAL}{GENERATED}")
    );
    assert_eq!(
        application.store.views().get(first).unwrap().document,
        application.store.views().get(second).unwrap().document
    );
    application.store.undo(document).unwrap();
    assert_eq!(
        application
            .store
            .documents()
            .snapshot(document)
            .unwrap()
            .rope
            .to_string(),
        ORIGINAL
    );
    assert_eq!(std::fs::read_to_string(&fixture.path).unwrap(), ORIGINAL);
    eframe::App::on_exit(application);
    assert_eq!(application.services.tasks.tracked_count(), 0);
}

#[test]
fn 실제_ai_inline의_peek는_다른_파일_문맥으로_요청하고_소스만_수락한다() {
    ai_inline_peek(false);
}

#[test]
fn 실제_ai_inline의_팔레트는_다른파일_peek의_현재_source에_요청과_수락을_연결한다() {
    ai_inline_peek(true);
}

fn ai_inline_peek(from_palette: bool) {
    let mut fixture = fixture_with_view_state(
        "--native-locations-cross-file",
        false,
        |application, project, document| {
            let snapshot = application.store.documents().snapshot(document).unwrap();
            application.editor_state.lsp.as_ref().is_some_and(|lsp| {
                !lsp.location_providers(
                    project,
                    &snapshot,
                    taide_native_editor::symbol_locations::Kind::Definition,
                )
                .is_empty()
            })
        },
        None,
        ORIGINAL,
    );
    let application = fixture.application.as_mut().unwrap();
    let context = &fixture.context;
    let owner = body_view(application, &fixture.path, &fixture.tab);
    let owner_document = application.files[&fixture.path].id;
    application.editor_state.document_edits.push((
        fixture.tab.clone(),
        DocumentEdit::Location(taide_native_editor::symbol_locations::Command::Request {
            kind: taide_native_editor::symbol_locations::Kind::Definition,
            mode: taide_native_editor::symbol_locations::Mode::Peek,
        }),
    ));
    wait(application, context, "AI cross-file peek", |application| {
        application
            .editor_state
            .editor_locations
            .current(owner)
            .is_some_and(|session| session.preview.is_some())
    });
    let source = application
        .editor_state
        .editor_locations
        .current(owner)
        .unwrap()
        .preview
        .unwrap();
    let source_document = application.store.views().get(source).unwrap().document;
    assert_ne!(source_document, owner_document);
    let before = application
        .store
        .documents()
        .snapshot(source_document)
        .unwrap();
    let original = before.rope.to_string();
    {
        let mut settings = application.services.state.settings.write();
        settings.ai_auto_tab_enabled = true;
        settings.ai_provider = Some(taide_model::ai::AiProviderId::Omlx);
        settings.ai_model = Some("fixture".into());
        settings.keymap_overrides = Some(r#"[{"actionId":"monaco.editor.action.inlineSuggest.trigger","key":"q","mods":["mod"]}]"#.into());
    }
    let requests = Arc::new(std::sync::Mutex::new(Vec::new()));
    let recorded = requests.clone();
    application.editor_state.editor_completion.inline =
        crate::editor_ai_completion::State::with_complete(Arc::new(move |_, request, _| {
            recorded.lock().unwrap().push(request.clone());
            Box::pin(async move {
                Ok(taide_model::ai::AiTextResponse {
                    request_id: request.request_id,
                    text: Some(GENERATED.into()),
                })
            })
        }));
    paint(application, context, Vec::new());
    let body = crate::editor_context_menu::body(context, source).unwrap();
    context.memory_mut(|memory| memory.request_focus(body));
    paint(
        application,
        context,
        key(egui::Key::End, egui::Modifiers::COMMAND),
    );
    if from_palette {
        super::selection_ranges_tests::run_palette(
            application,
            context,
            "monaco.editor.action.inlineSuggest.trigger",
        );
    } else {
        paint(
            application,
            context,
            key(
                egui::Key::Q,
                egui::Modifiers::MAC_CMD | egui::Modifiers::COMMAND,
            ),
        );
    }
    let deadline = Instant::now() + PAINT_DEADLINE;
    loop {
        eframe::App::logic(application, context, &mut eframe::Frame::_new_kittest());
        let output = paint(application, context, Vec::new());
        if text_contains(&output, "native_generated") {
            break;
        }
        assert!(Instant::now() < deadline, "peek AI ghost was not painted");
        crate::idle_step::idle(context);
    }
    let request = requests.lock().unwrap().last().unwrap().clone();
    assert_eq!(request.file_path, fixture.peek_path);
    assert_eq!(request.language, before.metadata.language_id);
    assert_eq!(request.prefix, original);
    assert_eq!(request.suffix, "");
    paint(
        application,
        context,
        key(egui::Key::Tab, egui::Modifiers::NONE),
    );
    assert_eq!(
        application
            .store
            .documents()
            .snapshot(source_document)
            .unwrap()
            .rope
            .to_string(),
        format!("{original}{GENERATED}")
    );
    assert_eq!(
        application
            .store
            .documents()
            .snapshot(owner_document)
            .unwrap()
            .rope
            .to_string(),
        ORIGINAL
    );
    assert_eq!(
        std::fs::read_to_string(&fixture.peek_path).unwrap(),
        original
    );
    application.store.undo(source_document).unwrap();
    assert_eq!(
        application
            .store
            .documents()
            .snapshot(source_document)
            .unwrap()
            .rope
            .to_string(),
        original
    );
    application.editor_state.document_edits.push((
        fixture.tab.clone(),
        DocumentEdit::Location(taide_native_editor::symbol_locations::Command::Close),
    ));
    wait(application, context, "AI peek closed", |application| {
        application
            .editor_state
            .editor_locations
            .current(owner)
            .is_none()
    });
    assert!(
        application
            .editor_state
            .editor_completion
            .inline
            .poll(&application.store, source)
            .is_empty()
    );
    eframe::App::on_exit(application);
    assert_eq!(application.services.tasks.tracked_count(), 0);
}

#[test]
fn 실제_ai_inline의_명시_키_재정의는_입력없이_요청하고_수락한다() {
    let mut fixture = fixture_with_view_state(
        "--native-inlay-hints",
        false,
        |_, _, _| true,
        None,
        ORIGINAL,
    );
    let application = fixture.application.as_mut().unwrap();
    let context = &fixture.context;
    let view = body_view(application, &fixture.path, &fixture.tab);
    let document = application.files[&fixture.path].id;
    {
        let mut settings = application.services.state.settings.write();
        settings.ai_auto_tab_enabled = true;
        settings.ai_provider = Some(taide_model::ai::AiProviderId::Omlx);
        settings.ai_model = Some("fixture".into());
        settings.keymap_overrides = Some(r#"[{"actionId":"monaco.editor.action.inlineSuggest.trigger","key":"q","mods":["mod"]}]"#.into());
    }
    let requests = Arc::new(std::sync::Mutex::new(Vec::new()));
    let recorded = requests.clone();
    application.editor_state.editor_completion.inline =
        crate::editor_ai_completion::State::with_complete(Arc::new(move |_, request, _| {
            recorded.lock().unwrap().push(request.clone());
            Box::pin(async move {
                Ok(taide_model::ai::AiTextResponse {
                    request_id: request.request_id,
                    text: Some(GENERATED.into()),
                })
            })
        }));
    let body = crate::editor_context_menu::body(context, view).unwrap();
    context.memory_mut(|memory| memory.request_focus(body));
    paint(
        application,
        context,
        key(egui::Key::End, egui::Modifiers::COMMAND),
    );
    assert!(requests.lock().unwrap().is_empty());
    paint(
        application,
        context,
        key(
            egui::Key::Q,
            egui::Modifiers::MAC_CMD | egui::Modifiers::COMMAND,
        ),
    );
    let deadline = Instant::now() + PAINT_DEADLINE;
    loop {
        eframe::App::logic(application, context, &mut eframe::Frame::_new_kittest());
        let output = paint(application, context, Vec::new());
        if text_contains(&output, "native_generated") {
            break;
        }
        assert!(
            Instant::now() < deadline,
            "explicit AI ghost was not painted"
        );
        crate::idle_step::idle(context);
    }
    let request = requests.lock().unwrap().last().unwrap().clone();
    assert_eq!(request.prefix, ORIGINAL);
    assert_eq!(request.file_path, fixture.path);
    assert_eq!(
        application
            .store
            .documents()
            .snapshot(document)
            .unwrap()
            .rope
            .to_string(),
        ORIGINAL
    );
    paint(
        application,
        context,
        key(egui::Key::Tab, egui::Modifiers::NONE),
    );
    assert_eq!(
        application
            .store
            .documents()
            .snapshot(document)
            .unwrap()
            .rope
            .to_string(),
        format!("{ORIGINAL}{GENERATED}")
    );
    assert_eq!(std::fs::read_to_string(&fixture.path).unwrap(), ORIGINAL);
    eframe::App::on_exit(application);
    assert_eq!(application.services.tasks.tracked_count(), 0);
}

struct Credentials;

impl taide_infra::secret::SecretStore for Credentials {
    fn set(&self, _: taide_infra::secret::SecretAccount, _: &str) -> AppResult<()> {
        panic!("credential deletion fixture must not store values");
    }
    fn get(&self, _: taide_infra::secret::SecretAccount) -> AppResult<Option<String>> {
        panic!("credential deletion fixture must not read values");
    }
    fn delete(&self, account: taide_infra::secret::SecretAccount) -> AppResult<()> {
        assert_eq!(account, taide_infra::secret::SecretAccount::AiOmlx);
        Ok(())
    }
}

#[test]
fn 실제_ai_inline의_자격증명_삭제는_표시를_회수하고_원문과_디스크를_보존한다() {
    let secrets = taide_infra::secret::SecretStoreState::with_store(Arc::new(Credentials));
    let mut fixture = fixture_with_view_state_and_secrets(
        "--native-inlay-hints",
        false,
        |_, _, _| true,
        ORIGINAL,
        secrets,
    );
    let application = fixture.application.as_mut().unwrap();
    let context = &fixture.context;
    let view = body_view(application, &fixture.path, &fixture.tab);
    let document = application.files[&fixture.path].id;
    {
        let mut settings = application.services.state.settings.write();
        settings.ai_auto_tab_enabled = true;
        settings.ai_provider = Some(taide_model::ai::AiProviderId::Omlx);
        settings.ai_model = Some("fixture".into());
    }
    application.editor_state.editor_completion.inline =
        crate::editor_ai_completion::State::with_complete(Arc::new(|_, request, _| {
            Box::pin(async move {
                Ok(taide_model::ai::AiTextResponse {
                    request_id: request.request_id,
                    text: Some(GENERATED.into()),
                })
            })
        }));
    let body = crate::editor_context_menu::body(context, view).unwrap();
    context.memory_mut(|memory| memory.request_focus(body));
    paint(
        application,
        context,
        key(egui::Key::End, egui::Modifiers::COMMAND),
    );
    paint(application, context, vec![egui::Event::Text(";".into())]);
    let deadline = Instant::now() + PAINT_DEADLINE;
    loop {
        eframe::App::logic(application, context, &mut eframe::Frame::_new_kittest());
        let output = paint(application, context, Vec::new());
        if text_contains(&output, "native_generated") {
            break;
        }
        assert!(Instant::now() < deadline, "AI ghost was not painted");
        crate::idle_step::idle(context);
    }
    application
        .runtime
        .block_on(taide_runtime::ai_actions::ai_clear_token(
            &application.services.secrets,
            taide_model::ai::AiProviderId::Omlx,
        ))
        .unwrap();
    eframe::App::logic(application, context, &mut eframe::Frame::_new_kittest());
    let output = paint(application, context, Vec::new());
    assert!(!text_contains(&output, "native_generated"));
    assert!(
        application
            .editor_state
            .editor_completion
            .inline
            .poll(&application.store, view)
            .is_empty()
    );
    assert_eq!(
        application
            .store
            .documents()
            .snapshot(document)
            .unwrap()
            .rope
            .to_string(),
        format!("{ORIGINAL};")
    );
    assert_eq!(std::fs::read_to_string(&fixture.path).unwrap(), ORIGINAL);
    eframe::App::on_exit(application);
    assert_eq!(application.services.tasks.tracked_count(), 0);
}

struct ProviderCredentials;

impl taide_infra::secret::SecretStore for ProviderCredentials {
    fn set(&self, _: taide_infra::secret::SecretAccount, _: &str) -> AppResult<()> {
        panic!("provider credential fixture must not store values");
    }
    fn get(&self, _: taide_infra::secret::SecretAccount) -> AppResult<Option<String>> {
        panic!("provider credential fixture must not read values");
    }
    fn delete(&self, _: taide_infra::secret::SecretAccount) -> AppResult<()> {
        Ok(())
    }
}

#[test]
fn 실제_ai_inline은_anthropic과_gemini를_설정의_provider_model로_요청하고_그_자격증명_삭제에_표시를_회수한다()
 {
    let secrets = taide_infra::secret::SecretStoreState::with_store(Arc::new(ProviderCredentials));
    let mut fixture = fixture_with_view_state_and_secrets(
        "--native-inlay-hints",
        false,
        |_, _, _| true,
        ORIGINAL,
        secrets,
    );
    let application = fixture.application.as_mut().unwrap();
    let context = &fixture.context;
    let view = body_view(application, &fixture.path, &fixture.tab);
    let document = application.files[&fixture.path].id;
    let requests = Arc::new(std::sync::Mutex::new(Vec::new()));
    let recorded = requests.clone();
    application.editor_state.editor_completion.inline =
        crate::editor_ai_completion::State::with_complete(Arc::new(move |_, request, _| {
            recorded.lock().unwrap().push(request.clone());
            Box::pin(async move {
                Ok(taide_model::ai::AiTextResponse {
                    request_id: request.request_id,
                    text: Some(GENERATED.into()),
                })
            })
        }));
    let body = crate::editor_context_menu::body(context, view).unwrap();
    context.memory_mut(|memory| memory.request_focus(body));
    paint(
        application,
        context,
        key(egui::Key::End, egui::Modifiers::COMMAND),
    );
    let mut typed = ORIGINAL.to_owned();
    for (provider, model, account) in [
        (
            taide_model::ai::AiProviderId::Anthropic,
            "claude-fixture",
            taide_infra::secret::SecretAccount::AiAnthropic,
        ),
        (
            taide_model::ai::AiProviderId::Gemini,
            "gemini-fixture",
            taide_infra::secret::SecretAccount::AiGemini,
        ),
    ] {
        {
            let mut settings = application.services.state.settings.write();
            settings.ai_auto_tab_enabled = true;
            settings.ai_provider = Some(provider);
            settings.ai_model = Some(model.into());
        }
        context.memory_mut(|memory| memory.request_focus(body));
        typed.push(';');
        paint(application, context, vec![egui::Event::Text(";".into())]);
        wait(application, context, "provider completion request", |_| {
            requests.lock().unwrap().last().is_some_and(|request| {
                request.provider == provider && request.model == model && request.prefix == typed
            })
        });
        let deadline = Instant::now() + PAINT_DEADLINE;
        loop {
            eframe::App::logic(application, context, &mut eframe::Frame::_new_kittest());
            let output = paint(application, context, Vec::new());
            if text_contains(&output, "native_generated") {
                break;
            }
            assert!(
                Instant::now() < deadline,
                "{provider:?} ghost was not painted"
            );
            crate::idle_step::idle(context);
        }
        assert_eq!(application.services.secrets.0.revision(account), None);
        application
            .runtime
            .block_on(taide_runtime::ai_actions::ai_clear_token(
                &application.services.secrets,
                provider,
            ))
            .unwrap();
        assert!(application.services.secrets.0.revision(account).is_some());
        eframe::App::logic(application, context, &mut eframe::Frame::_new_kittest());
        let output = paint(application, context, Vec::new());
        assert!(!text_contains(&output, "native_generated"), "{provider:?}");
        assert!(
            application
                .editor_state
                .editor_completion
                .inline
                .poll(&application.store, view)
                .is_empty()
        );
    }
    assert_eq!(
        application
            .store
            .documents()
            .snapshot(document)
            .unwrap()
            .rope
            .to_string(),
        typed
    );
    assert_eq!(std::fs::read_to_string(&fixture.path).unwrap(), ORIGINAL);
    eframe::App::on_exit(application);
    assert_eq!(application.services.tasks.tracked_count(), 0);
}

const UNSENDABLE_KEY: &str = "fixture\nkey";

struct UnsendableKeys(std::sync::Mutex<Vec<taide_infra::secret::SecretAccount>>);

impl taide_infra::secret::SecretStore for UnsendableKeys {
    fn set(&self, _: taide_infra::secret::SecretAccount, _: &str) -> AppResult<()> {
        panic!("unsendable key fixture must not store values");
    }
    fn get(&self, account: taide_infra::secret::SecretAccount) -> AppResult<Option<String>> {
        Ok(self
            .0
            .lock()
            .unwrap()
            .contains(&account)
            .then(|| UNSENDABLE_KEY.to_owned()))
    }
    fn delete(&self, _: taide_infra::secret::SecretAccount) -> AppResult<()> {
        panic!("unsendable key fixture must not delete values");
    }
}

#[test]
fn 실제_ai_inline_기본_포트는_키가_있는_anthropic과_gemini만_자기_provider_client로_보낸다() {
    use taide_infra::secret::SecretAccount::{AiAnthropic, AiGemini};
    use taide_model::ai::AiProviderId::{Anthropic, Gemini};
    let keys = Arc::new(UnsendableKeys(std::sync::Mutex::new(Vec::new())));
    let mut fixture = fixture_with_view_state_and_secrets(
        "--native-inlay-hints",
        false,
        |_, _, _| true,
        ORIGINAL,
        taide_infra::secret::SecretStoreState::with_store(keys.clone()),
    );
    let application = fixture.application.as_mut().unwrap();
    let context = &fixture.context;
    let view = body_view(application, &fixture.path, &fixture.tab);
    let results = Arc::new(std::sync::Mutex::new(Vec::new()));
    let recorded = results.clone();
    let runtime = crate::editor_ai_completion::State::runtime_complete();
    application.editor_state.editor_completion.inline =
        crate::editor_ai_completion::State::with_complete(Arc::new(
            move |services, request, cached| {
                let provider = request.provider;
                let completion = runtime(services, request, cached);
                let recorded = recorded.clone();
                Box::pin(async move {
                    let result = completion.await;
                    let outcome = match &result {
                        Ok(response) => Ok(response.text.clone()),
                        Err(error) => Err(error.to_string()),
                    };
                    recorded.lock().unwrap().push((provider, outcome));
                    result
                })
            },
        ));
    let body = crate::editor_context_menu::body(context, view).unwrap();
    context.memory_mut(|memory| memory.request_focus(body));
    paint(
        application,
        context,
        key(egui::Key::End, egui::Modifiers::COMMAND),
    );
    let unsendable = |provider: &str| -> Result<Option<String>, String> {
        Err(format!(
            "invalid argument: {provider} API key contains characters an HTTP header cannot carry"
        ))
    };
    for (provider, stored, expected) in [
        (Anthropic, vec![AiAnthropic], unsendable("anthropic")),
        (Gemini, vec![AiAnthropic], Ok(None)),
        (Gemini, vec![AiGemini], unsendable("gemini")),
        (Anthropic, vec![AiGemini], Ok(None)),
    ] {
        *keys.0.lock().unwrap() = stored;
        {
            let mut settings = application.services.state.settings.write();
            settings.ai_auto_tab_enabled = true;
            settings.ai_provider = Some(provider);
            settings.ai_model = Some("fixture-model".into());
        }
        let count = results.lock().unwrap().len();
        context.memory_mut(|memory| memory.request_focus(body));
        paint(application, context, vec![egui::Event::Text(";".into())]);
        wait(application, context, "runtime completion result", |_| {
            results.lock().unwrap()[count..]
                .iter()
                .any(|(recorded, _)| *recorded == provider)
        });
        let settled = results.lock().unwrap()[count..].to_vec();
        assert!(
            settled
                .iter()
                .all(|entry| entry == &(provider, expected.clone())),
            "{settled:?}"
        );
    }
    assert!(
        application
            .editor_state
            .editor_completion
            .inline
            .poll(&application.store, view)
            .is_empty()
    );
    eframe::App::on_exit(application);
    assert_eq!(application.services.tasks.tracked_count(), 0);
}

#[test]
fn 실제_ai_inline은_주입된_응답을_표시하고_수락전_디스크와_원문을_보존한다() {
    let mut fixture = fixture_with_view_state(
        "--native-inlay-hints",
        false,
        |_, _, _| true,
        None,
        ORIGINAL,
    );
    let application = fixture.application.as_mut().unwrap();
    let context = &fixture.context;
    let view = body_view(application, &fixture.path, &fixture.tab);
    let document = application.files[&fixture.path].id;
    {
        let mut settings = application.services.state.settings.write();
        settings.ai_auto_tab_enabled = true;
        settings.ai_provider = Some(taide_model::ai::AiProviderId::Omlx);
        settings.ai_model = Some("fixture".into());
    }
    let requests = Arc::new(std::sync::Mutex::new(Vec::new()));
    let recorded = requests.clone();
    application.editor_state.editor_completion.inline =
        crate::editor_ai_completion::State::with_complete(Arc::new(move |_, request, _| {
            recorded.lock().unwrap().push(request.clone());
            Box::pin(async move {
                Ok(taide_model::ai::AiTextResponse {
                    request_id: request.request_id,
                    text: Some(GENERATED.into()),
                })
            })
        }));
    let body = crate::editor_context_menu::body(context, view).unwrap();
    context.memory_mut(|memory| memory.request_focus(body));
    paint(
        application,
        context,
        key(egui::Key::End, egui::Modifiers::COMMAND),
    );
    paint(application, context, vec![egui::Event::Text(";".into())]);
    wait(application, context, "native AI ghost", |application| {
        requests
            .lock()
            .unwrap()
            .last()
            .is_some_and(|request| request.prefix == format!("{ORIGINAL};"))
            && application
                .store
                .documents()
                .snapshot(document)
                .is_ok_and(|snapshot| snapshot.rope == format!("{ORIGINAL};"))
    });
    let deadline = Instant::now() + PAINT_DEADLINE;
    loop {
        eframe::App::logic(application, context, &mut eframe::Frame::_new_kittest());
        let output = paint(application, context, Vec::new());
        if text_contains(&output, "native_generated") && text_contains(&output, "next_line") {
            break;
        }
        assert!(Instant::now() < deadline, "AI ghost was not painted");
        crate::idle_step::idle(context);
    }
    assert_eq!(std::fs::read_to_string(&fixture.path).unwrap(), ORIGINAL);
    let request = requests.lock().unwrap().last().unwrap().clone();
    assert_eq!(request.file_path, fixture.path);
    assert_eq!(
        request.owner,
        application.store.views().get(view).unwrap().key.window
    );
    paint(
        application,
        context,
        key(egui::Key::Tab, egui::Modifiers::NONE),
    );
    assert_eq!(
        application
            .store
            .documents()
            .snapshot(document)
            .unwrap()
            .rope
            .to_string(),
        format!("{ORIGINAL};{GENERATED}")
    );
    assert_eq!(std::fs::read_to_string(&fixture.path).unwrap(), ORIGINAL);
    application.store.undo(document).unwrap();
    assert_eq!(
        application
            .store
            .documents()
            .snapshot(document)
            .unwrap()
            .rope
            .to_string(),
        format!("{ORIGINAL};")
    );
    eframe::App::on_exit(application);
    assert_eq!(application.services.tasks.tracked_count(), 0);
}

#[test]
fn 실제_ai_inline의_cmd_오른쪽과_toolbar는_부분수락과_남은_ghost와_undo_단위를_보존한다() {
    const PARTIAL: &str = "first second\nthird";
    let mut fixture = fixture_with_view_state(
        "--native-inlay-hints",
        false,
        |_, _, _| true,
        None,
        ORIGINAL,
    );
    let application = fixture.application.as_mut().unwrap();
    let context = &fixture.context;
    let view = body_view(application, &fixture.path, &fixture.tab);
    let document = application.files[&fixture.path].id;
    {
        let mut settings = application.services.state.settings.write();
        settings.ai_auto_tab_enabled = true;
        settings.ai_provider = Some(taide_model::ai::AiProviderId::Omlx);
        settings.ai_model = Some("fixture".into());
        settings.keymap_overrides = Some(r#"[{"actionId":"monaco.editor.action.inlineSuggest.trigger","key":"q","mods":["mod"]}]"#.into());
    }
    application.editor_state.editor_completion.inline =
        crate::editor_ai_completion::State::with_complete(Arc::new(|_, request, _| {
            Box::pin(async move {
                Ok(taide_model::ai::AiTextResponse {
                    request_id: request.request_id,
                    text: Some(PARTIAL.into()),
                })
            })
        }));
    let command = egui::Modifiers::MAC_CMD | egui::Modifiers::COMMAND;
    let text = |application: &NativeApplication| {
        application
            .store
            .documents()
            .snapshot(document)
            .unwrap()
            .rope
            .to_string()
    };
    let body = crate::editor_context_menu::body(context, view).unwrap();
    context.memory_mut(|memory| memory.request_focus(body));
    paint(
        application,
        context,
        key(egui::Key::End, egui::Modifiers::COMMAND),
    );
    paint(application, context, key(egui::Key::Q, command));
    wait(
        application,
        context,
        "explicit partial ghost",
        |application| {
            application
                .editor_state
                .editor_completion
                .inline
                .suggestion_count(view)
                .is_some()
        },
    );
    paint(application, context, key(egui::Key::ArrowRight, command));
    assert_eq!(text(application), format!("{ORIGINAL}first"));
    assert_eq!(
        application
            .editor_state
            .editor_completion
            .inline
            .suggestion_count(view),
        Some(1)
    );
    paint(application, context, key(egui::Key::ArrowRight, command));
    assert_eq!(text(application), format!("{ORIGINAL}first "));
    let output = paint(application, context, Vec::new());
    assert!(text_contains(&output, "second"));
    taide_native_ui::editor_inline_suggest_toolbar::toggle_always_shown(context);
    paint(application, context, Vec::new());
    let output = paint(application, context, Vec::new());
    let accept = output
        .shapes
        .iter()
        .find_map(|shape| match &shape.shape {
            egui::Shape::Text(shape)
                if shape.galley.job.text
                    == taide_native_ui::editor_inline_suggest_toolbar::ACCEPT =>
            {
                Some(shape.galley.rect.translate(shape.pos.to_vec2()).center())
            }
            _ => None,
        })
        .expect("inline suggest toolbar accept was not painted");
    let button = |pressed| egui::Event::PointerButton {
        pos: accept,
        button: egui::PointerButton::Primary,
        pressed,
        modifiers: egui::Modifiers::NONE,
    };
    paint(
        application,
        context,
        vec![egui::Event::PointerMoved(accept), button(true)],
    );
    paint(application, context, vec![button(false)]);
    assert_eq!(text(application), format!("{ORIGINAL}{PARTIAL}"));
    assert!(
        application
            .editor_state
            .editor_completion
            .inline
            .suggestion_count(view)
            .is_none()
    );
    taide_native_ui::editor_inline_suggest_toolbar::toggle_always_shown(context);
    for expected in [
        format!("{ORIGINAL}first "),
        format!("{ORIGINAL}first"),
        ORIGINAL.to_owned(),
    ] {
        paint(application, context, key(egui::Key::Z, command));
        assert_eq!(text(application), expected);
    }
    assert_eq!(std::fs::read_to_string(&fixture.path).unwrap(), ORIGINAL);
    eframe::App::on_exit(application);
    assert_eq!(application.services.tasks.tracked_count(), 0);
}

#[test]
fn 실제_ai_inline의_option_대괄호는_ghost가_보일_때만_키와_조합_글자를_소비한다() {
    const SUGGESTION: &str = "first second";
    const NEXT_GLYPH: &str = "\u{2018}";
    const PREVIOUS_GLYPH: &str = "\u{201C}";
    let mut fixture = fixture_with_view_state(
        "--native-inlay-hints",
        false,
        |_, _, _| true,
        None,
        ORIGINAL,
    );
    let application = fixture.application.as_mut().unwrap();
    let context = &fixture.context;
    let view = body_view(application, &fixture.path, &fixture.tab);
    let document = application.files[&fixture.path].id;
    {
        let mut settings = application.services.state.settings.write();
        settings.ai_auto_tab_enabled = true;
        settings.ai_provider = Some(taide_model::ai::AiProviderId::Omlx);
        settings.ai_model = Some("fixture".into());
        settings.keymap_overrides = Some(r#"[{"actionId":"monaco.editor.action.inlineSuggest.trigger","key":"q","mods":["mod"]}]"#.into());
    }
    application.editor_state.editor_completion.inline =
        crate::editor_ai_completion::State::with_complete(Arc::new(|_, request, _| {
            Box::pin(async move {
                Ok(taide_model::ai::AiTextResponse {
                    request_id: request.request_id,
                    text: Some(SUGGESTION.into()),
                })
            })
        }));
    let command = egui::Modifiers::MAC_CMD | egui::Modifiers::COMMAND;
    let text = |application: &NativeApplication| {
        application
            .store
            .documents()
            .snapshot(document)
            .unwrap()
            .rope
            .to_string()
    };
    let option_bracket = |key: egui::Key, glyph: &str| {
        let event = |pressed| egui::Event::Key {
            key,
            physical_key: Some(key),
            pressed,
            repeat: false,
            modifiers: egui::Modifiers::ALT,
        };
        vec![event(true), egui::Event::Text(glyph.into()), event(false)]
    };
    let body = crate::editor_context_menu::body(context, view).unwrap();
    context.memory_mut(|memory| memory.request_focus(body));
    paint(
        application,
        context,
        key(egui::Key::End, egui::Modifiers::COMMAND),
    );
    paint(application, context, key(egui::Key::Q, command));
    wait(application, context, "explicit ghost", |application| {
        application
            .editor_state
            .editor_completion
            .inline
            .suggestion_count(view)
            .is_some()
    });
    for (bracket, glyph) in [
        (egui::Key::CloseBracket, NEXT_GLYPH),
        (egui::Key::OpenBracket, PREVIOUS_GLYPH),
    ] {
        paint(application, context, option_bracket(bracket, glyph));
        assert_eq!(text(application), ORIGINAL);
        assert_eq!(
            application
                .editor_state
                .editor_completion
                .inline
                .suggestion_count(view),
            Some(1)
        );
    }
    let output = paint(application, context, Vec::new());
    assert!(text_contains(&output, "second"));
    paint(
        application,
        context,
        key(egui::Key::Escape, egui::Modifiers::NONE),
    );
    assert!(
        application
            .editor_state
            .editor_completion
            .inline
            .suggestion_count(view)
            .is_none()
    );
    paint(
        application,
        context,
        option_bracket(egui::Key::CloseBracket, NEXT_GLYPH),
    );
    assert_eq!(text(application), format!("{ORIGINAL}{NEXT_GLYPH}"));
    assert_eq!(std::fs::read_to_string(&fixture.path).unwrap(), ORIGINAL);
    eframe::App::on_exit(application);
    assert_eq!(application.services.tasks.tracked_count(), 0);
}
