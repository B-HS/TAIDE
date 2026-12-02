use super::*;
use std::time::{Duration, Instant};

fn key(key: &str, is_mac: bool) -> KeyEvent<'_> {
    KeyEvent {
        key,
        code: None,
        modifiers: Modifiers {
            meta: is_mac,
            control: !is_mac,
            ..Default::default()
        },
        repeat: false,
        composing: false,
    }
}

#[test]
fn editor_group은_실제_native_editor_focus에서_기본_chord를_실행한다() {
    use eframe::egui::{self, Color32, Event, FontId, Key};
    use taide_model::ids::{PaneId, TabId};
    use taide_native_editor::{
        store::{EditorLimits, EditorStore},
        view::ViewKey,
    };
    use taide_native_ui::editor_surface::{EditorAppearance, NativeEditor};
    const SCREEN: [f32; 2] = [640.0, 240.0];
    const FONT: f32 = 14.0;
    const LINE: f32 = 20.0;
    const PADDING: f32 = 8.0;
    const LIMIT: usize = 1024;
    const HISTORY: usize = 8;
    let mut store = EditorStore::new(EditorLimits {
        max_documents: 1,
        max_views: 1,
        max_document_bytes: LIMIT,
        max_undo_groups: HISTORY,
    })
    .unwrap();
    let tab = TabId::new();
    let document = store
        .open_untitled(tab.clone(), "", "plaintext".into())
        .unwrap();
    let view = store
        .attach_view(
            ViewKey {
                window: "main".into(),
                pane: PaneId::new(),
                tab,
            },
            document,
        )
        .unwrap();
    let editor = NativeEditor {
        appearance: EditorAppearance {
            font: FontId::monospace(FONT),
            line_height: LINE,
            horizontal_padding: PADDING,
            background: Color32::BLACK,
            foreground: Color32::WHITE,
            muted: Color32::GRAY,
            selection: Color32::GRAY,
            cursor: Color32::WHITE,
            current_line: Color32::BLACK,
            line_numbers: true,
            indent: "\t".into(),
        },
    };
    let context = egui::Context::default();
    let mut views = crate::terminal_surface::Views::default();
    let command = if cfg!(target_os = "macos") {
        egui::Modifiers::MAC_CMD | egui::Modifiers::COMMAND
    } else {
        egui::Modifiers::CTRL | egui::Modifiers::COMMAND
    };
    let key = |key, modifiers, pressed| Event::Key {
        key,
        physical_key: Some(key),
        pressed,
        repeat: false,
        modifiers,
    };
    {
        let mut registered_editor = None;
        let mut draw = |events: Vec<Event>, overrides: Option<&str>| {
            let mut actions = Vec::new();
            let releases = events
                .iter()
                .filter_map(|event| match event {
                    Event::Key {
                        key: pressed,
                        modifiers,
                        pressed: true,
                        ..
                    } => Some(key(*pressed, *modifiers, false)),
                    _ => None,
                })
                .collect::<Vec<_>>();
            let mut output = context.run_ui(
                egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_size(
                        egui::Pos2::ZERO,
                        egui::vec2(SCREEN[0], SCREEN[1]),
                    )),
                    events: events.into_iter().chain(releases).collect(),
                    ..Default::default()
                },
                |ui| {
                    let composing = store
                        .views()
                        .get(view)
                        .is_some_and(|view| view.composition.is_some());
                    views
                        .capture_window_keymap(ui.ctx(), overrides, &mut actions, true, |id| {
                            (registered_editor == Some(id)).then_some(composing)
                        })
                        .unwrap();
                    let mut next = 0;
                    let output = editor
                        .show_with_keymap(ui, &mut store, view, true, |ui, event, composing| {
                            let index = event_index(ui.ctx(), event, &mut next);
                            views
                                .route_keymap(
                                    Route {
                                        context: ui.ctx(),
                                        event,
                                        index,
                                        scope: Context {
                                            editor: true,
                                            terminal: false,
                                        },
                                        composing,
                                        overrides,
                                    },
                                    &mut actions,
                                    true,
                                )
                                .unwrap()
                        })
                        .unwrap();
                    registered_editor = Some(output.response.id);
                    assert!(output.response.has_focus());
                    assert!(!output.save_requested);
                    assert!(output.errors.is_empty());
                    if ui.ctx().current_pass_index() == 0 {
                        ui.ctx()
                            .request_discard("synthetic editor group multi-pass");
                    }
                },
            );
            output.textures_delta.clear();
            actions
        };
        assert!(draw(vec![key(Key::K, command, true)], None).is_empty());
        assert_eq!(
            draw(vec![key(Key::ArrowRight, command, true)], None),
            ["focus-group-right"]
        );
    }
    assert_eq!(
        store
            .documents()
            .snapshot(document)
            .unwrap()
            .rope
            .to_string(),
        ""
    );
}

