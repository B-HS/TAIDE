use super::inlay_hints_tests::{
    body_view, fixture_with_view_state, has_no_file_observation, paint, quiesce_file_observations,
    settle_startup_observations, wait,
};
use super::*;
use std::sync::atomic::{AtomicBool, Ordering};
use taide_model::layout::PaneNode;

const TEXT: &str = "class\n  body\nend";
const BINARY: &[u8] = b"synthetic\0binary";
const AUXILIARY_SLOT: u32 = 1;
const TIER_LINE_WIDTH: usize = 1023;
const NOTICE_TEXT_SIZE: f32 = 12.0;
const NOTICE_LINE_HEIGHT: f32 = 16.0;
const NOTICE_PADDING: egui::Vec2 = egui::vec2(12.0, 4.0);
const NOTICE_ALPHA: f32 = 0.15;
const RESTORE_PAUSE_DEADLINE: std::time::Duration = std::time::Duration::from_secs(10);

struct RescanPause {
    forward: Arc<dyn EventSink>,
    state: AppState,
    entered: std::sync::mpsc::Sender<bool>,
    release: std::sync::Mutex<Option<std::sync::mpsc::Receiver<()>>>,
    announced: Arc<AtomicBool>,
}

impl EventSink for RescanPause {
    fn publish(&self, event: AppEvent) {
        let is_rescan = matches!(event, AppEvent::FsRescanRequired { .. });
        if is_rescan && let Some(release) = self.release.lock().unwrap().take() {
            let is_lock_free =
                futures_util::FutureExt::now_or_never(self.state.begin_mutation()).is_some();
            let _ = self.entered.send(is_lock_free);
            let _ = release.recv_timeout(RESTORE_PAUSE_DEADLINE);
        }
        self.forward.publish(event);
        if is_rescan {
            self.announced.store(true, Ordering::SeqCst);
        }
    }
}

struct PausedRestore {
    restore: tokio::task::JoinHandle<AppResult<()>>,
    release: std::sync::mpsc::Sender<()>,
    is_lock_free_at_rescan: bool,
    announced: Arc<AtomicBool>,
}

fn restore_with_paused_rescan(application: &NativeApplication) -> PausedRestore {
    let (entered, paused) = std::sync::mpsc::channel();
    let (release, released) = std::sync::mpsc::channel();
    let announced = Arc::new(AtomicBool::new(false));
    let services = &application.services;
    let restoring = Arc::new(AppServices::new(
        services.state.clone(),
        services.tasks.clone(),
        services.platform.clone(),
        services.secrets.clone(),
        services.ide_save_file.clone(),
        Arc::new(RescanPause {
            forward: services.events.clone(),
            state: services.state.clone(),
            entered,
            release: std::sync::Mutex::new(Some(released)),
            announced: announced.clone(),
        }),
    ));
    let restore = application.runtime.spawn(async move {
        crate::projects::NativeProjects::with_hook_reconcile(
            restoring,
            Arc::new(|_| Box::pin(async {})),
        )
        .restore_watchers()
        .await
    });
    let is_lock_free_at_rescan = paused
        .recv_timeout(RESTORE_PAUSE_DEADLINE)
        .expect("the slowed watcher restore reached its rescan");
    PausedRestore {
        restore,
        release,
        is_lock_free_at_rescan,
        announced,
    }
}

fn is_rescan_announced_before_settle_lock(
    application: &NativeApplication,
    paused: &PausedRestore,
) -> bool {
    let mut settle_lock = Box::pin(application.services.state.begin_mutation());
    if futures_util::FutureExt::now_or_never(&mut settle_lock).is_some() {
        paused.release.send(()).unwrap();
        return false;
    }
    paused.release.send(()).unwrap();
    let guard = application
        .runtime
        .block_on(async { tokio::time::timeout(RESTORE_PAUSE_DEADLINE, &mut settle_lock).await })
        .expect("the lock requested while the restore paused was granted");
    let is_announced = paused.announced.load(Ordering::SeqCst);
    drop(guard);
    is_announced
}

