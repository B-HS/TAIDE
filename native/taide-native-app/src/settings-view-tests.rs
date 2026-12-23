use super::*;
use crate::host::{HostBridge, HostCommand, HostReply};
use crate::theme_edit::Command;
use std::{sync::Arc, time::Duration};
use taide_model::{layout::Tab, paths::AppPaths};
use taide_runtime::TaskSupervisor;

struct NoopEventSink;

impl taide_runtime::EventSink for NoopEventSink {
    fn publish(&self, _: taide_model::app_event::AppEvent) {}
}

const SCREEN: [f32; 2] = [1000.0, 900.0];
const DEADLINE: Duration = Duration::from_secs(5);

#[test]
fn native_settings_catalog는_소유자와_mount_독립결과를_보존한다() {
    let context = egui::Context::default();
    let directory =
        std::env::temp_dir().join(format!("taide-native-settings-view-{}", ProjectId::new()));
    std::fs::create_dir_all(&directory).unwrap();
    let state = AppState::new(AppPaths::new(directory.clone()));
    let owner = Owner {
        project: ProjectId::new(),
        pane: PaneId::new(),
        tab: TabId::new(),
    };
    let mut layout = taide_layout::service::default_layout();
    layout.root = PaneNode::Leaf {
        id: owner.pane.clone(),
        tabs: vec![Tab {
            id: owner.tab.clone(),
            kind: TabKind::Settings,
            title: "Settings".into(),
            pinned: false,
            preview: false,
            dirty: false,
            view_state: None,
        }],
        active: Some(owner.tab.clone()),
    };
    layout.focused_pane = owner.pane.clone();
    state
        .layouts
        .write()
        .insert(owner.project.clone(), layout.clone());
    assert!(owner.is_active(&state));
    let mut wrong = owner.clone();
    wrong.project = ProjectId::new();
    assert!(!wrong.is_active(&state));
    let settings = Settings::default();
    let locale = locale(&state, "en");
    let appearance = Appearance::new(
        &taide_runtime::theme_actions::theme_get(&state, "taide-dark".into()).unwrap(),
    )
    .unwrap();
    let mut views = Views::default();
    let request = frame(
        &mut views,
        &context,
        &owner,
        &settings,
        &locale,
        &appearance,
        (Vec::new(), 0.0),
    )
    .0
    .load
    .unwrap();
    assert!(
        frame(
            &mut views,
            &context,
            &owner,
            &settings,
            &locale,
            &appearance,
            (Vec::new(), 0.1),
        )
        .0
        .load
        .is_none()
    );
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .unwrap();
    let tasks = TaskSupervisor::new(runtime.handle().clone());
    let services =
        crate::bootstrap::services(state.clone(), tasks.clone(), Arc::new(NoopEventSink));
    let ready = Arc::new(tokio::sync::Notify::new());
    let signal = ready.clone();
    let mut bridge = HostBridge::connect_with_clipboard_ports(
        services,
        Arc::new(move || signal.notify_one()),
        Arc::new(|_| panic!("unexpected clipboard write")),
        Arc::new(|| panic!("unexpected clipboard read")),
        None,
    )
    .unwrap();
    runtime.block_on(async {
        bridge
            .submit(HostCommand::Settings(
                crate::domains::settings::Command::ReadSettingsCatalog(request.clone()),
            ))
            .unwrap();
        let reply = tokio::time::timeout(DEADLINE, async {
            loop {
                if let Some(reply) = bridge.poll() {
                    break reply;
                }
                ready.notified().await;
            }
        })
        .await
        .unwrap();
        let HostReply::Settings(crate::domains::settings::Reply::SettingsCatalog {
            request: completed,
            result,
        }) = reply
        else {
            panic!("unexpected reply");
        };
        assert_eq!(completed, request);
        let catalog = result.unwrap();
        assert!(
            catalog
                .themes
                .as_ref()
                .unwrap()
                .iter()
                .any(|theme| theme.id == "taide-dark")
        );
        assert!(
            catalog
                .locales
                .as_ref()
                .unwrap()
                .iter()
                .any(|locale| locale.id == "en")
        );
        assert!(views.accept(&completed, Ok(catalog)));
        assert!(!views.accept(&completed, Err(AppError::Internal("duplicate".into()))));
        views.begin_frame();
        views.finish_frame();
        let next = frame(
            &mut views,
            &context,
            &owner,
            &settings,
            &locale,
            &appearance,
            (Vec::new(), 0.2),
        )
        .0
        .load
        .unwrap();
        assert_ne!(next.mount(), completed.mount());
        assert!(!views.accept(&completed, Ok(Catalog::load(&state))));
        assert!(views.inspection().get(&owner).unwrap().pending.as_ref() == Some(&next));
        assert!(views.accept(
            &next,
            Ok(Catalog {
                themes: Err(AppError::Io("theme failure".into())),
                locales: Ok(vec![LocaleSummary {
                    id: "en".into(),
                    name: "English".into(),
                    builtin: true
                }])
            })
        ));
        let catalog = views
            .inspection()
            .get(&owner)
            .unwrap()
            .catalog
            .as_ref()
            .unwrap();
        assert!(catalog.themes.is_err() && catalog.locales.is_ok());
        assert!(
            frame(
                &mut views,
                &context,
                &owner,
                &settings,
                &locale,
                &appearance,
                (Vec::new(), 0.3),
            )
            .0
            .load
            .is_none()
        );
        state.layouts.write().remove(&owner.project);
        assert!(!next.is_active(&state));
        assert!(next.load(&state).is_err());
        views.clear();
        assert!(!views.accept(&next, Ok(Catalog::load(&state))));
        bridge.disconnect();
        tasks.shutdown().await;
    });
    std::fs::remove_dir_all(directory).unwrap();
}

