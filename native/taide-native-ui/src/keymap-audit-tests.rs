use std::collections::{BTreeMap, BTreeSet};

use serde_json::Value;

use super::catalog::{Binding, Overrides, Row, rows};
use super::*;

const IS_MAC: bool = true;
const SCREEN: [f32; 2] = [640.0, 240.0];
const FOCUSES: [Focus; 3] = [Focus::Nothing, Focus::Editor, Focus::Terminal];
const EDITOR_CHORD_PREFIX: &str = "open-keybindings-editor";
const REPLACEMENT: &str = r#"{"key":"F9","mods":["mod","alt","shift"]}"#;
const MAC_SYSTEM_SHORTCUTS: [&str; 8] = [
    r#"{"key":"q","mods":["mod"]}"#,
    r#"{"key":"h","mods":["mod"]}"#,
    r#"{"key":"m","mods":["mod"]}"#,
    r#"{"key":"tab","mods":["mod"]}"#,
    r#"{"key":"tab","mods":["mod","shift"]}"#,
    r#"{"key":"space","mods":["mod"]}"#,
    r#"{"key":"`","mods":["mod"]}"#,
    r#"{"key":"`","mods":["mod","shift"]}"#,
];
const NON_MAC_LIST_KEY_OVERLAPS: [(&str, crate::ui_command_list::Navigation); 2] = [
    ("view.togglePanel", crate::ui_command_list::Navigation::Next),
    ("file.newUntitled", crate::ui_command_list::Navigation::Next),
];
const EDITOR_TEXT_FOCUS: &str = "editorTextFocus";
#[cfg(feature = "native-host")]
const MONACO_WIDGET_DEFAULTS: &str = include_str!("editor-widget-keymap-defaults.json");
#[cfg(feature = "native-host")]
const PLATFORMS: [(egui::os::OperatingSystem, &str); 3] = [
    (egui::os::OperatingSystem::Mac, "mac"),
    (egui::os::OperatingSystem::Windows, "win"),
    (egui::os::OperatingSystem::Nix, "linux"),
];

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Focus {
    Nothing,
    Editor,
    Terminal,
}

impl Focus {
    fn scope(self) -> Context {
        Context {
            terminal: self == Focus::Terminal,
            editor: self == Focus::Editor,
        }
    }

    fn home(row: &Row) -> Self {
        if row.is_monaco || row.when.as_deref() == Some(EDITOR_TEXT_FOCUS) {
            return Focus::Editor;
        }
        if row.when.as_deref() == Some("terminalFocus") {
            return Focus::Terminal;
        }
        Focus::Nothing
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum Outcome {
    Runs(String),
    ChordNoMatch,
    Consumed,
    Passes,
}

fn egui_key(key: &str) -> egui::Key {
    match key {
        "space" | "Space" => return egui::Key::Space,
        "↑" => return egui::Key::ArrowUp,
        "↓" => return egui::Key::ArrowDown,
        "←" => return egui::Key::ArrowLeft,
        "→" => return egui::Key::ArrowRight,
        _ => (),
    }
    egui::Key::from_name(key)
        .or_else(|| egui::Key::from_name(&key.to_uppercase()))
        .unwrap_or_else(|| panic!("no egui key for {key:?}"))
}

fn stage_event(stage: &Value, pressed: bool) -> egui::Event {
    platform_stage_event(stage, pressed, IS_MAC)
}

fn platform_stage_event(stage: &Value, pressed: bool, is_mac: bool) -> egui::Event {
    let key = egui_key(stage["key"].as_str().unwrap());
    let has = |name: &str| {
        stage["mods"]
            .as_array()
            .unwrap()
            .iter()
            .any(|value| value.as_str() == Some(name))
    };
    let control = has("ctrl") || (has("mod") && !is_mac);
    egui::Event::Key {
        key,
        physical_key: Some(key),
        pressed,
        repeat: false,
        modifiers: egui::Modifiers {
            alt: has("alt"),
            ctrl: control,
            shift: has("shift"),
            mac_cmd: has("mod") && is_mac,
            command: if is_mac { has("mod") } else { control },
        },
    }
}

struct Press {
    decisions: Vec<Decision>,
    handled: bool,
}

fn press_event(
    windows: &mut Windows,
    context: &egui::Context,
    event: &egui::Event,
    focus: Focus,
    overrides: Option<&str>,
) -> Press {
    let mut released = event.clone();
    if let egui::Event::Key { pressed, .. } = &mut released {
        *pressed = false;
    }
    let mut decisions = Vec::new();
    let mut handled = false;
    let mut output = context.run_ui(
        egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(SCREEN[0], SCREEN[1]),
            )),
            events: vec![event.clone(), released],
            ..Default::default()
        },
        |ui| {
            let event = ui.input(|input| input.events[0].clone());
            handled = windows
                .route(
                    Route {
                        context: ui.ctx(),
                        event: &event,
                        index: 0,
                        scope: focus.scope(),
                        composing: false,
                        overrides,
                    },
                    |decision| {
                        decisions.push(decision.clone());
                        !matches!(
                            decision,
                            Decision::None
                                | Decision::Ignore
                                | Decision::ObserveEditorPrefix
                                | Decision::DeferToEditor
                        )
                    },
                )
                .unwrap();
        },
    );
    output.textures_delta.clear();
    Press { decisions, handled }
}

