use std::path::PathBuf;
use std::time::Duration;

use super::notifications_tests::{FakePlatform, frame, frame_until, launch_with_platform};
use super::*;
use crate::application::project_rail_tests::{
    Fixture, insert_project, isolated_state, project_ref,
};
use taide_model::app_event::AppEvent;
use taide_model::layout::{PaneNode, Tab};
use taide_runtime::AppState;

const SYNC_THEME: &str = "synthetic-sync-theme";
const FIRST_BACKGROUND: &str = "#101010";
const SYNCED_BACKGROUND: &str = "#202020";
const QUIET_FRAMES: usize = 8;
const FILE_NAME: &str = "notes.txt";
const DISK_TEXT: &str = "disk";
const LATE_TREE_FAILURE: &str = "synthetic late tree failure";
const SNAPSHOT_HOLD_DEADLINE: Duration = Duration::from_secs(10);
const SYNTHETIC_EXIT_FAILURE: &str = "synthetic exit failure";

pub(super) struct Opened {
    pub(super) fixture: Fixture,
    pub(super) context: egui::Context,
    pub(super) project: ProjectId,
    pub(super) root: PathBuf,
    pub(super) paths: Vec<String>,
}

/// One project whose main pane holds a file tab for each `files` entry, focused in its slot.
pub(super) fn open_project(name: &str, files: &[(&str, &[u8])]) -> Opened {
    open_project_with(name, files, |_| {})
}

pub(super) fn open_project_with(
    name: &str,
    files: &[(&str, &[u8])],
    setup: impl FnOnce(&AppState),
) -> Opened {
    let mut fixture = Fixture {
        directory: std::env::temp_dir().join(format!(
            "taide-native-providers-{name}-{}",
            ProjectId::new()
        )),
        application: None,
    };
    let root = fixture.directory.join("alpha");
    std::fs::create_dir_all(fixture.directory.join("data")).unwrap();
    std::fs::create_dir_all(&root).unwrap();
    let root = root.canonicalize().unwrap();
    let paths = files
        .iter()
        .map(|(file, bytes)| {
            let path = root.join(file);
            std::fs::write(&path, bytes).unwrap();
            path.to_str().unwrap().to_owned()
        })
        .collect::<Vec<_>>();
    let state = isolated_state(fixture.directory.join("data"));
    let project = ProjectId::new();
    insert_project(&state, &project, &root, "alpha", false);
    let leaves = paths
        .iter()
        .zip(files)
        .map(|(path, (file, _))| {
            let tab = Tab {
                id: TabId::new(),
                kind: TabKind::File { path: path.clone() },
                title: (*file).into(),
                pinned: false,
                preview: false,
                dirty: false,
                view_state: None,
            };
            PaneNode::Leaf {
                id: PaneId::new(),
                active: Some(tab.id.clone()),
                tabs: vec![tab],
            }
        })
        .collect::<Vec<_>>();
    if let Some(layout) = state.layouts.write().get_mut(&project)
        && let Some(PaneNode::Leaf { id, .. }) = leaves.first()
    {
        layout.focused_pane = id.clone();
        layout.root = PaneNode::Split {
            id: PaneId::new(),
            dir: taide_model::layout::SplitDir::Horizontal,
            sizes: vec![1.0 / leaves.len() as f32; leaves.len()],
            children: leaves,
        };
    }
    {
        let slot = taide_model::ids::ShellSlotId::new();
        let mut session = state.session.write();
        session.projects = vec![project_ref(&project, &root, "alpha")];
        session.active_project = Some(project.clone());
        session.focused_shell_slot = Some(slot.clone());
        session.shell_slots = Some(taide_model::project::ShellSlotTree::Leaf {
            slot_id: slot,
            project_id: project.clone(),
        });
    }
    setup(&state);
    let context = launch_with_platform(&mut fixture, state, Arc::new(FakePlatform::default()));
    let application = fixture.application.as_mut().unwrap();
    frame_until(application, &context, true, "documents", |application| {
        paths
            .iter()
            .all(|path| application.files.contains_key(path))
    });
    Opened {
        fixture,
        context,
        project,
        root,
        paths,
    }
}