#[test]
fn native_settings_view는_테마입력과_목차_scroll_번역을_연결한다() {
    let context = egui::Context::default();
    let state = AppState::new(AppPaths::new(
        std::env::temp_dir().join(format!("taide-settings-headless-{}", ProjectId::new())),
    ));
    let owner = Owner {
        project: ProjectId::new(),
        pane: PaneId::new(),
        tab: TabId::new(),
    };
    let settings = Settings::default();
    let english = locale(&state, "en");
    let theme = taide_runtime::theme_actions::theme_get(&state, "taide-dark".into()).unwrap();
    let appearance = Appearance::new(&theme).unwrap();
    let mut views = Views::default();
    let request = frame(
        &mut views,
        &context,
        &owner,
        &settings,
        &english,
        &appearance,
        (Vec::new(), 0.0),
    )
    .0
    .load
    .unwrap();
    let themes = vec![
        ThemeSummary {
            id: "taide-dark".into(),
            name: "Dark synthetic".into(),
            theme_type: ThemeType::Dark,
            builtin: true,
        },
        ThemeSummary {
            id: "taide-light".into(),
            name: "Light synthetic".into(),
            theme_type: ThemeType::Light,
            builtin: true,
        },
    ];
    assert!(views.accept(
        &request,
        Ok(Catalog {
            themes: Ok(themes),
            locales: Ok(vec![LocaleSummary {
                id: "en".into(),
                name: "English".into(),
                builtin: true
            }])
        })
    ));
    let (header, drawing) = frame(
        &mut views,
        &context,
        &owner,
        &settings,
        &english,
        &appearance,
        (Vec::new(), 0.1),
    );
    let header_rect = header
        .traces
        .iter()
        .find(|trace| trace.field == "open-settings-file")
        .unwrap()
        .rect;
    assert_eq!(header_rect.height(), SETTINGS_FILE_HEIGHT);
    assert!(!header.open_settings_file);
    assert!(
        frame(
            &mut views,
            &context,
            &owner,
            &settings,
            &english,
            &appearance,
            (click(header_rect.center()), 0.15),
        )
        .0
        .open_settings_file
    );
    let theme_rect = text_rect(&drawing, "Light synthetic", false);
    let output = frame(
        &mut views,
        &context,
        &owner,
        &settings,
        &english,
        &appearance,
        (click(theme_rect.center()), 0.2),
    )
    .0;
    assert!(
        output
            .changes
            .iter()
            .any(|change| matches!(change, Change::Theme(id) if id == "taide-light"))
    );
    let nav = text_rect(
        &drawing,
        &message(&english, "settings.interface", &[]),
        true,
    );
    frame(
        &mut views,
        &context,
        &owner,
        &settings,
        &english,
        &appearance,
        (click(nav.center()), 0.3),
    );
    assert_eq!(
        views.inspection().get(&owner).unwrap().active,
        Section::Interface
    );
    let (_, drawing) = frame(
        &mut views,
        &context,
        &owner,
        &settings,
        &english,
        &appearance,
        (Vec::new(), 1.0),
    );
    let resizer = text_rect(
        &drawing,
        &message(&english, "settings.resizerThickness", &[]),
        false,
    );
    assert!(resizer.top() >= 0.0 && resizer.bottom() < SCREEN[1]);
    let field = text_rect(
        &drawing,
        &message(&english, "settings.showSystemUsage", &[]),
        false,
    );
    let output = frame(
        &mut views,
        &context,
        &owner,
        &settings,
        &english,
        &appearance,
        (click(field.center()), 1.1),
    )
    .0;
    assert_eq!(output.changes.iter().filter(|change| matches!(change, Change::Switch(Switch::ShowSystemUsage, value) if *value != settings.show_system_usage)).count(), 1);
    let korean = locale(&state, "ko");
    let light = Appearance::new(
        &taide_runtime::theme_actions::theme_get(&state, "taide-light".into()).unwrap(),
    )
    .unwrap();
    let (_, drawing) = frame(
        &mut views,
        &context,
        &owner,
        &settings,
        &korean,
        &light,
        (Vec::new(), 1.2),
    );
    text_rect(&drawing, &message(&korean, "settings.interface", &[]), true);
    assert_eq!(
        views.inspection().get(&owner).unwrap().active,
        Section::Interface
    );
    assert_eq!(
        views.inspection().get(&owner).unwrap().mount,
        request.mount()
    );
    assert_ne!(
        appearance.inspection_background(),
        light.inspection_background()
    );
}

fn locale(state: &AppState, language: &str) -> ResolvedLocale {
    locale_actions::locale_get(state, language.into()).unwrap()
}

#[test]
fn native_settings_palette는_모든_builtin_테마에서_해석된다() {
    let state = AppState::new(AppPaths::new(
        std::env::temp_dir().join(format!("taide-settings-palette-{}", ProjectId::new())),
    ));
    let themes = theme_actions::theme_list(&state).unwrap();
    let mut count = 0;
    for theme in themes.into_iter().filter(|theme| theme.builtin) {
        let resolved = theme_actions::theme_get(&state, theme.id.clone()).unwrap();
        Appearance::new(&resolved).unwrap_or_else(|error| panic!("{}: {error}", theme.id));
        count += 1;
    }
    assert!(count > 1);
}

#[test]
fn native_settings_language_keyboard는_arrow_down_재열기를_보존한다() {
    let context = egui::Context::default();
    let state = AppState::new(AppPaths::new(
        std::env::temp_dir().join(format!("taide-settings-input-{}", ProjectId::new())),
    ));
    let owner = Owner {
        project: ProjectId::new(),
        pane: PaneId::new(),
        tab: TabId::new(),
    };
    let settings = Settings {
        language: "missing-synthetic".into(),
        ..Default::default()
    };
    let locale = locale(&state, "en");
    let appearance = Appearance::new(
        &taide_runtime::theme_actions::theme_get(&state, "taide-dark".into()).unwrap(),
    )
    .unwrap();
    let mut views = Views::default();
    let request = frame(
        &mut views,
        &context,
        &owner,
        &settings,
        &locale,
        &appearance,
        (Vec::new(), 0.0),
    )
    .0
    .load
    .unwrap();
    views.accept(
        &request,
        Ok(Catalog {
            themes: Ok(Vec::new()),
            locales: Ok(vec![LocaleSummary {
                id: "en".into(),
                name: "English".into(),
                builtin: true,
            }]),
        }),
    );
    let (_, drawing) = frame(
        &mut views,
        &context,
        &owner,
        &settings,
        &locale,
        &appearance,
        (Vec::new(), 0.1),
    );
    let language = text_rect(&drawing, &message(&locale, "settings.language", &[]), true);
    frame(
        &mut views,
        &context,
        &owner,
        &settings,
        &locale,
        &appearance,
        (click(language.center()), 0.2),
    );
    frame(
        &mut views,
        &context,
        &owner,
        &settings,
        &locale,
        &appearance,
        (Vec::new(), 1.0),
    );
    let (_, drawing) = frame(
        &mut views,
        &context,
        &owner,
        &settings,
        &locale,
        &appearance,
        (Vec::new(), 1.05),
    );
    let trigger = text_rect(
        &drawing,
        &message(&locale, "settings.systemLanguage", &[]),
        false,
    )
    .center();
    frame(
        &mut views,
        &context,
        &owner,
        &settings,
        &locale,
        &appearance,
        (click(trigger), 1.1),
    );
    assert!(views.inspection()[&owner].language.is_open());
    frame(
        &mut views,
        &context,
        &owner,
        &settings,
        &locale,
        &appearance,
        (click(trigger), 1.5),
    );
    assert!(!views.inspection()[&owner].language.is_open());
    let previous_focus = context.memory(|memory| memory.focused());
    let (output, _) = frame(
        &mut views,
        &context,
        &owner,
        &settings,
        &locale,
        &appearance,
        (key(egui::Key::ArrowDown), 1.6),
    );
    assert!(
        views.inspection()[&owner].language.is_open(),
        "before={previous_focus:?}, now={:?}, traces={:?}, keys={:?}",
        context.memory(|memory| memory.focused()),
        output.traces,
        context.input(|input| input.events.clone())
    );
    assert_eq!(views.inspection()[&owner].language.cursor(), 0);
    frame(
        &mut views,
        &context,
        &owner,
        &settings,
        &locale,
        &appearance,
        (key(egui::Key::ArrowDown), 1.7),
    );
    let output = frame(
        &mut views,
        &context,
        &owner,
        &settings,
        &locale,
        &appearance,
        (key(egui::Key::Enter), 1.8),
    )
    .0;
    assert!(
        output
            .changes
            .iter()
            .any(|change| matches!(change, Change::Language(id) if id == "en"))
    );
    assert!(!views.inspection()[&owner].language.is_open());
}

