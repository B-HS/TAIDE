use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use eframe::egui;
use taide_model::agent::ExternalOpenRequest;
use taide_model::app_event::AppEvent;
use taide_model::ids::{ProjectId, ShellSlotId, TabId};
use taide_model::layout::{PaneNode, Tab, TabKind};
use taide_model::project::ShellSlotTree;
use taide_native_editor::document::DocumentKey;
use taide_native_editor::symbol_locations::Mode;
use taide_native_editor::view::ViewId;
use taide_native_ui::commands::ShellMutation;
use taide_native_ui::conflict_banner::BannerVariant;
use taide_native_ui::toast::Kind;

use super::lifecycle_parity_tests::close_frame;
use super::notifications_tests::{frame, frame_until};
use crate::application::inlay_hints_tests::{
    Fixture as PeekFixture, body_view, fixture_with_view_state_and_setup, key, paint,
    quiesce_file_observations, wait,
};
use crate::application::project_rail_tests::{
    Fixture, choose_rail_menu, click_label, insert_project, isolated_state, launch, node_rect,
    project_ref, step, write_recent,
};
use crate::application::selection_ranges_tests::run_palette;
use crate::application::{NativeApplication, presentation};
use crate::host::HostCommand;
use crate::persistence::MIRROR_DEBOUNCE;

const CROSS_FILE_MODE: &str = "--native-locations-cross-file";
const PEEK_DEFINITION: &str = "monaco.editor.action.peekDefinition";
const SOURCE_TEXT: &str = "class\n  body\nend";
const DRAFT: &str = "draft of the last run\n";
const OTHER_DRAFT: &str = "draft of the other project\n";
const TYPED: &str = "typed ";
const DISK_TEXT: &str = "disk\n";
const CHANGED_DISK_TEXT: &str = "changed by another program\n";
const KEPT_FILE: &str = "keep.txt";
const RENAMED_FILE: &str = "renamed.rs";
const OUTSIDE_FILE: &str = "outside.txt";
const OUTER: &str = "outer";
const INNER: &str = "inner";
const PEEK_PROJECT: &str = "synthetic inlay hints";
const BROKEN_DRAFT: &str = "{";
const CLOSE_PROJECT: &str = "project.close";
const SAVE: &str = "tab.confirmCloseDirtySave";
const DISCARD: &str = "tab.confirmCloseDirtyDiscard";
const CANCEL: &str = "common.cancel";
const DEADLINE: Duration = Duration::from_secs(10);
const CHANGED_DISK_DELAY: Duration = Duration::from_secs(60);
const PAST_MIRROR: Duration = MIRROR_DEBOUNCE.saturating_mul(3);
const COMMAND: egui::Modifiers = egui::Modifiers::MAC_CMD.plus(egui::Modifiers::COMMAND);

fn write_draft(application: &NativeApplication, project: &ProjectId, path: &Path, content: &str) {
    taide_file::service::mirror_dirty(
        &application.services.state.paths,
        project,
        path,
        path.to_str().unwrap(),
        content,
    )
    .unwrap();
}

fn draft(application: &NativeApplication, project: &ProjectId, path: &Path) -> Option<String> {
    taide_file::service::list_mirrors(&application.services.state.paths, project)
        .unwrap()
        .into_iter()
        .find(|mirror| Path::new(&mirror.path) == path)
        .map(|mirror| mirror.content)
}

fn unsaved_tab(path: &Path) -> Tab {
    Tab {
        id: TabId::new(),
        kind: TabKind::File {
            path: path.to_str().unwrap().into(),
        },
        title: path.file_name().unwrap().to_str().unwrap().into(),
        pinned: false,
        preview: false,
        dirty: true,
        view_state: None,
    }
}

fn is_tab_dirty(application: &NativeApplication, project: &ProjectId, tab: &TabId) -> bool {
    let layouts = application.services.state.layouts.read();
    taide_layout::service::all_roots(&layouts[project])
        .flat_map(crate::tabs::tabs_in)
        .any(|candidate| &candidate.id == tab && candidate.dirty)
}

fn text_of(application: &NativeApplication, path: &Path) -> Option<String> {
    let document = application
        .store
        .documents()
        .find(&DocumentKey::File(path.to_owned()))?;
    let snapshot = application.store.documents().snapshot(document).ok()?;
    Some(snapshot.rope.to_string())
}

fn is_unsaved(application: &NativeApplication, path: &Path) -> bool {
    application
        .store
        .documents()
        .find(&DocumentKey::File(path.to_owned()))
        .and_then(|document| application.store.documents().snapshot(document).ok())
        .is_some_and(|snapshot| snapshot.dirty)
}