#[test]
fn 실제_파일_크기_등급은_host_로딩과_본문_입력에서_편집_읽기전용을_구분한다() {
    use super::inlay_hints_tests::key;
    use taide_model::file::{FileSizeTier, LARGE_FILE_BYTES, READ_ONLY_FILE_BYTES};
    for (bytes, tier, is_read_only) in [
        (LARGE_FILE_BYTES, FileSizeTier::Large, false),
        (READ_ONLY_FILE_BYTES, FileSizeTier::ReadOnly, true),
    ] {
        let mut fixture =
            fixture_with_view_state("--native-inlay-hints", false, |_, _, _| true, None, TEXT);
        let path = fixture
            .directory
            .join("project/tier.txt")
            .to_str()
            .unwrap()
            .to_owned();
        let line = format!("{}\n", "x".repeat(TIER_LINE_WIDTH));
        let text = line.repeat(usize::try_from(bytes).unwrap() / line.len());
        assert_eq!(u64::try_from(text.len()).unwrap(), bytes);
        std::fs::write(&path, &text).unwrap();
        let application = fixture.application.as_mut().unwrap();
        let context = &fixture.context;
        assert!(application.submit(HostCommand::Editor(
            crate::domains::editor::Command::OpenFileTab {
                project: fixture.project.clone(),
                pane: None,
                path: path.clone(),
                preview: false
            }
        )));
        wait(application, context, "actual tier loaded", |application| {
            application.files.contains_key(&path)
        });
        let snapshot = application.controller.snapshot();
        let tab = crate::tabs::tabs_in(&snapshot.layouts[&fixture.project].root)
            .into_iter()
            .find(|tab| matches!(&tab.kind, TabKind::File {path: current} if current == &path))
            .unwrap();
        let view = body_view(application, &path, &tab.id);
        let original = application
            .store
            .documents()
            .snapshot(application.files[&path].id)
            .unwrap();
        assert_eq!(original.metadata.tier, tier);
        assert_eq!(original.metadata.read_only, is_read_only);
        let output = paint(application, context, Vec::new());
        if is_read_only {
            let label = presentation::message(&application.locale, "editor.readOnlyLargeFile", &[]);
            let notice = output
                .shapes
                .iter()
                .find_map(|shape| match &shape.shape {
                    egui::Shape::Text(text) if text.galley.job.text == label => Some(text),
                    _ => None,
                })
                .unwrap();
            let line = notice.galley.rect.translate(notice.pos.to_vec2());
            assert_eq!(
                notice.galley.job.sections[0].format.font_id.size,
                NOTICE_TEXT_SIZE
            );
            assert_eq!(line.height(), NOTICE_LINE_HEIGHT);
            let band = line.expand2(NOTICE_PADDING);
            let fill = application
                .editor_state
                .banner_appearance
                .warning
                .gamma_multiply(NOTICE_ALPHA);
            assert!(output.shapes.iter().any(|shape| matches!(&shape.shape, egui::Shape::Rect(rect) if rect.fill == fill && rect.rect.left_top() == band.left_top() && rect.rect.bottom() == band.bottom() && rect.rect.right() > band.right())));
            assert!(taide_native_ui::button_audit::line_box_findings(&output, band).is_empty());
        }
        let focus = crate::editor_context_menu::body(context, view).unwrap();
        context.memory_mut(|memory| memory.request_focus(focus));
        paint(
            application,
            context,
            key(egui::Key::Home, egui::Modifiers::NONE),
        );
        paint(application, context, vec![egui::Event::Text("Z".into())]);
        let current = application.store.documents().snapshot(original.id).unwrap();
        assert_eq!(current.metadata.tier, tier);
        assert_eq!(current.metadata.read_only, is_read_only);
        if is_read_only {
            assert_eq!(current.revision, original.revision);
            assert_eq!(current.rope.to_string(), text);
            assert!(!current.dirty);
        } else {
            assert!(current.revision > original.revision);
            assert!(current.dirty);
            assert!(current.rope.to_string().starts_with('Z'));
        }
        assert_eq!(std::fs::read_to_string(&path).unwrap(), text);
        eframe::App::on_exit(application);
        assert_eq!(application.services.tasks.tracked_count(), 0);
    }
}