#[test]
fn native_settings_numeric_position는_저장변경과_blur를_연결한다() {
    let context = egui::Context::default();
    let state = AppState::new(AppPaths::new(
        std::env::temp_dir().join(format!("taide-settings-number-{}", ProjectId::new())),
    ));
    let owner = Owner {
        project: ProjectId::new(),
        pane: PaneId::new(),
        tab: TabId::new(),
    };
    let settings = Settings::default();
    let locale = locale(&state, "en");
    let appearance = Appearance::new(
        &taide_runtime::theme_actions::theme_get(&state, "taide-dark".into()).unwrap(),
    )
    .unwrap();
    let mut views = Views::default();
    let request = frame(
        &mut views,
        &context,
        &owner,
        &settings,
        &locale,
        &appearance,
        (Vec::new(), 0.0),
    )
    .0
    .load
    .unwrap();
    views.accept(
        &request,
        Ok(Catalog {
            themes: Ok(Vec::new()),
            locales: Ok(Vec::new()),
        }),
    );
    let (_, drawing) = frame(
        &mut views,
        &context,
        &owner,
        &settings,
        &locale,
        &appearance,
        (Vec::new(), 2.0),
    );
    let interface = text_rect(&drawing, &message(&locale, "settings.interface", &[]), true);
    frame(
        &mut views,
        &context,
        &owner,
        &settings,
        &locale,
        &appearance,
        (click(interface.center()), 2.1),
    );
    views.inspection_mut().get_mut(&owner).unwrap().resizer.text = "999".into();
    frame(
        &mut views,
        &context,
        &owner,
        &settings,
        &locale,
        &appearance,
        (Vec::new(), 3.0),
    );
    let (_, drawing) = frame(
        &mut views,
        &context,
        &owner,
        &settings,
        &locale,
        &appearance,
        (Vec::new(), 3.05),
    );
    let number = text_rect(&drawing, "999", false);
    let (number_output, drawing) = frame(
        &mut views,
        &context,
        &owner,
        &settings,
        &locale,
        &appearance,
        (click(number.center()), 3.1),
    );
    let number_traces = number_output.traces;
    let mut shapes = drawing
        .shapes
        .iter()
        .map(|shape| &shape.shape)
        .collect::<Vec<_>>();
    let mut positions = Vec::new();
    while let Some(shape) = shapes.pop() {
        match shape {
            egui::Shape::Vec(children) => shapes.extend(children),
            egui::Shape::Rect(rect)
                if rect.rect.height() == POSITION_HEIGHT && rect.rect.width() < POSITION_WIDTH =>
            {
                positions.push(rect.rect)
            }
            _ => (),
        }
    }
    assert_eq!(positions.len(), Position::ALL.len());
    positions.sort_by(|a, b| {
        a.top()
            .total_cmp(&b.top())
            .then(a.left().total_cmp(&b.left()))
    });
    let output = frame(
        &mut views,
        &context,
        &owner,
        &settings,
        &locale,
        &appearance,
        (click(positions.last().unwrap().center()), 3.2),
    )
    .0;
    assert!(output.changes.iter().any(
        |change| matches!(change, Change::Position(position) if position.value() == "bottom-right")
    ), "target={:?}, changes={:?}, focus={:?}", positions.last(), output.changes, context.memory(|memory| memory.focused()));
    assert!(
        output
            .changes
            .iter()
            .any(|change| matches!(change, Change::Numeric(Numeric::ResizerThickness, 8))),
        "number={number:?}, before={number_traces:?}, after={:?}, draft={:?}, changes={:?}",
        output.traces,
        views.inspection()[&owner].resizer.text,
        output.changes
    );
    assert_eq!(
        views.inspection()[&owner].resizer.text,
        settings.resizer_thickness.to_string()
    );
}

#[test]
fn native_settings_open_host는_선택pane와_중복_aux_거절을_보존한다() {
    let directory = std::env::temp_dir().join(format!("taide-settings-open-{}", ProjectId::new()));
    std::fs::create_dir_all(&directory).unwrap();
    let state = AppState::new(AppPaths::new(directory.clone()));
    let project = ProjectId::new();
    let mut layout = taide_layout::service::default_layout();
    let pane = layout.focused_pane.clone();
    let aux_pane = PaneId::new();
    layout
        .auxiliary_windows
        .push(taide_model::layout::AuxWindowLayout {
            slot: 1,
            root: PaneNode::Leaf {
                id: aux_pane.clone(),
                tabs: Vec::new(),
                active: None,
            },
            focused_pane: aux_pane.clone(),
        });
    state.layouts.write().insert(project.clone(), layout);
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .unwrap();
    let tasks = TaskSupervisor::new(runtime.handle().clone());
    let services =
        crate::bootstrap::services(state.clone(), tasks.clone(), Arc::new(NoopEventSink));
    let ready = Arc::new(tokio::sync::Notify::new());
    let signal = ready.clone();
    let mut bridge = HostBridge::connect_with_clipboard_ports(
        services,
        Arc::new(move || signal.notify_one()),
        Arc::new(|_| panic!("clipboard write")),
        Arc::new(|| panic!("clipboard read")),
        None,
    )
    .unwrap();
    runtime.block_on(async {
        for target in [&pane, &pane, &aux_pane] {
            bridge
                .submit(HostCommand::Settings(
                    crate::domains::settings::Command::OpenSettings {
                        project: project.clone(),
                        pane: target.clone(),
                        title: "Synthetic settings".into(),
                    },
                ))
                .unwrap();
            tokio::time::timeout(DEADLINE, ready.notified())
                .await
                .unwrap();
            assert!(bridge.poll().is_none());
        }
        let opened = state.layouts.read()[&project].clone();
        for root in taide_layout::service::all_roots(&opened) {
            let settings = crate::tabs::tabs_in(root)
                .into_iter()
                .filter(|tab| matches!(tab.kind, TabKind::Settings))
                .collect::<Vec<_>>();
            assert_eq!(settings.len(), 1);
            assert!(!settings[0].preview && !settings[0].dirty);
        }
        bridge
            .submit(HostCommand::Settings(
                crate::domains::settings::Command::OpenSettings {
                    project: project.clone(),
                    pane: PaneId::new(),
                    title: "Invalid pane".into(),
                },
            ))
            .unwrap();
        tokio::time::timeout(DEADLINE, ready.notified())
            .await
            .unwrap();
        assert!(matches!(bridge.poll(), Some(HostReply::Failed(_))));
        assert_eq!(state.layouts.read()[&project], opened);
        bridge.disconnect();
        tasks.shutdown().await;
    });
    std::fs::remove_dir_all(directory).unwrap();
}