fn past_mirror(application: &mut NativeApplication, context: &egui::Context) {
    let until = Instant::now() + PAST_MIRROR;
    while Instant::now() < until {
        frame(application, context, true);
        crate::idle_step::idle(context);
    }
}

struct Peeked {
    fixture: PeekFixture,
    source: ViewId,
    tab: TabId,
    path: PathBuf,
}

fn peek_with_background_draft() -> Peeked {
    let mut tab = None;
    let mut fixture = fixture_with_view_state_and_setup(
        CROSS_FILE_MODE,
        false,
        |application, project, document| {
            application.editor_state.lsp.as_ref().is_some_and(|lsp| {
                !lsp.location_providers(
                    project,
                    &application.store.documents().snapshot(document).unwrap(),
                    taide_native_editor::symbol_locations::Kind::Definition,
                )
                .is_empty()
            })
        },
        None,
        SOURCE_TEXT,
        |application, path, project, _| {
            let source = PathBuf::from(path).with_file_name("peek.rs");
            write_draft(application, project, &source, DRAFT);
            let mut layouts = application.services.state.layouts.write();
            layouts.get_mut(project).unwrap().revision += 1;
            let PaneNode::Leaf { tabs, .. } = &mut layouts.get_mut(project).unwrap().root else {
                panic!("expected fixture leaf")
            };
            tabs.push(unsaved_tab(&source));
            tab = tabs.last().map(|tab| tab.id.clone());
            let layout = layouts[project].clone();
            drop(layouts);
            application
                .controller
                .apply_layouts(std::collections::HashMap::from([(project.clone(), layout)]));
        },
    );
    let path = PathBuf::from(&fixture.peek_path);
    let application = fixture.application.as_mut().unwrap();
    quiesce_file_observations(application, &fixture.context, &fixture.project);
    let source = body_view(application, &fixture.path, &fixture.tab);
    let body = crate::editor_context_menu::body(&fixture.context, source).unwrap();
    fixture
        .context
        .memory_mut(|memory| memory.request_focus(body));
    paint(application, &fixture.context, Vec::new());
    run_palette(application, &fixture.context, PEEK_DEFINITION);
    wait(application, &fixture.context, "peek", |application| {
        application
            .editor_state
            .editor_locations
            .current(source)
            .is_some_and(|session| session.request.mode == Mode::Peek && session.preview.is_some())
    });
    Peeked {
        fixture,
        source,
        tab: tab.unwrap(),
        path,
    }
}

fn open_peeked_tab(peeked: &mut Peeked) {
    let Peeked {
        fixture, tab, path, ..
    } = peeked;
    let application = fixture.application.as_mut().unwrap();
    application
        .controller
        .submit(ShellMutation::ActivateTab(tab.clone()))
        .unwrap();
    let path = path.to_str().unwrap().to_owned();
    wait(application, &fixture.context, "opened tab", |application| {
        application.files.get(&path).is_some_and(|file| {
            application
                .store
                .views()
                .for_document(file.id)
                .any(|view| view.key.tab == *tab)
        })
    });
}

#[test]
fn 실제_app은_정의_미리보기로_먼저_읽은_파일의_탭을_열어도_초안과_안내를_복원하고_이어_친_글을_초안에_더한다()
 {
    let mut peeked = peek_with_background_draft();
    let context = peeked.fixture.context.clone();
    let (path, tab) = (peeked.path.clone(), peeked.tab.clone());
    let project = peeked.fixture.project.clone();
    let application = peeked.fixture.application.as_mut().unwrap();
    assert_eq!(
        text_of(application, &path),
        std::fs::read_to_string(&path).ok()
    );
    paint(
        application,
        &context,
        key(egui::Key::Escape, egui::Modifiers::NONE),
    );

    open_peeked_tab(&mut peeked);
    let application = peeked.fixture.application.as_mut().unwrap();
    assert_eq!(text_of(application, &path).as_deref(), Some(DRAFT));
    assert!(is_unsaved(application, &path));
    assert_eq!(
        application.editor_state.restore_notices.get(&tab),
        Some(&BannerVariant::MirrorRestored)
    );
    wait(application, &context, "unsaved dot", |application| {
        application.editor_state.pending_dirty.is_empty()
            && is_tab_dirty(application, &project, &tab)
    });

    paint(application, &context, vec![egui::Event::Text(TYPED.into())]);
    wait(application, &context, "typed draft", |application| {
        draft(application, &project, &path).is_some_and(|draft| draft == format!("{TYPED}{DRAFT}"))
    });
    eframe::App::on_exit(application);
}

