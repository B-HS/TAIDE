use super::*;
use crate::application::inlay_hints_tests::{
    Fixture, body_view, fixture_with_provider, has_no_file_observation, key, paint,
    quiesce_file_observations, wait,
};
use crate::application::selection_ranges_tests::run_palette;
use taide_native_editor::symbol_locations::{Kind, Mode};
use taide_native_editor::view::{Selection, SelectionSet};

const DEADLINE: Duration = Duration::from_secs(10);
const DEFINITION_BYTE: usize = 12;
const LINK_FRAGMENT: &str = "L2,5";
const BREADCRUMB_POSITION: (f64, f64) = (1.0, 1.0);
const CROSS_FILE_MODE: &str = "--native-locations-cross-file";
const WORKSPACE_SYMBOLS_MODE: &str = "--native-workspace-symbols-folding-highlights";
const WORKSPACE_QUERY: &str = "query";
const WORKSPACE_SYMBOL_COUNT: usize = 2;
const PEEK_DEFINITION: &str = "monaco.editor.action.peekDefinition";
const NO_MODIFIERS: egui::Modifiers = egui::Modifiers::NONE;
const MARKER_MODE: &str = "--native-code-actions";
const MARKER_BYTE: usize = 12;
const MARKER_TARGET_POSITION: u64 = 1;

#[derive(Clone, Copy, Debug)]
enum Activation {
    BeforeOpen,
    AfterOpen,
}

fn location_fixture() -> Fixture {
    fixture_with_provider(CROSS_FILE_MODE, false, |application, project, document| {
        application.editor_state.lsp.as_ref().is_some_and(|lsp| {
            !lsp.location_providers(
                project,
                &application.store.documents().snapshot(document).unwrap(),
                Kind::Definition,
            )
            .is_empty()
        })
    })
}

fn acquire_mutation(
    application: &mut NativeApplication,
    context: &egui::Context,
    phase: &str,
) -> tokio::sync::OwnedMutexGuard<()> {
    let state = application.services.state.clone();
    let acquiring = application
        .runtime
        .spawn(async move { state.begin_owned_mutation().await });
    wait(application, context, phase, |_| acquiring.is_finished());
    application.runtime.block_on(acquiring).unwrap()
}

pub(super) fn place_caret(application: &mut NativeApplication, view: ViewId, byte: usize) {
    let current = application.store.views().get(view).unwrap().clone();
    application
        .store
        .set_view_state(
            view,
            SelectionSet {
                primary: 0,
                selections: vec![Selection {
                    anchor: byte,
                    head: byte,
                }],
            },
            current.scroll,
            current.folds,
        )
        .unwrap();
}

pub(super) fn focus_body(
    application: &mut NativeApplication,
    context: &egui::Context,
    view: ViewId,
) {
    paint(application, context, Vec::new());
    let id = crate::editor_context_menu::body(context, view).unwrap();
    context.memory_mut(|memory| memory.request_focus(id));
    paint(application, context, Vec::new());
}

fn paint_until(
    application: &mut NativeApplication,
    context: &egui::Context,
    phase: &str,
    ready: impl Fn(&NativeApplication) -> bool,
) {
    let runtime = application.runtime.handle().clone();
    let result = runtime.block_on(async {
        tokio::time::timeout(DEADLINE, async {
            loop {
                paint(application, context, Vec::new());
                if ready(application) {
                    return;
                }
                crate::idle_step::idle_async(context).await;
            }
        })
        .await
    });
    assert!(result.is_ok(), "phase={phase}");
}

fn wait_before_paint(
    application: &mut NativeApplication,
    context: &egui::Context,
    phase: &str,
    ready: impl Fn(&NativeApplication) -> bool,
) {
    let runtime = application.runtime.handle().clone();
    let result = runtime.block_on(async {
        tokio::time::timeout(DEADLINE, async {
            loop {
                eframe::App::logic(application, context, &mut eframe::Frame::_new_kittest());
                if ready(application) {
                    return;
                }
                paint(application, context, Vec::new());
                crate::idle_step::idle_async(context).await;
            }
        })
        .await
    });
    assert!(result.is_ok(), "phase={phase}");
}