#[test]
fn native_settings_theme는_실제_create_host와_목록갱신_닫힘을_연결한다() {
    let directory =
        std::env::temp_dir().join(format!("taide-native-settings-theme-{}", ProjectId::new()));
    std::fs::create_dir_all(&directory).unwrap();
    let state = AppState::new(AppPaths::new(directory.clone()));
    let owner = Owner {
        project: ProjectId::new(),
        pane: PaneId::new(),
        tab: TabId::new(),
    };
    let mut layout = taide_layout::service::default_layout();
    layout.root = PaneNode::Leaf {
        id: owner.pane.clone(),
        tabs: vec![Tab {
            id: owner.tab.clone(),
            kind: TabKind::Settings,
            title: "Settings".into(),
            pinned: false,
            preview: false,
            dirty: false,
            view_state: None,
        }],
        active: Some(owner.tab.clone()),
    };
    layout.focused_pane = owner.pane.clone();
    state.layouts.write().insert(owner.project.clone(), layout);
    let context = egui::Context::default();
    let settings = Settings::default();
    let locale = locale(&state, "en");
    let appearance =
        Appearance::new(&theme_actions::theme_get(&state, "taide-dark".into()).unwrap()).unwrap();
    let mut views = Views::default();
    let stale = frame(
        &mut views,
        &context,
        &owner,
        &settings,
        &locale,
        &appearance,
        (Vec::new(), 0.0),
    )
    .0
    .load
    .unwrap();
    views.observe_theme_revision(1);
    let request = frame(
        &mut views,
        &context,
        &owner,
        &settings,
        &locale,
        &appearance,
        (Vec::new(), 0.1),
    )
    .0
    .load
    .unwrap();
    assert_ne!(stale, request);
    assert!(!views.accept(&stale, Ok(Catalog::load(&state))));
    let mut catalog = Catalog::load(&state);
    catalog
        .themes
        .as_mut()
        .unwrap()
        .retain(|theme| matches!(theme.id.as_str(), "taide-dark" | "taide-light"));
    assert!(views.accept(&request, Ok(catalog)));
    let first = frame(
        &mut views,
        &context,
        &owner,
        &settings,
        &locale,
        &appearance,
        (Vec::new(), 0.2),
    )
    .0;
    let create = first
        .traces
        .iter()
        .find(|trace| trace.field == "create-theme")
        .unwrap()
        .rect;
    let clicked = frame(
        &mut views,
        &context,
        &owner,
        &settings,
        &locale,
        &appearance,
        (click(create.center()), 0.3),
    )
    .0;
    assert!(clicked.error.is_none());
    assert!(clicked.changes.is_empty());
    assert!(views.inspection()[&owner].editor.is_some());
    let command = frame(
        &mut views,
        &context,
        &owner,
        &settings,
        &locale,
        &appearance,
        (Vec::new(), 0.4),
    )
    .0
    .themes
    .pop()
    .unwrap();
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .unwrap();
    let tasks = TaskSupervisor::new(runtime.handle().clone());
    let services =
        crate::bootstrap::services(state.clone(), tasks.clone(), Arc::new(NoopEventSink));
    let ready = Arc::new(tokio::sync::Notify::new());
    let wake = ready.clone();
    let mut bridge = HostBridge::connect_with_clipboard_ports(
        services,
        Arc::new(move || wake.notify_one()),
        Arc::new(|_| panic!("clipboard write")),
        Arc::new(|| panic!("clipboard read")),
        None,
    )
    .unwrap();
    runtime.block_on(async {
        bridge
            .submit(HostCommand::Settings(
                crate::domains::settings::Command::ThemeEdit(command),
            ))
            .unwrap();
        let reply = next_theme_reply(&mut bridge, &ready).await;
        assert!(views.accept_theme(reply).is_none());
        let loaded = frame(
            &mut views,
            &context,
            &owner,
            &settings,
            &locale,
            &appearance,
            (Vec::new(), 0.5),
        );
        assert!(loaded.0.error.is_none());
        assert!(views.preview(egui::ViewportId::ROOT, &state).is_some());
        assert!(
            views
                .preview(egui::ViewportId::from_hash_of("another-window"), &state)
                .is_none()
        );
        let id = views
            .preview(egui::ViewportId::ROOT, &state)
            .unwrap()
            .id
            .clone();
        let source = theme_actions::theme_get(&state, settings.theme_id.clone()).unwrap();
        assert_eq!(
            views.preview(egui::ViewportId::ROOT, &state).unwrap().name,
            message(
                &locale,
                "themeEditor.duplicateNameTemplate",
                &[("name", &source.name)]
            ),
            "the host names the new theme from its resolved source like the original editor"
        );
        let save = text_rect(&loaded.1, "Save", false);
        let mut output = frame(
            &mut views,
            &context,
            &owner,
            &settings,
            &locale,
            &appearance,
            (click(save.center()), 0.6),
        )
        .0;
        assert_eq!(output.themes.len(), 1);
        let command = output.themes.pop().unwrap();
        bridge
            .submit(HostCommand::Settings(
                crate::domains::settings::Command::ThemeEdit(command),
            ))
            .unwrap();
        assert!(
            views
                .accept_theme(next_theme_reply(&mut bridge, &ready).await)
                .is_none()
        );
        assert!(views.inspection()[&owner].editor.is_none());
        assert!(views.preview(egui::ViewportId::ROOT, &state).is_none());
        let request = frame(
            &mut views,
            &context,
            &owner,
            &settings,
            &locale,
            &appearance,
            (Vec::new(), 0.7),
        )
        .0
        .load
        .unwrap();
        assert_ne!(request, stale);
        assert!(
            views.inspection()[&owner]
                .catalog
                .as_ref()
                .and_then(|catalog| catalog.themes.as_ref().ok())
                .is_some_and(
                    |themes| !themes.is_empty() && themes.iter().all(|theme| theme.id != id)
                ),
            "the saved theme refetch keeps the previous list until its reply"
        );
        assert!(views.accept(&request, request.load(&state)));
        assert!(
            views.inspection()[&owner]
                .catalog
                .as_ref()
                .unwrap()
                .themes
                .as_ref()
                .unwrap()
                .iter()
                .any(|theme| theme.id == id && !theme.builtin)
        );
        views
            .inspection_mut()
            .get_mut(&owner)
            .unwrap()
            .catalog
            .as_mut()
            .unwrap()
            .themes
            .as_mut()
            .unwrap()
            .retain(|theme| {
                theme.id == id || matches!(theme.id.as_str(), "taide-dark" | "taide-light")
            });
        let listing = frame(
            &mut views,
            &context,
            &owner,
            &settings,
            &locale,
            &appearance,
            (Vec::new(), 0.8),
        )
        .0;
        let edit = listing
            .traces
            .iter()
            .find(|trace| trace.field == "edit-custom-theme")
            .unwrap()
            .rect;
        assert!(edit.right() <= SCREEN[0] - f32::from(PAGE_X));
        assert!(
            listing
                .traces
                .iter()
                .any(|trace| trace.field == "duplicate-custom-theme")
        );
        let clicked = frame(
            &mut views,
            &context,
            &owner,
            &settings,
            &locale,
            &appearance,
            (click(edit.center()), 0.9),
        )
        .0;
        assert!(clicked.changes.is_empty());
        assert!(views.inspection()[&owner].editor.is_some());
        let command = frame(
            &mut views,
            &context,
            &owner,
            &settings,
            &locale,
            &appearance,
            (Vec::new(), 1.0),
        )
        .0
        .themes
        .pop()
        .unwrap();
        bridge
            .submit(HostCommand::Settings(
                crate::domains::settings::Command::ThemeEdit(command),
            ))
            .unwrap();
        assert!(
            views
                .accept_theme(next_theme_reply(&mut bridge, &ready).await)
                .is_none()
        );
        let loaded = frame(
            &mut views,
            &context,
            &owner,
            &settings,
            &locale,
            &appearance,
            (Vec::new(), 1.1),
        );
        let delete = text_rect(&loaded.1, "Delete Theme", false);
        frame(
            &mut views,
            &context,
            &owner,
            &settings,
            &locale,
            &appearance,
            (click(delete.center()), 1.2),
        );
        let modal = frame(
            &mut views,
            &context,
            &owner,
            &settings,
            &locale,
            &appearance,
            (Vec::new(), 1.3),
        );
        let confirm = text_rect(&modal.1, "Delete Theme", false);
        let mut output = frame(
            &mut views,
            &context,
            &owner,
            &settings,
            &locale,
            &appearance,
            (click(confirm.center()), 1.4),
        )
        .0;
        assert_eq!(output.themes.len(), 1);
        bridge
            .submit(HostCommand::Settings(
                crate::domains::settings::Command::ThemeEdit(output.themes.pop().unwrap()),
            ))
            .unwrap();
        assert!(
            views
                .accept_theme(next_theme_reply(&mut bridge, &ready).await)
                .is_none()
        );
        assert!(views.inspection()[&owner].editor.is_none());
        assert!(views.preview(egui::ViewportId::ROOT, &state).is_none());
        assert!(
            !theme_actions::theme_list(&state)
                .unwrap()
                .iter()
                .any(|theme| theme.id == id)
        );
        bridge.disconnect().await.unwrap();
        tasks.shutdown().await;
    });
    std::fs::remove_dir_all(directory).unwrap();
}