#[test]
fn 실제_app은_미리보기_뒤에_디스크가_바뀐_파일의_초안을_충돌_안내와_함께_복원한다() {
    let mut peeked = peek_with_background_draft();
    let (path, tab) = (peeked.path.clone(), peeked.tab.clone());
    std::fs::write(&path, CHANGED_DISK_TEXT).unwrap();
    std::fs::File::options()
        .write(true)
        .open(&path)
        .unwrap()
        .set_modified(std::time::SystemTime::now() + CHANGED_DISK_DELAY)
        .unwrap();

    open_peeked_tab(&mut peeked);
    let application = peeked.fixture.application.as_mut().unwrap();
    assert_eq!(text_of(application, &path).as_deref(), Some(DRAFT));
    assert_eq!(
        application.editor_state.restore_notices.get(&tab),
        Some(&BannerVariant::MirrorRestoredConflict)
    );
    let document = application.files[path.to_str().unwrap()].id;
    assert!(!application.store.has_disk_conflict(document).unwrap());
    eframe::App::on_exit(application);
}

#[test]
fn 실제_app은_미리보기에서_고친_글로_아직_복원하지_않은_초안을_덮지_않고_끝낼_때_저장할지_묻는다() {
    let mut peeked = peek_with_background_draft();
    let context = peeked.fixture.context.clone();
    let path = peeked.path.clone();
    let project = peeked.fixture.project.clone();
    type_into_peek(&mut peeked);
    let application = peeked.fixture.application.as_mut().unwrap();
    past_mirror(application, &context);
    assert_eq!(draft(application, &project, &path).as_deref(), Some(DRAFT));
    assert!(application.drafts().is_empty());
    let unsaved = [DocumentKey::File(path.clone())];
    assert_eq!(asked_on_exit(application), unsaved);

    open_peeked_tab(&mut peeked);
    let application = peeked.fixture.application.as_mut().unwrap();
    past_mirror(application, &context);
    assert!(text_of(application, &path).unwrap().contains(TYPED));
    assert_eq!(draft(application, &project, &path).as_deref(), Some(DRAFT));
    assert_eq!(asked_on_exit(application), unsaved);
}

#[test]
fn 실제_app은_어느_초안에도_둘_수_없는_글을_프로젝트를_닫아도_버리지_않고_종료할_때_묻고_다시_열면_보여_준다()
 {
    let mut peeked = peek_with_background_draft();
    let context = peeked.fixture.context.clone();
    context.enable_accesskit();
    let path = peeked.path.clone();
    let project = peeked.fixture.project.clone();
    let root = path.parent().unwrap().to_owned();
    let disk = std::fs::read_to_string(&path).unwrap();
    write_recent(
        &peeked.fixture.application.as_ref().unwrap().services.state,
        &project,
        &root,
        PEEK_PROJECT,
        0.0,
    );
    type_into_peek(&mut peeked);
    paint(
        peeked.fixture.application.as_mut().unwrap(),
        &context,
        key(egui::Key::Escape, egui::Modifiers::NONE),
    );
    open_peeked_tab(&mut peeked);
    let application = peeked.fixture.application.as_mut().unwrap();
    past_mirror(application, &context);
    let edited = text_of(application, &path).unwrap();
    assert!(edited.contains(TYPED));

    close_from_rail(application, &context, &project, PEEK_PROJECT, &path);
    assert_eq!(text_of(application, &path).as_ref(), Some(&edited));
    assert!(is_unsaved(application, &path));
    assert_eq!(draft(application, &project, &path).as_deref(), Some(DRAFT));
    assert_eq!(
        asked_on_exit(application),
        [DocumentKey::File(path.clone())]
    );
    close_frame(application, &context);
    answer(application, &context, SAVE);
    frame_until(application, &context, true, "refused save", |application| {
        application
            .toasts
            .inspection()
            .iter()
            .any(|toast| toast.kind == Kind::Error)
    });
    answer(application, &context, CANCEL);
    past_mirror(application, &context);
    assert!(!application.is_exit_ready);
    assert_eq!(std::fs::read_to_string(&path).unwrap(), disk);

    let (project, tab) = reopen(application, &context, &root, &path);
    assert_eq!(text_of(application, &path).as_ref(), Some(&edited));
    assert!(is_tab_dirty(application, &project, &tab));
    past_mirror(application, &context);
    assert_eq!(text_of(application, &path), Some(edited));
    assert_eq!(draft(application, &project, &path).as_deref(), Some(DRAFT));
}