fn settle_without_frames(
    application: &NativeApplication,
    phase: &str,
    ready: impl Fn(&NativeApplication) -> bool,
) {
    assert!(
        has_no_file_observation(application) && application.editor_state.loading.is_empty(),
        "phase={phase}; a file observation or document load would hold the mutation lock while frames stop: pending={:?}; observing={:?}; loading={}",
        application.editor_state.pending_file_observations,
        application.editor_state.observing_files,
        application.editor_state.loading.len()
    );
    let runtime = application.runtime.handle().clone();
    let result = runtime.block_on(async {
        tokio::time::timeout(DEADLINE, async {
            while !ready(application) {
                crate::idle_step::idle_async(None).await;
            }
        })
        .await
    });
    assert!(result.is_ok(), "phase={phase}");
}

fn active_tab(application: &NativeApplication, project: &ProjectId, pane: &PaneId) -> Option<Tab> {
    let layouts = application.services.state.layouts.read();
    taide_layout::service::all_roots(layouts.get(project)?)
        .find_map(|root| taide_native_ui::snapshot::active_tab(root, pane))
        .cloned()
}

fn active_file_tab(
    application: &NativeApplication,
    project: &ProjectId,
    pane: &PaneId,
    path: &str,
) -> Option<TabId> {
    active_tab(application, project, pane)
        .filter(|tab| matches!(&tab.kind, TabKind::File { path: candidate } if candidate == path))
        .map(|tab| tab.id)
}

fn has_tab(application: &NativeApplication, project: &ProjectId, tab: &TabId) -> bool {
    application
        .services
        .state
        .layouts
        .read()
        .get(project)
        .is_some_and(|layout| {
            taide_layout::service::all_roots(layout)
                .flat_map(crate::tabs::tabs_in)
                .any(|candidate| &candidate.id == tab)
        })
}

fn has_file_tab(application: &NativeApplication, project: &ProjectId, path: &str) -> bool {
    application
        .services
        .state
        .layouts
        .read()
        .get(project)
        .is_some_and(|layout| {
            taide_layout::service::all_roots(layout)
                .flat_map(crate::tabs::tabs_in)
                .any(|tab| matches!(&tab.kind, TabKind::File { path: candidate } if candidate == path))
        })
}

fn view_in(
    application: &NativeApplication,
    path: &str,
    pane: &PaneId,
    tab: &TabId,
) -> Option<ViewId> {
    let file = application.files.get(path)?;
    application
        .store
        .views()
        .for_document(file.id)
        .find(|view| &view.key.pane == pane && &view.key.tab == tab)
        .map(|view| view.id)
}

fn caret_is(
    application: &NativeApplication,
    path: &str,
    pane: &PaneId,
    tab: &TabId,
    byte: usize,
) -> bool {
    view_in(application, path, pane, tab).is_some_and(|view| {
        application
            .store
            .views()
            .get(view)
            .unwrap()
            .selection
            .selections
            == vec![Selection {
                anchor: byte,
                head: byte,
            }]
    })
}

fn layout_revision(application: &NativeApplication, project: &ProjectId) -> u32 {
    application.services.state.layouts.read()[project].revision
}

fn shell_snapshot_shows(
    application: &NativeApplication,
    project: &ProjectId,
    pane: &PaneId,
    tab: &TabId,
) -> bool {
    application
        .controller
        .snapshot()
        .layouts
        .get(project)
        .is_some_and(|layout| {
            layout.revision == layout_revision(application, project)
                && taide_layout::service::all_roots(layout)
                    .find_map(|root| taide_native_ui::snapshot::active_tab(root, pane))
                    .is_some_and(|active| &active.id == tab)
        })
}