pub(super) fn edit(application: &mut NativeApplication, path: &str, text: &str) -> u64 {
    let document = application.files[path].id;
    let view = application
        .store
        .views()
        .for_document(document)
        .next()
        .unwrap()
        .id;
    taide_native_editor::editing::replace_selections(&mut application.store, view, text, None)
        .unwrap();
    application
        .store
        .documents()
        .snapshot(document)
        .unwrap()
        .revision
}

fn theme_json(background: &str) -> String {
    serde_json::json!({
        "version": 1,
        "id": SYNC_THEME,
        "name": "Synthetic sync",
        "type": "dark",
        "colors": { "app.background": background },
    })
    .to_string()
}

fn background(application: &NativeApplication) -> Option<&str> {
    application
        .settings_state
        .resolved_theme
        .colors
        .get("app.background")
        .map(String::as_str)
}

#[test]
fn 실제_app은_sync_적용_뒤_같은_테마의_바뀐_파일을_다시_읽는다() {
    let opened = open_project_with("sync-theme", &[], |state| {
        let file = state.paths.themes_dir().join(format!("{SYNC_THEME}.json"));
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        std::fs::write(file, theme_json(FIRST_BACKGROUND)).unwrap();
        let mut settings = state.settings.write();
        settings.follow_system_theme = false;
        settings.theme_id = SYNC_THEME.into();
    });
    let Opened {
        mut fixture,
        context,
        ..
    } = opened;
    let application = fixture.application.as_mut().unwrap();
    frame_until(application, &context, true, "first theme", |application| {
        background(application) == Some(FIRST_BACKGROUND)
    });
    let file = application
        .services
        .state
        .paths
        .themes_dir()
        .join(format!("{SYNC_THEME}.json"));
    std::fs::write(file, theme_json(SYNCED_BACKGROUND)).unwrap();
    for _ in 0..QUIET_FRAMES {
        frame(application, &context, true);
    }
    assert_eq!(background(application), Some(FIRST_BACKGROUND));
    application
        .services
        .events
        .publish(AppEvent::SyncStateChanged {
            status: taide_model::sync::SyncStatus {
                connected: true,
                has_gist: true,
                last_synced_at: None,
                remote_newer: None,
            },
        });
    frame_until(application, &context, true, "synced theme", |application| {
        background(application) == Some(SYNCED_BACKGROUND)
    });
}

#[test]
fn 실제_app은_앱_밖에서_닫힌_프로젝트의_문서와_탐색기_캐시를_비운다() {
    let Opened {
        mut fixture,
        context,
        project,
        paths,
        ..
    } = open_project("remote-close", &[(FILE_NAME, DISK_TEXT.as_bytes())]);
    let application = fixture.application.as_mut().unwrap();
    frame_until(
        application,
        &context,
        true,
        "explorer tree",
        |application| {
            application
                .explorer_search_state
                .trees
                .contains_key(&project)
        },
    );
    edit(application, &paths[0], "draft ");
    frame(application, &context, true);
    let services = application.services.clone();
    application
        .runtime
        .block_on(taide_runtime::project_actions::project_close(
            services.events.as_ref(),
            &services.state,
            &crate::projects::NativeProjects::new(services.clone()),
            project.clone(),
        ))
        .unwrap();
    frame_until(application, &context, true, "released", |application| {
        !application.files.contains_key(&paths[0])
    });
    let explorer = &application.explorer_search_state;
    assert!(!explorer.trees.contains_key(&project));
    assert!(explorer.explorers.of_project(&project).next().is_none());
    assert!(!explorer.tree_loading.contains(&project));
    assert!(
        application
            .drafts()
            .unwrap()
            .iter()
            .all(|draft| draft.project != project)
    );
}

#[derive(Default)]
struct HeldEvents(std::sync::Mutex<Vec<AppEvent>>);

impl taide_runtime::EventSink for HeldEvents {
    fn publish(&self, event: AppEvent) {
        self.0.lock().unwrap().push(event);
    }
}