fn type_into_peek(peeked: &mut Peeked) {
    let context = peeked.fixture.context.clone();
    let path = peeked.path.clone();
    let application = peeked.fixture.application.as_mut().unwrap();
    let preview = application
        .editor_state
        .editor_locations
        .current(peeked.source)
        .unwrap()
        .preview
        .unwrap();
    let body = application
        .editor_state
        .editor_keymap_targets
        .iter()
        .find_map(|((_, id), (view, _))| (*view == preview).then_some(*id))
        .unwrap();
    context.memory_mut(|memory| memory.request_focus(body));
    paint(application, &context, Vec::new());
    paint(application, &context, vec![egui::Event::Text(TYPED.into())]);
    wait(application, &context, "peek edit", |application| {
        is_unsaved(application, &path)
    });
}

fn asked_on_exit(application: &NativeApplication) -> Vec<DocumentKey> {
    application
        .unsaved_outside_files()
        .into_iter()
        .map(|file| {
            application
                .store
                .documents()
                .snapshot(file.document)
                .unwrap()
                .key
        })
        .collect()
}

fn close_from_rail(
    application: &mut NativeApplication,
    context: &egui::Context,
    project: &ProjectId,
    name: &str,
    path: &Path,
) {
    let document = application
        .store
        .documents()
        .find(&DocumentKey::File(path.to_owned()))
        .unwrap();
    choose_rail_menu(application, context, name, CLOSE_PROJECT);
    frame_until(
        application,
        context,
        true,
        "closed project",
        |application| {
            let snapshot = application.controller.snapshot();
            snapshot.project(project).is_none()
                && !snapshot.layouts.contains_key(project)
                && !application
                    .editor_state
                    .draft_homes
                    .has_project(document, project)
        },
    );
}

fn file_tab_at(
    application: &NativeApplication,
    root: &Path,
    path: &Path,
) -> Option<(ProjectId, TabId)> {
    let project = application
        .services
        .state
        .projects
        .read()
        .values()
        .find(|project| Path::new(&project.root) == root)?
        .id
        .clone();
    let layouts = application.services.state.layouts.read();
    let tab = taide_layout::service::all_roots(layouts.get(&project)?)
        .flat_map(crate::tabs::tabs_in)
        .find(|tab| matches!(&tab.kind, TabKind::File { path: open } if Path::new(open) == path))?
        .id
        .clone();
    Some((project, tab))
}

fn reopen(
    application: &mut NativeApplication,
    context: &egui::Context,
    root: &Path,
    path: &Path,
) -> (ProjectId, TabId) {
    assert!(application.submit(HostCommand::Shell(
        crate::domains::shell::Command::OpenProjectByPath(root.to_str().unwrap().into())
    )));
    frame_until(
        application,
        context,
        true,
        "reopened project",
        |application| {
            application.editor_state.loading.is_empty()
                && application.editor_state.pending_dirty.is_empty()
                && file_tab_at(application, root, path).is_some_and(|(project, tab)| {
                    application
                        .files
                        .get(path.to_str().unwrap())
                        .is_some_and(|file| {
                            application
                                .editor_state
                                .draft_homes
                                .has_project(file.id, &project)
                                && application
                                    .store
                                    .views()
                                    .for_document(file.id)
                                    .any(|view| view.key.tab == tab)
                        })
                })
        },
    );
    file_tab_at(application, root, path).unwrap()
}

fn rename(application: &mut NativeApplication, project: &ProjectId, from: &Path, to: &Path) {
    application.rename_entry(
        project.clone(),
        crate::explorer::RenameRequest {
            token: 0,
            mount: None,
            from: from.to_str().unwrap().into(),
            to: to.to_str().unwrap().into(),
        },
    );
}

#[test]
fn 실제_app은_미리보기로_먼저_읽은_파일의_이름을_바꿔도_복원하지_않은_초안을_디스크_내용으로_덮지_않는다()
 {
    let mut peeked = peek_with_background_draft();
    let context = peeked.fixture.context.clone();
    let (path, project) = (peeked.path.clone(), peeked.fixture.project.clone());
    let renamed = path.with_file_name(RENAMED_FILE);
    let application = peeked.fixture.application.as_mut().unwrap();
    rename(application, &project, &path, &renamed);
    wait(application, &context, "renamed", |application| {
        renamed.is_file() && application.editor_state.workspace_activity.is_none()
    });
    assert_eq!(draft(application, &project, &path), None);
    assert_eq!(
        draft(application, &project, &renamed).as_deref(),
        Some(DRAFT)
    );
    peeked.path = renamed.clone();
    open_peeked_tab(&mut peeked);
    let application = peeked.fixture.application.as_mut().unwrap();
    assert_eq!(text_of(application, &renamed).as_deref(), Some(DRAFT));
    eframe::App::on_exit(application);
}

fn answer(application: &mut NativeApplication, context: &egui::Context, key: &str) {
    let label = presentation::message(&application.locale, key, &[]);
    let deadline = Instant::now() + DEADLINE;
    while node_rect(
        &step(application, context, Vec::new()),
        &label,
        egui::Rect::EVERYTHING,
    )
    .is_none()
    {
        assert!(Instant::now() < deadline, "phase=close question");
        crate::idle_step::idle(context);
    }
    click_label(application, context, &label, |_| egui::Rect::EVERYTHING);
}