fn activate_holding_lock(application: &NativeApplication, project: &ProjectId, tab: &TabId) {
    let mut layouts = application.services.state.layouts.read().clone();
    let layout = layouts.get_mut(project).unwrap();
    taide_layout::service::activate_tab(layout, tab).unwrap();
    layout_actions::finish_mutation(
        application.services.events.as_ref(),
        &application.services.state,
        project,
        layout,
    );
    *application.services.state.layouts.write() = layouts;
}

fn activate_after_open(application: &NativeApplication, project: &ProjectId, tab: &TabId) {
    let state = application.services.state.clone();
    let runtime = application.runtime.handle().clone();
    let guard = runtime
        .block_on(async { tokio::time::timeout(DEADLINE, state.begin_mutation()).await })
        .unwrap_or_else(|elapsed| {
            panic!(
                "mutation lock after open: {elapsed:?}; pending_replies={:?}; loading={}; pending_observations={:?}; observing={:?}; tasks={}",
                application
                    .bridge
                    .as_ref()
                    .map(crate::host::HostBridge::pending_replies),
                application.editor_state.loading.len(),
                application.editor_state.pending_file_observations,
                application.editor_state.observing_files,
                application.services.tasks.tracked_count()
            )
        });
    activate_holding_lock(application, project, tab);
    drop(guard);
}

fn visible_toasts(application: &mut NativeApplication) -> Vec<String> {
    application
        .toasts
        .main()
        .inspection()
        .into_iter()
        .filter(|toast| !toast.is_dismissed)
        .map(|toast| toast.title)
        .collect()
}

fn breadcrumb_reveal(
    application: &mut NativeApplication,
    context: &egui::Context,
    tab: &TabId,
    path: &str,
) -> Option<crate::editor_reveal::Position> {
    let runtime = application.runtime.handle().clone();
    runtime
        .block_on(async {
            tokio::time::timeout(DEADLINE, async {
                loop {
                    eframe::App::logic(application, context, &mut eframe::Frame::_new_kittest());
                    if let Some(position) = application.reveals.consume(
                        tab,
                        path,
                        egui::ViewportId::ROOT,
                        Instant::now(),
                    ) {
                        return position;
                    }
                    crate::idle_step::idle_async(context).await;
                }
            })
            .await
        })
        .ok()
}

#[test]
fn 실제_정의_이동은_열기_앞뒤에_낀_탭_활성화와_무관하게_대상_탭의_정의로_이동한다() {
    for activation in [Activation::BeforeOpen, Activation::AfterOpen] {
        let mut fixture = location_fixture();
        let application = fixture.application.as_mut().unwrap();
        let context = &fixture.context;
        quiesce_file_observations(application, context, &fixture.project);
        let source = body_view(application, &fixture.path, &fixture.tab);
        let pane = application
            .store
            .views()
            .get(source)
            .unwrap()
            .key
            .pane
            .clone();
        let toasts = visible_toasts(application);
        place_caret(application, source, 0);
        focus_body(application, context, source);
        let guard = matches!(activation, Activation::BeforeOpen)
            .then(|| acquire_mutation(application, context, "mutation lock before open"));
        paint(application, context, key(egui::Key::F12, NO_MODIFIERS));
        wait_before_paint(
            application,
            context,
            "definition open submitted",
            |application| {
                application
                    .editor_state
                    .editor_locations
                    .current(source)
                    .is_some_and(|session| session.model.is_some())
            },
        );
        match activation {
            Activation::BeforeOpen => {
                activate_holding_lock(application, &fixture.project, &fixture.tab);
                drop(guard);
            }
            Activation::AfterOpen => {
                settle_without_frames(application, "definition opened", |application| {
                    active_file_tab(application, &fixture.project, &pane, &fixture.peek_path)
                        .is_some()
                });
                let destination =
                    active_file_tab(application, &fixture.project, &pane, &fixture.peek_path)
                        .unwrap();
                activate_after_open(application, &fixture.project, &destination);
            }
        }
        wait(
            application,
            context,
            "definition navigation",
            |application| {
                active_file_tab(application, &fixture.project, &pane, &fixture.peek_path)
                    .is_some_and(|tab| {
                        caret_is(
                            application,
                            &fixture.peek_path,
                            &pane,
                            &tab,
                            DEFINITION_BYTE,
                        )
                    })
            },
        );
        assert!(
            application
                .editor_state
                .editor_locations
                .current(source)
                .is_none(),
            "{activation:?}"
        );
        assert_eq!(visible_toasts(application), toasts, "{activation:?}");
    }
}

