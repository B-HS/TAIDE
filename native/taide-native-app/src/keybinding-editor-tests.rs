use super::*;
use crate::{
    host::HostCommand,
    keymap::{Context, Decision},
    presentation::message,
    terminal_surface::Views,
};
use eframe::egui::{self, Event, Id, Key};
use std::time::Instant;
use taide_model::{ids::ProjectId, locale::ResolvedLocale, paths::AppPaths, theme::ResolvedTheme};
use taide_native_ui::{icons::Icon, keybinding_editor::INSPECTION_CONTEXT_POLL};
use taide_runtime::AppState;

const SCREEN: [f32; 2] = [1000.0, 800.0];

fn locale(id: &str) -> ResolvedLocale {
    let json = match id {
        "en" => include_str!("../../../crates/taide-locale/resources/locales/en.json"),
        "ko" => include_str!("../../../crates/taide-locale/resources/locales/ko.json"),
        "ja" => include_str!("../../../crates/taide-locale/resources/locales/ja.json"),
        _ => unreachable!(),
    };
    ResolvedLocale {
        id: id.into(),
        name: id.into(),
        messages: serde_json::from_str(json).unwrap(),
        warnings: Vec::new(),
    }
}

fn theme() -> ResolvedTheme {
    let state = AppState::new(AppPaths::new(
        std::env::temp_dir().join(format!("taide-keybinding-ui-{}", ProjectId::new())),
    ));
    taide_runtime::theme_actions::theme_get(&state, "vscode-dark-modern".into()).unwrap()
}

fn raw(events: Vec<Event>) -> egui::RawInput {
    egui::RawInput {
        events,
        screen_rect: Some(egui::Rect::from_min_size(
            egui::Pos2::ZERO,
            egui::vec2(SCREEN[0], SCREEN[1]),
        )),
        ..Default::default()
    }
}

fn key(key: Key, command: bool) -> Event {
    Event::Key {
        key,
        physical_key: Some(key),
        pressed: true,
        repeat: false,
        modifiers: egui::Modifiers {
            command,
            mac_cmd: command,
            ..Default::default()
        },
    }
}

fn frame(
    editor: &mut Editor,
    context: &egui::Context,
    locale: &ResolvedLocale,
    raw: egui::RawInput,
    overrides: Option<&str>,
    enabled: bool,
) -> (Output, egui::FullOutput) {
    let mut result = Output::default();
    let mut drawing = context.run_ui(raw, |ui| {
        let output = editor.show(ui.ctx(), locale, overrides, enabled).unwrap();
        result.saves.extend(output.saves);
        result.warnings.extend(output.warnings);
        result.started_capture |= output.started_capture;
        let current_focus = context
            .memory(|memory| memory.focused())
            .and_then(|id| context.read_response(id))
            .map(|response| (response.id, response.rect, response.interact_rect));
        context
            .data_mut(|data| data.insert_temp(Id::new("keybinding-current-focus"), current_focus));
    });
    drawing.textures_delta.clear();
    (result, drawing)
}

fn text_position(output: &egui::FullOutput, value: &str) -> egui::Pos2 {
    output
        .shapes
        .iter()
        .find_map(|shape| {
            let egui::Shape::Text(text) = &shape.shape else {
                return None;
            };
            (text.galley.text() == value).then(|| text.pos + text.galley.size() * 0.5)
        })
        .unwrap_or_else(|| panic!("missing rendered text: {value}"))
}

fn icon_position(output: &egui::FullOutput, texture: egui::TextureId) -> egui::Pos2 {
    output
        .shapes
        .iter()
        .find_map(|shape| match &shape.shape {
            egui::Shape::Mesh(mesh) if mesh.texture_id == texture => {
                Some(mesh.calc_bounds().center())
            }
            egui::Shape::Rect(rect)
                if rect
                    .brush
                    .as_ref()
                    .is_some_and(|brush| brush.fill_texture_id == texture) =>
            {
                Some(rect.rect.center())
            }
            _ => None,
        })
        .expect("expected rendered keybinding icon")
}