struct Nested {
    fixture: Fixture,
    context: egui::Context,
    path: PathBuf,
    outer: ProjectId,
    inner: ProjectId,
    outer_tab: TabId,
    inner_tab: TabId,
}

fn nested(name: &str, shows_inner: bool, drafts: [Option<&str>; 2]) -> Nested {
    nested_at(name, shows_inner, drafts, INNER)
}

fn nested_at(name: &str, shows_inner: bool, drafts: [Option<&str>; 2], folder: &str) -> Nested {
    let directory = std::env::temp_dir()
        .canonicalize()
        .unwrap()
        .join(format!("taide-native-{name}-{}", ProjectId::new()));
    let mut fixture = Fixture {
        directory: directory.clone(),
        application: None,
    };
    let outer_root = directory.join(OUTER);
    let inner_root = outer_root.join(INNER);
    std::fs::create_dir_all(directory.join("data")).unwrap();
    std::fs::create_dir_all(&inner_root).unwrap();
    let path = outer_root.join(folder).join(KEPT_FILE);
    std::fs::write(&path, DISK_TEXT).unwrap();
    let state = isolated_state(directory.join("data"));
    let ids = [ProjectId::new(), ProjectId::new()];
    let roots = [&outer_root, &inner_root];
    let names = [OUTER, INNER];
    let mut tabs = Vec::new();
    for (index, id) in ids.iter().enumerate() {
        insert_project(&state, id, roots[index], names[index], false);
        let mut tab = unsaved_tab(&path);
        tab.dirty = drafts[index].is_some();
        tabs.push(tab.id.clone());
        if let Some(content) = drafts[index] {
            taide_file::service::mirror_dirty(
                &state.paths,
                id,
                &path,
                path.to_str().unwrap(),
                content,
            )
            .unwrap();
        }
        let mut layouts = state.layouts.write();
        let PaneNode::Leaf {
            tabs: leaf, active, ..
        } = &mut layouts.get_mut(id).unwrap().root
        else {
            panic!("expected leaf")
        };
        *active = Some(tab.id.clone());
        *leaf = vec![tab];
    }
    let slot = ShellSlotId::new();
    let shown = ids[usize::from(shows_inner)].clone();
    {
        let mut session = state.session.write();
        session.projects = ids
            .iter()
            .zip(roots)
            .zip(names)
            .map(|((id, root), name)| project_ref(id, root, name))
            .collect();
        session.active_project = Some(shown.clone());
        session.shell_slots = Some(ShellSlotTree::Leaf {
            slot_id: slot.clone(),
            project_id: shown,
        });
        session.focused_shell_slot = Some(slot);
    }
    let context = launch(&mut fixture, state);
    let [outer, inner] = ids;
    let [outer_tab, inner_tab] = <[TabId; 2]>::try_from(tabs).unwrap();
    let mut nested = Nested {
        fixture,
        context,
        path,
        outer,
        inner,
        outer_tab,
        inner_tab,
    };
    nested.until_shown(shows_inner);
    nested
}

impl Nested {
    fn application(&mut self) -> &mut NativeApplication {
        self.fixture.application.as_mut().unwrap()
    }

    fn until_shown(&mut self, is_inner: bool) {
        let tab = if is_inner {
            self.inner_tab.clone()
        } else {
            self.outer_tab.clone()
        };
        let (context, path) = (self.context.clone(), self.path.to_str().unwrap().to_owned());
        let application = self.application();
        frame_until(application, &context, true, "shown tab", |application| {
            application.editor_state.loading.is_empty()
                && application.editor_state.pending_dirty.is_empty()
                && application.files.get(&path).is_some_and(|file| {
                    application.store.views().for_document(file.id).any(|view| {
                        view.key.tab == tab
                            && crate::editor_context_menu::body(&context, view.id)
                                .is_some_and(|body| context.memory(|memory| memory.has_focus(body)))
                    })
                })
        });
        for _ in 0..4 {
            step(application, &context, Vec::new());
            crate::idle_step::idle(&context);
        }
    }

    fn show(&mut self, is_inner: bool) {
        let project = if is_inner {
            self.inner.clone()
        } else {
            self.outer.clone()
        };
        self.application()
            .controller
            .submit(ShellMutation::ActivateProject(project))
            .unwrap();
        self.until_shown(is_inner);
    }