#[test]
fn 실제_peek의_다른_파일_참조_이동은_열기_뒤에_낀_탭_활성화와_무관하게_이동하고_peek을_옮긴다() {
    let mut fixture = location_fixture();
    let application = fixture.application.as_mut().unwrap();
    let context = &fixture.context;
    quiesce_file_observations(application, context, &fixture.project);
    let owner = body_view(application, &fixture.path, &fixture.tab);
    let pane = application
        .store
        .views()
        .get(owner)
        .unwrap()
        .key
        .pane
        .clone();
    let toasts = visible_toasts(application);
    place_caret(application, owner, 0);
    focus_body(application, context, owner);
    run_palette(application, context, PEEK_DEFINITION);
    wait(application, context, "peek preview", |application| {
        application
            .editor_state
            .editor_locations
            .current(owner)
            .is_some_and(|session| session.shown && session.preview.is_some())
    });
    focus_body(application, context, owner);
    paint(application, context, key(egui::Key::F4, NO_MODIFIERS));
    settle_without_frames(application, "peek reference opened", |application| {
        active_file_tab(application, &fixture.project, &pane, &fixture.peek_path).is_some()
    });
    let destination =
        active_file_tab(application, &fixture.project, &pane, &fixture.peek_path).unwrap();
    activate_after_open(application, &fixture.project, &destination);
    wait(
        application,
        context,
        "peek reference navigation",
        |application| {
            caret_is(
                application,
                &fixture.peek_path,
                &pane,
                &destination,
                DEFINITION_BYTE,
            ) && view_in(application, &fixture.peek_path, &pane, &destination).is_some_and(|view| {
                application
                    .editor_state
                    .editor_locations
                    .current(view)
                    .is_some_and(|session| session.shown)
            })
        },
    );
    assert!(
        application
            .editor_state
            .editor_locations
            .current(owner)
            .is_none()
    );
    assert_eq!(visible_toasts(application), toasts);
}

#[test]
fn 실제_workspace_심볼_이동은_열기_앞뒤에_낀_탭_활성화와_무관하게_심볼_위치로_이동한다() {
    for activation in [Activation::BeforeOpen, Activation::AfterOpen] {
        let mut fixture = fixture_with_provider(WORKSPACE_SYMBOLS_MODE, false, |_, _, _| true);
        let application = fixture.application.as_mut().unwrap();
        let context = &fixture.context;
        quiesce_file_observations(application, context, &fixture.project);
        let view = body_view(application, &fixture.path, &fixture.tab);
        let pane = application
            .store
            .views()
            .get(view)
            .unwrap()
            .key
            .pane
            .clone();
        let toasts = visible_toasts(application);
        place_caret(application, view, 0);
        application.reconcile_lsp();
        application.commands_state.palette.open(
            context,
            taide_native_ui::command_registry::PaletteEntry::WorkspaceSymbols,
        );
        paint(application, context, Vec::new());
        paint(application, context, Vec::new());
        paint(
            application,
            context,
            vec![egui::Event::Text(WORKSPACE_QUERY.into())],
        );
        wait(application, context, "workspace symbols", |application| {
            let index = application
                .explorer_search_state
                .workspace_symbols
                .index(Some(&fixture.project));
            !index.is_pending
                && index
                    .entries
                    .is_some_and(|symbols| symbols.len() == WORKSPACE_SYMBOL_COUNT)
        });
        let guard = matches!(activation, Activation::BeforeOpen)
            .then(|| acquire_mutation(application, context, "mutation lock before open"));
        let revision = layout_revision(application, &fixture.project);
        paint(application, context, key(egui::Key::Enter, NO_MODIFIERS));
        assert!(!application.commands_state.palette.is_open());
        match activation {
            Activation::BeforeOpen => {
                activate_holding_lock(application, &fixture.project, &fixture.tab);
                drop(guard);
            }
            Activation::AfterOpen => {
                settle_without_frames(application, "workspace symbol opened", |application| {
                    layout_revision(application, &fixture.project) > revision
                });
                activate_after_open(application, &fixture.project, &fixture.tab);
            }
        }
        wait(
            application,
            context,
            "workspace symbol navigation",
            |application| {
                caret_is(
                    application,
                    &fixture.path,
                    &pane,
                    &fixture.tab,
                    DEFINITION_BYTE,
                )
            },
        );
        assert_eq!(visible_toasts(application), toasts, "{activation:?}");
    }
}