#[test]
fn editor_group_override는_후등록우선_단일키소유_ime와_cache를_보존한다() {
    use eframe::egui::{self, Event, Key};
    const SCREEN: [f32; 2] = [640.0, 240.0];
    const AFTER_TIMEOUT: Duration = Duration::from_secs(6);
    let context = egui::Context::default();
    let mut windows = Windows::default();
    let command = if cfg!(target_os = "macos") {
        egui::Modifiers::MAC_CMD | egui::Modifiers::COMMAND
    } else {
        egui::Modifiers::CTRL | egui::Modifiers::COMMAND
    };
    let mut frame = |key, modifiers, overrides, composing, twice, expected: Vec<&str>, consumed| {
        let event = |pressed| Event::Key {
            key,
            physical_key: Some(key),
            pressed,
            repeat: false,
            modifiers,
        };
        let mut actions = Vec::new();
        let mut output = context.run_ui(
            egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(SCREEN[0], SCREEN[1]),
                )),
                events: vec![event(true), event(false)],
                ..Default::default()
            },
            |ui| {
                let event = ui.input(|input| input.events[0].clone());
                let listeners = if twice { 0..=1 } else { 0..=0 };
                for _ in listeners {
                    let handled = windows
                        .route(
                            Route {
                                context: ui.ctx(),
                                event: &event,
                                index: 0,
                                scope: Context {
                                    editor: true,
                                    terminal: false,
                                },
                                composing,
                                overrides,
                            },
                            |decision| match decision {
                                Decision::Dispatch(id) | Decision::ResolveChord(id)
                                    if crate::shell_keymap::supports(id) =>
                                {
                                    actions.push(id.clone());
                                    true
                                }
                                Decision::EnterChord | Decision::NoMatch => true,
                                _ => false,
                            },
                        )
                        .unwrap();
                    assert_eq!(handled, consumed);
                }
            },
        );
        output.textures_delta.clear();
        assert_eq!(actions, expected);
    };
    let collision = Some(
        r#"[{"actionId":"focus-group-left","key":"j","mods":["mod"],"chord":{"key":"h","mods":["mod"]}},{"actionId":"focus-group-right","key":"j","mods":["mod"],"chord":{"key":"h","mods":["mod"]}}]"#,
    );
    frame(Key::J, command, collision, false, true, vec![], true);
    frame(
        Key::H,
        command,
        collision,
        false,
        true,
        vec!["focus-group-right"],
        true,
    );
    let single = Some(r#"[{"actionId":"focus-group-right","key":"h","mods":["mod"]}]"#);
    frame(
        Key::H,
        command,
        single,
        false,
        false,
        vec!["focus-group-right"],
        true,
    );
    let invalid = Some(
        r#"[{"actionId":"focus-group-right","key":"j","mods":["mod"],"chord":{"key":"Unknown","mods":[]}}]"#,
    );
    frame(Key::J, command, invalid, false, false, vec![], false);
    let bare = Some(
        r#"[{"actionId":"focus-group-right","key":"j","mods":["mod"],"chord":{"key":"h","mods":[]}}]"#,
    );
    frame(Key::J, command, bare, false, true, vec![], true);
    frame(Key::H, Default::default(), bare, true, false, vec![], false);
    frame(
        Key::H,
        Default::default(),
        bare,
        false,
        true,
        vec!["focus-group-right"],
        true,
    );
    let save = Some(
        r#"[{"actionId":"focus-group-right","key":"j","mods":["mod"],"chord":{"key":"s","mods":["mod"]}}]"#,
    );
    frame(Key::J, command, save, false, true, vec![], true);
    frame(Key::S, command, save, false, false, vec!["save"], true);
    let mut map = Keymap::new().unwrap();
    let now = Instant::now();
    assert_eq!(
        map.decide_editor(&key("k", true), true, now),
        Decision::EnterChord
    );
    let mut modifier = key("Shift", true);
    modifier.modifiers = Default::default();
    assert_eq!(map.decide_editor(&modifier, true, now), Decision::Ignore);
    assert_eq!(
        map.decide_editor(&key("ArrowRight", true), true, now + AFTER_TIMEOUT),
        Decision::None
    );
    assert_eq!(
        map.decide_editor(&key("k", false), false, now),
        Decision::EnterChord
    );
    assert_eq!(
        map.decide_editor(&key("ArrowRight", false), false, now),
        Decision::ResolveChord("focus-group-right".into())
    );
    assert_eq!(
        map.decide_editor(&key("k", true), true, now),
        Decision::EnterChord
    );
    let mut repeat = key("ArrowRight", true);
    repeat.repeat = true;
    assert_eq!(
        map.decide_editor(&repeat, true, now),
        Decision::ResolveChord("focus-group-right".into())
    );
    assert_eq!(inspection_editor_groups().len(), 7);
    assert!(!inspection_editor_key("F13"));
    assert!(!inspection_editor_key("ß"));
    windows.retain(|_| false);
    assert_eq!(windows.inspection_window_count(), 0);
}