fn click(
    editor: &mut Editor,
    context: &egui::Context,
    locale: &ResolvedLocale,
    position: egui::Pos2,
    overrides: Option<&str>,
) -> Output {
    let pointer = |pressed| {
        vec![
            Event::PointerMoved(position),
            Event::PointerButton {
                pos: position,
                button: egui::PointerButton::Primary,
                pressed,
                modifiers: egui::Modifiers::NONE,
            },
        ]
    };
    let (first, _) = frame(editor, context, locale, raw(pointer(true)), overrides, true);
    let (mut second, _) = frame(
        editor,
        context,
        locale,
        raw(pointer(false)),
        overrides,
        true,
    );
    assert!(first.saves.is_empty());
    second.started_capture |= first.started_capture;
    second
}

#[test]
fn keybinding_editor는_실제modal_버튼_focus_캡처_저장_검색과_창chord를_연결한다() {
    let theme = theme();
    let locale = locale("en");
    let context = egui::Context::default();
    let previous_focus = Id::new("synthetic-editor-focus");
    context.memory_mut(|memory| memory.request_focus(previous_focus));
    let mut editor = Editor::new(&theme, "en-US", true).unwrap();
    let now = Instant::now();
    editor.observe_closed(
        Context {
            editor: true,
            terminal: false,
        },
        now,
    );
    assert!(editor.inspection_context_keys().is_empty());
    editor.open(&context);
    assert!(editor.inspection_context_keys().is_empty());
    frame(&mut editor, &context, &locale, raw(Vec::new()), None, true);
    let (_, drawing) = frame(
        &mut editor,
        &context,
        &locale,
        raw(vec![Event::Text("font-size-up".into())]),
        None,
        true,
    );
    assert_eq!(editor.inspection(&context).query, "font-size-up");
    let change = text_position(&drawing, &message(&locale, "settings.keymapChange", &[]));
    assert!(context.content_rect().contains(change));
    let capture = click(&mut editor, &context, &locale, change, None);
    assert!(capture.started_capture && editor.is_capturing());
    let (output, _) = frame(&mut editor, &context, &locale, raw(Vec::new()), None, true);
    assert!(output.saves.is_empty());
    assert_eq!(
        context.memory(|memory| memory.focused()),
        editor.inspection_capture_focus()
    );
    let (output, _) = frame(
        &mut editor,
        &context,
        &locale,
        raw(vec![key(Key::X, false), Event::Text("x".into())]),
        None,
        true,
    );
    assert_eq!(
        output.warnings,
        [message(&locale, "settings.keymapModifierRequired", &[])]
    );
    assert_eq!(editor.inspection(&context).query, "font-size-up");
    let (output, _) = frame(
        &mut editor,
        &context,
        &locale,
        raw(vec![key(Key::K, true)]),
        None,
        true,
    );
    assert!(output.saves.is_empty());
    let (_, drawing) = frame(&mut editor, &context, &locale, raw(Vec::new()), None, true);
    let confirm = text_position(
        &drawing,
        &message(&locale, "settings.keymapChordConfirmSingle", &[]),
    );
    let output = click(&mut editor, &context, &locale, confirm, None);
    assert_eq!(output.saves.len(), 1);
    let encoded = output.saves[0].json().unwrap();
    assert!(encoded.contains("font-size-up") && encoded.contains("\"key\":\"k\""));
    let _command = HostCommand::Commands(crate::domains::commands::Command::SetKeymapOverrides(
        output.saves[0].clone(),
    ));
    assert!(!editor.is_capturing());
    let (_, drawing) = frame(
        &mut editor,
        &context,
        &locale,
        raw(Vec::new()),
        Some(&encoded),
        true,
    );
    let reset = icon_position(
        &drawing,
        editor.inspection_icon_texture(Icon::Reset).unwrap(),
    );
    let output = click(&mut editor, &context, &locale, reset, Some(&encoded));
    assert_eq!(output.saves.len(), 1);
    assert_eq!(output.saves[0].json().unwrap(), "[]");
    let (_, drawing) = frame(&mut editor, &context, &locale, raw(Vec::new()), None, true);
    let search = text_position(
        &drawing,
        &message(&locale, "settings.keymapSearchByKey", &[]),
    );
    let output = click(&mut editor, &context, &locale, search, None);
    assert!(output.started_capture && editor.inspection(&context).query.is_empty());
    frame(&mut editor, &context, &locale, raw(Vec::new()), None, true);
    frame(
        &mut editor,
        &context,
        &locale,
        raw(vec![key(Key::S, true)]),
        None,
        true,
    );
    assert!(editor.inspection_has_searched_key());
    assert!(
        editor
            .inspection_visible_row_ids(&locale)
            .iter()
            .any(|id| *id == "save")
    );
    frame(
        &mut editor,
        &context,
        &locale,
        raw(vec![key(Key::Escape, false)]),
        None,
        true,
    );
    assert!(editor.is_open() && !editor.is_capturing() && !editor.inspection_has_searched_key());
    frame(
        &mut editor,
        &context,
        &locale,
        raw(vec![
            Event::Ime(egui::ImeEvent::Preedit {
                text: "가".into(),
                active_range_chars: None,
            }),
            key(Key::Escape, false),
        ]),
        None,
        true,
    );
    assert!(editor.is_open());
    frame(
        &mut editor,
        &context,
        &locale,
        raw(vec![Event::Ime(egui::ImeEvent::Preedit {
            text: String::new(),
            active_range_chars: None,
        })]),
        None,
        true,
    );
    frame(
        &mut editor,
        &context,
        &locale,
        raw(vec![key(Key::Escape, false)]),
        None,
        false,
    );
    assert!(editor.is_open());
    frame(
        &mut editor,
        &context,
        &locale,
        raw(vec![key(Key::Escape, false)]),
        None,
        true,
    );
    assert!(!editor.is_open() && editor.inspection(&context).query.is_empty());
    assert_eq!(
        context.memory(|memory| memory.focused()),
        Some(previous_focus)
    );
    editor.observe_closed(
        Context {
            editor: true,
            terminal: false,
        },
        now,
    );
    editor.observe_closed(
        Context {
            editor: false,
            terminal: true,
        },
        now + INSPECTION_CONTEXT_POLL / 2,
    );
    assert_eq!(editor.inspection_context_keys(), ["editorTextFocus"]);
    editor.observe_closed(
        Context {
            editor: false,
            terminal: true,
        },
        now + INSPECTION_CONTEXT_POLL,
    );
    assert_eq!(editor.inspection_context_keys(), ["terminalFocus"]);
    editor.open(&context);
    editor.observe_closed(Context::default(), now + INSPECTION_CONTEXT_POLL * 2);
    assert_eq!(editor.inspection_context_keys(), ["terminalFocus"]);

    let key_context = egui::Context::default();
    let mut views = Views::default();
    let mut actions = Vec::new();
    for event in [key(Key::K, true), key(Key::S, true)] {
        let mut drawing = key_context.run_ui(raw(vec![event]), |ui| {
            let events = ui.input_mut(|input| std::mem::take(&mut input.events));
            for (index, event) in events.iter().enumerate() {
                assert!(
                    views
                        .route_keymap(
                            crate::keymap::Route {
                                context: ui.ctx(),
                                event,
                                index,
                                scope: Context::default(),
                                composing: false,
                                overrides: None
                            },
                            &mut actions,
                            false
                        )
                        .unwrap()
                );
            }
        });
        drawing.textures_delta.clear();
    }
    assert_eq!(actions, ["open-keybindings-editor"]);
    assert!(crate::shell_keymap::supports(&actions[0]));
    let mut map = crate::keymap::Keymap::new().unwrap();
    assert_eq!(
        map.decide_egui(&key(Key::K, true), Context::default(), false, now),
        Decision::EnterChord
    );
    let mut maps = crate::keymap::Windows::default();
    let mut drawing = key_context.run_ui(raw(vec![key(Key::K, true)]), |ui| {
        let event = key(Key::K, true);
        assert!(
            maps.route(
                crate::keymap::Route {
                    context: ui.ctx(),
                    event: &event,
                    index: 0,
                    scope: Context::default(),
                    composing: false,
                    overrides: None
                },
                |decision| matches!(decision, Decision::EnterChord)
            )
            .unwrap()
        );
        maps.clear_chord(ui.ctx().viewport_id());
        assert!(
            !maps
                .route(
                    crate::keymap::Route {
                        context: ui.ctx(),
                        event: &key(Key::Z, false),
                        index: 1,
                        scope: Context::default(),
                        composing: false,
                        overrides: None
                    },
                    |decision| matches!(decision, Decision::ResolveChord(_))
                )
                .unwrap()
        );
    });
    drawing.textures_delta.clear();
    for id in ["ko", "ja"] {
        let translated = self::locale(id);
        let (_, drawing) = frame(
            &mut editor,
            &context,
            &translated,
            raw(Vec::new()),
            None,
            true,
        );
        text_position(
            &drawing,
            &message(&translated, "settings.keymapEditorTitle", &[]),
        );
    }
}
