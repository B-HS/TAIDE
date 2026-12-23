use crate::application::NativeApplication;
use crate::application::project_rail_tests::{
    Fixture, alpha_beta_side_by_side, insert_project, isolated_state, launch, node_rect,
    project_ref,
};
use eframe::egui;
use std::time::{Duration, Instant};
use taide_model::ids::{PaneId, ProjectId, ShellSlotId};
use taide_model::layout::{PaneNode, SplitDir, Tab, TabKind};
use taide_model::project::ShellSlotTree;
use taide_native_ui::presentation;
use taide_native_ui::shell::{PROJECT_RAIL_WIDTH, TAB_HEIGHT, TITLE_HEIGHT};

const DEADLINE: Duration = Duration::from_secs(10);
const WINDOW: egui::Vec2 = egui::vec2(1200.0, 800.0);
const FRAME_SECONDS: f64 = 1.0 / 60.0;
const SETTLE_FRAMES: usize = 40;
const HALF: f32 = 50.0;
const PALETTE: &str = "native-command-palette";
const PALETTE_INSET: f32 = 24.0;
const COMMAND: egui::Modifiers = egui::Modifiers {
    alt: false,
    ctrl: false,
    shift: false,
    mac_cmd: true,
    command: true,
};
const COMMAND_SHIFT: egui::Modifiers = egui::Modifiers {
    shift: true,
    ..COMMAND
};
const FOLDER: &str = "docs";
const FILE: &str = "readme.md";
const SLOW_DOUBLE_CLICK_SHARE: f64 = 0.8;
const QUICK_CLICK_SECONDS: f64 = 0.15;

struct Scene {
    fixture: Fixture,
    context: egui::Context,
    time: f64,
}

impl Scene {
    fn new(fixture: Fixture, context: egui::Context) -> Self {
        let mut scene = Self {
            fixture,
            context,
            time: 0.0,
        };
        scene.settle();
        scene
    }

    fn project(name: &str, arrange: impl FnOnce(&taide_runtime::AppState, &ProjectId)) -> Self {
        let mut fixture = Fixture {
            directory: std::env::temp_dir()
                .join(format!("taide-native-{name}-{}", ProjectId::new())),
            application: None,
        };
        let root = fixture.directory.join("alpha");
        std::fs::create_dir_all(root.join(FOLDER)).unwrap();
        std::fs::create_dir_all(fixture.directory.join("data")).unwrap();
        std::fs::write(root.join(FILE), "readme\n").unwrap();
        let root = root.canonicalize().unwrap();
        let state = isolated_state(fixture.directory.join("data"));
        let (project, slot) = (ProjectId::new(), ShellSlotId::new());
        insert_project(&state, &project, &root, "alpha", false);
        arrange(&state, &project);
        {
            let mut session = state.session.write();
            session.projects = vec![project_ref(&project, &root, "alpha")];
            session.active_project = Some(project.clone());
            session.shell_slots = Some(ShellSlotTree::Leaf {
                slot_id: slot.clone(),
                project_id: project,
            });
            session.focused_shell_slot = Some(slot);
        }
        let context = launch(&mut fixture, state);
        Self::new(fixture, context)
    }

    fn application(&mut self) -> &mut NativeApplication {
        self.fixture.application.as_mut().unwrap()
    }

    fn state(&self) -> &taide_runtime::AppState {
        &self.fixture.application.as_ref().unwrap().services.state
    }

    fn frame(&mut self, events: Vec<egui::Event>) -> egui::FullOutput {
        self.time += FRAME_SECONDS;
        self.frame_at(events)
    }

