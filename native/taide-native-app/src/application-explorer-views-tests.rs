use super::project_rail_tests::{Fixture, insert_project, isolated_state, launch, project_ref};
use super::*;
use taide_model::layout::SplitDir;
use taide_model::project::ShellSlotTree;

const DEADLINE: Duration = Duration::from_secs(10);
const FRAME_SIZE: egui::Vec2 = egui::vec2(1000.0, 700.0);
const FRAME_SECONDS: f64 = 1.0 / 60.0;
const HALF: f32 = 50.0;
const SETTLE_FRAMES: usize = 5;
const BEFORE_DELAY_SECONDS: f64 = 0.3;
const AFTER_DELAY_SECONDS: f64 = 0.45;
const MOTION_SETTLE_SECONDS: f64 = 1.0;
const TOOLTIP_FONT_SIZE: f32 = 12.0;
const TOOLTIP_ICON_SIDE: f32 = 12.0;
const SECONDARY_OPACITY: f32 = 0.7;
const BANNER_STACK_OFFSET: f32 = 32.0;
const BANNER_BACKGROUND_OPACITY: f32 = 0.15;
const UNDERLINE_WIDTH: f32 = 1.0;
const ALPHA_FILE: &str = "readme.md";
const BETA_FILE: &str = "notes.txt";
const BROKEN_JSON: &str = "{";
const THEME_ID: &str = "synthetic-broken-theme";
const LOCALE_ID: &str = "xx";
const THEME_JSON: &str = r#"{"version":1,"id":"synthetic-broken-theme","name":"Synthetic","type":"dark","extends":"vscode-dark-modern"}"#;
const LOCALE_JSON: &str =
    r#"{"version":1,"id":"xx","name":"Synthetic","extends":"en","messages":{}}"#;
const TOAST_TEXT: &str = "synthetic toast";
const AWAY: egui::Pos2 = egui::pos2(900.0, 600.0);

struct Clock(f64);

impl Clock {
    fn frame(
        &mut self,
        application: &mut NativeApplication,
        context: &egui::Context,
        events: Vec<egui::Event>,
    ) -> egui::FullOutput {
        self.0 += FRAME_SECONDS;
        eframe::App::logic(application, context, &mut eframe::Frame::_new_kittest());
        let mut output = context.run_ui(
            egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, FRAME_SIZE)),
                time: Some(self.0),
                events,
                ..Default::default()
            },
            |ui| eframe::App::ui(application, ui, &mut eframe::Frame::_new_kittest()),
        );
        output.textures_delta.clear();
        output
    }

    fn until(
        &mut self,
        application: &mut NativeApplication,
        context: &egui::Context,
        phase: &str,
        ready: impl Fn(&mut NativeApplication, &egui::FullOutput) -> bool,
    ) -> egui::FullOutput {
        let deadline = Instant::now() + DEADLINE;
        loop {
            let output = self.frame(application, context, Vec::new());
            if ready(application, &output) {
                return output;
            }
            assert!(Instant::now() < deadline, "phase={phase}");
            crate::idle_step::idle(context);
        }
    }

    fn click(
        &mut self,
        application: &mut NativeApplication,
        context: &egui::Context,
        position: egui::Pos2,
    ) {
        let button = |pressed| egui::Event::PointerButton {
            pos: position,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        };
        self.frame(
            application,
            context,
            vec![egui::Event::PointerMoved(position), button(true)],
        );
        self.frame(application, context, vec![button(false)]);
    }
}

fn label(application: &NativeApplication, key: &str) -> String {
    presentation::message(&application.locale, key, &[])
}

