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

const USER_KEYS_ON_ADDED_DEFAULTS: &str = r#"[{"actionId":"view.welcome","key":"j","mods":["mod"]},{"actionId":"monaco.editor.action.deleteLines","key":"m","mods":["mod","shift"]},{"actionId":"app.openSettingsFile","key":"s","mods":["mod","alt"]},{"actionId":"tab.moveToNewWindow","key":"n","mods":["mod"]},{"actionId":"save","key":"w","mods":["mod","shift"]}]"#;
const DELETE_LINES: &str = "monaco.editor.action.deleteLines";

fn chorded(name: &str, shift: bool, alt: bool) -> KeyEvent<'_> {
    let mut event = key(name, true);
    event.modifiers.shift = shift;
    event.modifiers.alt = alt;
    event
}

fn contexts() -> [Context; 3] {
    [(false, false), (true, false), (false, true)]
        .map(|(terminal, editor)| Context { terminal, editor })
}

#[test]
fn 저장된_사용자_단축키는_native가_더한_기본_키보다_앞서고_편집기_동작은_편집기에서만_앞선다() {
    let now = Instant::now();
    let mut map = Keymap::new().unwrap();
    let dispatched = |id: &str| Decision::Dispatch(id.into());
    for context in contexts() {
        for (event, id) in [
            (chorded("j", false, false), "view.togglePanel"),
            (chorded("m", true, false), "view.toggleProblems"),
            (chorded("s", false, true), "file.saveAll"),
            (chorded("n", false, false), "file.newUntitled"),
            (chorded("w", true, false), "window.close"),
        ] {
            assert_eq!(map.decide(&event, context, true, now), dispatched(id));
        }
    }
    map.update(Some(USER_KEYS_ON_ADDED_DEFAULTS));
    for context in contexts() {
        for (event, id) in [
            (chorded("j", false, false), "view.welcome"),
            (chorded("s", false, true), "app.openSettingsFile"),
            (chorded("n", false, false), "tab.moveToNewWindow"),
            (chorded("w", true, false), "save"),
        ] {
            assert_eq!(map.decide(&event, context, true, now), dispatched(id));
        }
        let delete = chorded("m", true, false);
        let decision = map.decide(&delete, context, true, now);
        if context.editor {
            assert_eq!(decision, Decision::None);
            assert_eq!(
                map.decide_editor(&delete, true, now),
                dispatched(DELETE_LINES)
            );
        } else {
            assert_eq!(decision, dispatched("view.toggleProblems"));
        }
    }
}

#[test]
fn 해제하거나_chord로_둔_사용자_항목은_native_기본_키를_막지_않고_사용자가_다시_정한_native_항목은_그대로_앱_키다()
 {
    let now = Instant::now();
    let mut map = Keymap::new().unwrap();
    let panel = Decision::Dispatch("view.togglePanel".into());
    for overrides in [
        r#"[{"actionId":"view.welcome","key":"","mods":[]}]"#,
        r#"[{"actionId":"view.welcome","key":"j","mods":["mod"],"chord":{"key":"x","mods":["mod"]}}]"#,
        r#"[{"actionId":"monaco.editor.action.goToLocation","key":"j","mods":["mod"]}]"#,
        r#"[{"actionId":"view.welcome","key":"j","mods":["mod"]},{"actionId":"view.togglePanel","key":"j","mods":["mod"]}]"#,
    ] {
        map.update(Some(overrides));
        for context in contexts() {
            assert_eq!(
                map.decide(&key("j", true), context, true, now),
                panel,
                "{overrides}"
            );
        }
    }
}

#[test]
fn native가_더한_chord도_사용자가_같은_키에_둔_앱_항목과_편집기_동작에_양보한다() {
    let now = Instant::now();
    let mut map = Keymap::new().unwrap();
    let second = {
        let mut event = key("Enter", true);
        event.modifiers.meta = false;
        event.modifiers.shift = true;
        event
    };
    let editor = Context {
        editor: true,
        terminal: false,
    };
    let resolved = |map: &mut Keymap, context: Context| {
        if context.editor {
            assert_eq!(
                map.decide_editor(&key("k", true), true, now),
                Decision::EnterChord
            );
            return map.decide_editor(&second, true, now);
        }
        assert_eq!(
            map.decide(&key("k", true), context, true, now),
            Decision::EnterChord
        );
        map.decide(&second, context, true, now)
    };
    for context in [Context::default(), editor] {
        assert_eq!(
            resolved(&mut map, context),
            Decision::ResolveChord("tab.togglePin".into())
        );
    }
    map.update(Some(
        r#"[{"actionId":"navigation.back","key":"k","mods":["mod"],"chord":{"key":"Enter","mods":["shift"]}},{"actionId":"monaco.editor.action.deleteLines","key":"k","mods":["mod"],"chord":{"key":"Enter","mods":["shift"]}}]"#,
    ));
    assert_eq!(
        resolved(&mut map, Context::default()),
        Decision::ResolveChord("navigation.back".into())
    );
    assert_eq!(
        resolved(&mut map, editor),
        Decision::ResolveChord(DELETE_LINES.into())
    );
}

#[test]
fn 사용자_단축키에_밀려난_native_명령은_단축키_편집기_목록에서_원본처럼_서로의_충돌로_나온다() {
    let rows = catalog::rows(
        &catalog::Overrides::parse(Some(USER_KEYS_ON_ADDED_DEFAULTS)),
        true,
    )
    .unwrap();
    let index = catalog::ConflictIndex::new(&rows, true);
    let conflict = |id: &str| {
        index
            .find(rows.iter().find(|row| row.id == id).unwrap())
            .map(|row| row.id.as_str())
    };
    for (added, user) in [
        ("view.togglePanel", "view.welcome"),
        ("view.toggleProblems", DELETE_LINES),
        ("file.saveAll", "app.openSettingsFile"),
        ("file.newUntitled", "tab.moveToNewWindow"),
        ("window.close", "save"),
    ] {
        assert_eq!(conflict(added), Some(user));
        assert_eq!(conflict(user), Some(added));
    }
}

#[test]
fn 편집기에서_사용자가_정한_chord의_첫_키와_둘째_키는_native가_더한_기본_키에_빼앗기지_않는다() {
    let now = Instant::now();
    let editor = Context {
        editor: true,
        terminal: false,
    };
    let mut map = Keymap::new().unwrap();
    map.update(Some(
        r#"[{"actionId":"focus-group-left","key":"j","mods":["mod"],"chord":{"key":"n","mods":["mod"]}}]"#,
    ));
    assert_eq!(
        map.decide(&key("j", true), editor, true, now),
        Decision::None
    );
    assert_eq!(
        map.decide_editor(&key("j", true), true, now),
        Decision::EnterChord
    );
    assert_eq!(
        map.decide(&key("n", true), editor, true, now),
        Decision::None
    );
    assert_eq!(
        map.decide_editor(&key("n", true), true, now),
        Decision::ResolveChord("focus-group-left".into())
    );
    assert_eq!(
        map.decide(&key("n", true), editor, true, now),
        Decision::Dispatch("file.newUntitled".into())
    );
}