#[test]
fn 실제_거절_캐시는_보조_mirror의_수명_파일_변경과_프로젝트_종료를_따른다() {
    let mut fixture =
        fixture_with_view_state("--native-inlay-hints", false, |_, _, _| true, None, TEXT);
    let application = fixture.application.as_mut().unwrap();
    let context = &fixture.context;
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
    wait(application, context, "refused cache", |application| {
        application
            .editor_state
            .refused
            .contains(&fixture.peek_path)
    });
    let mut layout = application.services.state.layouts.read()[&fixture.project].clone();
    let first = crate::tabs::tabs_in(&layout.root)
        .into_iter()
        .find(|tab| matches!(&tab.kind, TabKind::File {path} if path == &fixture.peek_path))
        .unwrap()
        .id
        .clone();
    let pane = PaneId::new();
    let mirror = TabId::new();
    layout
        .auxiliary_windows
        .push(taide_model::layout::AuxWindowLayout {
            slot: AUXILIARY_SLOT,
            root: PaneNode::Leaf {
                id: pane.clone(),
                tabs: vec![Tab {
                    id: mirror.clone(),
                    kind: TabKind::File {
                        path: fixture.peek_path.clone(),
                    },
                    title: "mirror.rs".into(),
                    pinned: false,
                    preview: false,
                    dirty: false,
                    view_state: None,
                }],
                active: Some(mirror.clone()),
            },
            focused_pane: pane,
        });
    layout.revision += 1;
    taide_runtime::layout_actions::finish_mutation(
        application.services.events.as_ref(),
        &application.services.state,
        &fixture.project,
        &mut layout,
    );
    application
        .services
        .state
        .layouts
        .write()
        .insert(fixture.project.clone(), layout.clone());
    application
        .controller
        .apply_layouts(HashMap::from([(fixture.project.clone(), layout)]));
    application.shell.scope = WindowScope::Auxiliary {
        project: fixture.project.clone(),
        slot: AUXILIARY_SLOT,
    };
    let output = paint(application, context, Vec::new());
    let label = presentation::message(&application.locale, "editor.binaryOrTooLarge", &[]);
    assert!(output.shapes.iter().any(|shape| matches!(&shape.shape, egui::Shape::Text(text) if text.galley.job.text.contains(&label))));
    application.request_tab_close(first.clone());
    wait(
        application,
        context,
        "refused first tab closed",
        |application| {
            application.editor_state.pending_tab_close.is_none()
                && !crate::tabs::tabs_in(
                    &application.controller.snapshot().layouts[&fixture.project].root,
                )
                .iter()
                .any(|tab| tab.id == first)
        },
    );
    assert!(
        application
            .editor_state
            .refused
            .contains(&fixture.peek_path)
    );
    std::fs::write(&fixture.peek_path, TEXT).unwrap();
    application
        .services
        .events
        .publish(taide_model::app_event::AppEvent::FsChanged {
            project_id: fixture.project.clone(),
            change: taide_model::file::FsChange {
                kind: taide_model::file::FsChangeKind::Modified,
                paths: vec![fixture.peek_path.clone()],
                from_app: false,
            },
        });
    wait(
        application,
        context,
        "refused changed to text",
        |application| application.files.contains_key(&fixture.peek_path),
    );
    assert!(
        !application
            .editor_state
            .refused
            .contains(&fixture.peek_path)
    );
    let view = body_view(application, &fixture.peek_path, &mirror);
    let document = application
        .store
        .documents()
        .snapshot(application.store.views().get(view).unwrap().document)
        .unwrap();
    assert_eq!(document.rope.to_string(), TEXT);
    assert!(!document.dirty);
    let rejected = fixture
        .directory
        .join("project/rejected.rs")
        .to_str()
        .unwrap()
        .to_owned();
    std::fs::write(&rejected, BINARY).unwrap();
    application.shell.scope = WindowScope::Main;
    assert!(application.submit(HostCommand::Editor(
        crate::domains::editor::Command::OpenFileTab {
            project: fixture.project.clone(),
            pane: None,
            path: rejected.clone(),
            preview: false
        }
    )));
    wait(
        application,
        context,
        "refused before project close",
        |application| application.editor_state.refused.contains(&rejected),
    );
    assert!(application.submit(HostCommand::Shell(
        crate::domains::shell::Command::CloseProject(fixture.project.clone())
    )));
    wait(
        application,
        context,
        "refused project removed",
        |application| {
            !application
                .services
                .state
                .projects
                .read()
                .contains_key(&fixture.project)
                && application.editor_state.refused.is_empty()
        },
    );
    assert_eq!(std::fs::read(&rejected).unwrap(), BINARY);
    assert_eq!(std::fs::read_to_string(&fixture.path).unwrap(), TEXT);
    eframe::App::on_exit(application);
    assert_eq!(application.services.tasks.tracked_count(), 0);
}