#[test]
fn native_settings_preview는_창과_활성_owner_미저장값_수명을_보존한다() {
    let state = AppState::new(AppPaths::new(
        std::env::temp_dir().join(format!("taide-native-theme-preview-{}", ProjectId::new())),
    ));
    let owner = Owner {
        project: ProjectId::new(),
        pane: PaneId::new(),
        tab: TabId::new(),
    };
    let mut layout = taide_layout::service::default_layout();
    layout.root = PaneNode::Leaf {
        id: owner.pane.clone(),
        tabs: vec![Tab {
            id: owner.tab.clone(),
            kind: TabKind::Settings,
            title: "Settings".into(),
            pinned: false,
            preview: false,
            dirty: false,
            view_state: None,
        }],
        active: Some(owner.tab.clone()),
    };
    layout.focused_pane = owner.pane.clone();
    state
        .layouts
        .write()
        .insert(owner.project.clone(), layout.clone());
    let context = egui::Context::default();
    let settings = Settings::default();
    let locale = locale(&state, "en");
    let theme = theme_actions::theme_get(&state, "taide-dark".into()).unwrap();
    let appearance = Appearance::new(&theme).unwrap();
    let mut views = Views::default();
    frame(
        &mut views,
        &context,
        &owner,
        &settings,
        &locale,
        &appearance,
        (Vec::new(), 0.0),
    );
    views.inspection_mut().get_mut(&owner).unwrap().editor = Some(
        Editor::new(
            owner.clone(),
            "taide-dark".into(),
            Mode::Create,
            "Preview copy".into(),
        )
        .unwrap(),
    );
    let Command::Load(request) = frame(
        &mut views,
        &context,
        &owner,
        &settings,
        &locale,
        &appearance,
        (Vec::new(), 0.1),
    )
    .0
    .themes
    .pop()
    .unwrap() else {
        panic!("expected load");
    };
    let mut draft =
        crate::theme_draft::Draft::load(&state, "taide-dark", Mode::Create, "Preview copy".into())
            .unwrap();
    draft
        .set_color(
            crate::theme_draft::ColorDomain::Colors,
            "app.background",
            "#abc".into(),
        )
        .unwrap();
    draft
        .set_color(
            crate::theme_draft::ColorDomain::Terminal,
            "background",
            "transparent".into(),
        )
        .unwrap();
    assert!(
        views
            .accept_theme(crate::theme_edit::Reply::Loaded {
                request,
                result: Ok(Box::new(draft))
            })
            .is_none()
    );
    frame(
        &mut views,
        &context,
        &owner,
        &settings,
        &locale,
        &appearance,
        (Vec::new(), 0.2),
    );
    let preview = views.preview(egui::ViewportId::ROOT, &state).unwrap();
    let palette = crate::presentation_refresh::Appearances::new(preview, &settings).unwrap();
    assert_eq!(palette.shell.background, Color32::from_rgb(170, 187, 204));
    assert_eq!(preview.terminal["background"], "transparent");
    assert_eq!(state.settings.read().theme_id, settings.theme_id);
    assert_eq!(
        theme_actions::theme_get(&state, "taide-dark".into())
            .unwrap()
            .colors,
        theme.colors
    );
    assert!(
        views
            .preview(egui::ViewportId::from_hash_of("another-window"), &state)
            .is_none()
    );
    if let PaneNode::Leaf { active, .. } =
        &mut state.layouts.write().get_mut(&owner.project).unwrap().root
    {
        *active = None;
    }
    assert!(views.preview(egui::ViewportId::ROOT, &state).is_none());
    state.layouts.write().insert(owner.project.clone(), layout);
    assert!(views.preview(egui::ViewportId::ROOT, &state).is_some());
    views.begin_frame();
    views.finish_frame();
    assert!(views.preview(egui::ViewportId::ROOT, &state).is_none());
}

async fn next_theme_reply(
    bridge: &mut HostBridge,
    ready: &tokio::sync::Notify,
) -> crate::theme_edit::Reply {
    let reply = tokio::time::timeout(DEADLINE, async {
        loop {
            if let Some(reply) = bridge.poll() {
                break reply;
            }
            ready.notified().await;
        }
    })
    .await
    .unwrap();
    let HostReply::Settings(crate::domains::settings::Reply::ThemeEdit(reply)) = reply else {
        panic!("expected theme edit reply");
    };
    reply
}

fn key(key: egui::Key) -> Vec<egui::Event> {
    vec![egui::Event::Key {
        key,
        physical_key: Some(key),
        pressed: true,
        repeat: false,
        modifiers: egui::Modifiers::NONE,
    }]
}

fn frame(
    views: &mut Views,
    context: &egui::Context,
    owner: &Owner,
    settings: &Settings,
    locale: &ResolvedLocale,
    appearance: &Appearance,
    input: (Vec<egui::Event>, f64),
) -> (Output, egui::FullOutput) {
    let input = egui::RawInput {
        screen_rect: Some(Rect::from_min_size(
            egui::Pos2::ZERO,
            egui::vec2(SCREEN[0], SCREEN[1]),
        )),
        events: input.0,
        time: Some(input.1),
        ..Default::default()
    };
    let mut output = Output::default();
    views.begin_frame();
    let mut drawing = context.run_ui(input, |ui| {
        output = views.show(ui, owner.clone(), settings, locale, appearance);
    });
    views.finish_frame();
    drawing.textures_delta.clear();
    (output, drawing)
}

fn click(position: egui::Pos2) -> Vec<egui::Event> {
    vec![
        egui::Event::PointerMoved(position),
        egui::Event::PointerButton {
            pos: position,
            button: egui::PointerButton::Primary,
            pressed: true,
            modifiers: egui::Modifiers::NONE,
        },
        egui::Event::PointerButton {
            pos: position,
            button: egui::PointerButton::Primary,
            pressed: false,
            modifiers: egui::Modifiers::NONE,
        },
    ]
}

fn text_rect(drawing: &egui::FullOutput, value: &str, is_nav: bool) -> Rect {
    let mut pending = drawing
        .shapes
        .iter()
        .map(|shape| &shape.shape)
        .collect::<Vec<_>>();
    while let Some(shape) = pending.pop() {
        match shape {
            egui::Shape::Vec(shapes) => pending.extend(shapes),
            egui::Shape::Text(text)
                if text.galley.job.text == value && (text.pos.x < TOC_WIDTH) == is_nav =>
            {
                return text.galley.rect.translate(text.pos.to_vec2());
            }
            _ => (),
        }
    }
    panic!("text not rendered: {value}, nav: {is_nav}");
}

const BUNDLED_THEME: &str = "bundled-synthetic";
const BUNDLED_NAME: &str = "Bundled synthetic";
const CUSTOM_THEME: &str = "custom-synthetic";
const CUSTOM_NAME: &str = "Custom synthetic";
const TAIDE_NAMES: [&str; 2] = ["Dark synthetic", "Light synthetic"];
const PANEL_FRAME_SECONDS: f64 = 0.1;
const CHECK_SIZE: f32 = 16.0;
const ALIGN_TOLERANCE: f32 = 1.0;

fn theme_summary(id: &str, name: &str, theme_type: ThemeType, builtin: bool) -> ThemeSummary {
    ThemeSummary {
        id: id.into(),
        name: name.into(),
        theme_type,
        builtin,
    }
}

fn appearance_themes() -> Vec<ThemeSummary> {
    vec![
        theme_summary("taide-dark", TAIDE_NAMES[0], ThemeType::Dark, true),
        theme_summary("taide-light", TAIDE_NAMES[1], ThemeType::Light, true),
        theme_summary(BUNDLED_THEME, BUNDLED_NAME, ThemeType::Dark, true),
        theme_summary(CUSTOM_THEME, CUSTOM_NAME, ThemeType::Light, false),
    ]
}

fn text_rects(drawing: &egui::FullOutput, value: &str) -> Vec<Rect> {
    let mut pending = drawing
        .shapes
        .iter()
        .map(|shape| &shape.shape)
        .collect::<Vec<_>>();
    let mut rects = Vec::new();
    while let Some(shape) = pending.pop() {
        match shape {
            egui::Shape::Vec(shapes) => pending.extend(shapes),
            egui::Shape::Text(text) if text.galley.job.text == value => {
                rects.push(text.galley.rect.translate(text.pos.to_vec2()))
            }
            _ => (),
        }
    }
    rects.sort_by(|left, right| left.top().total_cmp(&right.top()));
    rects
}