    fn type_text(&mut self) {
        let (context, path) = (self.context.clone(), self.path.clone());
        let application = self.application();
        step(application, &context, vec![egui::Event::Text(TYPED.into())]);
        assert!(text_of(application, &path).unwrap().contains(TYPED));
    }

    fn save(&mut self) {
        let (context, path) = (self.context.clone(), self.path.clone());
        let before = std::fs::read_to_string(&path).unwrap();
        let application = self.application();
        step(application, &context, key(egui::Key::S, COMMAND));
        frame_until(application, &context, true, "saved", |_| {
            std::fs::read_to_string(&path).unwrap() != before
        });
    }

    fn drafts(&self) -> [Option<String>; 2] {
        let application = self.fixture.application.as_ref().unwrap();
        [&self.outer, &self.inner].map(|project| draft(application, project, &self.path))
    }

    fn notice(&self, tab: &TabId) -> Option<BannerVariant> {
        self.fixture
            .application
            .as_ref()
            .unwrap()
            .editor_state
            .restore_notices
            .get(tab)
            .copied()
    }
}

#[test]
fn 실제_app은_겹치는_두_프로젝트에서_같은_파일을_열어도_각_탭이_자기_초안을_안내와_함께_복원한다() {
    let mut nested = nested("draft-nested", true, [Some(DRAFT), None]);
    let (context, path) = (nested.context.clone(), nested.path.clone());
    let (outer, outer_tab, inner_tab) = (
        nested.outer.clone(),
        nested.outer_tab.clone(),
        nested.inner_tab.clone(),
    );
    let application = nested.application();
    assert_eq!(text_of(application, &path).as_deref(), Some(DISK_TEXT));
    assert!(is_tab_dirty(application, &outer, &outer_tab));

    nested.show(false);
    let application = nested.application();
    assert_eq!(text_of(application, &path).as_deref(), Some(DRAFT));
    assert!(is_unsaved(application, &path));
    assert!(is_tab_dirty(application, &outer, &outer_tab));
    assert_eq!(
        nested.notice(&outer_tab),
        Some(BannerVariant::MirrorRestored)
    );
    assert_eq!(nested.notice(&inner_tab), None);

    nested.type_text();
    past_mirror(nested.application(), &context);
    let typed = Some(format!("{TYPED}{DRAFT}"));
    assert_eq!(nested.drafts(), [typed.clone(), typed]);

    nested.save();
    let application = nested.application();
    frame_until(application, &context, true, "settled", |application| {
        !is_unsaved(application, &path)
    });
    assert_eq!(nested.drafts(), [None, None]);
}

#[test]
fn 실제_app은_다른_프로젝트에서_고치고_있는_글을_초안으로_덮지_않고_저장된_뒤에_초안을_충돌_안내와_함께_복원한다()
 {
    let mut nested = nested("draft-nested-edited", true, [Some(DRAFT), None]);
    let (context, path) = (nested.context.clone(), nested.path.clone());
    let outer_tab = nested.outer_tab.clone();
    nested.type_text();
    nested.show(false);
    let edited = format!("{TYPED}{DISK_TEXT}");
    let application = nested.application();
    past_mirror(application, &context);
    assert_eq!(
        text_of(application, &path).as_deref(),
        Some(edited.as_str())
    );
    assert_eq!(
        nested.drafts(),
        [Some(DRAFT.to_owned()), Some(edited.clone())]
    );
    assert_eq!(nested.notice(&outer_tab), None);

    nested.save();
    let application = nested.application();
    frame_until(application, &context, true, "own draft", |application| {
        text_of(application, &path).as_deref() == Some(DRAFT)
    });
    assert_eq!(std::fs::read_to_string(&path).unwrap(), edited);
    assert_eq!(
        nested.notice(&outer_tab),
        Some(BannerVariant::MirrorRestoredConflict)
    );
    assert_eq!(nested.drafts(), [Some(DRAFT.to_owned()), None]);
}

#[test]
fn 실제_app은_상위_프로젝트에서_고쳐_저장해도_하위_프로젝트의_복원하지_않은_초안을_지우지_않는다() {
    let mut nested = nested("draft-nested-owner", false, [None, Some(OTHER_DRAFT)]);
    let (context, path) = (nested.context.clone(), nested.path.clone());
    let (inner, inner_tab) = (nested.inner.clone(), nested.inner_tab.clone());
    assert_eq!(
        text_of(nested.application(), &path).as_deref(),
        Some(DISK_TEXT)
    );
    nested.type_text();
    past_mirror(nested.application(), &context);
    let edited = format!("{TYPED}{DISK_TEXT}");
    let other = Some(OTHER_DRAFT.to_owned());
    assert_eq!(nested.drafts(), [Some(edited), other.clone()]);

    nested.save();
    past_mirror(nested.application(), &context);
    assert_eq!(nested.drafts(), [None, other]);
    assert!(is_tab_dirty(nested.application(), &inner, &inner_tab));

    nested.show(true);
    assert_eq!(
        text_of(nested.application(), &path).as_deref(),
        Some(OTHER_DRAFT)
    );
    assert_eq!(
        nested.notice(&inner_tab),
        Some(BannerVariant::MirrorRestoredConflict)
    );
}