fn resolved(decisions: &[Decision]) -> Option<String> {
    decisions.iter().find_map(|decision| match decision {
        Decision::Dispatch(id) | Decision::ResolveChord(id) => Some(id.clone()),
        _ => None,
    })
}

fn outcome(
    context: &egui::Context,
    binding: &Value,
    focus: Focus,
    overrides: Option<&str>,
) -> Outcome {
    platform_outcome(context, binding, focus, overrides, IS_MAC)
}

fn platform_outcome(
    context: &egui::Context,
    binding: &Value,
    focus: Focus,
    overrides: Option<&str>,
    is_mac: bool,
) -> Outcome {
    let mut windows = Windows::default();
    let first = press_event(
        &mut windows,
        context,
        &platform_stage_event(binding, true, is_mac),
        focus,
        overrides,
    );
    if let Some(id) = resolved(&first.decisions) {
        return Outcome::Runs(id);
    }
    let entered = first.decisions.iter().any(|decision| {
        matches!(
            decision,
            Decision::EnterChord | Decision::ObserveEditorPrefix
        )
    });
    let Some(second) = binding.get("chord").filter(|_| entered) else {
        return if first.handled {
            Outcome::Consumed
        } else {
            Outcome::Passes
        };
    };
    let second = press_event(
        &mut windows,
        context,
        &platform_stage_event(second, true, is_mac),
        focus,
        overrides,
    );
    match resolved(&second.decisions) {
        Some(id) => Outcome::Runs(id),
        None if second.decisions.contains(&Decision::NoMatch) => Outcome::ChordNoMatch,
        None if second.handled => Outcome::Consumed,
        None => Outcome::Passes,
    }
}

#[cfg(feature = "native-host")]
fn editor_widget_run(binding: &Value) -> Option<command_registry::Run> {
    use command_registry::{DocumentEdit, Run};
    if binding.get("chord").is_some() {
        return None;
    }
    let event = stage_event(binding, true);
    crate::editor_problems::shortcut(&event, false, false)
        .map(|command| Run::EditDocument(DocumentEdit::Problem(command)))
        .or_else(|| {
            crate::editor_completion::shortcut(&event, IS_MAC, false)
                .map(|command| Run::EditDocument(DocumentEdit::Completion(command)))
        })
}

#[cfg(not(feature = "native-host"))]
fn editor_widget_run(_: &Value) -> Option<command_registry::Run> {
    None
}

#[cfg(feature = "native-host")]
fn editor_widget_takes(binding: &Value, is_mac: bool) -> bool {
    let event = platform_stage_event(binding, true, is_mac);
    [false, true].into_iter().any(|visible| {
        crate::editor_problems::shortcut(&event, false, visible).is_some()
            || crate::editor_completion::shortcut(&event, is_mac, visible).is_some()
            || crate::editor_locations::shortcut(&event, false, visible).is_some()
    })
}

#[cfg(not(feature = "native-host"))]
fn editor_widget_takes(_: &Value, _: bool) -> bool {
    false
}

#[cfg(feature = "native-host")]
fn editor_widget_command(event: &egui::Event, is_mac: bool, visible: bool) -> Option<String> {
    use command_registry::{DocumentEdit, Execution, Run};
    let run = crate::editor_problems::shortcut(event, false, visible)
        .map(|command| Run::EditDocument(DocumentEdit::Problem(command)))
        .or_else(|| {
            crate::editor_completion::shortcut(event, is_mac, visible)
                .map(|command| Run::EditDocument(DocumentEdit::Completion(command)))
        })?;
    command_registry::registry()
        .unwrap()
        .commands()
        .iter()
        .find(|command| {
            command.editor_action_id().is_some()
                && matches!(command.execution, Execution::Native(native) if native == run)
        })
        .map(|command| command.id.clone())
}

fn command_list_step(binding: &Value, is_mac: bool) -> Option<crate::ui_command_list::Navigation> {
    let egui::Event::Key { key, modifiers, .. } = platform_stage_event(binding, true, is_mac)
    else {
        return None;
    };
    crate::ui_command_list::navigation(key, modifiers)
}