#[test]
fn 실제_문서_링크_파일_열기는_열기_뒤에_낀_탭_활성화와_무관하게_링크_위치로_이동한다() {
    let mut fixture = location_fixture();
    let application = fixture.application.as_mut().unwrap();
    let context = &fixture.context;
    quiesce_file_observations(application, context, &fixture.project);
    let source = body_view(application, &fixture.path, &fixture.tab);
    let source_key = application.store.views().get(source).unwrap().key.clone();
    let pane = source_key.pane.clone();
    let toasts = visible_toasts(application);
    let mut uri = url::Url::from_file_path(&fixture.peek_path).unwrap();
    uri.set_fragment(Some(LINK_FRAGMENT));
    let request = crate::editor_documentation::FileRequest::new(
        fixture.project.clone(),
        source_key,
        &uri,
        egui::ViewportId::ROOT,
    )
    .unwrap();
    assert!(
        application.submit(HostCommand::Editor(super::Command::OpenDocumentationFile(
            request
        )))
    );
    settle_without_frames(application, "documentation link opened", |application| {
        active_file_tab(application, &fixture.project, &pane, &fixture.peek_path).is_some()
    });
    let destination =
        active_file_tab(application, &fixture.project, &pane, &fixture.peek_path).unwrap();
    activate_after_open(application, &fixture.project, &destination);
    wait(
        application,
        context,
        "documentation link navigation",
        |application| {
            caret_is(
                application,
                &fixture.peek_path,
                &pane,
                &destination,
                DEFINITION_BYTE,
            )
        },
    );
    assert_eq!(visible_toasts(application), toasts);
}

#[test]
fn 실제_breadcrumb_파일_열기는_열기_뒤에_낀_탭_활성화와_무관하게_파일_처음으로_이동을_예약한다() {
    let mut fixture = location_fixture();
    let application = fixture.application.as_mut().unwrap();
    let context = &fixture.context;
    quiesce_file_observations(application, context, &fixture.project);
    let source = body_view(application, &fixture.path, &fixture.tab);
    let pane = application
        .store
        .views()
        .get(source)
        .unwrap()
        .key
        .pane
        .clone();
    let toasts = visible_toasts(application);
    let document = application.files[&fixture.path].id;
    let snapshot = application.store.documents().snapshot(document).unwrap();
    let breadcrumb = crate::breadcrumbs::Source {
        project: fixture.project.clone(),
        pane: pane.clone(),
        tab: fixture.tab.clone(),
        path: fixture.path.clone(),
        document,
        revision: snapshot.revision,
        language: snapshot.metadata.language_id.clone(),
        generation: 0,
    };
    assert!(
        application.submit(HostCommand::Editor(super::Command::OpenBreadcrumbFile {
            source: breadcrumb,
            path: fixture.peek_path.clone(),
            viewport: egui::ViewportId::ROOT,
        }))
    );
    settle_without_frames(application, "breadcrumb opened", |application| {
        active_file_tab(application, &fixture.project, &pane, &fixture.peek_path).is_some()
    });
    let destination =
        active_file_tab(application, &fixture.project, &pane, &fixture.peek_path).unwrap();
    activate_after_open(application, &fixture.project, &destination);
    let position = breadcrumb_reveal(application, context, &destination, &fixture.peek_path)
        .expect("breadcrumb reveal");
    assert_eq!((position.line, position.column), BREADCRUMB_POSITION);
    assert_eq!(visible_toasts(application), toasts);
}