#[test]
fn 실제_느린_감시자_복원은_재검사를_알린_뒤에만_잠금을_놓아_정착_뒤_재검사_관찰이_없다() {
    let mut fixture =
        fixture_with_view_state("--native-inlay-hints", false, |_, _, _| true, None, TEXT);
    let application = fixture.application.as_mut().unwrap();
    let context = &fixture.context;
    quiesce_file_observations(application, context, &fixture.project);
    let paused = restore_with_paused_rescan(application);
    let is_watcher_restored = application
        .services
        .state
        .watchers
        .read()
        .contains_key(&fixture.project);
    let is_announced_at_pause = paused.announced.load(Ordering::SeqCst);
    let is_announced_before_settle_lock =
        is_rescan_announced_before_settle_lock(application, &paused);
    application
        .runtime
        .block_on(paused.restore)
        .unwrap()
        .unwrap();
    assert!(is_watcher_restored);
    assert!(
        !is_announced_at_pause,
        "the paused restore must not have announced its rescan yet"
    );
    assert!(
        !paused.is_lock_free_at_rescan,
        "the watcher restore released the mutation lock before publishing its rescan, so settle_startup_observations could finish before that rescan's file observation"
    );
    assert!(
        is_announced_before_settle_lock,
        "a mutation lock requested while the restore paused at its rescan was granted before the rescan was announced, so settle_startup_observations could finish before that rescan's file observation"
    );
    settle_startup_observations(application, context, &fixture.project);
    wait(
        application,
        context,
        "frame after settled observations",
        |_| true,
    );
    assert!(
        has_no_file_observation(application),
        "a rescan observation arrived after the startup observations settled: pending={:?}; observing={:?}",
        application.editor_state.pending_file_observations,
        application.editor_state.observing_files
    );
    eframe::App::on_exit(application);
    assert_eq!(application.services.tasks.tracked_count(), 0);
}

#[test]
fn 실제_거절_파일은_전용_안내와_외부_열기를_표시하고_문서_모델을_생성하지_않는다() {
    for bytes in [
        None,
        Some(taide_model::file::REFUSED_FILE_BYTES),
        Some(u64::from(u32::MAX) + 1),
    ] {
        let mut fixture =
            fixture_with_view_state("--native-inlay-hints", false, |_, _, _| true, None, TEXT);
        let application = fixture.application.as_mut().unwrap();
        let context = &fixture.context;
        let view = body_view(application, &fixture.path, &fixture.tab);
        let original = application
            .store
            .documents()
            .snapshot(application.store.views().get(view).unwrap().document)
            .unwrap();
        if let Some(bytes) = bytes {
            std::fs::File::create(&fixture.peek_path)
                .unwrap()
                .set_len(bytes)
                .unwrap();
        } else {
            std::fs::write(&fixture.peek_path, BINARY).unwrap();
        }
        assert!(application.submit(HostCommand::Editor(
            crate::domains::editor::Command::OpenFileTab {
                project: fixture.project.clone(),
                pane: None,
                path: fixture.peek_path.clone(),
                preview: false,
            }
        )));
        let had_loading = AtomicBool::new(false);
        wait(application, context, "refused file loaded", |application| {
            if application
                .editor_state
                .loading
                .contains(&fixture.peek_path)
            {
                had_loading.store(true, Ordering::Release);
                return false;
            }
            had_loading.load(Ordering::Acquire)
        });
        let output = paint(application, context, Vec::new());
        for key in [
            "editor.cannotOpen",
            "editor.binaryOrTooLarge",
            "editor.openExternally",
        ] {
            let label = presentation::message(&application.locale, key, &[]);
            assert!(output.shapes.iter().any(|shape| matches!(&shape.shape, egui::Shape::Text(text) if text.galley.job.text.contains(&label))), "missing refused label {key}");
        }
        assert!(!application.files.contains_key(&fixture.peek_path));
        assert!(
            application
                .store
                .documents()
                .find(&taide_native_editor::document::DocumentKey::File(
                    PathBuf::from(&fixture.peek_path)
                ))
                .is_none()
        );
        let current = application.store.documents().snapshot(original.id).unwrap();
        assert_eq!(current.rope.to_string(), TEXT);
        assert_eq!(current.revision, original.revision);
        assert!(!current.dirty);
        assert_eq!(std::fs::read_to_string(&fixture.path).unwrap(), TEXT);
        if let Some(bytes) = bytes {
            assert_eq!(std::fs::metadata(&fixture.peek_path).unwrap().len(), bytes);
        } else {
            assert_eq!(std::fs::read(&fixture.peek_path).unwrap(), BINARY);
        }
    }
}

