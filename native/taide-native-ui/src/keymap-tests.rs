use super::*;

const ORIGINAL_CATALOG_COUNT: usize = 41;
const CATALOG_COUNT: usize = ORIGINAL_CATALOG_COUNT + NATIVE_ADDITIONS.len();
const BEFORE_TIMEOUT: Duration = Duration::from_millis(4999);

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
fn keymap_catalog와_override는_첫_우선순위_scope_chord제거와_legacy를_보존한다() {
    let mut map = Keymap::new().unwrap();
    assert_eq!(map.entries.len(), CATALOG_COUNT);
    let now = Instant::now();
    let terminal = Context {
        terminal: true,
        editor: false,
    };
    for is_mac in [true, false] {
        assert_eq!(
            map.decide(&key("ArrowUp", is_mac), terminal, is_mac, now),
            Decision::Dispatch("terminal-jump-to-previous-command".into())
        );
        assert_eq!(
            map.decide(&key("ArrowUp", is_mac), Context::default(), is_mac, now),
            Decision::None
        );
    }
    map.update(Some(r#"[{"actionId":"terminal-jump-to-previous-command","key":"j","mods":["mod"]},{"actionId":"terminal-jump-to-previous-command","key":"u","mods":["mod"]}]"#));
    assert_eq!(
        map.decide(&key("ArrowUp", true), terminal, true, now),
        Decision::None
    );
    assert_eq!(
        map.decide(&key("j", true), terminal, true, now),
        Decision::Dispatch("terminal-jump-to-previous-command".into())
    );
    assert_eq!(
        map.decide(&key("u", true), terminal, true, now),
        Decision::None
    );
    map.update(Some(
        r#"[{"actionId":"terminal-jump-to-previous-command","key":"p","mods":["mod"]}]"#,
    ));
    assert_eq!(
        map.decide(&key("p", true), terminal, true, now),
        Decision::Dispatch("quick-open".into())
    );
    map.update(Some(
        r#"[{"actionId":"keybindings.open","key":"g","mods":["mod"],"chord":{"key":1,"mods":[]}}]"#,
    ));
    assert_eq!(
        map.decide(&key("g", true), terminal, true, now),
        Decision::Dispatch("open-keybindings-editor".into())
    );
    map.update(Some("not json"));
    assert_eq!(
        map.decide(&key("g", true), terminal, true, now),
        Decision::None
    );
    map.update(None);
    assert_eq!(
        map.decide(&key("ArrowUp", true), terminal, true, now),
        Decision::Dispatch("terminal-jump-to-previous-command".into())
    );
}

#[test]
fn 원본_뒤의_키맵_항목은_native_추가_목록과_순서_키_포커스조건_문구가_같다() {
    let defaults: Vec<Value> = serde_json::from_str(DEFAULTS).unwrap();
    assert_eq!(defaults.len(), CATALOG_COUNT);
    let appended = defaults[ORIGINAL_CATALOG_COUNT..]
        .iter()
        .map(|entry| {
            serde_json::json!({
                "id": entry["id"],
                "key": entry["key"],
                "mods": entry["mods"],
                "chord": entry.get("chord"),
                "when": entry.get("when"),
                "descriptionKey": entry["descriptionKey"],
            })
        })
        .collect::<Vec<_>>();
    let declared = NATIVE_ADDITIONS
        .iter()
        .map(|addition| {
            let binding: Value = serde_json::from_str(addition.binding).unwrap();
            serde_json::json!({
                "id": addition.id,
                "key": binding["key"],
                "mods": binding["mods"],
                "chord": binding.get("chord"),
                "when": addition.when,
                "descriptionKey": addition.title_key,
            })
        })
        .collect::<Vec<_>>();
    assert_eq!(appended, declared);
    assert!(defaults[..ORIGINAL_CATALOG_COUNT].iter().all(|entry| {
        !NATIVE_ADDITIONS
            .iter()
            .any(|addition| entry["id"] == addition.id)
    }));
}

#[test]
fn keymap_override는_keymap_id없는_명령행을_앱_keymap_다음_순위와_등록순서로_dispatch한다() {
    let mut map = Keymap::new().unwrap();
    let now = Instant::now();
    let terminal = Context {
        terminal: true,
        editor: false,
    };
    let editor = Context {
        editor: true,
        terminal: false,
    };
    map.update(Some(r#"[{"actionId":"app.openSettingsFile","key":"j","mods":["mod"]},{"actionId":"settings.open","key":"j","mods":["mod"]},{"actionId":"settings.open","key":"u","mods":["mod"]},{"actionId":"sync.uploadNow","key":"p","mods":["mod"]},{"actionId":"sync.downloadNow","key":"y","mods":["mod"],"chord":{"key":"s","mods":["mod"]}},{"actionId":"task.runTask","key":"","mods":[]},{"actionId":"monaco.deleteAllLeft","key":"i","mods":["mod"]},{"actionId":"editor.save","key":"l","mods":["mod"]}]"#));
    for context in [Context::default(), terminal, editor] {
        assert_eq!(
            map.decide(&key("j", true), context, true, now),
            Decision::Dispatch("settings.open".into())
        );
    }
    assert_eq!(
        map.decide(&key("u", true), Context::default(), true, now),
        Decision::None
    );
    assert_eq!(
        map.decide(&key("p", true), Context::default(), true, now),
        Decision::Dispatch("quick-open".into())
    );
    for unbound in ["y", "i", "l"] {
        assert_eq!(
            map.decide(&key(unbound, true), Context::default(), true, now),
            Decision::None,
            "{unbound}"
        );
    }
    assert_eq!(
        map.decide(&key("k", true), Context::default(), true, now),
        Decision::EnterChord
    );
    assert_eq!(
        map.decide(&key("j", true), Context::default(), true, now),
        Decision::NoMatch
    );
    assert_eq!(
        map.decide(&key("k", true), editor, true, now),
        Decision::ObserveEditorPrefix
    );
    assert_eq!(
        map.decide(&key("j", true), editor, true, now),
        Decision::DeferToEditor
    );
    map.update(Some(
        r#"[{"actionId":"cli.installShellCommand","key":"g","mods":["mod"]}]"#,
    ));
    assert_eq!(
        map.decide(&key("g", true), Context::default(), true, now),
        Decision::Dispatch("cli.installShellCommand".into())
    );
    assert_eq!(
        map.decide(&key("g", false), Context::default(), false, now),
        Decision::None
    );
    map.update(Some(
        r#"[{"actionId":"settings.open","key":"j","mods":[]}]"#,
    ));
    let mut composing = key("j", true);
    composing.modifiers.meta = false;
    composing.composing = true;
    assert_eq!(
        map.decide(&composing, Context::default(), true, now),
        Decision::Ignore
    );
    composing.composing = false;
    assert_eq!(
        map.decide(&composing, Context::default(), true, now),
        Decision::Dispatch("settings.open".into())
    );
    map.update(None);
    assert_eq!(
        map.decide(&composing, Context::default(), true, now),
        Decision::None
    );
}

#[test]
fn keymap_chord는_형제_두단계_삼킴_repeat_ime_editor_유예와_timeout을_보존한다() {
    let mut map = Keymap::new().unwrap();
    let now = Instant::now();
    let context = Context::default();
    let terminal = Context {
        terminal: true,
        editor: false,
    };
    assert_eq!(
        map.decide(&key("k", true), terminal, true, now),
        Decision::None
    );
    assert_eq!(
        map.decide(&key("k", true), context, true, now),
        Decision::EnterChord
    );
    let mut repeat = key("k", true);
    repeat.repeat = true;
    assert_eq!(map.decide(&repeat, context, true, now), Decision::Ignore);
    let mut ime = key("s", false);
    ime.modifiers.control = false;
    ime.composing = true;
    assert_eq!(map.decide(&ime, context, true, now), Decision::Ignore);
    assert_eq!(
        map.decide(
            &key("ArrowRight", true),
            terminal,
            true,
            now + BEFORE_TIMEOUT
        ),
        Decision::ResolveChord("focus-group-right".into())
    );
    assert_eq!(
        map.decide(&key("k", true), context, true, now),
        Decision::EnterChord
    );
    assert_eq!(
        map.decide(&key("q", true), context, true, now),
        Decision::NoMatch
    );
    assert_eq!(
        map.decide(&key("k", true), context, true, now),
        Decision::EnterChord
    );
    assert_eq!(
        map.decide(&key("s", true), context, true, now + CHORD_TIMEOUT),
        Decision::Dispatch("save".into())
    );
    let editor = Context {
        editor: true,
        terminal: false,
    };
    assert_eq!(
        map.decide(&key("k", true), editor, true, now),
        Decision::ObserveEditorPrefix
    );
    assert_eq!(map.decide(&repeat, editor, true, now), Decision::Ignore);
    assert_eq!(
        map.decide(&key("p", true), editor, true, now),
        Decision::DeferToEditor
    );
    assert_eq!(
        map.decide(&key("p", true), editor, true, now),
        Decision::Dispatch("quick-open".into())
    );
}

#[test]
fn keymap_physical키와_정확한_mod_ime_명령조합을_보존한다() {
    let mut map = Keymap::new().unwrap();
    let now = Instant::now();
    let mut event = key("π", true);
    event.code = Some("KeyP");
    assert_eq!(
        map.decide(&event, Context::default(), true, now),
        Decision::Dispatch("quick-open".into())
    );
    event.key = "g";
    assert_eq!(
        map.decide(&event, Context::default(), true, now),
        Decision::None
    );
    event.key = "p";
    event.modifiers.alt = true;
    assert_eq!(
        map.decide(&event, Context::default(), true, now),
        Decision::None
    );
    event.modifiers.alt = false;
    event.composing = true;
    assert_eq!(
        map.decide(&event, Context::default(), true, now),
        Decision::Dispatch("quick-open".into())
    );
    event.modifiers.meta = false;
    assert_eq!(
        map.decide(&event, Context::default(), true, now),
        Decision::Ignore
    );
}

#[test]
fn keymap_egui_adapter는_arrow_문자_modifier와_keyup을_구분한다() {
    use egui::{Event, Key, Modifiers as EguiModifiers};
    let mut map = Keymap::new().unwrap();
    let now = Instant::now();
    let context = Context {
        terminal: true,
        editor: false,
    };
    let modifiers = if cfg!(target_os = "macos") {
        EguiModifiers::MAC_CMD | EguiModifiers::COMMAND
    } else {
        EguiModifiers::CTRL | EguiModifiers::COMMAND
    };
    let key = |key, pressed| Event::Key {
        key,
        physical_key: Some(key),
        pressed,
        repeat: false,
        modifiers,
    };
    assert_eq!(
        map.decide_egui(&key(Key::ArrowUp, true), context, false, now),
        Decision::Dispatch("terminal-jump-to-previous-command".into())
    );
    assert_eq!(
        map.decide_egui(&key(Key::ArrowUp, false), context, false, now),
        Decision::None
    );
    assert_eq!(dom_key(Key::Minus), "-");
    assert_eq!(dom_key(Key::Quote), "'");
    assert_eq!(dom_key(Key::Space), " ");
    assert_eq!(dom_code(Key::Num1), "Digit1");
    assert_eq!(dom_code(Key::OpenBracket), "BracketLeft");
    assert_eq!(dom_key(Key::ShiftLeft), "Shift");
    map.update(Some(r#"[{"actionId":"terminal-jump-to-previous-command","key":"k","mods":["mod"],"chord":{"key":"j","mods":["mod"]}}]"#));
    assert_eq!(
        map.decide_egui(&key(Key::K, true), context, false, now),
        Decision::EnterChord
    );
    assert_eq!(
        map.decide_egui(&key(Key::ShiftLeft, true), context, false, now),
        Decision::Ignore
    );
    assert_eq!(
        map.decide_egui(&key(Key::J, true), context, true, now),
        Decision::ResolveChord("terminal-jump-to-previous-command".into())
    );
}

#[test]
fn window_keymap은_같은_raw_이벤트의_chord_결정을_두_listener에_공유한다() {
    use egui::{Event, Key, Modifiers as EguiModifiers};
    const SCREEN: [f32; 2] = [640.0, 240.0];
    let context = egui::Context::default();
    let mut windows = Windows::default();
    let modifiers = if cfg!(target_os = "macos") {
        EguiModifiers::MAC_CMD | EguiModifiers::COMMAND
    } else {
        EguiModifiers::CTRL | EguiModifiers::COMMAND
    };
    let event = |key| Event::Key {
        key,
        physical_key: Some(key),
        pressed: true,
        repeat: false,
        modifiers,
    };
    let mut frame = |event: Event, expected: Decision| {
        let mut output = context.run_ui(
            egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(SCREEN[0], SCREEN[1]),
                )),
                events: vec![event],
                ..Default::default()
            },
            |ui| {
                let event = ui.input(|input| input.events[0].clone());
                let mut next = 0;
                let index = event_index(ui.ctx(), &event, &mut next);
                assert_eq!(index, 0);
                for scope in [
                    Context::default(),
                    Context {
                        editor: true,
                        terminal: false,
                    },
                ] {
                    windows
                        .route(
                            Route {
                                context: ui.ctx(),
                                event: &event,
                                index,
                                scope,
                                composing: false,
                                overrides: None,
                            },
                            |decision| {
                                assert_eq!(decision, &expected);
                                false
                            },
                        )
                        .unwrap();
                }
            },
        );
        output.textures_delta.clear();
    };
    frame(event(Key::K), Decision::EnterChord);
    frame(event(Key::K), Decision::Ignore);
    frame(
        event(Key::ArrowRight),
        Decision::ResolveChord("focus-group-right".into()),
    );
    assert_eq!(windows.windows.len(), 1);
    windows.retain(|_| false);
    assert!(windows.windows.is_empty());
}

#[test]
fn local_editor_입력은_ax_focus_전후_실제_view에_전달된다() {
    verify_local_editor_input(false);
}

#[test]
fn local_editor는_ax_focus_왕복에서_확정하지_않은_조합을_취소한다() {
    verify_local_editor_input(true);
}

fn verify_local_editor_input(is_cancel: bool) {
    use crate::editor_surface::{EditorAppearance, NativeEditor};
    use egui::{self, Color32, Event, FontId};
    use taide_model::ids::{PaneId, TabId};
    use taide_native_editor::{
        store::{EditorLimits, EditorStore},
        view::ViewKey,
    };
    const SCREEN: egui::Vec2 = egui::vec2(640.0, 240.0);
    const FONT: f32 = 14.0;
    const LINE: f32 = 20.0;
    const PADDING: f32 = 8.0;
    const LIMIT: usize = 1024;
    const HISTORY: usize = 8;
    for reverse in [false, true] {
        let mut store = EditorStore::new(EditorLimits {
            max_documents: 2,
            max_views: 2,
            max_document_bytes: LIMIT,
            max_undo_groups: HISTORY,
        })
        .unwrap();
        let mut views = Vec::new();
        for _ in 0..2 {
            let tab = TabId::new();
            let document = store
                .open_untitled(tab.clone(), "", "plaintext".into())
                .unwrap();
            views.push(
                store
                    .attach_view(
                        ViewKey {
                            window: "main".into(),
                            pane: PaneId::new(),
                            tab,
                        },
                        document,
                    )
                    .unwrap(),
            );
        }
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
        context.enable_accesskit();
        let mut render = |events| {
            let mut ids = Vec::new();
            let mut output = context.run_ui(
                egui::RawInput {
                    events,
                    screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, SCREEN)),
                    ..Default::default()
                },
                |ui| {
                    let mut order = [0, 1];
                    if reverse {
                        order.reverse();
                    }
                    for index in order {
                        let shown = ui
                            .scope_builder(
                                egui::UiBuilder::new()
                                    .id(egui::Id::new(("local-event-owner", index))),
                                |ui| {
                                    editor
                                        .show_with_input_route(
                                            ui,
                                            &mut store,
                                            views[index],
                                            false,
                                            |_, _, _| false,
                                            |response| {
                                                response.ctx.keyboard_input_route(response.id)
                                            },
                                        )
                                        .unwrap()
                                },
                            )
                            .inner;
                        assert!(shown.errors.is_empty());
                        ids.push((index, shown.response.id));
                    }
                },
            );
            output.textures_delta.clear();
            ids.sort_by_key(|(index, _)| *index);
            ids
        };
        let ids = render(Vec::new());
        context.memory_mut(|memory| memory.request_focus(ids[0].1));
        render(Vec::new());
        render(vec![
            Event::Ime(egui::ImeEvent::Preedit {
                text: "old-composition".into(),
                active_range_chars: None,
            }),
            Event::Text("suppressed".into()),
        ]);
        let focus = |index: usize| {
            Event::AccessKitActionRequest(egui::accesskit::ActionRequest {
                action: egui::accesskit::Action::Focus,
                target_tree: egui::accesskit::TreeId::ROOT,
                target_node: ids[index].1.accesskit_id(),
                data: None,
            })
        };
        let preedit = Event::Ime(egui::ImeEvent::Preedit {
            text: "new-composition".into(),
            active_range_chars: None,
        });
        let expected = if is_cancel {
            render(vec![
                Event::Text("suppressed".into()),
                focus(1),
                preedit,
                focus(0),
                Event::Text("returned".into()),
            ]);
            ["returned", ""]
        } else {
            render(vec![
                Event::Ime(egui::ImeEvent::Commit("before".into())),
                focus(1),
                preedit,
                Event::Text("suppressed".into()),
                Event::Ime(egui::ImeEvent::Commit("after".into())),
            ]);
            ["before", "after"]
        };
        for (index, expected) in expected.into_iter().enumerate() {
            assert!(
                store
                    .views()
                    .get(views[index])
                    .unwrap()
                    .composition
                    .is_none()
            );
            let document = store.views().get(views[index]).unwrap().document;
            assert_eq!(
                store
                    .documents()
                    .snapshot(document)
                    .unwrap()
                    .rope
                    .to_string(),
                expected,
                "reverse={reverse} view={index}"
            );
        }
    }
}