    fn frame_at(&mut self, events: Vec<egui::Event>) -> egui::FullOutput {
        let (context, time) = (self.context.clone(), self.time);
        let application = self.application();
        eframe::App::logic(application, &context, &mut eframe::Frame::_new_kittest());
        let mut output = context.run_ui(
            egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, WINDOW)),
                time: Some(time),
                focused: true,
                events,
                ..Default::default()
            },
            |ui| eframe::App::ui(application, ui, &mut eframe::Frame::_new_kittest()),
        );
        output.textures_delta.clear();
        output
    }

    fn settle(&mut self) -> egui::FullOutput {
        for _ in 0..SETTLE_FRAMES {
            self.frame(Vec::new());
            crate::idle_step::idle(&self.context);
        }
        self.frame(Vec::new())
    }

    fn until(&mut self, phase: &str, ready: impl Fn(&Self, &egui::FullOutput) -> bool) {
        let deadline = Instant::now() + DEADLINE;
        loop {
            let output = self.frame(Vec::new());
            if ready(self, &output) {
                return;
            }
            assert!(Instant::now() < deadline, "phase={phase}");
            crate::idle_step::idle(&self.context);
        }
    }

    fn press(&mut self, at: egui::Pos2, button: egui::PointerButton) {
        self.frame(vec![egui::Event::PointerMoved(at)]);
        for pressed in [true, false] {
            self.frame(vec![egui::Event::PointerButton {
                pos: at,
                button,
                pressed,
                modifiers: egui::Modifiers::NONE,
            }]);
        }
    }

    fn click(&mut self, at: egui::Pos2) {
        self.press(at, egui::PointerButton::Primary);
    }

    fn key(&mut self, key: egui::Key, modifiers: egui::Modifiers) {
        for pressed in [true, false] {
            self.frame(vec![egui::Event::Key {
                key,
                physical_key: Some(key),
                pressed,
                repeat: false,
                modifiers,
            }]);
        }
    }

    fn find(&mut self, key: &str, within: egui::Rect) -> egui::Rect {
        let name = self.message(key);
        self.node(&name, within)
    }

    fn message(&mut self, key: &str) -> String {
        presentation::message(&self.application().locale, key, &[])
    }

    fn node(&mut self, name: &str, within: egui::Rect) -> egui::Rect {
        let output = self.frame(Vec::new());
        node_rect(&output, name, within).unwrap_or_else(|| panic!("{name}"))
    }

    fn open_palette(&mut self) -> egui::Rect {
        self.key(egui::Key::P, COMMAND_SHIFT);
        self.settle();
        self.context
            .memory(|memory| memory.area_rect(egui::Id::new(PALETTE)))
            .expect("the palette is open")
    }

    fn focused_slot(&self) -> Option<ShellSlotId> {
        self.state().session.read().focused_shell_slot.clone()
    }

    fn open_tooltips(&mut self) -> usize {
        let context = self.context.clone();
        self.application().tooltips.inspection_open(&context).len()
    }

    fn untitled_tabs(&self) -> usize {
        let layouts = self.state().layouts.read();
        layouts
            .values()
            .map(|layout| {
                tabs(&layout.root)
                    .iter()
                    .filter(|tab| matches!(tab.kind, TabKind::Untitled { .. }))
                    .count()
            })
            .sum()
    }
}

fn tabs(node: &PaneNode) -> Vec<&Tab> {
    match node {
        PaneNode::Split { children, .. } => children.iter().flat_map(tabs).collect(),
        PaneNode::Leaf { tabs, .. } => tabs.iter().collect(),
    }
}

fn rail() -> egui::Rect {
    egui::Rect::from_min_max(egui::Pos2::ZERO, egui::pos2(PROJECT_RAIL_WIDTH, WINDOW.y))
}

fn sidebar() -> egui::Rect {
    egui::Rect::from_min_max(
        egui::pos2(PROJECT_RAIL_WIDTH, TITLE_HEIGHT),
        egui::pos2(WINDOW.x / 2.0, WINDOW.y),
    )
}