fn check_marks(context: &egui::Context, drawing: &egui::FullOutput, accent: Color32) -> Vec<Rect> {
    let check = taide_native_ui::lucide_icons::texture(
        context,
        taide_native_ui::lucide_icons::Lucide::Check,
        CHECK_SIZE,
    );
    let mut pending = drawing
        .shapes
        .iter()
        .map(|shape| &shape.shape)
        .collect::<Vec<_>>();
    let mut marks = Vec::new();
    while let Some(shape) = pending.pop() {
        match shape {
            egui::Shape::Vec(shapes) => pending.extend(shapes),
            egui::Shape::Mesh(mesh)
                if Some(mesh.texture_id) == check && mesh.vertices[0].color == accent =>
            {
                marks.push(mesh.calc_bounds())
            }
            _ => (),
        }
    }
    marks
}

fn is_between(rect: Rect, above: Rect, below: Rect) -> bool {
    rect.center().y > above.bottom() && rect.center().y < below.top()
}

struct Panel {
    context: egui::Context,
    owner: Owner,
    locale: ResolvedLocale,
    appearance: Appearance,
    accent: Color32,
    views: Views,
    time: f64,
    theme: taide_model::theme::ResolvedTheme,
}

impl Panel {
    fn open(themes: Option<Result<Vec<ThemeSummary>, AppError>>, settings: &Settings) -> Self {
        let state = AppState::new(AppPaths::new(
            std::env::temp_dir().join(format!("taide-settings-appearance-{}", ProjectId::new())),
        ));
        let theme = theme_actions::theme_get(&state, "taide-dark".into()).unwrap();
        let mut panel = Self {
            context: egui::Context::default(),
            owner: Owner {
                project: ProjectId::new(),
                pane: PaneId::new(),
                tab: TabId::new(),
            },
            locale: locale(&state, "en"),
            appearance: Appearance::new(&theme).unwrap(),
            accent: color(&theme, "app.accent").unwrap(),
            views: Views::default(),
            time: 0.0,
            theme,
        };
        let request = panel.step(settings, Vec::new()).0.load.unwrap();
        if let Some(themes) = themes {
            assert!(panel.views.accept(
                &request,
                Ok(Catalog {
                    themes,
                    locales: Ok(Vec::new()),
                })
            ));
        }
        panel
    }

    fn step(
        &mut self,
        settings: &Settings,
        events: Vec<egui::Event>,
    ) -> (Output, egui::FullOutput) {
        self.time += PANEL_FRAME_SECONDS;
        frame(
            &mut self.views,
            &self.context,
            &self.owner,
            settings,
            &self.locale,
            &self.appearance,
            (events, self.time),
        )
    }

    fn text(&self, key: &str) -> String {
        message(&self.locale, key, &[])
    }

    fn duplicate_name(&self, name: &str) -> String {
        message(
            &self.locale,
            "themeEditor.duplicateNameTemplate",
            &[("name", name)],
        )
    }

    fn opened_editor(&mut self, settings: &Settings) -> (String, Mode, String) {
        assert!(self.views.inspection()[&self.owner].editor.is_some());
        match self.step(settings, Vec::new()).0.themes.pop() {
            Some(Command::Load(request)) => (
                request.source_id().to_owned(),
                request.mode(),
                request.create_name().to_owned(),
            ),
            _ => panic!("the opened theme editor requests its source theme"),
        }
    }

    fn opened_draft(
        &mut self,
        settings: &Settings,
        themes: &[ThemeSummary],
    ) -> (String, Mode, String) {
        assert!(self.views.inspection()[&self.owner].editor.is_some());
        let Some(Command::Load(request)) = self.step(settings, Vec::new()).0.themes.pop() else {
            panic!("the opened theme editor requests its source theme");
        };
        let resolved = |id: &str| {
            let summary = themes
                .iter()
                .find(|theme| theme.id == id)
                .expect("the synthetic catalog has the theme");
            taide_model::theme::ResolvedTheme {
                id: summary.id.clone(),
                name: summary.name.clone(),
                theme_type: summary.theme_type,
                ..self.theme.clone()
            }
        };
        let source = resolved(request.source_id());
        let base = if themes
            .iter()
            .any(|theme| theme.id == source.id && theme.builtin)
        {
            source.clone()
        } else {
            resolved(crate::theme_draft::builtin_id(source.theme_type))
        };
        let draft = request.resolve(themes, source, base).unwrap();
        (
            request.source_id().to_owned(),
            request.mode(),
            draft.current().name.clone(),
        )
    }
}

fn trace_rect(output: &Output, field: &str) -> Rect {
    output
        .traces
        .iter()
        .find(|trace| trace.field == field)
        .unwrap_or_else(|| panic!("trace exists: {field}"))
        .rect
}

#[test]
fn native_settings_appearance는_테마를_원본_3그룹으로_나누고_taide_외_카드에만_복제와_선택_체크를_그린다()
 {
    let mut settings = Settings {
        theme_id: BUNDLED_THEME.into(),
        ..Settings::default()
    };
    let mut panel = Panel::open(Some(Ok(appearance_themes())), &settings);
    let (output, drawing) = panel.step(&settings, Vec::new());
    let builtin_title = text_rects(&drawing, &panel.text("settings.builtinThemesSection"));
    let bundled_title = text_rects(&drawing, &panel.text("settings.bundledThemesSection"));
    let custom_titles = text_rects(&drawing, &panel.text("themeEditor.customThemes"));
    assert_eq!(
        (
            builtin_title.len(),
            bundled_title.len(),
            custom_titles.len()
        ),
        (1, 1, 2),
        "three picker groups plus the custom list header"
    );
    let (builtin_title, bundled_title, custom_title, custom_header) = (
        builtin_title[0],
        bundled_title[0],
        custom_titles[0],
        custom_titles[1],
    );
    for name in TAIDE_NAMES {
        let cards = text_rects(&drawing, name);
        assert_eq!(cards.len(), 1);
        assert!(is_between(cards[0], builtin_title, bundled_title));
    }
    let bundled = text_rects(&drawing, BUNDLED_NAME);
    assert_eq!(bundled.len(), 1);
    assert!(is_between(bundled[0], bundled_title, custom_title));
    let custom = text_rects(&drawing, CUSTOM_NAME);
    assert_eq!(custom.len(), 2, "custom card and custom list row");
    assert!(is_between(custom[0], custom_title, custom_header));
    assert!(custom[1].top() > custom_header.bottom());
    let duplicate = panel.text("themeEditor.duplicateTheme");
    let mut duplicates = output
        .tooltips
        .iter()
        .filter(|trigger| trigger.label == duplicate)
        .map(|trigger| trigger.response.rect)
        .collect::<Vec<_>>();
    duplicates.sort_by(|left, right| left.top().total_cmp(&right.top()));
    assert_eq!(
        duplicates.len(),
        3,
        "bundled card, custom card and custom row duplicate; TAIDE cards have none"
    );
    assert!(is_between(duplicates[0], bundled_title, custom_title));
    assert!(duplicates[0].left() > bundled[0].right());
    assert!(is_between(duplicates[1], custom_title, custom_header));
    assert!(duplicates[2].top() > custom_header.bottom());
    let checks = check_marks(&panel.context, &drawing, panel.accent);
    assert_eq!(checks.len(), 1, "only the active theme card is checked");
    assert!(is_between(checks[0], bundled_title, custom_title));
    assert!(checks[0].left() >= duplicates[0].right());

    settings.theme_id = "taide-light".into();
    let (_, drawing) = panel.step(&settings, Vec::new());
    let checks = check_marks(&panel.context, &drawing, panel.accent);
    assert_eq!(checks.len(), 1);
    assert!(is_between(checks[0], builtin_title, bundled_title));
    let light = text_rects(&drawing, TAIDE_NAMES[1])[0];
    assert!(checks[0].left() > light.right());

    settings.theme_id = BUNDLED_THEME.into();
    panel.step(&settings, Vec::new());
    let (clicked, _) = panel.step(&settings, click(duplicates[0].center()));
    assert!(
        clicked.changes.is_empty(),
        "duplicating a card does not select it"
    );
    assert_eq!(
        panel.opened_draft(&settings, &appearance_themes()),
        (
            BUNDLED_THEME.to_owned(),
            Mode::Create,
            panel.duplicate_name(BUNDLED_NAME)
        )
    );
    let mut panel = Panel::open(Some(Ok(appearance_themes())), &settings);
    panel.step(&settings, Vec::new());
    let (clicked, _) = panel.step(&settings, click(duplicates[1].center()));
    assert!(clicked.changes.is_empty());
    assert_eq!(
        panel.opened_draft(&settings, &appearance_themes()),
        (
            CUSTOM_THEME.to_owned(),
            Mode::Create,
            panel.duplicate_name(CUSTOM_NAME)
        )
    );
}