#[test]
fn 실제_읽기_실패_탭을_마지막으로_닫고_다시_열면_오류_캐시가_정상_본문을_막지_않는다() {
    let mut fixture =
        fixture_with_view_state("--native-inlay-hints", false, |_, _, _| true, None, TEXT);
    let application = fixture.application.as_mut().unwrap();
    let context = &fixture.context;
    let failed = TabId::new();
    let failed_path = fixture
        .directory
        .join("project/missing.rs")
        .to_str()
        .unwrap()
        .to_owned();
    let mut layout = application.services.state.layouts.read()[&fixture.project].clone();
    let PaneNode::Leaf { tabs, active, .. } = &mut layout.root else {
        panic!("expected fixture leaf")
    };
    tabs.push(Tab {
        id: failed.clone(),
        kind: TabKind::File {
            path: failed_path.clone(),
        },
        title: "missing.rs".into(),
        pinned: false,
        preview: false,
        dirty: false,
        view_state: None,
    });
    *active = Some(failed.clone());
    layout.revision += 1;
    taide_runtime::layout_actions::finish_mutation(
        application.services.events.as_ref(),
        &application.services.state,
        &fixture.project,
        &mut layout,
    );
    application
        .services
        .state
        .layouts
        .write()
        .insert(fixture.project.clone(), layout.clone());
    application
        .controller
        .apply_layouts(HashMap::from([(fixture.project.clone(), layout)]));
    wait(
        application,
        context,
        "missing file failure",
        |application| application.editor_state.failed.contains_key(&failed_path),
    );
    application.request_tab_close(failed.clone());
    wait(application, context, "failed tab closed", |application| {
        application.editor_state.pending_tab_close.is_none()
            && !crate::tabs::tabs_in(
                &application.controller.snapshot().layouts[&fixture.project].root,
            )
            .iter()
            .any(|tab| tab.id == failed)
    });
    assert!(
        !application.editor_state.failed.contains_key(&failed_path),
        "last failed tab retained a stale error"
    );
    std::fs::write(&failed_path, TEXT).unwrap();
    assert!(application.submit(HostCommand::Editor(
        crate::domains::editor::Command::OpenFileTab {
            project: fixture.project.clone(),
            pane: None,
            path: failed_path.clone(),
            preview: false
        }
    )));
    wait(
        application,
        context,
        "reopened normal file",
        |application| application.files.contains_key(&failed_path),
    );
    let document = application
        .store
        .documents()
        .snapshot(application.files[&failed_path].id)
        .unwrap();
    assert_eq!(document.rope.to_string(), TEXT);
    assert!(!document.dirty);
    assert_eq!(std::fs::read_to_string(&failed_path).unwrap(), TEXT);
}

const MOVED_FROM: &str = "moved-from.rs";
const RESTORED_TEXT: &str = "fresh\n  restored\nend";
const STALE_LINE: &str = "body";
const RESTORED_LINE: &str = "restored";
const OBSERVATION_FAILURE: &str = "file observation";
const HINTLESS_LSP_MODE: &str = "--native-inlay-hints-empty";

fn publish_file_change(
    application: &NativeApplication,
    project: &ProjectId,
    path: &str,
    kind: taide_model::file::FsChangeKind,
) {
    application
        .services
        .events
        .publish(taide_model::app_event::AppEvent::FsChanged {
            project_id: project.clone(),
            change: taide_model::file::FsChange {
                kind,
                paths: vec![path.into()],
                from_app: false,
            },
        });
}

fn is_synced(application: &NativeApplication, project: &ProjectId, document: DocumentId) -> bool {
    application
        .editor_state
        .lsp
        .as_ref()
        .is_some_and(|lsp| lsp.is_synced(project, document))
}

