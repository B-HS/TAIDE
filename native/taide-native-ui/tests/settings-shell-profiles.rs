use egui::{Event, PointerButton, Pos2, RawInput, Rect, accesskit::Toggled};
use taide_model::{
    ids::{PaneId, ProjectId, TabId},
    locale::ResolvedLocale,
    paths::AppPaths,
    settings::Settings,
    terminal::ShellProfile,
};
use taide_native_ui::{
    presentation::message,
    settings_code_controls::Change as CodeChange,
    settings_controls::Change,
    settings_owner::Owner,
    settings_resources::{Kind, Reply},
    settings_view::{Appearance, Output, Views},
};
use taide_runtime::{AppState, locale_actions, theme_actions};

const SCREEN: [f32; 2] = [1280.0, 8000.0];
const FRAME_STEP: f64 = 0.1;
const SHELL_PROFILE: &str = "shell-profile";

struct Scene {
    context: egui::Context,
    views: Views,
    owner: Owner,
    appearance: Appearance,
    locale: ResolvedLocale,
    settings: Settings,
    time: f64,
}

impl Scene {
    fn new() -> Self {
        let state = AppState::new(AppPaths::new(
            std::env::temp_dir().join(format!("taide-shell-profiles-{}", ProjectId::new())),
        ));
        let theme = theme_actions::theme_get(&state, "taide-dark".into()).unwrap();
        let context = egui::Context::default();
        context.enable_accesskit();
        Self {
            context,
            views: Views::default(),
            owner: Owner {
                project: ProjectId::new(),
                pane: PaneId::new(),
                tab: TabId::new(),
            },
            appearance: Appearance::new(&theme).unwrap(),
            locale: locale_actions::locale_get(&state, "en".into()).unwrap(),
            settings: Settings::default(),
            time: 0.0,
        }
    }

    fn frame(&mut self, events: Vec<Event>) -> (Output, egui::FullOutput) {
        self.time += FRAME_STEP;
        let mut output = Output::default();
        self.views.begin_frame();
        let mut drawing = self.context.run_ui(
            RawInput {
                screen_rect: Some(Rect::from_min_size(
                    Pos2::ZERO,
                    egui::vec2(SCREEN[0], SCREEN[1]),
                )),
                time: Some(self.time),
                events,
                ..Default::default()
            },
            |ui| {
                output = self.views.show(
                    ui,
                    self.owner.clone(),
                    &self.settings,
                    &self.locale,
                    &self.appearance,
                );
            },
        );
        self.views.finish_frame();
        drawing.textures_delta.clear();
        (output, drawing)
    }
}

fn profile(id: &str, name: &str, path: &str) -> ShellProfile {
    ShellProfile {
        id: id.into(),
        name: name.into(),
        path: path.into(),
        args: Vec::new(),
    }
}

fn painted(drawing: &egui::FullOutput) -> Vec<(String, egui::FontFamily)> {
    let mut pending = drawing
        .shapes
        .iter()
        .map(|shape| &shape.shape)
        .collect::<Vec<_>>();
    let mut texts = Vec::new();
    while let Some(shape) = pending.pop() {
        match shape {
            egui::Shape::Vec(shapes) => pending.extend(shapes),
            egui::Shape::Text(text) => texts.push((
                text.galley.job.text.clone(),
                text.galley.job.sections[0].format.font_id.family.clone(),
            )),
            _ => (),
        }
    }
    texts
}

fn toggled(drawing: &egui::FullOutput, label: &str) -> Option<Toggled> {
    drawing
        .platform_output
        .accesskit_update
        .as_ref()?
        .nodes
        .iter()
        .find(|(_, node)| node.label() == Some(label))
        .and_then(|(_, node)| node.toggled())
}

fn click(position: Pos2) -> Vec<Event> {
    [true, false]
        .into_iter()
        .map(|pressed| Event::PointerButton {
            pos: position,
            button: PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        })
        .fold(vec![Event::PointerMoved(position)], |mut events, event| {
            events.push(event);
            events
        })
}

#[test]
fn 터미널_셸_프로필_목록은_조회중_문구_뒤_이름과_경로_행을_그리고_현재_override만_눌린_상태이며_클릭은_그_경로를_patch한다()
 {
    let profiles = [
        profile("zsh", "Zsh", "/bin/zsh"),
        profile("bash", "Bash", "/opt/homebrew/bin/bash"),
    ];
    let mut scene = Scene::new();
    scene.settings.shell_override = Some(profiles[0].path.clone());
    let loading = message(&scene.locale, "settings.loading", &[]);
    let loading_count = |drawing: &egui::FullOutput| {
        painted(drawing)
            .iter()
            .filter(|(text, _)| text == &loading)
            .count()
    };
    let (output, _) = scene.frame(Vec::new());
    let (shells, fonts): (Vec<_>, Vec<_>) = output
        .resources
        .into_iter()
        .partition(|request| request.kind() == Kind::Shells);
    assert_eq!(shells.len(), 1);
    for request in fonts {
        assert!(scene.views.accept_resource(Reply::Fonts {
            request,
            result: Ok(Vec::new()),
        }));
    }
    let (output, drawing) = scene.frame(Vec::new());
    let pending = loading_count(&drawing);
    assert!(pending > 0);
    assert!(traces_of(&output).is_empty());
    for request in shells {
        assert!(scene.views.accept_resource(Reply::Shells {
            request,
            result: Ok(profiles.to_vec()),
        }));
    }
    let (output, drawing) = scene.frame(Vec::new());
    assert_eq!(loading_count(&drawing), pending - 1);
    let texts = painted(&drawing);
    for shell in &profiles {
        assert!(
            texts
                .iter()
                .any(|(text, family)| text == &shell.name && family != &egui::FontFamily::Monospace)
        );
        assert!(
            texts
                .iter()
                .any(|(text, family)| text == &shell.path && family == &egui::FontFamily::Monospace)
        );
    }
    let rows = traces_of(&output);
    assert_eq!(rows.len(), profiles.len());
    assert!(rows[0].bottom() <= rows[1].top());
    let label = |shell: &ShellProfile| format!("{} {}", shell.name, shell.path);
    assert_eq!(toggled(&drawing, &label(&profiles[0])), Some(Toggled::True));
    assert_eq!(
        toggled(&drawing, &label(&profiles[1])),
        Some(Toggled::False)
    );
    let (output, _) = scene.frame(click(rows[1].center()));
    assert_eq!(
        output.changes,
        [Change::Code(CodeChange::Shell(profiles[1].path.clone()))]
    );
    scene.settings.shell_override = Some(profiles[1].path.clone());
    let (_, drawing) = scene.frame(Vec::new());
    assert_eq!(
        toggled(&drawing, &label(&profiles[0])),
        Some(Toggled::False)
    );
    assert_eq!(toggled(&drawing, &label(&profiles[1])), Some(Toggled::True));
}

fn traces_of(output: &Output) -> Vec<Rect> {
    output
        .traces
        .iter()
        .filter(|trace| trace.field == SHELL_PROFILE)
        .map(|trace| trace.rect)
        .collect()
}