fn hold_shell_snapshot(application: &mut NativeApplication) -> tokio::sync::oneshot::Sender<()> {
    let (entered, held) = std::sync::mpsc::channel();
    let (release, released) = tokio::sync::oneshot::channel::<()>();
    let released = std::sync::Mutex::new(Some(released));
    application
        .controller
        .set_before_mutation(Arc::new(move |_, _| {
            let entered = entered.clone();
            let released = released.lock().unwrap().take();
            Box::pin(async move {
                entered.send(()).ok();
                if let Some(released) = released {
                    drop(released.await);
                }
                Ok(())
            })
        }));
    let tab = application
        .controller
        .snapshot()
        .focused_tab()
        .unwrap()
        .id
        .clone();
    application
        .controller
        .submit(taide_native_ui::commands::ShellMutation::ActivateTab(tab))
        .unwrap();
    held.recv_timeout(SNAPSHOT_HOLD_DEADLINE).unwrap();
    release
}

fn release_shell_snapshot(
    application: &mut NativeApplication,
    release: tokio::sync::oneshot::Sender<()>,
) {
    let view_states = application.application_ports.view_states.clone();
    application
        .controller
        .set_before_mutation(Arc::new(move |state, events| {
            let capture = view_states.clone();
            Box::pin(async move { capture.flush_state(&state, events.as_ref()).await })
        }));
    release.send(()).unwrap();
}

fn close_with_held_events(application: &mut NativeApplication, project: &ProjectId) {
    let services = application.services.clone();
    let held = HeldEvents::default();
    application
        .runtime
        .block_on(taide_runtime::project_actions::project_close(
            &held,
            &services.state,
            &crate::projects::NativeProjects::new(services.clone()),
            project.clone(),
        ))
        .unwrap();
    for event in held.0.into_inner().unwrap() {
        services.events.publish(event);
    }
}

#[test]
fn 실제_app은_shell_스냅샷이_닫힘을_늦게_따라와도_닫힌_프로젝트의_문서와_탐색기를_되살리지_않는다()
{
    let Opened {
        mut fixture,
        context,
        project,
        paths,
        ..
    } = open_project("remote-close-stale", &[(FILE_NAME, DISK_TEXT.as_bytes())]);
    let application = fixture.application.as_mut().unwrap();
    frame_until(
        application,
        &context,
        true,
        "explorer tree",
        |application| {
            application
                .explorer_search_state
                .trees
                .contains_key(&project)
        },
    );
    let release = hold_shell_snapshot(application);
    close_with_held_events(application, &project);
    frame(application, &context, true);
    assert!(
        application
            .controller
            .snapshot()
            .project(&project)
            .is_some()
    );
    assert!(
        !application.editor_state.loading.contains(&paths[0]),
        "닫힌 프로젝트의 파일을 다시 열지 않습니다"
    );
    assert!(
        !application
            .explorer_search_state
            .tree_loading
            .contains(&project),
        "닫힌 프로젝트의 tree 를 다시 읽지 않습니다"
    );
    assert!(
        application.files.contains_key(&paths[0])
            || application
                .explorer_search_state
                .explorers
                .of_project(&project)
                .next()
                .is_none(),
        "문서를 놓은 프로젝트의 탐색기를 다시 만들지 않습니다"
    );
    release_shell_snapshot(application, release);
    frame_until(application, &context, true, "released", |application| {
        !application.files.contains_key(&paths[0])
    });
    assert!(
        application
            .controller
            .snapshot()
            .project(&project)
            .is_none()
    );
    let explorer = &application.explorer_search_state;
    assert!(!explorer.trees.contains_key(&project));
    assert!(explorer.explorers.of_project(&project).next().is_none());
    assert!(!explorer.tree_loading.contains(&project));
    assert!(!application.editor_state.loading.contains(&paths[0]));
}