#[test]
fn 실제_app은_다른_슬롯_위에_뜬_팔레트와_메뉴를_눌러도_초점_슬롯을_바꾸지_않고_슬롯을_직접_누르면_바꾼다()
 {
    let (fixture, context, _) = alpha_beta_side_by_side("press-over-slot");
    let mut scene = Scene::new(fixture, context);
    let alpha = scene.focused_slot();

    let palette = scene.open_palette();
    let over_beta = palette.right_top() + egui::vec2(-PALETTE_INSET, PALETTE_INSET);
    assert!(
        over_beta.x > (PROJECT_RAIL_WIDTH + WINDOW.x) / 2.0,
        "{palette:?}"
    );
    scene.click(over_beta);
    scene.settle();
    assert_eq!(scene.focused_slot(), alpha, "a press on the palette");
    scene.click(egui::pos2(
        WINDOW.x - PALETTE_INSET,
        WINDOW.y - 4.0 * PALETTE_INSET,
    ));
    scene.settle();
    assert!(!scene.application().commands_state.palette.is_open());
    assert_eq!(
        scene.focused_slot(),
        alpha,
        "a press on the palette's backdrop"
    );

    scene.click(egui::pos2(
        WINDOW.x - PALETTE_INSET,
        WINDOW.y - 4.0 * PALETTE_INSET,
    ));
    scene.until("beta takes focus", |scene, _| scene.focused_slot() != alpha);
    let beta = scene.focused_slot();

    let button = scene.node("alpha", rail());
    scene.press(button.center(), egui::PointerButton::Secondary);
    scene.settle();
    let reset = scene.find("project.displayReset", egui::Rect::EVERYTHING);
    assert!(sidebar().contains(reset.center()), "{reset:?}");
    scene.click(reset.center());
    scene.settle();
    assert_eq!(scene.focused_slot(), beta, "a press on a rail menu item");
}

#[test]
fn 실제_app은_나눈_칸_위에_뜬_팔레트를_눌러도_초점_칸을_바꾸지_않는다() {
    let panes = [PaneId::new(), PaneId::new()];
    let focused = panes[0].clone();
    let mut scene = Scene::project("press-over-pane", |state, project| {
        let mut layouts = state.layouts.write();
        let layout = layouts.get_mut(project).unwrap();
        let welcome = tabs(&layout.root)[0].clone();
        layout.root = PaneNode::Split {
            id: PaneId::new(),
            dir: SplitDir::Horizontal,
            children: panes
                .iter()
                .map(|pane| {
                    let tab = Tab {
                        id: taide_model::ids::TabId::new(),
                        ..welcome.clone()
                    };
                    PaneNode::Leaf {
                        id: pane.clone(),
                        active: Some(tab.id.clone()),
                        tabs: vec![tab],
                    }
                })
                .collect(),
            sizes: vec![HALF, HALF],
        };
        layout.focused_pane = panes[0].clone();
    });
    let focused_pane = |scene: &Scene| {
        let layouts = scene.state().layouts.read();
        layouts.values().next().unwrap().focused_pane.clone()
    };
    let palette = scene.open_palette();
    scene.click(palette.right_top() + egui::vec2(-PALETTE_INSET, PALETTE_INSET));
    scene.settle();
    assert_eq!(focused_pane(&scene), focused);
}

#[test]
fn 실제_app은_사이드바_단추를_누른_뒤_팔레트와_메뉴를_닫아도_그_단추의_tooltip을_열지_않는다() {
    let mut scene = Scene::project("restored-tooltip", |_, _| ());
    let git = scene.find("git.title", sidebar());
    let away = egui::pos2(WINDOW.x - PALETTE_INSET, WINDOW.y / 2.0);
    scene.click(git.center());
    scene.frame(vec![egui::Event::PointerMoved(away)]);
    scene.settle();
    assert_eq!(scene.open_tooltips(), 0);

    scene.open_palette();
    scene.key(egui::Key::Escape, egui::Modifiers::NONE);
    scene.settle();
    assert_eq!(scene.open_tooltips(), 0, "after the palette");

    let project = scene.node("alpha", rail());
    scene.press(project.center(), egui::PointerButton::Secondary);
    scene.settle();
    scene.frame(vec![egui::Event::PointerMoved(away)]);
    scene.key(egui::Key::Escape, egui::Modifiers::NONE);
    scene.settle();
    assert_eq!(scene.open_tooltips(), 0, "after the rail menu");
}