fn with_editor_widgets(row: &Row, binding: &Value, focus: Focus, outcome: Outcome) -> Outcome {
    if focus != Focus::Editor || outcome != Outcome::Passes || !row.is_monaco {
        return outcome;
    }
    let registered = command_registry::registry()
        .unwrap()
        .command(&row.id)
        .and_then(|command| match &command.execution {
            command_registry::Execution::Native(run) => Some(*run),
            command_registry::Execution::Unavailable => None,
        });
    match editor_widget_run(binding) {
        Some(run) if registered == Some(run) => Outcome::Runs(row.id.clone()),
        _ => outcome,
    }
}

fn app_single_stage_owner(row: &Row, focus: Focus) -> Option<String> {
    let map = Keymap::new().unwrap();
    let binding = row.effective_binding();
    let event = binding.event(IS_MAC);
    map.base
        .iter()
        .find(|entry| {
            entry.second.is_none()
                && entry.enabled(focus.scope())
                && entry.first.matches(&event, IS_MAC)
        })
        .map(|entry| entry.id.clone())
}

#[derive(Debug, PartialEq, Eq)]
enum Expected {
    Exactly(Outcome),
    NotThisRow,
}

impl Expected {
    fn accepts(&self, row: &Row, actual: &Outcome) -> bool {
        match self {
            Expected::Exactly(outcome) => outcome == actual,
            Expected::NotThisRow => *actual != Outcome::Runs(row.id.clone()),
        }
    }
}

fn expected(row: &Row, focus: Focus) -> Expected {
    let runs = || Expected::Exactly(Outcome::Runs(row.id.clone()));
    let binding = row.effective_binding().json();
    let has_chord = binding.get("chord").is_some();
    if !row.is_monaco {
        let is_enabled = Entry {
            id: row.id.clone(),
            first: Stage::parse(&binding).unwrap(),
            second: None,
            when: row.when.clone(),
        }
        .enabled(focus.scope());
        if !is_enabled {
            return Expected::NotThisRow;
        }
        if focus == Focus::Editor && has_chord {
            return if is_editor_group(&row.id) {
                runs()
            } else {
                Expected::Exactly(Outcome::ChordNoMatch)
            };
        }
        return runs();
    }
    if focus != Focus::Editor {
        return Expected::NotThisRow;
    }
    if let Some(owner) = app_single_stage_owner(row, focus) {
        return Expected::Exactly(Outcome::Runs(owner));
    }
    let map = Keymap::new().unwrap();
    let is_app_chord_prefix = map
        .base
        .iter()
        .find(|entry| entry.id == EDITOR_CHORD_PREFIX)
        .is_some_and(|entry| {
            entry
                .first
                .matches(&row.effective_binding().event(IS_MAC), IS_MAC)
        });
    if is_app_chord_prefix && !has_chord {
        return Expected::Exactly(Outcome::Passes);
    }
    runs()
}

fn audited_rows() -> Vec<Row> {
    rows(&Overrides::default(), IS_MAC)
        .unwrap()
        .into_iter()
        .filter(|row| !row.effective_binding().key().is_empty() && !row.is_unavailable)
        .collect()
}

fn mac_context() -> egui::Context {
    platform_context(IS_MAC)
}

fn platform_context(is_mac: bool) -> egui::Context {
    let context = egui::Context::default();
    context.set_os(if is_mac {
        egui::os::OperatingSystem::Mac
    } else {
        egui::os::OperatingSystem::Windows
    });
    context
}