#[test]
fn native_settings_theme_header는_사용자_테마_폴더_열기와_현재_테마로_새로만들기를_원본_순서로_요청한다()
 {
    let settings = Settings {
        theme_id: BUNDLED_THEME.into(),
        ..Settings::default()
    };
    let mut panel = Panel::open(Some(Ok(appearance_themes())), &settings);
    let (output, drawing) = panel.step(&settings, Vec::new());
    let header = text_rects(&drawing, &panel.text("themeEditor.customThemes"))[1];
    let folder = trace_rect(&output, "themes-folder");
    let create = trace_rect(&output, "create-theme");
    assert!(
        output
            .traces
            .iter()
            .filter(|trace| matches!(trace.field, "themes-folder" | "create-theme"))
            .all(|trace| trace.enabled)
    );
    for button in [folder, create] {
        assert!(button.left() > header.right());
        assert!(button.top() <= header.center().y && button.bottom() >= header.center().y);
    }
    assert!(
        folder.right() <= create.left(),
        "the folder button precedes create like the original header"
    );
    assert_eq!(
        text_rects(&drawing, &panel.text("settings.themesOpenFolder")).len(),
        1
    );
    assert_eq!(
        text_rects(&drawing, &panel.text("themeEditor.createNew")).len(),
        1
    );
    let (clicked, _) = panel.step(&settings, click(folder.center()));
    assert_eq!(
        clicked.folders,
        vec![taide_model::system::AppDataPathKind::Themes]
    );
    assert!(clicked.changes.is_empty());
    assert!(panel.views.inspection()[&panel.owner].editor.is_none());
    let (clicked, _) = panel.step(&settings, click(create.center()));
    assert!(clicked.folders.is_empty() && clicked.changes.is_empty());
    assert_eq!(
        panel.opened_draft(&settings, &appearance_themes()),
        (
            BUNDLED_THEME.to_owned(),
            Mode::Create,
            panel.duplicate_name(BUNDLED_NAME)
        )
    );
}

#[test]
fn native_settings_theme_header의_새로만들기는_목록_대기와_실패에도_눌려_현재_테마로_편집기를_연다()
{
    let settings = Settings {
        theme_id: BUNDLED_THEME.into(),
        ..Settings::default()
    };
    for themes in [
        None,
        Some(Err(AppError::Internal(
            "synthetic theme list failure".into(),
        ))),
    ] {
        let is_pending = themes.is_none();
        let mut panel = Panel::open(themes, &settings);
        let (output, _) = panel.step(&settings, Vec::new());
        let create = output
            .traces
            .iter()
            .find(|trace| trace.field == "create-theme")
            .expect("create button trace");
        assert!(
            create.enabled,
            "the original button has no disabled state, pending={is_pending}"
        );
        let (clicked, _) = panel.step(&settings, click(create.rect.center()));
        assert!(clicked.changes.is_empty());
        assert_eq!(
            panel.opened_draft(&settings, &appearance_themes()),
            (
                BUNDLED_THEME.to_owned(),
                Mode::Create,
                panel.duplicate_name(BUNDLED_NAME)
            ),
            "pending={is_pending}"
        );
    }
}

#[test]
fn native_settings_appearance의_첫_목록_실패는_오류_문구_없이_원본처럼_빈_테마_목록과_사용자_테마_없음을_그린다()
 {
    let settings = Settings {
        theme_id: BUNDLED_THEME.into(),
        ..Settings::default()
    };
    let failure = AppError::Internal("synthetic theme list failure".into());
    let mut panel = Panel::open(Some(Err(failure.clone())), &settings);
    let (_, drawing) = panel.step(&settings, Vec::new());
    assert!(
        text_rects(&drawing, &failure.to_string()).is_empty(),
        "useQuery leaves `data = []` after a failed first fetch and draws no error"
    );
    for key in [
        "settings.loading",
        "settings.builtinThemesSection",
        "settings.bundledThemesSection",
    ] {
        assert!(text_rects(&drawing, &panel.text(key)).is_empty(), "{key}");
    }
    assert_eq!(
        text_rects(&drawing, &panel.text("themeEditor.noCustomThemes")).len(),
        1
    );
}

#[test]
fn native_settings_appearance는_재조회_동안_이전_테마를_그리고_새_응답으로_바꾸며_실패는_이전_목록을_남긴다()
 {
    let settings = Settings {
        theme_id: BUNDLED_THEME.into(),
        ..Settings::default()
    };
    let mut panel = Panel::open(Some(Ok(appearance_themes())), &settings);
    panel.step(&settings, Vec::new());
    let loading = panel.text("settings.loading");
    let added = "Added synthetic";
    panel.views.observe_theme_revision(1);
    let (output, drawing) = panel.step(&settings, Vec::new());
    let request = output.load.expect("a theme revision refetches the catalog");
    assert!(
        text_rects(&drawing, &loading).is_empty(),
        "the refetch does not fold Appearance back to the loading text"
    );
    assert_eq!(text_rects(&drawing, BUNDLED_NAME).len(), 1);
    assert_eq!(
        text_rects(&drawing, CUSTOM_NAME).len(),
        2,
        "the custom card and the custom list row stay during the refetch"
    );
    let mut themes = appearance_themes();
    themes.push(theme_summary(
        "added-synthetic",
        added,
        ThemeType::Dark,
        false,
    ));
    assert!(panel.views.accept(
        &request,
        Ok(Catalog {
            themes: Ok(themes),
            locales: Ok(Vec::new()),
        })
    ));
    let (_, drawing) = panel.step(&settings, Vec::new());
    assert_eq!(
        text_rects(&drawing, added).len(),
        2,
        "the reply replaces the list"
    );

    panel.views.invalidate_catalog();
    let (output, drawing) = panel.step(&settings, Vec::new());
    let request = output.load.expect("a catalog invalidation refetches");
    assert!(text_rects(&drawing, &loading).is_empty());
    assert_eq!(text_rects(&drawing, added).len(), 2);
    let failure = "synthetic refetch failure";
    assert!(panel.views.accept(
        &request,
        Ok(Catalog {
            themes: Err(AppError::Io(failure.into())),
            locales: Ok(Vec::new()),
        })
    ));
    let (_, drawing) = panel.step(&settings, Vec::new());
    assert_eq!(
        text_rects(&drawing, added).len(),
        2,
        "a failed refetch keeps the last list like the original query data"
    );
    assert!(
        panel.views.inspection()[&panel.owner]
            .catalog
            .as_ref()
            .unwrap()
            .themes
            .as_ref()
            .is_ok_and(|themes| themes.iter().any(|theme| theme.name == added))
    );

    panel.views.reset_viewport(egui::ViewportId::ROOT);
    let (output, drawing) = panel.step(&settings, Vec::new());
    assert!(output.load.is_some());
    assert_eq!(
        text_rects(&drawing, &loading).len(),
        3,
        "a reloaded window mounts afresh and waits like the reloaded original"
    );
}

