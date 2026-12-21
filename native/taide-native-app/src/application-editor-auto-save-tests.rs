use super::*;
use crate::application::project_rail_tests::{
    Fixture, insert_project, isolated_state, launch, project_ref, step,
};
use taide_model::layout::PaneNode;
use taide_model::project::ShellSlotTree;

const DEADLINE: Duration = Duration::from_secs(20);
const FILE: &str = "auto.txt";
const DISK_TEXT: &str = "saved\n";
const AUTO_SAVE_DELAY_MS: u32 = 1500;
const DISABLED_WAIT_FACTOR: u32 = 2;
const FIRST_TYPED: &str = "x";
const SECOND_TYPED: &str = "y";
const AUTO_SAVED_TEXT: &str = "xysaved\n";

struct Opened {
    fixture: Fixture,
    context: egui::Context,
    project: ProjectId,
    tab: TabId,
    path: String,
}

fn open(name: &str) -> Opened {
    let mut fixture = Fixture {
        directory: std::env::temp_dir().join(format!(
            "taide-native-auto-save-{name}-{}",
            ProjectId::new()
        )),
        application: None,
    };
    let root = fixture.directory.join("alpha");
    std::fs::create_dir_all(fixture.directory.join("data")).unwrap();
    std::fs::create_dir_all(&root).unwrap();
    let root = root.canonicalize().unwrap();
    let path = root.join(FILE);
    std::fs::write(&path, DISK_TEXT).unwrap();
    let path = path.to_str().unwrap().to_owned();
    let tab = Tab {
        id: TabId::new(),
        kind: TabKind::File { path: path.clone() },
        title: FILE.into(),
        pinned: false,
        preview: false,
        dirty: false,
        view_state: None,
    };
    let pane = PaneId::new();
    let state = isolated_state(fixture.directory.join("data"));
    let project = ProjectId::new();
    insert_project(&state, &project, &root, "alpha", false);
    if let Some(layout) = state.layouts.write().get_mut(&project) {
        layout.focused_pane = pane.clone();
        layout.root = PaneNode::Leaf {
            id: pane,
            active: Some(tab.id.clone()),
            tabs: vec![tab.clone()],
        };
    }
    let slot = ShellSlotId::new();
    {
        let mut session = state.session.write();
        session.projects = vec![project_ref(&project, &root, "alpha")];
        session.active_project = Some(project.clone());
        session.focused_shell_slot = Some(slot.clone());
        session.shell_slots = Some(ShellSlotTree::Leaf {
            slot_id: slot,
            project_id: project.clone(),
        });
    }
    let context = launch(&mut fixture, state);
    let application = fixture.application.as_mut().unwrap();
    step_until(application, &context, "mounted editor", |application| {
        view(application, &path, &tab.id)
            .is_some_and(|view| crate::editor_context_menu::body(&context, view).is_some())
    });
    Opened {
        fixture,
        context,
        project,
        tab: tab.id,
        path,
    }
}

fn step_until(
    application: &mut NativeApplication,
    context: &egui::Context,
    phase: &str,
    ready: impl Fn(&NativeApplication) -> bool,
) {
    let deadline = Instant::now() + DEADLINE;
    loop {
        step(application, context, Vec::new());
        if ready(application) {
            return;
        }
        assert!(Instant::now() < deadline, "phase={phase}");
        crate::idle_step::idle(context);
    }
}

fn view(application: &NativeApplication, path: &str, tab: &TabId) -> Option<ViewId> {
    let document = application.files.get(path)?.id;
    application
        .store
        .views()
        .for_document(document)
        .find(|view| &view.key.tab == tab)
        .map(|view| view.id)
}

fn type_text(
    application: &mut NativeApplication,
    context: &egui::Context,
    opened: (&str, &TabId),
    text: &str,
) {
    let view = view(application, opened.0, opened.1).expect("mounted editor view");
    let body = crate::editor_context_menu::body(context, view).expect("mounted editor body");
    context.memory_mut(|memory| memory.request_focus(body));
    step(application, context, Vec::new());
    step(application, context, vec![egui::Event::Text(text.into())]);
}

fn document_text(application: &NativeApplication, path: &str) -> String {
    application
        .store
        .documents()
        .snapshot(application.files[path].id)
        .unwrap()
        .rope
        .to_string()
}

fn is_tab_dirty(application: &NativeApplication, project: &ProjectId, tab: &TabId) -> bool {
    crate::tabs::tabs_in(&application.controller.snapshot().layouts[project].root)
        .iter()
        .any(|candidate| &candidate.id == tab && candidate.dirty)
}

#[test]
fn 실제_자동_저장은_지연이_0이면_쓰지_않고_지연을_주면_마지막_편집에서_그_시간이_지난_뒤_디스크에_쓰고_dirty를_지운다()
 {
    let mut opened = open("delay");
    let context = opened.context.clone();
    let (project, tab, path) = (
        opened.project.clone(),
        opened.tab.clone(),
        opened.path.clone(),
    );
    let application = opened.fixture.application.as_mut().unwrap();
    let delay = Duration::from_millis(u64::from(AUTO_SAVE_DELAY_MS));
    assert_eq!(
        application
            .services
            .state
            .settings
            .read()
            .auto_save_delay_ms,
        0,
        "기본값은 꺼짐(autoSaveDelayMs ?? 0)입니다"
    );

    type_text(application, &context, (&path, &tab), FIRST_TYPED);
    let typed_at = Instant::now();
    step_until(application, &context, "dirty", |application| {
        is_tab_dirty(application, &project, &tab)
    });
    step_until(application, &context, "disabled wait", |_| {
        typed_at.elapsed() >= delay * DISABLED_WAIT_FACTOR
    });
    assert_eq!(std::fs::read_to_string(&path).unwrap(), DISK_TEXT);
    assert!(is_tab_dirty(application, &project, &tab));

    application
        .services
        .state
        .settings
        .write()
        .auto_save_delay_ms = AUTO_SAVE_DELAY_MS;
    let typed_at = Instant::now();
    type_text(application, &context, (&path, &tab), SECOND_TYPED);
    assert_eq!(document_text(application, &path), AUTO_SAVED_TEXT);
    step_until(application, &context, "auto saved", |_| {
        std::fs::read_to_string(&path).unwrap() == AUTO_SAVED_TEXT
    });
    assert!(
        typed_at.elapsed() >= delay,
        "마지막 편집에서 지연이 지나기 전에는 쓰지 않습니다"
    );
    step_until(application, &context, "clean", |application| {
        !is_tab_dirty(application, &project, &tab)
    });
}