#[test]
fn 실제_정의_이동의_열기가_잠금을_기다리는_동안_같은_원본의_새_요청이_오면_옛_열기는_적용하지_않는다()
 {
    let mut fixture = location_fixture();
    let application = fixture.application.as_mut().unwrap();
    let context = &fixture.context;
    quiesce_file_observations(application, context, &fixture.project);
    let source = body_view(application, &fixture.path, &fixture.tab);
    let pane = application
        .store
        .views()
        .get(source)
        .unwrap()
        .key
        .pane
        .clone();
    let toasts = visible_toasts(application);
    place_caret(application, source, 0);
    focus_body(application, context, source);
    let guard = acquire_mutation(application, context, "mutation lock before open");
    paint(application, context, key(egui::Key::F12, NO_MODIFIERS));
    wait_before_paint(
        application,
        context,
        "definition open submitted",
        |application| {
            application
                .editor_state
                .editor_locations
                .current(source)
                .is_some_and(|session| session.model.is_some())
        },
    );
    run_palette(application, context, PEEK_DEFINITION);
    wait(application, context, "newer peek request", |application| {
        application
            .editor_state
            .editor_locations
            .current(source)
            .is_some_and(|session| session.request.mode == Mode::Peek && session.shown)
    });
    drop(guard);
    wait(application, context, "newer peek preview", |application| {
        application
            .editor_state
            .editor_locations
            .current(source)
            .is_some_and(|session| session.request.mode == Mode::Peek && session.preview.is_some())
    });
    assert_eq!(
        active_tab(application, &fixture.project, &pane).map(|tab| tab.id),
        Some(fixture.tab.clone())
    );
    assert!(!has_file_tab(
        application,
        &fixture.project,
        &fixture.peek_path
    ));
    assert_eq!(visible_toasts(application), toasts);
}

#[test]
fn 실제_정의_이동은_응답_적용_전에_대상_탭이_닫히면_이동을_버리고_원본_탭을_보존한다() {
    let mut fixture = location_fixture();
    let application = fixture.application.as_mut().unwrap();
    let context = &fixture.context;
    quiesce_file_observations(application, context, &fixture.project);
    let source = body_view(application, &fixture.path, &fixture.tab);
    let pane = application
        .store
        .views()
        .get(source)
        .unwrap()
        .key
        .pane
        .clone();
    let toasts = visible_toasts(application);
    place_caret(application, source, 0);
    focus_body(application, context, source);
    paint(application, context, key(egui::Key::F12, NO_MODIFIERS));
    wait_before_paint(
        application,
        context,
        "definition open submitted",
        |application| {
            application
                .editor_state
                .editor_locations
                .current(source)
                .is_some_and(|session| session.model.is_some())
        },
    );
    settle_without_frames(application, "definition opened", |application| {
        active_file_tab(application, &fixture.project, &pane, &fixture.peek_path).is_some()
    });
    let destination =
        active_file_tab(application, &fixture.project, &pane, &fixture.peek_path).unwrap();
    assert!(
        application.submit(HostCommand::Editor(super::Command::CloseTab {
            tab: destination.clone(),
            discard: false,
        }))
    );
    paint_until(application, context, "destination closed", |application| {
        !has_tab(application, &fixture.project, &destination)
    });
    wait(application, context, "source restored", |application| {
        active_tab(application, &fixture.project, &pane).is_some_and(|tab| tab.id == fixture.tab)
            && caret_is(application, &fixture.path, &pane, &fixture.tab, 0)
    });
    assert!(
        application
            .editor_state
            .editor_locations
            .take_navigation(
                &destination,
                &fixture.peek_path,
                egui::ViewportId::ROOT,
                Instant::now()
            )
            .is_none()
    );
    assert!(
        application
            .reveals
            .consume(
                &destination,
                &fixture.peek_path,
                egui::ViewportId::ROOT,
                Instant::now()
            )
            .is_none()
    );
    assert_eq!(visible_toasts(application), toasts);
}