#[test]
fn 실제_app은_종료_대기_중에_미룬_닫힌_프로젝트_정리를_종료가_실패한_뒤_이어간다() {
    let Opened {
        mut fixture,
        context,
        project,
        paths,
        ..
    } = open_project("close-deferral-exit", &[(FILE_NAME, DISK_TEXT.as_bytes())]);
    let application = fixture.application.as_mut().unwrap();
    frame_until(
        application,
        &context,
        true,
        "explorer tree",
        |application| {
            application
                .explorer_search_state
                .trees
                .contains_key(&project)
        },
    );
    let release = hold_shell_snapshot(application);
    close_with_held_events(application, &project);
    frame(application, &context, true);
    assert!(
        application
            .controller
            .snapshot()
            .project(&project)
            .is_some()
    );
    assert!(
        application.files.contains_key(&paths[0]),
        "스냅샷이 닫힘을 따라오기 전에는 정리를 미룹니다"
    );
    let (exit, closing) = tokio::sync::oneshot::channel();
    application.closing = Some(closing);
    frame(application, &context, true);
    release_shell_snapshot(application, release);
    frame_until(
        application,
        &context,
        true,
        "snapshot without the closed project",
        |application| {
            application
                .controller
                .snapshot()
                .project(&project)
                .is_none()
        },
    );
    assert!(
        application.files.contains_key(&paths[0]),
        "종료를 기다리는 동안에는 정리하지 않습니다"
    );
    exit.send(Err(taide_model::error::AppError::Internal(
        SYNTHETIC_EXIT_FAILURE.into(),
    )))
    .unwrap();
    frame_until(
        application,
        &context,
        true,
        "released after the failed exit",
        |application| application.closing.is_none() && !application.files.contains_key(&paths[0]),
    );
    assert!(!application.is_exit_ready);
    let explorer = &application.explorer_search_state;
    assert!(!explorer.trees.contains_key(&project));
    assert!(explorer.explorers.of_project(&project).next().is_none());
    assert!(!explorer.tree_loading.contains(&project));
}

#[test]
fn 실제_app은_앱_밖에서_닫힌_프로젝트의_탐색기_실패를_비우고_늦게_온_tree_응답을_버린다() {
    use crate::application::domains::explorer_search::{RefreshOrigin, Reply};
    let failure = || taide_model::error::AppError::Internal(LATE_TREE_FAILURE.into());
    let Opened {
        mut fixture,
        context,
        project,
        paths,
        ..
    } = open_project("remote-close-late", &[(FILE_NAME, DISK_TEXT.as_bytes())]);
    let application = fixture.application.as_mut().unwrap();
    frame_until(
        application,
        &context,
        true,
        "explorer tree",
        |application| {
            application
                .explorer_search_state
                .trees
                .contains_key(&project)
        },
    );
    let page = application.explorer_search_state.trees[&project].clone();
    application.apply_explorer_search_reply(
        &context,
        Reply::TreeSynced {
            project: project.clone(),
            result: Err(failure()),
            errors: Vec::new(),
            origin: RefreshOrigin::Watcher,
        },
    );
    assert!(
        application
            .explorer_search_state
            .tree_failures
            .contains(&project)
    );
    let services = application.services.clone();
    application
        .runtime
        .block_on(taide_runtime::project_actions::project_close(
            services.events.as_ref(),
            &services.state,
            &crate::projects::NativeProjects::new(services.clone()),
            project.clone(),
        ))
        .unwrap();
    frame_until(application, &context, true, "released", |application| {
        !application.files.contains_key(&paths[0])
    });
    assert!(
        !application
            .explorer_search_state
            .tree_failures
            .contains(&project)
    );
    for reply in [
        Reply::TreeSynced {
            project: project.clone(),
            result: Ok(page.clone()),
            errors: Vec::new(),
            origin: RefreshOrigin::Watcher,
        },
        Reply::TreeSynced {
            project: project.clone(),
            result: Err(failure()),
            errors: Vec::new(),
            origin: RefreshOrigin::Watcher,
        },
        Reply::Tree {
            project: project.clone(),
            offset: 0,
            result: Ok(page.clone()),
        },
        Reply::Tree {
            project: project.clone(),
            offset: 0,
            result: Err(failure()),
        },
        Reply::TreeToggled {
            project: project.clone(),
            path: paths[0].clone(),
            result: Ok(page.clone()),
        },
        Reply::ExplorerPathRevealed {
            project: project.clone(),
            mount: taide_model::ids::ShellSlotId::new(),
            path: paths[0].clone(),
            rename: false,
            quiet: true,
            result: Ok(page.clone()),
        },
    ] {
        application.apply_explorer_search_reply(&context, reply);
    }
    frame(application, &context, true);
    let explorer = &application.explorer_search_state;
    assert!(!explorer.trees.contains_key(&project));
    assert!(!explorer.tree_failures.contains(&project));
    assert!(explorer.explorers.of_project(&project).next().is_none());
}