#[test]
fn 실제_app은_종료할_때_다른_프로젝트의_복원하지_않은_초안을_덮어쓰지_않는다() {
    let mut nested = nested("draft-nested-exit", false, [None, Some(OTHER_DRAFT)]);
    nested.type_text();
    eframe::App::on_exit(nested.application());
    assert_eq!(
        nested.drafts(),
        [
            Some(format!("{TYPED}{DISK_TEXT}")),
            Some(OTHER_DRAFT.to_owned())
        ]
    );
}

#[test]
fn 실제_app은_복원하지_않은_초안이_있는_뒤쪽_탭을_닫을_때_묻고_저장을_고르면_그_초안을_저장한다() {
    let mut nested = nested("draft-nested-close", true, [Some(DRAFT), None]);
    let (context, path) = (nested.context.clone(), nested.path.clone());
    let (outer, outer_tab) = (nested.outer.clone(), nested.outer_tab.clone());
    let application = nested.application();
    application.request_tab_close(outer_tab.clone());
    answer(application, &context, SAVE);
    frame_until(application, &context, true, "closed", |application| {
        application.editor_state.pending_tab_close.is_none()
            && !application
                .services
                .state
                .layouts
                .read()
                .get(&outer)
                .is_some_and(|layout| {
                    taide_layout::service::all_roots(layout)
                        .any(|root| taide_layout::service::find_tab(root, &outer_tab).is_some())
                })
    });
    assert_eq!(std::fs::read_to_string(&path).unwrap(), DRAFT);
    assert_eq!(nested.drafts(), [None, None]);
}

#[test]
fn 실제_app은_다른_프로젝트에서_고치던_파일의_이름을_바꿔도_이_프로젝트의_복원하지_않은_초안을_덮지_않는다()
 {
    let mut nested = nested("draft-nested-rename", false, [None, Some(OTHER_DRAFT)]);
    let (context, path) = (nested.context.clone(), nested.path.clone());
    let (outer, inner) = (nested.outer.clone(), nested.inner.clone());
    let renamed = path.with_file_name(RENAMED_FILE);
    nested.type_text();
    let application = nested.application();
    rename(application, &outer, &path, &renamed);
    frame_until(application, &context, true, "renamed", |application| {
        renamed.is_file() && application.editor_state.workspace_activity.is_none()
    });
    past_mirror(application, &context);
    assert_eq!(
        draft(application, &outer, &renamed),
        Some(format!("{TYPED}{DISK_TEXT}"))
    );
    let kept = [&path, &renamed].map(|path| draft(application, &inner, path));
    assert!(kept.contains(&Some(OTHER_DRAFT.to_owned())), "{kept:?}");
}

#[test]
fn 실제_app은_다른_프로젝트의_글을_저장하고_닫으려_하면_이_탭의_초안을_지우지_않고_복원해_보여_준다()
 {
    let mut nested = nested("draft-nested-save-close", true, [Some(DRAFT), None]);
    let (context, path) = (nested.context.clone(), nested.path.clone());
    let outer_tab = nested.outer_tab.clone();
    nested.type_text();
    nested.show(false);
    let application = nested.application();
    application.request_tab_close(outer_tab.clone());
    answer(application, &context, SAVE);
    frame_until(application, &context, true, "own draft", |application| {
        application.editor_state.pending_tab_close.is_none()
            && text_of(application, &path).as_deref() == Some(DRAFT)
    });
    assert_eq!(
        std::fs::read_to_string(&path).unwrap(),
        format!("{TYPED}{DISK_TEXT}")
    );
    assert_eq!(nested.drafts(), [Some(DRAFT.to_owned()), None]);
    assert_eq!(
        nested.notice(&outer_tab),
        Some(BannerVariant::MirrorRestoredConflict)
    );
}