#[test]
fn 키바인딩_편집기의_모든_기본_키는_포커스별로_원본_우선순위대로_실행된다() {
    let context = mac_context();
    let catalog = audited_rows();
    let app_ids = Keymap::new()
        .unwrap()
        .base
        .iter()
        .map(|entry| entry.id.clone())
        .collect::<BTreeSet<_>>();
    let audited_app_ids = catalog
        .iter()
        .filter(|row| !row.is_monaco)
        .map(|row| row.id.clone())
        .collect::<BTreeSet<_>>();
    assert_eq!(audited_app_ids, app_ids);
    let mut mismatches = BTreeMap::new();
    let mut table = Vec::new();
    for row in &catalog {
        let binding = row.effective_binding().json();
        for focus in FOCUSES {
            let actual = with_editor_widgets(
                row,
                &binding,
                focus,
                outcome(&context, &binding, focus, None),
            );
            let expected = expected(row, focus);
            table.push(format!(
                "{} | {} | {focus:?} | {actual:?}",
                row.id,
                row.effective_binding().label(IS_MAC)
            ));
            if !expected.accepts(row, &actual) {
                mismatches.insert((row.id.clone(), focus), (expected, actual));
            }
        }
    }
    println!("shortcut-audit rows={}\n{}", table.len(), table.join("\n"));
    let unavailable = rows(&Overrides::default(), IS_MAC)
        .unwrap()
        .into_iter()
        .filter(|row| row.is_unavailable && !row.effective_binding().key().is_empty())
        .map(|row| format!("{} {}", row.id, row.effective_binding().label(IS_MAC)))
        .collect::<Vec<_>>();
    println!(
        "shortcut-audit unavailable={}\n{}",
        unavailable.len(),
        unavailable.join("\n")
    );
    let map = Keymap::new().unwrap();
    let secondary = map
        .editor_base
        .iter()
        .filter(|binding| {
            binding
                .platform
                .as_deref()
                .is_none_or(|target| target == "mac")
        })
        .filter(|binding| {
            !catalog.iter().any(|row| {
                let mut label = row.effective_binding().json();
                let key = dom_key(egui_key(label["key"].as_str().unwrap()));
                label["key"] = Value::String(key.into());
                row.id == binding.entry.id
                    && label.get("chord").is_none()
                    && Stage::parse(&label)
                        .is_some_and(|stage| stage.same_keys(&binding.entry.first))
            }) && binding.entry.second.is_none()
        })
        .map(|binding| {
            format!(
                "{} {}",
                binding.entry.id,
                catalog::stage_label(&binding.entry.first, IS_MAC)
            )
        })
        .collect::<Vec<_>>();
    println!(
        "shortcut-audit editor-only={}\n{}",
        secondary.len(),
        secondary.join("\n")
    );
    assert!(
        mismatches.is_empty(),
        "{} mismatches: {mismatches:#?}",
        mismatches.len()
    );
}

#[test]
fn 재지정한_모든_행은_새_키로만_실행되고_옛_기본_키는_편집기_위젯으로도_실행되지_않는다() {
    let context = mac_context();
    let replacement: Value = serde_json::from_str(REPLACEMENT).unwrap();
    let binding = Binding::parse(&replacement).unwrap();
    let mut failures = BTreeMap::new();
    let mut checked = 0;
    for row in audited_rows() {
        let previous = row.effective_binding().json();
        let overrides = Overrides::default()
            .assign(&row.id, &binding)
            .json()
            .unwrap();
        let focus = Focus::home(&row);
        let rebound = with_editor_widgets(
            &row,
            &replacement,
            focus,
            outcome(&context, &replacement, focus, Some(&overrides)),
        );
        let old = with_editor_widgets(
            &row,
            &previous,
            focus,
            outcome(&context, &previous, focus, Some(&overrides)),
        );
        let runs = Outcome::Runs(row.id.clone());
        if rebound != runs || old == runs {
            failures.insert(row.id.clone(), (focus, rebound, old));
        }
        checked += 1;
    }
    assert!(checked > 0);
    assert!(
        failures.is_empty(),
        "{} failures of {checked}: {failures:#?}",
        failures.len()
    );
}

#[test]
fn 처리한_option_키_바로_뒤에_오는_그_키의_글자는_삼키고_넘긴_option_키의_글자는_그대로_둔다() {
    const OPTION_Z: &str = r#"{"key":"z","mods":["alt"]}"#;
    const OPTION_Z_TEXT: &str = "Ω";
    let context = mac_context();
    let binding: Value = serde_json::from_str(OPTION_Z).unwrap();
    let key = stage_event(&binding, true);
    let text = egui::Event::Text(OPTION_Z_TEXT.into());
    for (focus, handled) in [
        (Focus::Editor, true),
        (Focus::Terminal, false),
        (Focus::Nothing, false),
    ] {
        let mut windows = Windows::default();
        let mut outcomes = Vec::new();
        let mut output = context.run_ui(
            egui::RawInput {
                events: vec![key.clone(), text.clone()],
                ..Default::default()
            },
            |ui| {
                let events = ui.input(|input| input.events.clone());
                for (index, event) in events.iter().enumerate() {
                    outcomes.push(
                        windows
                            .route(
                                Route {
                                    context: ui.ctx(),
                                    event,
                                    index,
                                    scope: focus.scope(),
                                    composing: false,
                                    overrides: None,
                                },
                                |decision| matches!(decision, Decision::Dispatch(_)),
                            )
                            .unwrap(),
                    );
                }
            },
        );
        output.textures_delta.clear();
        assert_eq!(outcomes, [handled, handled], "{focus:?}");
    }
}