#[test]
fn 실제_app은_rail_닫기_뒤_다시_연_프로젝트를_새_tree와_빈_선택으로_시작한다() {
    let Opened {
        mut fixture,
        context,
        project,
        root,
        paths,
    } = open_project("reopen", &[(FILE_NAME, DISK_TEXT.as_bytes())]);
    let application = fixture.application.as_mut().unwrap();
    frame_until(
        application,
        &context,
        true,
        "explorer tree",
        |application| {
            application
                .explorer_search_state
                .trees
                .contains_key(&project)
                && application
                    .explorer_search_state
                    .explorers
                    .of_project(&project)
                    .next()
                    .is_some()
        },
    );
    let rows = application.explorer_search_state.trees[&project]
        .rows
        .clone();
    if let Some(explorer) = application
        .explorer_search_state
        .explorers
        .of_project_mut(&project)
        .next()
    {
        explorer.select_path(&rows, &paths[0]);
        assert!(!explorer.selected_paths().is_empty());
    }
    application.close_project(project.clone());
    frame_until(application, &context, true, "closed", |application| {
        !application
            .services
            .state
            .projects
            .read()
            .contains_key(&project)
            && !application.files.contains_key(&paths[0])
    });
    assert!(
        !application
            .explorer_search_state
            .explorers
            .of_project(&project)
            .next()
            .is_some()
    );
    assert!(
        !application
            .explorer_search_state
            .trees
            .contains_key(&project)
    );
    application.submit(HostCommand::Shell(Command::OpenProjectByPath(
        root.to_str().unwrap().into(),
    )));
    frame_until(
        application,
        &context,
        true,
        "reopened tree",
        |application| {
            let reopened = application
                .services
                .state
                .projects
                .read()
                .values()
                .find(|candidate| std::path::Path::new(&candidate.root) == root)
                .map(|candidate| candidate.id.clone());
            reopened.is_some_and(|reopened| {
                application
                    .explorer_search_state
                    .trees
                    .contains_key(&reopened)
            })
        },
    );
    assert!(
        application
            .explorer_search_state
            .explorers
            .all_mut()
            .all(|explorer| explorer.selected_paths().is_empty())
    );
}

#[test]
fn 실제_app은_전송중_mirror보다_새_본문을_닫기_전에_mirror한다() {
    let Opened {
        mut fixture,
        context,
        project,
        paths,
        ..
    } = open_project("closing-mirror", &[(FILE_NAME, DISK_TEXT.as_bytes())]);
    let application = fixture.application.as_mut().unwrap();
    let document = application.files[&paths[0]].id;
    let first = edit(application, &paths[0], "first ");
    application.editor_state.persistence.changed(
        document,
        first,
        Instant::now(),
        true,
        Duration::ZERO,
    );
    let snapshot = application.store.documents().snapshot(document).unwrap();
    let inflight = application
        .editor_state
        .persistence
        .closing_mirror_job(snapshot, project.clone())
        .unwrap();
    application
        .editor_state
        .persistence
        .mirror_started(&inflight);
    let latest = edit(application, &paths[0], "second ");
    application.editor_state.persistence.changed(
        document,
        latest,
        Instant::now(),
        true,
        Duration::ZERO,
    );
    let expected = application
        .store
        .documents()
        .snapshot(document)
        .unwrap()
        .rope
        .to_string();
    application.close_project(project.clone());
    frame_until(application, &context, true, "closed", |application| {
        !application
            .services
            .state
            .projects
            .read()
            .contains_key(&project)
    });
    let mirrors =
        taide_file::service::list_mirrors(&application.services.state.paths, &project).unwrap();
    assert!(
        mirrors
            .iter()
            .any(|mirror| mirror.path == paths[0] && mirror.content == expected),
        "{mirrors:?}"
    );
}