fn has_focus(context: &egui::Context, view: ViewId) -> bool {
    crate::editor_context_menu::body(context, view)
        .is_some_and(|body| context.memory(|memory| memory.has_focus(body)))
}

#[test]
fn 실제_정의_이동의_응답_전에_사용자가_원본_탭으로_옮기면_탭과_포커스를_그대로_두고_대상_탭을_다시_열면_정의로_이동한다()
 {
    let mut fixture = location_fixture();
    let application = fixture.application.as_mut().unwrap();
    let context = &fixture.context;
    quiesce_file_observations(application, context, &fixture.project);
    let source = body_view(application, &fixture.path, &fixture.tab);
    let pane = application
        .store
        .views()
        .get(source)
        .unwrap()
        .key
        .pane
        .clone();
    let toasts = visible_toasts(application);
    place_caret(application, source, 0);
    focus_body(application, context, source);
    paint(application, context, key(egui::Key::F12, NO_MODIFIERS));
    wait_before_paint(
        application,
        context,
        "definition open submitted",
        |application| {
            application
                .editor_state
                .editor_locations
                .current(source)
                .is_some_and(|session| session.model.is_some())
        },
    );
    settle_without_frames(application, "definition opened", |application| {
        active_file_tab(application, &fixture.project, &pane, &fixture.peek_path).is_some()
    });
    let destination =
        active_file_tab(application, &fixture.project, &pane, &fixture.peek_path).unwrap();
    activate_after_open(application, &fixture.project, &fixture.tab);
    settle_without_frames(
        application,
        "shell snapshot after the user returned to the source tab",
        |application| shell_snapshot_shows(application, &fixture.project, &pane, &fixture.tab),
    );
    wait(
        application,
        context,
        "definition reply after the user returned to the source tab",
        |application| {
            application
                .editor_state
                .editor_locations
                .current(source)
                .is_none()
        },
    );
    assert_eq!(
        active_tab(application, &fixture.project, &pane).map(|tab| tab.id),
        Some(fixture.tab.clone())
    );
    assert!(caret_is(application, &fixture.path, &pane, &fixture.tab, 0));
    assert!(has_focus(context, source));
    assert!(has_tab(application, &fixture.project, &destination));
    assert!(!caret_is(
        application,
        &fixture.peek_path,
        &pane,
        &destination,
        DEFINITION_BYTE
    ));
    assert_eq!(visible_toasts(application), toasts);

    let guard = acquire_mutation(
        application,
        context,
        "mutation lock to reopen the destination",
    );
    activate_holding_lock(application, &fixture.project, &destination);
    drop(guard);
    wait(
        application,
        context,
        "definition navigation after reopening the destination",
        |application| {
            active_file_tab(application, &fixture.project, &pane, &fixture.peek_path).as_ref()
                == Some(&destination)
                && caret_is(
                    application,
                    &fixture.peek_path,
                    &pane,
                    &destination,
                    DEFINITION_BYTE,
                )
        },
    );
    let target = view_in(application, &fixture.peek_path, &pane, &destination).unwrap();
    assert!(has_focus(context, target));
    assert_eq!(visible_toasts(application), toasts);
}

fn has_problem(application: &NativeApplication, path: &str) -> bool {
    application.files.get(path).is_some_and(|file| {
        application
            .editor_state
            .lsp_diagnostics
            .problems(&application.store)
            .iter()
            .any(|problem| problem.document == file.id)
    })
}