#[test]
fn native_settings_custom_themes는_목록의_복제_편집과_로딩_빈상태를_원본대로_보인다() {
    let settings = Settings::default();
    let mut panel = Panel::open(None, &settings);
    let (_, drawing) = panel.step(&settings, Vec::new());
    let loading = text_rects(&drawing, &panel.text("settings.loading"));
    let header = text_rects(&drawing, &panel.text("themeEditor.customThemes"));
    let language = text_rect(&drawing, &panel.text("settings.language"), false);
    assert_eq!(
        (loading.len(), header.len()),
        (3, 1),
        "picker, custom list and language picker wait for the catalog"
    );
    assert!(
        loading[0].bottom() < header[0].top(),
        "the picker waits above the custom header"
    );
    assert!(
        is_between(loading[1], header[0], language),
        "the custom list waits under its header like the original"
    );
    assert!(text_rects(&drawing, &panel.text("themeEditor.noCustomThemes")).is_empty());

    let builtin_only = appearance_themes()
        .into_iter()
        .filter(|theme| theme.builtin)
        .collect();
    let mut panel = Panel::open(Some(Ok(builtin_only)), &settings);
    let (output, drawing) = panel.step(&settings, Vec::new());
    let header = text_rects(&drawing, &panel.text("themeEditor.customThemes"));
    assert_eq!(header.len(), 1, "an empty custom group has no picker title");
    let empty = text_rects(&drawing, &panel.text("themeEditor.noCustomThemes"));
    assert_eq!(empty.len(), 1);
    assert!(empty[0].top() > header[0].bottom());
    assert!(
        !output
            .traces
            .iter()
            .any(|trace| matches!(trace.field, "duplicate-custom-theme" | "edit-custom-theme"))
    );

    let mut panel = Panel::open(
        Some(Err(AppError::Internal(
            "synthetic theme list failure".into(),
        ))),
        &settings,
    );
    let (_, drawing) = panel.step(&settings, Vec::new());
    assert_eq!(
        text_rects(&drawing, &panel.text("themeEditor.noCustomThemes")).len(),
        1,
        "a failed theme list leaves the original empty custom list"
    );

    let mut panel = Panel::open(Some(Ok(appearance_themes())), &settings);
    let (output, drawing) = panel.step(&settings, Vec::new());
    assert!(text_rects(&drawing, &panel.text("themeEditor.noCustomThemes")).is_empty());
    let duplicate = trace_rect(&output, "duplicate-custom-theme");
    let edit = trace_rect(&output, "edit-custom-theme");
    assert!(duplicate.right() <= edit.left());
    assert!((duplicate.center().y - edit.center().y).abs() < ALIGN_TOLERANCE);
    let (clicked, _) = panel.step(&settings, click(duplicate.center()));
    assert!(clicked.changes.is_empty());
    assert_eq!(
        panel.opened_draft(&settings, &appearance_themes()),
        (
            CUSTOM_THEME.to_owned(),
            Mode::Create,
            panel.duplicate_name(CUSTOM_NAME)
        )
    );
    let mut panel = Panel::open(Some(Ok(appearance_themes())), &settings);
    panel.step(&settings, Vec::new());
    let (clicked, _) = panel.step(&settings, click(edit.center()));
    assert!(clicked.changes.is_empty());
    assert_eq!(
        panel.opened_editor(&settings),
        (CUSTOM_THEME.to_owned(), Mode::Edit, String::new())
    );
}

const PLACEHOLDER_THEME_NAME: &str = "Custom {{name}} synthetic";
const LOCALE_LIST_FAILURE: &str = "synthetic locale list failure";

#[test]
fn native_settings_테마_카드와_사용자_목록_복제는_이름에_자리표시가_있어도_원본_이름을_한번만_넣는다()
 {
    let settings = Settings::default();
    let themes = appearance_themes()
        .into_iter()
        .map(|theme| {
            if theme.id == CUSTOM_THEME {
                theme_summary(
                    CUSTOM_THEME,
                    PLACEHOLDER_THEME_NAME,
                    theme.theme_type,
                    false,
                )
            } else {
                theme
            }
        })
        .collect::<Vec<_>>();
    let mut panel = Panel::open(Some(Ok(themes.clone())), &settings);
    let expected = panel.duplicate_name(PLACEHOLDER_THEME_NAME);
    assert_eq!(
        expected.matches(PLACEHOLDER_THEME_NAME).count(),
        1,
        "{expected}"
    );
    let (output, _) = panel.step(&settings, Vec::new());
    let duplicate = panel.text("themeEditor.duplicateTheme");
    let mut duplicates = output
        .tooltips
        .iter()
        .filter(|trigger| trigger.label == duplicate)
        .map(|trigger| trigger.response.rect)
        .collect::<Vec<_>>();
    duplicates.sort_by(|left, right| left.top().total_cmp(&right.top()));
    assert_eq!(duplicates.len(), 3, "{duplicates:?}");
    for target in [duplicates[1], trace_rect(&output, "duplicate-custom-theme")] {
        let mut panel = Panel::open(Some(Ok(themes.clone())), &settings);
        panel.step(&settings, Vec::new());
        panel.step(&settings, click(target.center()));
        assert_eq!(
            panel.opened_draft(&settings, &themes),
            (CUSTOM_THEME.to_owned(), Mode::Create, expected.clone())
        );
    }
}

#[test]
fn native_settings_language는_첫_목록_적재가_실패하면_오류_원문_없이_빈_언어_picker를_그린다() {
    let settings = Settings::default();
    let mut panel = Panel::open(None, &settings);
    let request = panel.views.inspection()[&panel.owner]
        .pending
        .clone()
        .expect("the first catalog load is pending");
    assert!(panel.views.accept(
        &request,
        Ok(Catalog {
            themes: Ok(appearance_themes()),
            locales: Err(AppError::Internal(LOCALE_LIST_FAILURE.into())),
        })
    ));
    let (output, drawing) = panel.step(&settings, Vec::new());
    assert!(
        text_rects(
            &drawing,
            &AppError::Internal(LOCALE_LIST_FAILURE.into()).to_string()
        )
        .is_empty(),
        "the original section draws no error text"
    );
    let picker = trace_rect(&output, "settings.languageSelectPlaceholder");
    let system = text_rects(&drawing, &panel.text("settings.systemLanguage"));
    assert_eq!(system.len(), 1, "{system:?}");
    assert!(picker.contains_rect(system[0]) || picker.intersects(system[0]));
    assert!(trace_rect(&output, "settings.localesOpenFolder").top() > picker.bottom());
}

#[test]
fn native_settings_language_folder는_오른쪽_끝_버튼으로_locales_폴더를_요청한다() {
    let settings = Settings::default();
    let mut panel = Panel::open(Some(Ok(appearance_themes())), &settings);
    let (output, drawing) = panel.step(&settings, Vec::new());
    let picker = trace_rect(&output, "settings.languageSelectPlaceholder");
    let folder = trace_rect(&output, "settings.localesOpenFolder");
    assert!(folder.bottom() < SCREEN[1]);
    assert!(folder.top() > picker.bottom());
    assert!(folder.width() < picker.width());
    assert!(
        (folder.right() - picker.right()).abs() < ALIGN_TOLERANCE,
        "the locales button is right-aligned like the original justify-end row: {folder:?} {picker:?}"
    );
    assert_eq!(
        text_rects(&drawing, &panel.text("settings.localesOpenFolder")).len(),
        1
    );
    let (clicked, _) = panel.step(&settings, click(folder.center()));
    assert_eq!(
        clicked.folders,
        vec![taide_model::system::AppDataPathKind::Locales]
    );
    assert!(clicked.changes.is_empty());
}