#[test]
fn 추가한_단축키는_키바인딩_편집기에_보이고_정의된_다른_어떤_단축키와도_겹치지_않는다() {
    let now = Instant::now();
    let replacement: Value = serde_json::from_str(REPLACEMENT).unwrap();
    let system_shortcuts = MAC_SYSTEM_SHORTCUTS
        .map(|shortcut| Stage::parse(&serde_json::from_str(shortcut).unwrap()).unwrap());
    for is_mac in [true, false] {
        let context = platform_context(is_mac);
        let rows = rows(&Overrides::default(), is_mac).unwrap();
        for addition in NATIVE_ADDITIONS {
            let id = addition.id;
            let value: Value = serde_json::from_str(addition.binding).unwrap();
            let row = rows
                .iter()
                .find(|row| row.id == id)
                .unwrap_or_else(|| panic!("{id}: the keybinding editor has no row"));
            assert_eq!(row.title_key, addition.title_key, "{id}");
            assert_eq!(
                row.category_key.as_deref(),
                Some(addition.category_key),
                "{id}"
            );
            assert_eq!(row.when.as_deref(), addition.when, "{id}");
            assert_eq!(
                row.command_id.is_some(),
                addition.command != AddedCommand::KeymapOnly,
                "{id}"
            );
            assert!(!row.is_unavailable && !row.is_monaco, "{id}");
            let has_key = is_mac || !addition.is_mac_only;
            if has_key {
                assert_eq!(row.effective_binding().json(), value, "{id} mac={is_mac}");
            } else {
                assert!(row.is_unassigned(), "{id}: no default key outside macOS");
            }
            let stage = Stage::parse(&value).unwrap();
            let chord = value.get("chord").and_then(Stage::parse);
            assert!(
                stage.command || stage.control || addition.when == Some(EDITOR_TEXT_FOCUS),
                "{id}: a key that types text outside the code editor"
            );
            assert!(
                !system_shortcuts
                    .iter()
                    .any(|system| system.same_keys(&stage)),
                "{id}: shadows a macOS system shortcut"
            );
            let runs = Outcome::Runs(id.into());
            let enabled = |when: Option<&str>, focus: Focus| {
                Entry {
                    id: id.into(),
                    first: stage.clone(),
                    second: None,
                    when: when.map(str::to_owned),
                }
                .enabled(focus.scope())
            };
            for focus in FOCUSES {
                let actual = platform_outcome(&context, &value, focus, None, is_mac);
                assert_eq!(
                    actual == runs,
                    has_key && enabled(addition.when, focus),
                    "{id} {focus:?} mac={is_mac}: {actual:?}"
                );
            }
            let rebound = Overrides::default()
                .assign(id, &Binding::parse(&replacement).unwrap())
                .json()
                .unwrap();
            let rebound_row = super::catalog::rows(&Overrides::parse(Some(&rebound)), is_mac)
                .unwrap()
                .into_iter()
                .find(|row| row.id == id)
                .unwrap();
            assert_eq!(rebound_row.effective_binding().json(), replacement, "{id}");
            for focus in FOCUSES {
                let actual =
                    platform_outcome(&context, &replacement, focus, Some(&rebound), is_mac);
                assert_eq!(
                    actual == runs,
                    enabled(rebound_row.when.as_deref(), focus),
                    "{id} rebound {focus:?} mac={is_mac}: {actual:?}"
                );
                assert_ne!(
                    platform_outcome(&context, &value, focus, Some(&rebound), is_mac),
                    runs,
                    "{id} old key after rebinding {focus:?} mac={is_mac}"
                );
            }
            if !has_key {
                continue;
            }
            let shares_second = |other: Option<&Stage>| match (&chord, other) {
                (Some(added), Some(other)) => added.same_keys(other),
                _ => true,
            };
            let event = row.effective_binding().event(is_mac);
            let mut map = Keymap::new().unwrap();
            let app_owners = map
                .base
                .iter()
                .filter(|entry| {
                    entry.id != id
                        && entry.first.matches(&event, is_mac)
                        && shares_second(entry.second.as_ref())
                })
                .map(|entry| entry.id.as_str())
                .collect::<Vec<_>>();
            assert!(app_owners.is_empty(), "{id} mac={is_mac}: {app_owners:?}");
            let editor_event = KeyEvent {
                key: event.key,
                code: event.code,
                modifiers: if is_mac {
                    event.modifiers
                } else {
                    Modifiers {
                        meta: event.modifiers.control,
                        control: event.modifiers.meta,
                        ..event.modifiers
                    }
                },
                repeat: false,
                composing: false,
            };
            let editor_owners = map
                .editor_base
                .iter()
                .filter(|binding| {
                    binding
                        .platform
                        .as_deref()
                        .is_none_or(|target| (target == "mac") == is_mac)
                })
                .filter(|binding| {
                    binding.entry.first.matches(&editor_event, true)
                        && shares_second(binding.entry.second.as_ref())
                })
                .map(|binding| binding.entry.id.as_str())
                .collect::<Vec<_>>();
            assert!(
                editor_owners.is_empty(),
                "{id} mac={is_mac}: {editor_owners:?}"
            );
            if chord.is_none() {
                assert_eq!(
                    map.decide_editor(&event, is_mac, now),
                    Decision::None,
                    "{id} mac={is_mac}"
                );
            }
            let row_owners = rows
                .iter()
                .filter(|other| {
                    let binding = other.effective_binding();
                    other.id != id
                        && !binding.key().is_empty()
                        && binding.matches(&event, is_mac)
                        && shares_second(
                            binding.json().get("chord").and_then(Stage::parse).as_ref(),
                        )
                })
                .map(|other| other.id.as_str())
                .collect::<Vec<_>>();
            let label_overlaps = NON_MAC_LABEL_OVERLAPS
                .iter()
                .filter(|(added, _)| !is_mac && *added == id)
                .map(|(_, row)| *row)
                .collect::<Vec<_>>();
            assert_eq!(row_owners, label_overlaps, "{id} mac={is_mac}");
            for overlap in &label_overlaps {
                let row = rows.iter().find(|row| row.id == *overlap).unwrap();
                assert!(row.is_monaco && row.binding.key().is_empty(), "{overlap}");
                assert!(
                    row.default_binding_label
                        .as_deref()
                        .is_some_and(|label| label.starts_with('⌃')),
                    "{overlap}: a macOS-only label read as Ctrl elsewhere"
                );
            }
            assert!(
                !editor_widget_takes(&value, is_mac),
                "{id} mac={is_mac}: an editor widget shortcut"
            );
        }
    }
}