#[test]
fn 실제_외부_삭제로_관찰이_실패하면_편집기_자리_인라인_오류와_lsp_제외를_유지하고_다음_관찰_성공에_회복한다()
 {
    use super::inlay_hints_tests::text_contains;
    use taide_model::file::FsChangeKind;
    let mut fixture = fixture_with_view_state(HINTLESS_LSP_MODE, false, |_, _, _| true, None, TEXT);
    let path = fixture.path.clone();
    let project = fixture.project.clone();
    let application = fixture.application.as_mut().unwrap();
    let context = &fixture.context;
    let document = application.files[&path].id;
    wait(
        application,
        context,
        "visible document synced",
        |application| is_synced(application, &project, document),
    );
    assert!(text_contains(
        &paint(application, context, Vec::new()),
        STALE_LINE
    ));
    let toasts = application.toasts.inspection().len();

    std::fs::remove_file(&path).unwrap();
    publish_file_change(application, &project, &path, FsChangeKind::Removed);
    wait(application, context, "observation failure", |application| {
        application.editor_state.failed.contains_key(&path)
            && application.editor_state.observing_files.is_empty()
            && !is_synced(application, &project, document)
    });
    let message =
        crate::toast::describe_error(&application.locale, &application.editor_state.failed[&path]);
    let output = paint(application, context, Vec::new());
    assert!(text_contains(&output, &message));
    assert!(!text_contains(&output, STALE_LINE));
    assert!(application.store.documents().snapshot(document).is_ok());

    publish_file_change(application, &project, &path, FsChangeKind::Modified);
    eframe::App::logic(application, context, &mut eframe::Frame::_new_kittest());
    let output = paint(application, context, Vec::new());
    assert!(application.editor_state.failed.contains_key(&path));
    assert!(text_contains(&output, &message));
    assert!(!text_contains(&output, STALE_LINE));
    assert!(!is_synced(application, &project, document));
    wait(
        application,
        context,
        "repeated observation failure",
        |application| {
            application.editor_state.observing_files.is_empty()
                && application
                    .editor_state
                    .pending_file_observations
                    .is_empty()
                && application.editor_state.failed.contains_key(&path)
        },
    );
    assert!(!is_synced(application, &project, document));

    std::fs::write(&path, RESTORED_TEXT).unwrap();
    publish_file_change(application, &project, &path, FsChangeKind::Created);
    wait(
        application,
        context,
        "observation recovered",
        |application| {
            !application.editor_state.failed.contains_key(&path)
                && is_synced(application, &project, document)
        },
    );
    let restored = application.store.documents().snapshot(document).unwrap();
    assert_eq!(restored.rope.to_string(), RESTORED_TEXT);
    assert!(!restored.dirty);
    let output = paint(application, context, Vec::new());
    assert!(text_contains(&output, RESTORED_LINE));
    assert!(!text_contains(&output, &message));
    assert_eq!(application.toasts.inspection().len(), toasts);
    assert!(
        !application
            .failure_log
            .logged
            .iter()
            .any(|logged| logged.contains(OBSERVATION_FAILURE))
    );
}

#[test]
fn 실제_옮기기_전_경로로_제출된_관찰이_늦게_실패해도_지금_경로를_인라인_오류로_바꾸지_않는다() {
    use super::inlay_hints_tests::text_contains;
    use taide_native_editor::document::DocumentKey;
    let mut fixture =
        fixture_with_view_state("--native-inlay-hints", false, |_, _, _| true, None, TEXT);
    let path = fixture.path.clone();
    let context = fixture.context.clone();
    let application = fixture.application.as_mut().unwrap();
    let document = application.files[&path].id;
    let DocumentKey::File(current) = application
        .store
        .documents()
        .snapshot(document)
        .unwrap()
        .key
    else {
        panic!("file document");
    };
    let not_found = || taide_model::error::AppError::NotFound(MOVED_FROM.into());

    application.apply_editor_reply(
        &context,
        crate::domains::editor::Reply::ObservedFile {
            document,
            path: current
                .with_file_name(MOVED_FROM)
                .to_string_lossy()
                .into_owned(),
            result: Err(not_found()),
        },
    );
    assert!(!application.editor_state.failed.contains_key(&path));
    assert!(text_contains(
        &paint(application, &context, Vec::new()),
        STALE_LINE
    ));

    application.apply_editor_reply(
        &context,
        crate::domains::editor::Reply::ObservedFile {
            document,
            path: current.to_string_lossy().into_owned(),
            result: Err(not_found()),
        },
    );
    assert!(application.editor_state.failed.contains_key(&path));
}