#[test]
fn 실제_app은_폴더를_만들거나_이름을_바꾼_직후의_새_폴더_키를_탐색기에서_받는다() {
    let mut scene = Scene::project("create-again", |_, _| ());
    scene.until("tree", |_, output| {
        node_rect(output, FOLDER, sidebar()).is_some()
    });
    let folder = scene.node(FOLDER, sidebar());
    scene.click(folder.center());
    scene.settle();
    scene.key(egui::Key::N, COMMAND_SHIFT);
    scene.settle();
    scene.frame(vec![egui::Event::Text("made".into())]);
    scene.key(egui::Key::Enter, egui::Modifiers::NONE);
    scene.until("made", |_, output| {
        node_rect(output, "made", sidebar()).is_some()
    });
    scene.settle();

    let has_draft = |scene: &Scene| {
        let layouts = scene.state().session.read().active_project.clone().unwrap();
        let mount = scene.focused_slot();
        scene.context.memory(|memory| {
            memory.has_focus(egui::Id::new(("native-create-input", &layouts, &mount)))
        })
    };
    let tabs = scene.untitled_tabs();
    scene.key(egui::Key::N, COMMAND);
    scene.settle();
    assert!(
        has_draft(&scene),
        "the new file key opens the tree's name input"
    );
    assert_eq!(scene.untitled_tabs(), tabs);
    scene.key(egui::Key::Escape, egui::Modifiers::NONE);
    scene.settle();

    let made = scene.node("made", sidebar());
    scene.click(made.center());
    scene.settle();
    scene.key(egui::Key::F2, egui::Modifiers::NONE);
    scene.settle();
    scene.key(egui::Key::A, COMMAND);
    scene.frame(vec![egui::Event::Text("renamed".into())]);
    scene.key(egui::Key::Enter, egui::Modifiers::NONE);
    scene.until("renamed", |_, output| {
        node_rect(output, "renamed", sidebar()).is_some()
    });
    scene.settle();
    scene.key(egui::Key::N, COMMAND_SHIFT);
    scene.settle();
    assert!(has_draft(&scene), "the new folder key after renaming");
}

#[test]
fn 실제_app의_두_번_누르기는_시스템_간격을_따르고_다른_곳을_누른_직후에도_탭_줄에_무제_탭을_연다() {
    let mut scene = Scene::project("double-click", |_, _| ());
    let interval = scene
        .context
        .options(|options| options.input_options.max_double_click_delay);
    assert_eq!(interval, crate::pointer_settings::double_click_seconds());
    let blank = egui::pos2(
        WINDOW.x - 8.0 * PALETTE_INSET,
        TITLE_HEIGHT + TAB_HEIGHT / 2.0,
    );
    let press_twice = |scene: &mut Scene, gap: f64| {
        for start in [0.0, gap] {
            scene.time += start;
            scene.click(blank);
        }
        scene.settle();
    };
    scene.time += interval;
    press_twice(
        &mut scene,
        interval * SLOW_DOUBLE_CLICK_SHARE - 3.0 * FRAME_SECONDS,
    );
    assert_eq!(scene.untitled_tabs(), 1, "a slow double click");

    scene.time += interval;
    scene.until("tree", |_, output| {
        node_rect(output, FOLDER, sidebar()).is_some()
    });
    let folder = scene.node(FOLDER, sidebar());
    scene.click(folder.center());
    press_twice(&mut scene, QUICK_CLICK_SECONDS);
    assert_eq!(scene.untitled_tabs(), 2, "right after a press elsewhere");
}