#[test]
fn 추가한_단축키가_앱_키로_가리는_명령_목록_키는_다른_os의_ctrl_n과_ctrl_j_다음_키뿐이다() {
    let map = Keymap::new().unwrap();
    for is_mac in [true, false] {
        let context = platform_context(is_mac);
        let rows = rows(&Overrides::default(), is_mac).unwrap();
        let mut shadowed = Vec::new();
        for addition in NATIVE_ADDITIONS {
            let id = addition.id;
            if !is_mac && addition.is_mac_only {
                continue;
            }
            let value: Value = serde_json::from_str(addition.binding).unwrap();
            let Some(step) = command_list_step(&value, is_mac) else {
                continue;
            };
            if value.get("chord").is_some() {
                let event = rows
                    .iter()
                    .find(|row| row.id == id)
                    .unwrap()
                    .effective_binding()
                    .event(is_mac);
                assert!(
                    map.base.iter().any(|entry| {
                        entry.second.is_some()
                            && entry.first.matches(&event, is_mac)
                            && NATIVE_ADDITIONS.iter().all(|added| added.id != entry.id)
                    }),
                    "{id} mac={is_mac}: no original chord starts with this command list key"
                );
                continue;
            }
            assert_eq!(
                platform_outcome(&context, &value, Focus::Nothing, None, is_mac),
                Outcome::Runs(id.into()),
                "{id} mac={is_mac}: the app keymap takes the key before the command list"
            );
            shadowed.push((id, step));
        }
        let expected = if is_mac {
            Vec::new()
        } else {
            NON_MAC_LIST_KEY_OVERLAPS.to_vec()
        };
        assert_eq!(shadowed, expected, "mac={is_mac}");
    }
}

#[test]
fn 창과_탭_네_기본_키는_원본_표기_규칙대로_보이고_전체_화면만_mac_밖에서_키가_없다() {
    for (id, mac, other) in [
        ("tab.moveToNewWindow", "⇧⌘N", "Ctrl+Shift+N"),
        ("window.close", "⇧⌘W", "Ctrl+Shift+W"),
        ("window.toggleFullScreen", "⌃⌘F", ""),
        ("tab.togglePin", "⌘K ⇧ENTER", "Ctrl+K Shift+ENTER"),
    ] {
        for (is_mac, expected) in [(true, mac), (false, other)] {
            let rows = rows(&Overrides::default(), is_mac).unwrap();
            let binding = rows
                .iter()
                .find(|row| row.id == id)
                .unwrap()
                .effective_binding();
            let label = if binding.key().is_empty() {
                String::new()
            } else {
                binding.label(is_mac)
            };
            assert_eq!(label, expected, "{id} mac={is_mac}");
        }
    }
}