fn text_shapes<'a>(
    output: &'a egui::FullOutput,
    text: &'a str,
) -> impl Iterator<Item = (usize, &'a egui::epaint::TextShape)> + 'a {
    output
        .shapes
        .iter()
        .enumerate()
        .filter_map(move |(index, clipped)| match &clipped.shape {
            egui::Shape::Text(shape) if shape.galley.text() == text => Some((index, shape)),
            _ => None,
        })
}

fn has_text(output: &egui::FullOutput, text: &str) -> bool {
    text_shapes(output, text).next().is_some()
}

fn text_rect(shape: &egui::epaint::TextShape) -> egui::Rect {
    shape.galley.rect.translate(shape.pos.to_vec2())
}

fn rect_of(node: &egui::accesskit::Node) -> Option<egui::Rect> {
    node.bounds().map(|bounds| {
        egui::Rect::from_min_max(
            egui::pos2(bounds.x0 as f32, bounds.y0 as f32),
            egui::pos2(bounds.x1 as f32, bounds.y1 as f32),
        )
    })
}

fn nodes(
    output: &egui::FullOutput,
    role: egui::accesskit::Role,
) -> Vec<(egui::accesskit::NodeId, &egui::accesskit::Node)> {
    output
        .platform_output
        .accesskit_update
        .as_ref()
        .map(|update| {
            update
                .nodes
                .iter()
                .filter(|(_, node)| node.role() == role)
                .map(|(id, node)| (*id, node))
                .collect()
        })
        .unwrap_or_default()
}

fn node(
    output: &egui::FullOutput,
    role: egui::accesskit::Role,
    label: &str,
    within: egui::Rect,
) -> Option<(egui::accesskit::NodeId, egui::Rect, bool)> {
    nodes(output, role).into_iter().find_map(|(id, node)| {
        let rect = rect_of(node)?;
        (node.label() == Some(label) && within.contains_rect(rect))
            .then(|| (id, rect, node.is_selected() == Some(true)))
    })
}

fn labeled(
    output: &egui::FullOutput,
    label: &str,
    within: egui::Rect,
) -> Option<(egui::accesskit::NodeId, egui::Rect)> {
    output
        .platform_output
        .accesskit_update
        .as_ref()?
        .nodes
        .iter()
        .find_map(|(id, node)| {
            let rect = rect_of(node)?;
            (node.label() == Some(label) && within.contains_rect(rect)).then_some((*id, rect))
        })
}

fn left_half() -> egui::Rect {
    egui::Rect::from_min_max(
        egui::Pos2::ZERO,
        egui::pos2(FRAME_SIZE.x / 2.0, FRAME_SIZE.y),
    )
}

#[test]
fn 실제_app_사이드바는_네_보기를_slot별로_전환하고_검색은_패널을_git은_scm_본문을_보인다() {
    let mut fixture = Fixture {
        directory: std::env::temp_dir()
            .join(format!("taide-native-explorer-views-{}", ProjectId::new())),
        application: None,
    };
    let data = fixture.directory.join("data");
    let roots = [
        fixture.directory.join("alpha"),
        fixture.directory.join("beta"),
    ];
    for directory in [&data, &roots[0], &roots[1]] {
        std::fs::create_dir_all(directory).unwrap();
    }
    std::fs::write(roots[0].join(ALPHA_FILE), "").unwrap();
    std::fs::write(roots[1].join(BETA_FILE), "").unwrap();
    let projects = [ProjectId::new(), ProjectId::new()];
    let slots = [ShellSlotId::new(), ShellSlotId::new()];
    let names = ["alpha", "beta"];
    let state = isolated_state(data);
    for ((project, root), name) in projects.iter().zip(&roots).zip(names) {
        insert_project(&state, project, root, name, false);
    }
    {
        let mut session = state.session.write();
        session.projects = projects
            .iter()
            .zip(&roots)
            .zip(names)
            .map(|((project, root), name)| project_ref(project, root, name))
            .collect();
        session.active_project = Some(projects[1].clone());
        session.shell_slots = Some(ShellSlotTree::Split {
            dir: SplitDir::Horizontal,
            children: projects
                .iter()
                .zip(&slots)
                .map(|(project, slot)| ShellSlotTree::Leaf {
                    slot_id: slot.clone(),
                    project_id: project.clone(),
                })
                .collect(),
            sizes: vec![HALF, HALF],
        });
        session.focused_shell_slot = Some(slots[1].clone());
    }
    let context = launch(&mut fixture, state);
    let application = fixture.application.as_mut().unwrap();
    let mut clock = Clock(0.0);
    let output = clock.until(application, &context, "trees", |_, output| {
        has_text(output, ALPHA_FILE) && has_text(output, BETA_FILE)
    });
    let overlay_area = |text: &str| {
        let (_, shape) = text_shapes(&output, text).next().unwrap();
        taide_native_ui::ui_scroll::inspection_area_at(&context, text_rect(shape).center())
    };
    for file in [ALPHA_FILE, BETA_FILE] {
        let (_, orientation) = overlay_area(file).expect("file-tree.tsx OverlayScrollbar");
        assert_eq!(
            orientation,
            taide_native_ui::ui_scroll::Orientation::Vertical,
            "{file}"
        );
    }
    let switcher = label(application, "explorer.sidebarSwitchLabel");
    let (_, header, _) = node(
        &output,
        egui::accesskit::Role::TabList,
        &switcher,
        left_half(),
    )
    .expect("the left slot's view switcher");
    let body = egui::Rect::from_min_max(
        egui::pos2(header.left(), header.bottom()),
        egui::pos2(
            header.right(),
            FRAME_SIZE.y - taide_native_ui::shell::STATUS_HEIGHT,
        ),
    );
    let view = |application: &mut NativeApplication, index: usize| {
        application
            .explorer_search_state
            .symbol_sidebars
            .entry(&projects[index], &slots[index])
            .view
    };
    for (key, expected) in [
        ("git.title", crate::symbol_sidebar::View::Git),
        ("search.title", crate::symbol_sidebar::View::Search),
    ] {
        let name = label(application, key);
        let output = clock.frame(application, &context, Vec::new());
        let (_, tab, _) = node(&output, egui::accesskit::Role::Tab, &name, header)
            .unwrap_or_else(|| panic!("{key}"));
        clock.click(application, &context, tab.center());
        let notice = label(application, "git.notARepository");
        let output = clock.until(application, &context, key, |application, output| {
            view(application, 0) == expected
                && (expected != crate::symbol_sidebar::View::Git || has_text(output, &notice))
        });
        assert!(!has_text(&output, ALPHA_FILE), "{key}");
        assert!(
            has_text(&output, BETA_FILE),
            "{key}: the other slot keeps its files"
        );
        let output = clock.frame(application, &context, Vec::new());
        assert!(
            node(&output, egui::accesskit::Role::Tab, &name, header).is_some_and(|tab| tab.2),
            "{key}"
        );
        let stray = output
            .shapes
            .iter()
            .filter_map(|clipped| match &clipped.shape {
                egui::Shape::Text(shape) if body.intersects(text_rect(shape)) => {
                    Some((shape.galley.text().to_owned(), text_rect(shape), tab))
                }
                _ => None,
            })
            .collect::<Vec<_>>();
        if expected == crate::symbol_sidebar::View::Search {
            let hint = label(application, "search.liveSearchHint");
            let (_, hint_rect, _) = stray
                .iter()
                .find(|(text, ..)| *text == hint)
                .unwrap_or_else(|| panic!("{key}: the search panel body {stray:?}"));
            let (viewport, orientation) =
                taide_native_ui::ui_scroll::inspection_area_at(&context, hint_rect.center())
                    .expect("search-panel.tsx ScrollContainer around the hint");
            assert_eq!(
                orientation,
                taide_native_ui::ui_scroll::Orientation::Vertical
            );
            assert!(body.contains_rect(viewport), "{viewport:?} {body:?}");
        }
        assert_eq!(view(application, 1), crate::symbol_sidebar::View::Files);
    }
    let explorer = label(application, "explorer.title");
    let output = clock.frame(application, &context, Vec::new());
    let (_, tab, _) = node(&output, egui::accesskit::Role::Tab, &explorer, header).unwrap();
    clock.click(application, &context, tab.center());
    clock.until(application, &context, "files again", |_, output| {
        has_text(output, ALPHA_FILE)
    });
    assert_eq!(view(application, 0), crate::symbol_sidebar::View::Files);
}

#[test]
fn 실제_app은_테마와_로케일_로드_실패를_상단_배너로_쌓고_재시도로_다시_불러온다() {
    let mut fixture = Fixture {
        directory: std::env::temp_dir()
            .join(format!("taide-native-load-banner-{}", ProjectId::new())),
        application: None,
    };
    let data = fixture.directory.join("data");
    std::fs::create_dir_all(&data).unwrap();
    let context = launch(&mut fixture, isolated_state(data));
    let application = fixture.application.as_mut().unwrap();
    let mut clock = Clock(0.0);
    for _ in 0..SETTLE_FRAMES {
        clock.frame(application, &context, Vec::new());
    }
    let state = application.services.state.clone();
    let theme_file = state.paths.themes_dir().join(format!("{THEME_ID}.json"));
    let locale_file = state.paths.locales_dir().join(format!("{LOCALE_ID}.json"));
    for file in [&theme_file, &locale_file] {
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        std::fs::write(file, BROKEN_JSON).unwrap();
    }
    {
        let mut settings = state.settings.write();
        settings.follow_system_theme = false;
        settings.theme_id = THEME_ID.into();
        settings.language = LOCALE_ID.into();
    }
    let theme_message = label(application, "theme.loadFailed");
    let locale_message = crate::status_error_banner::LOCALE_MESSAGE;
    let output = clock.until(application, &context, "both banners", |_, output| {
        has_text(output, locale_message) && has_text(output, &theme_message)
    });
    let error = presentation::color(
        &application.settings_state.resolved_theme,
        "statusIndicator.error",
    )
    .unwrap();
    let mut backgrounds = output
        .shapes
        .iter()
        .filter_map(|clipped| match &clipped.shape {
            egui::Shape::Rect(rect)
                if rect.fill == error.gamma_multiply(BANNER_BACKGROUND_OPACITY) =>
            {
                Some(rect.rect)
            }
            _ => None,
        })
        .collect::<Vec<_>>();
    backgrounds.sort_by(|left, right| left.top().total_cmp(&right.top()));
    assert_eq!(backgrounds.len(), 2, "{backgrounds:?}");
    assert_eq!(backgrounds[0].min, egui::Pos2::ZERO);
    assert_eq!(backgrounds[1].min, egui::pos2(0.0, BANNER_STACK_OFFSET));
    assert!(backgrounds.iter().all(|rect| rect.width() == FRAME_SIZE.x));
    let (_, locale_text) = text_shapes(&output, locale_message).next().unwrap();
    let (_, theme_text) = text_shapes(&output, &theme_message).next().unwrap();
    assert!(text_rect(locale_text).bottom() <= BANNER_STACK_OFFSET);
    assert!(text_rect(theme_text).top() >= BANNER_STACK_OFFSET);
    for text in [locale_text, theme_text] {
        assert_eq!(text.galley.job.sections[0].format.color, error);
        assert_eq!(
            text.galley.job.sections[0].format.font_id.size,
            TOOLTIP_FONT_SIZE
        );
    }
    let retry = label(application, "common.retry");
    let (_, retry_text) = text_shapes(&output, &retry).next().unwrap();
    assert_eq!(
        retry_text.galley.job.sections[0].format.underline,
        egui::Stroke::new(UNDERLINE_WIDTH, error)
    );
    let retries = |output: &egui::FullOutput| {
        nodes(output, egui::accesskit::Role::Button)
            .into_iter()
            .filter(|(_, node)| node.label() == Some(retry.as_str()))
            .filter_map(|(_, node)| rect_of(node))
            .collect::<Vec<_>>()
    };
    let buttons = retries(&output);
    assert_eq!(buttons.len(), 2, "{buttons:?}");

    std::fs::write(&theme_file, THEME_JSON).unwrap();
    taide_runtime::theme_actions::theme_get(&state, THEME_ID.into()).unwrap();
    for _ in 0..SETTLE_FRAMES {
        let output = clock.frame(application, &context, Vec::new());
        assert!(has_text(&output, &theme_message), "no reload without retry");
    }
    let theme_retry = buttons
        .iter()
        .find(|rect| rect.top() >= BANNER_STACK_OFFSET)
        .unwrap()
        .center();
    clock.click(application, &context, theme_retry);
    let output = clock.until(application, &context, "theme retried", |_, output| {
        !has_text(output, &theme_message)
    });
    assert!(has_text(&output, locale_message));
    let (_, locale_text) = text_shapes(&output, locale_message).next().unwrap();
    assert!(text_rect(locale_text).bottom() <= BANNER_STACK_OFFSET);

    std::fs::write(&locale_file, LOCALE_JSON).unwrap();
    taide_runtime::locale_actions::locale_get(&state, LOCALE_ID.into()).unwrap();
    let [locale_retry] = retries(&output)[..] else {
        panic!("only the locale banner is left")
    };
    clock.click(application, &context, locale_retry.center());
    clock.until(application, &context, "locale retried", |_, output| {
        !has_text(output, locale_message)
    });
    assert_eq!(application.locale.id, LOCALE_ID);
}

#[test]
fn 실제_app_rail_tooltip은_공통_채널로_400ms_지연과_focus로_열고_다줄_아이콘_외형과_toast_아래_층을_지킨다()
 {
    let mut fixture = Fixture {
        directory: std::env::temp_dir()
            .join(format!("taide-native-shell-tooltip-{}", ProjectId::new())),
        application: None,
    };
    let data = fixture.directory.join("data");
    std::fs::create_dir_all(&data).unwrap();
    let root = fixture.directory.join("alpha-gone");
    let project = ProjectId::new();
    let state = isolated_state(data);
    insert_project(&state, &project, &root, "alpha", true);
    {
        let mut session = state.session.write();
        let mut entry = project_ref(&project, &root, "alpha");
        entry.root_missing = true;
        session.projects = vec![entry];
        session.active_project = Some(project.clone());
    }
    let context = launch(&mut fixture, state);
    let application = fixture.application.as_mut().unwrap();
    let mut clock = Clock(0.0);
    let rail = egui::Rect::from_min_max(
        egui::Pos2::ZERO,
        egui::pos2(taide_native_ui::shell::PROJECT_RAIL_WIDTH, FRAME_SIZE.y),
    );
    let output = clock.until(application, &context, "rail", |_, output| {
        labeled(output, "alpha", rail).is_some()
    });
    let (button_node, button) = labeled(&output, "alpha", rail).unwrap();
    application
        .toasts
        .warning(TOAST_TEXT.into(), Instant::now());
    clock.until(application, &context, "toast", |_, output| {
        has_text(output, TOAST_TEXT)
    });
    let warning = label(application, "app.recentProjectRootMissing");
    let root_text = root.to_str().unwrap().to_owned();
    let expected_label = format!("alpha\n{warning}\n{root_text}");
    let tooltip = |output: &egui::FullOutput| {
        nodes(output, egui::accesskit::Role::Tooltip)
            .into_iter()
            .find_map(|(_, node)| {
                (node.label() == Some(expected_label.as_str())).then(|| rect_of(node))
            })
            .flatten()
    };

    clock.frame(
        application,
        &context,
        vec![egui::Event::PointerMoved(button.center())],
    );
    let start = clock.0;
    clock.0 = start + BEFORE_DELAY_SECONDS;
    let output = clock.frame(application, &context, Vec::new());
    assert!(tooltip(&output).is_none(), "the tooltip waits 400ms");
    clock.0 = start + AFTER_DELAY_SECONDS;
    let output = clock.frame(application, &context, Vec::new());
    assert!(tooltip(&output).is_some(), "the tooltip opens after 400ms");
    clock.0 += MOTION_SETTLE_SECONDS;
    let output = clock.frame(application, &context, Vec::new());
    let bounds = tooltip(&output).expect("the tooltip stays open");
    assert!(bounds.left() >= button.right(), "side right: {bounds:?}");
    let theme = &application.settings_state.resolved_theme;
    let color = |key| presentation::color(theme, key).unwrap();
    assert!(output.shapes.iter().any(|clipped| matches!(&clipped.shape,
        egui::Shape::Rect(rect) if rect.fill == color("tooltip.background")
            && rect.stroke.color == color("tooltip.border")
            && rect.rect.contains_rect(bounds.shrink(1.0)))));
    let foreground = color("app.foreground");
    let (warning_index, warning_text) = text_shapes(&output, &warning)
        .find(|(_, shape)| bounds.contains_rect(text_rect(shape)))
        .expect("the warning row");
    let (_, root_line) = text_shapes(&output, &root_text)
        .find(|(_, shape)| bounds.contains_rect(text_rect(shape)))
        .expect("the root row");
    for (text, expected) in [
        (warning_text, foreground),
        (root_line, foreground.gamma_multiply(SECONDARY_OPACITY)),
    ] {
        let format = &text.galley.job.sections[0].format;
        assert_eq!(format.font_id.size, TOOLTIP_FONT_SIZE);
        assert_eq!(format.color, expected);
    }
    let warning_rect = text_rect(warning_text);
    assert!(text_rect(root_line).top() >= warning_rect.bottom());
    assert!(
        output.shapes.iter().any(|clipped| matches!(&clipped.shape,
        egui::Shape::Mesh(mesh) if {
            let icon = mesh.calc_bounds();
            icon.size() == egui::vec2(TOOLTIP_ICON_SIDE, TOOLTIP_ICON_SIDE)
                && icon.right() < warning_rect.left()
                && bounds.contains_rect(icon)
        })),
        "the warning row leads with its 12px glyph"
    );
    let (toast_index, _) = text_shapes(&output, TOAST_TEXT).next().unwrap();
    assert!(
        toast_index > warning_index,
        "the toast layer paints over the tooltip"
    );

    clock.frame(application, &context, vec![egui::Event::PointerMoved(AWAY)]);
    clock.0 += MOTION_SETTLE_SECONDS;
    let output = clock.frame(application, &context, Vec::new());
    assert!(tooltip(&output).is_none());
    clock.frame(
        application,
        &context,
        vec![egui::Event::AccessKitActionRequest(
            egui::accesskit::ActionRequest {
                action: egui::accesskit::Action::Focus,
                target_tree: egui::accesskit::TreeId::ROOT,
                target_node: button_node,
                data: None,
            },
        )],
    );
    let output = clock.frame(application, &context, Vec::new());
    assert!(
        tooltip(&output).is_some(),
        "keyboard focus opens it without the delay"
    );
}

/// Synthetic data whose chosen theme file holds `theme_json` and whose chosen language pack is
/// broken, so the launch's theme and locale loads go through the startup fallback.
pub(super) fn broken_presentation_state(data: PathBuf, theme_json: &str) -> AppState {
    let state = isolated_state(data);
    let theme_file = state.paths.themes_dir().join(format!("{THEME_ID}.json"));
    let locale_file = state.paths.locales_dir().join(format!("{LOCALE_ID}.json"));
    for (file, contents) in [(&theme_file, theme_json), (&locale_file, BROKEN_JSON)] {
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        std::fs::write(file, contents).unwrap();
    }
    {
        let mut settings = state.settings.write();
        settings.follow_system_theme = false;
        settings.theme_id = THEME_ID.into();
        settings.language = LOCALE_ID.into();
        std::fs::write(
            state.paths.settings_file(),
            serde_json::to_vec(&*settings).unwrap(),
        )
        .unwrap();
    }
    state
}

pub(super) const UNPAINTABLE_THEME_JSON: &str = r##"{"version":1,"id":"synthetic-broken-theme","name":"Synthetic","type":"dark","extends":"vscode-dark-modern","colors":{"editor.background":"not-a-color"}}"##;

fn shell_background_painted(output: &egui::FullOutput, background: egui::Color32) -> bool {
    output
        .shapes
        .iter()
        .any(|clipped| matches!(&clipped.shape, egui::Shape::Rect(rect) if rect.fill == background))
}

#[test]
fn 실제_app은_시작_때_테마와_로케일_로드가_실패해도_번들_기본값으로_띄우고_배너를_보인다() {
    let mut fixture = Fixture {
        directory: std::env::temp_dir()
            .join(format!("taide-native-startup-banner-{}", ProjectId::new())),
        application: None,
    };
    let data = fixture.directory.join("data");
    std::fs::create_dir_all(&data).unwrap();
    let state = broken_presentation_state(data, BROKEN_JSON);
    let context = launch(&mut fixture, state.clone());
    let application = fixture.application.as_mut().unwrap();
    let bundled_locale = taide_runtime::locale_actions::locale_get(&state, "en".into()).unwrap();
    assert_eq!(application.locale.id, bundled_locale.id);
    assert_eq!(
        application.settings_state.resolved_theme.id,
        taide_model::settings::DEFAULT_THEME_ID
    );
    let bundled_background = egui::Color32::from_rgb(0x1e, 0x1e, 0x2e);
    assert_eq!(application.shell.colors.background, bundled_background);
    let mut clock = Clock(0.0);
    let output = clock.frame(application, &context, Vec::new());
    let theme_message = presentation::message(&bundled_locale, "theme.loadFailed", &[]);
    let locale_message = crate::status_error_banner::LOCALE_MESSAGE;
    let (_, locale_text) = text_shapes(&output, locale_message).next().unwrap();
    let (_, theme_text) = text_shapes(&output, &theme_message).next().unwrap();
    assert!(text_rect(locale_text).bottom() <= BANNER_STACK_OFFSET);
    assert!(text_rect(theme_text).top() >= BANNER_STACK_OFFSET);
    assert!(shell_background_painted(&output, bundled_background));

    let theme_file = state.paths.themes_dir().join(format!("{THEME_ID}.json"));
    std::fs::write(&theme_file, THEME_JSON).unwrap();
    let user_theme = taide_runtime::theme_actions::theme_get(&state, THEME_ID.into()).unwrap();
    let user_background = presentation::color(&user_theme, "app.background").unwrap();
    assert_ne!(user_background, bundled_background);
    let retry = label(application, "common.retry");
    let retries = nodes(&output, egui::accesskit::Role::Button)
        .into_iter()
        .filter(|(_, node)| node.label() == Some(retry.as_str()))
        .filter_map(|(_, node)| rect_of(node))
        .collect::<Vec<_>>();
    assert_eq!(retries.len(), 2, "{retries:?}");
    let theme_retry = retries
        .iter()
        .find(|rect| rect.top() >= BANNER_STACK_OFFSET)
        .unwrap()
        .center();
    clock.click(application, &context, theme_retry);
    let output = clock.until(application, &context, "theme retried", |_, output| {
        !has_text(output, &theme_message)
    });
    assert!(has_text(&output, locale_message));
    assert_eq!(application.settings_state.resolved_theme.id, THEME_ID);
    assert_eq!(application.shell.colors.background, user_background);
    assert!(shell_background_painted(&output, user_background));
}

#[test]
fn 실제_app은_시작_때_사용자_테마를_그릴_수_없으면_번들_테마로_띄우고_테마_배너를_보인다() {
    let mut fixture = Fixture {
        directory: std::env::temp_dir().join(format!(
            "taide-native-startup-unpaintable-{}",
            ProjectId::new()
        )),
        application: None,
    };
    let data = fixture.directory.join("data");
    std::fs::create_dir_all(&data).unwrap();
    let state = broken_presentation_state(data, UNPAINTABLE_THEME_JSON);
    taide_runtime::theme_actions::theme_get(&state, THEME_ID.into()).unwrap();
    let context = launch(&mut fixture, state);
    let application = fixture.application.as_mut().unwrap();
    assert_eq!(
        application.settings_state.resolved_theme.id,
        taide_model::settings::DEFAULT_THEME_ID
    );
    assert_eq!(
        application.settings_state.presentation_failures,
        crate::status_error_banner::Failures {
            theme: true,
            locale: true,
        }
    );
    let output = Clock(0.0).frame(application, &context, Vec::new());
    assert!(has_text(&output, &label(application, "theme.loadFailed")));
}

const ORIGINAL_SWITCH_ROW_PX: f32 = 36.0;
const ORIGINAL_FILES_HEADER_PX: f32 = 32.0;
const CSS_BORDER_WIDTH: f32 = 1.0;
const RETINA_PIXELS_PER_POINT: f32 = 2.0;

fn panel_body_top(
    output: &egui::FullOutput,
    column: egui::Rect,
    fill: egui::Color32,
) -> Option<f32> {
    output
        .shapes
        .iter()
        .filter_map(|clipped| match &clipped.shape {
            egui::Shape::Rect(rect)
                if rect.fill == fill
                    && rect.rect.left() == column.left()
                    && rect.rect.right() == column.right()
                    && rect.rect.top() > column.top() =>
            {
                Some(rect.rect.top())
            }
            _ => None,
        })
        .min_by(f32::total_cmp)
}

#[test]
fn 실제_app_사이드바_보기_전환_줄은_원본_h_9_border_b처럼_파일_검색_git_본문을_바로_아래에_두고_하단선을_줄_안_마지막_1px에_그린다()
 {
    let mut fixture = Fixture {
        directory: std::env::temp_dir()
            .join(format!("taide-native-sidebar-switch-{}", ProjectId::new())),
        application: None,
    };
    let data = fixture.directory.join("data");
    let root = fixture.directory.join("alpha");
    for directory in [&data, &root] {
        std::fs::create_dir_all(directory).unwrap();
    }
    std::fs::write(root.join(ALPHA_FILE), "").unwrap();
    let (project, slot) = (ProjectId::new(), ShellSlotId::new());
    let state = isolated_state(data);
    insert_project(&state, &project, &root, "alpha", false);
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
    let application = fixture.application.as_mut().unwrap();
    let mut clock = Clock(0.0);
    let output = clock.until(application, &context, "tree", |_, output| {
        has_text(output, ALPHA_FILE)
    });
    let theme = &application.settings_state.resolved_theme;
    let tab_border = presentation::color(theme, "tabBar.tabBorder").unwrap();
    let panel = presentation::color(theme, "panel.background").unwrap();
    let switcher = label(application, "explorer.sidebarSwitchLabel");
    let (_, switch, _) = node(
        &output,
        egui::accesskit::Role::TabList,
        &switcher,
        egui::Rect::EVERYTHING,
    )
    .expect("the view switcher");
    let mut failures = Vec::new();
    if switch.height() != ORIGINAL_SWITCH_ROW_PX {
        failures.push(format!("switch {switch:?} is not h-9"));
    }
    let lines = output
        .shapes
        .iter()
        .filter_map(|clipped| match &clipped.shape {
            egui::Shape::LineSegment { points, stroke }
                if points[0].y == points[1].y
                    && stroke.color == tab_border
                    && points[0].x.min(points[1].x) == switch.left()
                    && (points[0].y - switch.bottom()).abs() <= CSS_BORDER_WIDTH =>
            {
                Some((points[0].y, *stroke))
            }
            _ => None,
        })
        .collect::<Vec<_>>();
    let [(y, stroke)] = lines.as_slice() else {
        panic!("one switch bottom line in tabBar.tabBorder: {lines:?}, {failures:#?}")
    };
    let inside = egui::Rangef::new(switch.bottom() - CSS_BORDER_WIDTH, switch.bottom());
    for pixels_per_point in [1.0, RETINA_PIXELS_PER_POINT] {
        let mut center = *y;
        stroke.round_center_to_pixel(pixels_per_point, &mut center);
        let rows = egui::Rangef::new(center - stroke.width / 2.0, center + stroke.width / 2.0);
        if rows != inside {
            failures.push(format!("ppp={pixels_per_point}: switch line rows {rows:?}"));
        }
    }
    let new_file = label(application, "explorer.newFile");
    let (_, toolbar) =
        labeled(&output, &new_file, egui::Rect::EVERYTHING).expect("the files header toolbar");
    let header_top = toolbar.center().y - (ORIGINAL_FILES_HEADER_PX - CSS_BORDER_WIDTH) / 2.0;
    if header_top != switch.bottom() {
        failures.push(format!(
            "files header top {header_top} instead of the switch bottom {}",
            switch.bottom()
        ));
    }
    let column =
        egui::Rect::from_min_max(switch.left_top(), egui::pos2(switch.right(), FRAME_SIZE.y));
    for (key, shown) in [
        ("search.title", "search.liveSearchHint"),
        ("git.title", "git.notARepository"),
    ] {
        let name = label(application, key);
        let output = clock.frame(application, &context, Vec::new());
        let (_, tab, _) = node(&output, egui::accesskit::Role::Tab, &name, switch)
            .unwrap_or_else(|| panic!("{key}"));
        clock.click(application, &context, tab.center());
        let shown = label(application, shown);
        let output = clock.until(application, &context, key, |_, output| {
            has_text(output, &shown)
        });
        let top = panel_body_top(&output, column, panel);
        if top != Some(switch.bottom()) {
            failures.push(format!(
                "{key}: panel body top {top:?} instead of the switch bottom {}",
                switch.bottom()
            ));
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}