fn shows_marker(application: &mut NativeApplication, view: ViewId, project: &ProjectId) -> bool {
    let mut provider = crate::editor_problems::Provider {
        scope: &application.shell.scope,
        state: &mut application.editor_state.editor_problems,
        diagnostics: &application.editor_state.lsp_diagnostics,
        project: Some(project.clone()),
        commands: &mut Vec::new(),
        viewport: egui::ViewportId::ROOT,
    };
    taide_native_ui::editor_problems::Provider::current(&mut provider, &application.store, view)
        .is_some()
}

fn marker_fixture() -> (Fixture, PaneId, TabId) {
    let mut fixture = fixture_with_provider(MARKER_MODE, false, |application, _, document| {
        application
            .editor_state
            .lsp_diagnostics
            .problems(&application.store)
            .iter()
            .any(|problem| problem.document == document)
    });
    let application = fixture.application.as_mut().unwrap();
    let context = &fixture.context;
    quiesce_file_observations(application, context, &fixture.project);
    let source = body_view(application, &fixture.path, &fixture.tab);
    let pane = application
        .store
        .views()
        .get(source)
        .unwrap()
        .key
        .pane
        .clone();
    assert!(
        application.submit(HostCommand::Editor(super::Command::OpenProblem {
            project: fixture.project.clone(),
            path: fixture.peek_path.clone(),
            line: MARKER_TARGET_POSITION,
            column: MARKER_TARGET_POSITION,
            viewport: egui::ViewportId::ROOT,
        }))
    );
    wait(
        application,
        context,
        "marker target problem",
        |application| has_problem(application, &fixture.peek_path),
    );
    let target = active_file_tab(application, &fixture.project, &pane, &fixture.peek_path).unwrap();
    let guard = acquire_mutation(
        application,
        context,
        "mutation lock to return to the source",
    );
    activate_holding_lock(application, &fixture.project, &fixture.tab);
    drop(guard);
    wait(application, context, "source tab again", |application| {
        active_tab(application, &fixture.project, &pane).is_some_and(|tab| tab.id == fixture.tab)
            && has_problem(application, &fixture.peek_path)
    });
    (fixture, pane, target)
}

#[test]
fn 실제_f8의_다른_파일_문제_이동은_열기_앞뒤에_낀_탭_활성화와_무관하게_대상_탭에_문제를_보인다() {
    for activation in [Activation::BeforeOpen, Activation::AfterOpen] {
        let (mut fixture, pane, target) = marker_fixture();
        let application = fixture.application.as_mut().unwrap();
        let context = &fixture.context;
        let source = body_view(application, &fixture.path, &fixture.tab);
        let toasts = visible_toasts(application);
        let end = application
            .store
            .documents()
            .snapshot(application.store.views().get(source).unwrap().document)
            .unwrap()
            .rope
            .to_string()
            .len();
        place_caret(application, source, end);
        focus_body(application, context, source);
        let guard = matches!(activation, Activation::BeforeOpen)
            .then(|| acquire_mutation(application, context, "mutation lock before open"));
        paint(application, context, key(egui::Key::F8, NO_MODIFIERS));
        match activation {
            Activation::BeforeOpen => {
                activate_holding_lock(application, &fixture.project, &fixture.tab);
                drop(guard);
            }
            Activation::AfterOpen => {
                settle_without_frames(application, "marker opened", |application| {
                    active_file_tab(application, &fixture.project, &pane, &fixture.peek_path)
                        .as_ref()
                        == Some(&target)
                });
                activate_after_open(application, &fixture.project, &target);
            }
        }
        wait(application, context, "marker navigation", |application| {
            active_file_tab(application, &fixture.project, &pane, &fixture.peek_path).as_ref()
                == Some(&target)
                && caret_is(application, &fixture.peek_path, &pane, &target, MARKER_BYTE)
        });
        let view = view_in(application, &fixture.peek_path, &pane, &target).unwrap();
        assert!(
            shows_marker(application, view, &fixture.project),
            "{activation:?}"
        );
        assert_eq!(visible_toasts(application), toasts, "{activation:?}");
    }
}