#[test]
fn 실제_app은_프로젝트_밖_파일에_친_글을_레일에서_프로젝트를_닫았다_다시_열어도_점과_함께_남긴다() {
    let mut nested = nested("draft-outside-close", false, [None, None]);
    let context = nested.context.clone();
    let outside = nested.fixture.directory.join(OUTSIDE_FILE);
    let root = nested.fixture.directory.join(OUTER);
    std::fs::write(&outside, DISK_TEXT).unwrap();
    let request = ExternalOpenRequest {
        path: outside.to_str().unwrap().into(),
        wait_marker: None,
    };
    let application = nested.application();
    crate::external_open::queue(&application.services, request.clone());
    application
        .services
        .events
        .publish(AppEvent::AgentExternalOpen { request });
    frame_until(application, &context, true, "outside tab", |application| {
        file_tab_at(application, &root, &outside).is_some()
    });
    nested.outer_tab = file_tab_at(nested.application(), &root, &outside)
        .unwrap()
        .1;
    nested.path = outside.clone();
    nested.until_shown(false);
    nested.type_text();
    let edited = Some(format!("{TYPED}{DISK_TEXT}"));
    let outer = nested.outer.clone();
    let application = nested.application();
    past_mirror(application, &context);

    close_from_rail(application, &context, &outer, OUTER, &outside);
    assert_eq!(text_of(application, &outside), edited);
    assert!(is_unsaved(application, &outside));
    assert_eq!(
        asked_on_exit(application),
        [DocumentKey::File(outside.clone())]
    );

    let (reopened, tab) = reopen(application, &context, &root, &outside);
    assert_eq!(text_of(application, &outside), edited);
    assert!(is_tab_dirty(application, &reopened, &tab));
    nested.outer_tab = tab;
    nested.until_shown(false);
    nested.save();
    let application = nested.application();
    frame_until(application, &context, true, "settled", |application| {
        !is_unsaved(application, &outside)
    });
    assert_eq!(std::fs::read_to_string(&outside).ok(), edited);
    assert!(asked_on_exit(application).is_empty());
}

#[test]
fn 실제_app은_파일의_주인_프로젝트에_탭이_없어_초안을_쓰지_못한_글을_두_프로젝트를_닫아도_남긴다() {
    let mut nested = nested_at("draft-visitor-close", false, [None, None], "");
    let (context, path) = (nested.context.clone(), nested.path.clone());
    let (outer, inner) = (nested.outer.clone(), nested.inner.clone());
    let root = path.parent().unwrap().to_owned();
    let outer_tab = nested.outer_tab.clone();
    let application = nested.application();
    application.request_tab_close(outer_tab);
    frame_until(application, &context, true, "closed tab", |application| {
        application.editor_state.pending_tab_close.is_none()
            && file_tab_at(application, &root, &path).is_none()
    });
    nested.show(true);
    nested.type_text();
    past_mirror(nested.application(), &context);
    assert_eq!(nested.drafts(), [None, None]);
    let edited = Some(format!("{TYPED}{DISK_TEXT}"));

    let application = nested.application();
    let unsaved = [DocumentKey::File(path.clone())];
    close_from_rail(application, &context, &inner, INNER, &path);
    assert_eq!(text_of(application, &path), edited);
    assert_eq!(asked_on_exit(application), unsaved);
    close_from_rail(application, &context, &outer, OUTER, &path);
    assert_eq!(text_of(application, &path), edited);
    assert_eq!(asked_on_exit(application), unsaved);
}

#[test]
fn 실제_app은_초안을_읽지_못한_탭을_닫을_때_묻고_저장이_안_되면_남기고_저장_안_함이면_닫는다() {
    let mut nested = nested("draft-unreadable-close", true, [Some(DRAFT), None]);
    let (context, path) = (nested.context.clone(), nested.path.clone());
    let root = nested.fixture.directory.join(OUTER);
    let (outer, outer_tab) = (nested.outer.clone(), nested.outer_tab.clone());
    let buffers = nested
        .application()
        .services
        .state
        .paths
        .buffers_dir(&outer);
    let broken = std::fs::read_dir(&buffers)
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .find(|entry| entry.is_file())
        .unwrap();
    std::fs::write(&broken, BROKEN_DRAFT).unwrap();
    nested.show(false);
    let application = nested.application();
    assert_eq!(text_of(application, &path).as_deref(), Some(DISK_TEXT));
    assert!(is_tab_dirty(application, &outer, &outer_tab));

    application.request_tab_close(outer_tab.clone());
    answer(application, &context, SAVE);
    frame_until(application, &context, true, "kept tab", |application| {
        application.editor_state.pending_tab_close.is_none()
    });
    assert!(file_tab_at(application, &root, &path).is_some());
    assert_eq!(std::fs::read_to_string(&broken).unwrap(), BROKEN_DRAFT);

    application.request_tab_close(outer_tab);
    answer(application, &context, DISCARD);
    frame_until(application, &context, true, "closed tab", |application| {
        application.editor_state.pending_tab_close.is_none()
            && file_tab_at(application, &root, &path).is_none()
    });
    assert!(!broken.exists());
    assert_eq!(std::fs::read_to_string(&path).unwrap(), DISK_TEXT);
}