#[test]
fn 뒤로_앞으로_기본_키는_mac에서만_ctrl_빼기이고_cmd_빼기와_다른_os의_ctrl_빼기는_글꼴_줄이기로_남으며_터미널에서는_넘긴다()
 {
    const BACK: &str = "navigation.back";
    const FORWARD: &str = "navigation.forward";
    const FONT_SIZE_DOWN: &str = "font-size-down";
    let control_minus: Value = serde_json::from_str(r#"{"key":"-","mods":["ctrl"]}"#).unwrap();
    let control_shift_minus: Value =
        serde_json::from_str(r#"{"key":"-","mods":["ctrl","shift"]}"#).unwrap();
    let command_minus: Value = serde_json::from_str(r#"{"key":"-","mods":["mod"]}"#).unwrap();
    for (id, mac) in [(BACK, "⌃-"), (FORWARD, "⌃⇧-")] {
        for (is_mac, expected) in [(true, mac), (false, "")] {
            let rows = rows(&Overrides::default(), is_mac).unwrap();
            let binding = rows
                .iter()
                .find(|row| row.id == id)
                .unwrap()
                .effective_binding();
            let label = if binding.key().is_empty() {
                String::new()
            } else {
                binding.label(is_mac)
            };
            assert_eq!(label, expected, "{id} mac={is_mac}");
        }
    }
    let mac = platform_context(true);
    for focus in [Focus::Nothing, Focus::Editor] {
        for (binding, id) in [
            (&control_minus, BACK),
            (&control_shift_minus, FORWARD),
            (&command_minus, FONT_SIZE_DOWN),
        ] {
            assert_eq!(
                platform_outcome(&mac, binding, focus, None, true),
                Outcome::Runs(id.into()),
                "{id} {focus:?}"
            );
        }
    }
    for binding in [&control_minus, &control_shift_minus] {
        assert_eq!(
            platform_outcome(&mac, binding, Focus::Terminal, None, true),
            Outcome::Passes,
            "{binding}"
        );
    }
    let other = platform_context(false);
    for focus in FOCUSES {
        assert_eq!(
            platform_outcome(&other, &control_minus, focus, None, false),
            Outcome::Runs(FONT_SIZE_DOWN.into()),
            "{focus:?}"
        );
        assert!(
            !matches!(
                platform_outcome(&other, &control_shift_minus, focus, None, false),
                Outcome::Runs(id) if id == BACK || id == FORWARD
            ),
            "{focus:?}"
        );
    }
}

#[test]
fn 탭_고정_chord는_다른_cmd_k_chord와_같은_대기_표시를_보이고_편집기에서도_실행되며_터미널에서는_cmd_k를_넘긴다()
 {
    const PIN: &str = "tab.togglePin";
    const WAITING: &str = "⌘K";
    let context = mac_context();
    let defaults: Vec<Value> = serde_json::from_str(DEFAULTS).unwrap();
    let binding = |id: &str| {
        defaults
            .iter()
            .find(|entry| entry["id"] == id)
            .cloned()
            .unwrap()
    };
    let pin = binding(PIN);
    for focus in [Focus::Nothing, Focus::Editor] {
        let waiting = ["toggle-zen-mode", PIN].map(|id| {
            let mut windows = Windows::default();
            let first = press_event(
                &mut windows,
                &context,
                &stage_event(&binding(id), true),
                focus,
                None,
            );
            assert_eq!(resolved(&first.decisions), None, "{id} {focus:?}");
            windows
                .chord_status(&context, Instant::now(), IS_MAC)
                .shortcut
        });
        assert_eq!(waiting[0].as_deref(), Some(WAITING), "{focus:?}");
        assert_eq!(waiting[1], waiting[0], "{focus:?}");
        assert_eq!(
            outcome(&context, &pin, focus, None),
            Outcome::Runs(PIN.into()),
            "{focus:?}"
        );
    }
    let mut windows = Windows::default();
    let first = press_event(
        &mut windows,
        &context,
        &stage_event(&pin, true),
        Focus::Terminal,
        None,
    );
    assert!(!first.handled);
    assert_eq!(first.decisions, [Decision::None]);
    assert_eq!(
        windows
            .chord_status(&context, Instant::now(), IS_MAC)
            .shortcut,
        None
    );
}

#[cfg(feature = "native-host")]
#[test]
fn 재지정한_위젯_처리_편집기_동작은_모든_플랫폼에서_monaco의_기본_키와_보조_키를_모두_내려놓는다() {
    let defaults: Vec<Value> = serde_json::from_str(MONACO_WIDGET_DEFAULTS).unwrap();
    let replacement: Value = serde_json::from_str(REPLACEMENT).unwrap();
    let binding = Binding::parse(&replacement).unwrap();
    let map = Keymap::new().unwrap();
    let widget_owned = map
        .commands
        .commands()
        .iter()
        .filter(|command| {
            command.editor_action_id().is_some()
                && command.is_registered(IS_MAC)
                && matches!(command.execution, command_registry::Execution::Native(_))
                && command.default_binding_label.is_some()
                && !map
                    .editor_base
                    .iter()
                    .any(|binding| binding.entry.id == command.id)
        })
        .map(|command| command.id.clone())
        .collect::<BTreeSet<_>>();
    let listed = defaults
        .iter()
        .map(|value| value["id"].as_str().unwrap().to_owned())
        .collect::<BTreeSet<_>>();
    assert_eq!(listed, widget_owned);
    let mut failures = Vec::new();
    let mut checked = 0;
    for (os, platform) in PLATFORMS {
        let is_mac = os == egui::os::OperatingSystem::Mac;
        let context = egui::Context::default();
        context.set_os(os);
        let platform_defaults = defaults
            .iter()
            .filter(|value| value["platform"] == platform)
            .collect::<Vec<_>>();
        for value in &platform_defaults {
            assert_eq!(
                editor_widget_command(&platform_stage_event(value, true, is_mac), is_mac, false)
                    .as_deref(),
                value["id"].as_str(),
                "{platform} {value}: the editor widget runs this Monaco default"
            );
        }
        for id in &listed {
            let overrides = Overrides::default().assign(id, &binding).json().unwrap();
            let rebound = press_event(
                &mut Windows::default(),
                &context,
                &platform_stage_event(&replacement, true, is_mac),
                Focus::Editor,
                Some(&overrides),
            );
            if resolved(&rebound.decisions).as_deref() != Some(id.as_str()) {
                failures.push(format!("{platform} {id}: new key {:?}", rebound.decisions));
            }
            for value in &platform_defaults {
                let event = platform_stage_event(value, true, is_mac);
                let owner = value["id"].as_str().unwrap();
                let before = press_event(
                    &mut Windows::default(),
                    &context,
                    &event,
                    Focus::Editor,
                    None,
                );
                let after = press_event(
                    &mut Windows::default(),
                    &context,
                    &event,
                    Focus::Editor,
                    Some(&overrides),
                );
                let label = format!("{platform} rebound={id} default={value}");
                if owner != id {
                    if (before.handled, &before.decisions) != (after.handled, &after.decisions) {
                        failures.push(format!(
                            "{label}: another action's default changed {:?} -> {:?}",
                            before.decisions, after.decisions
                        ));
                    }
                    continue;
                }
                checked += 1;
                let reaches_widget = !after.handled;
                if reaches_widget || resolved(&after.decisions).as_deref() == Some(owner) {
                    failures.push(format!("{label}: still runs {owner} {:?}", after.decisions));
                }
            }
        }
    }
    assert!(checked > 0);
    assert!(
        failures.is_empty(),
        "{} failures of {checked}: {failures:#?}",
        failures.len()
    );
}

#[cfg(feature = "native-host")]
#[test]
fn 편집기_위젯의_고정_단축키는_monaco_기본_키와_수식_키가_정확히_같을_때만_그_명령을_실행한다() {
    const EXTRA_MODIFIERS: [&str; 4] = ["alt", "shift", "ctrl", "mod"];
    let defaults: Vec<Value> = serde_json::from_str(MONACO_WIDGET_DEFAULTS).unwrap();
    let key_and_modifiers = |event: egui::Event| match event {
        egui::Event::Key { key, modifiers, .. } => (key, modifiers),
        other => panic!("not a key event: {other:?}"),
    };
    let mut failures = Vec::new();
    let mut checked = 0;
    for (os, platform) in PLATFORMS {
        let is_mac = os == egui::os::OperatingSystem::Mac;
        let platform_defaults = defaults
            .iter()
            .filter(|value| value["platform"] == platform)
            .collect::<Vec<_>>();
        for value in &platform_defaults {
            let id = value["id"].as_str().unwrap();
            let mods = value["mods"]
                .as_array()
                .unwrap()
                .iter()
                .map(|modifier| modifier.as_str().unwrap())
                .collect::<Vec<_>>();
            let extras = EXTRA_MODIFIERS
                .into_iter()
                .filter(|modifier| !mods.contains(modifier))
                .collect::<Vec<_>>();
            for mask in 1..1_u32 << extras.len() {
                let widened_mods = mods
                    .iter()
                    .copied()
                    .chain(
                        extras
                            .iter()
                            .enumerate()
                            .filter(|(bit, _)| mask & (1 << bit) != 0)
                            .map(|(_, modifier)| *modifier),
                    )
                    .collect::<Vec<_>>();
                let widened = serde_json::json!({ "key": value["key"], "mods": widened_mods });
                let event = platform_stage_event(&widened, true, is_mac);
                let pressed = key_and_modifiers(event.clone());
                let is_own_default = platform_defaults.iter().any(|other| {
                    other["id"] == id
                        && key_and_modifiers(platform_stage_event(other, true, is_mac)) == pressed
                });
                if is_own_default {
                    continue;
                }
                for visible in [false, true] {
                    checked += 1;
                    if editor_widget_command(&event, is_mac, visible).as_deref() == Some(id) {
                        failures.push(format!(
                            "{platform} default={value} widened={widened_mods:?} visible={visible}: still runs {id}"
                        ));
                    }
                }
            }
        }
    }
    assert!(checked > 0);
    assert!(
        failures.is_empty(),
        "{} failures of {checked}: {failures:#?}",
        failures.len()
    );
}
