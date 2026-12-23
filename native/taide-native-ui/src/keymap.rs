use std::collections::{HashMap, HashSet};
use std::time::Duration;

use super::Instant;
use super::command_registry;

use serde_json::Value;
use taide_model::error::{AppError, AppResult};

const DEFAULTS: &str = include_str!("keymap-defaults.json");
const EDITOR_DEFAULTS: &str = include_str!("editor-keymap-defaults.json");
const EDITOR_WIDGET_DEFAULTS: &str = include_str!("editor-widget-keymap-defaults.json");
#[path = "keybinding-catalog.rs"]
pub mod catalog;
const CHORD_TIMEOUT: Duration = Duration::from_secs(5);
const NO_MATCH_DURATION: Duration = Duration::from_millis(1500);
const SHOW_HOVER: &str = "monaco.editor.action.showHover";
const EDITOR_GROUPS: [&str; 7] = [
    "focus-group-left",
    "focus-group-right",
    "focus-group-up",
    "focus-group-down",
    "move-tab-to-group-left",
    "move-tab-to-group-right",
    "close-all-tabs",
];
const NATIVE_EDITOR_GROUPS: [&str; 1] = ["tab.togglePin"];
const MODIFIER_ONLY: [&str; 10] = [
    "Shift",
    "Control",
    "Alt",
    "Meta",
    "AltGraph",
    "CapsLock",
    "NumLock",
    "ScrollLock",
    "OS",
    "Fn",
];
/// How a [`NativeAddition`] relates to the original command registry (`keybinding-commands.json`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AddedCommand {
    /// A keymap row of the keybinding editor without a command.
    KeymapOnly,
    /// An original command that gains this default key through a keymap entry of the same id.
    Original,
    /// A command appended after the original registry, run through a keymap entry of the same id.
    Appended,
}

/// A default shortcut appended after the original app keymap (`keymap-defaults.json`).
#[derive(Clone, Copy, Debug)]
pub struct NativeAddition {
    pub id: &'static str,
    pub title_key: &'static str,
    pub category_key: &'static str,
    pub binding: &'static str,
    pub when: Option<&'static str>,
    pub command: AddedCommand,
    /// Whether [`NativeAddition::binding`] is the default only on macOS; elsewhere the row starts
    /// unassigned because the `mod` to Ctrl substitution would land on an existing app key.
    pub is_mac_only: bool,
}

#[cfg(test)]
pub(crate) const NON_MAC_LABEL_OVERLAPS: [(&str, &str); 3] = [
    (
        "view.toggleProblems",
        "monaco.editor.action.toggleTabFocusMode",
    ),
    ("view.togglePanel", "monaco.editor.action.joinLines"),
    ("tab.togglePin", "monaco.deleteAllRight"),
];

/// Every shortcut and command added on top of the original app keymap and command registry, in
/// the order they follow the original entries of both catalogs.
pub const NATIVE_ADDITIONS: [NativeAddition; 14] = [
    NativeAddition {
        id: "open-folder",
        title_key: "app.openFolder",
        category_key: "keymap.category.file",
        binding: r#"{"key":"o","mods":["mod"]}"#,
        when: None,
        command: AddedCommand::KeymapOnly,
        is_mac_only: false,
    },
    NativeAddition {
        id: "settings.open",
        title_key: "settings.title",
        category_key: "keymap.category.app",
        binding: r#"{"key":",","mods":["mod"]}"#,
        when: None,
        command: AddedCommand::Original,
        is_mac_only: false,
    },
    NativeAddition {
        id: "view.toggleWordWrap",
        title_key: "keymap.toggleWordWrap",
        category_key: "keymap.category.view",
        binding: r#"{"key":"z","mods":["alt"]}"#,
        when: Some("editorTextFocus"),
        command: AddedCommand::Appended,
        is_mac_only: false,
    },
    NativeAddition {
        id: "view.toggleProblems",
        title_key: "problems.toggleAriaLabel",
        category_key: "keymap.category.view",
        binding: r#"{"key":"m","mods":["mod","shift"]}"#,
        when: None,
        command: AddedCommand::Appended,
        is_mac_only: false,
    },
    NativeAddition {
        id: "view.togglePanel",
        title_key: "keymap.togglePanel",
        category_key: "keymap.category.view",
        binding: r#"{"key":"j","mods":["mod"]}"#,
        when: None,
        command: AddedCommand::Appended,
        is_mac_only: false,
    },
    NativeAddition {
        id: "file.newUntitled",
        title_key: "tab.newUntitledFile",
        category_key: "keymap.category.file",
        binding: r#"{"key":"n","mods":["mod"]}"#,
        when: None,
        command: AddedCommand::Appended,
        is_mac_only: false,
    },
    NativeAddition {
        id: "file.saveAs",
        title_key: "tab.saveAsTitle",
        category_key: "keymap.category.file",
        binding: r#"{"key":"s","mods":["mod","shift"]}"#,
        when: None,
        command: AddedCommand::Appended,
        is_mac_only: false,
    },
    NativeAddition {
        id: "file.saveAll",
        title_key: "keymap.saveAll",
        category_key: "keymap.category.file",
        binding: r#"{"key":"s","mods":["mod","alt"]}"#,
        when: None,
        command: AddedCommand::Appended,
        is_mac_only: false,
    },
    NativeAddition {
        id: "tab.moveToNewWindow",
        title_key: "tab.moveToNewWindow",
        category_key: "keymap.category.tab",
        binding: r#"{"key":"n","mods":["mod","shift"]}"#,
        when: None,
        command: AddedCommand::Original,
        is_mac_only: false,
    },
    NativeAddition {
        id: "window.close",
        title_key: "keymap.closeWindow",
        category_key: "keymap.category.window",
        binding: r#"{"key":"w","mods":["mod","shift"]}"#,
        when: None,
        command: AddedCommand::Appended,
        is_mac_only: false,
    },
    NativeAddition {
        id: "window.toggleFullScreen",
        title_key: "keymap.toggleFullScreen",
        category_key: "keymap.category.window",
        binding: r#"{"key":"f","mods":["ctrl","mod"]}"#,
        when: None,
        command: AddedCommand::Appended,
        is_mac_only: true,
    },
    NativeAddition {
        id: "tab.togglePin",
        title_key: "keymap.togglePinTab",
        category_key: "keymap.category.tab",
        binding: r#"{"key":"k","mods":["mod"],"chord":{"key":"Enter","mods":["shift"]}}"#,
        when: Some("!terminalFocus"),
        command: AddedCommand::Appended,
        is_mac_only: false,
    },
    NativeAddition {
        id: "navigation.back",
        title_key: "keymap.navigateBack",
        category_key: "keymap.category.editorNavigation",
        binding: r#"{"key":"-","mods":["ctrl"]}"#,
        when: Some("!terminalFocus"),
        command: AddedCommand::Appended,
        is_mac_only: true,
    },
    NativeAddition {
        id: "navigation.forward",
        title_key: "keymap.navigateForward",
        category_key: "keymap.category.editorNavigation",
        binding: r#"{"key":"-","mods":["ctrl","shift"]}"#,
        when: Some("!terminalFocus"),
        command: AddedCommand::Appended,
        is_mac_only: true,
    },
];

fn is_native_addition(id: &str) -> bool {
    NATIVE_ADDITIONS.iter().any(|addition| addition.id == id)
}

fn is_mac_only_default(id: &str) -> bool {
    NATIVE_ADDITIONS
        .iter()
        .any(|addition| addition.is_mac_only && addition.id == id)
}

fn is_editor_group(id: &str) -> bool {
    EDITOR_GROUPS.contains(&id) || NATIVE_EDITOR_GROUPS.contains(&id)
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Modifiers {
    pub meta: bool,
    pub control: bool,
    pub shift: bool,
    pub alt: bool,
}

pub struct KeyEvent<'event> {
    pub key: &'event str,
    pub code: Option<&'event str>,
    pub modifiers: Modifiers,
    pub repeat: bool,
    pub composing: bool,
}

#[derive(Clone, Copy, Default)]
pub struct Context {
    pub terminal: bool,
    pub editor: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct Stage {
    key: String,
    mods: Vec<Value>,
    command: bool,
    control: bool,
    shift: bool,
    alt: bool,
}

impl Stage {
    fn parse(value: &Value) -> Option<Self> {
        let key = value.get("key")?.as_str()?.to_owned();
        let mods = value.get("mods")?.as_array()?;
        let contains = |name| mods.iter().any(|value| value.as_str() == Some(name));
        Some(Self {
            key,
            mods: mods.clone(),
            command: contains("mod"),
            control: contains("ctrl"),
            shift: contains("shift"),
            alt: contains("alt"),
        })
    }

    fn matches(&self, event: &KeyEvent<'_>, is_mac: bool) -> bool {
        if self.key.is_empty() {
            return false;
        }
        let expected = canonical(&self.key);
        if expected != canonical(event.key) && expected != event_key(event) {
            return false;
        }
        event.modifiers
            == Modifiers {
                meta: self.command && is_mac,
                control: self.control || (self.command && !is_mac),
                shift: self.shift,
                alt: self.alt,
            }
    }

    fn matches_in_editor(&self, event: &KeyEvent<'_>, is_mac: bool) -> bool {
        let mut event = KeyEvent {
            key: event.key,
            code: event.code,
            modifiers: event.modifiers,
            repeat: event.repeat,
            composing: event.composing,
        };
        if !is_mac {
            std::mem::swap(&mut event.modifiers.meta, &mut event.modifiers.control);
        }
        self.matches(&event, true)
    }

    fn same_keys(&self, other: &Stage) -> bool {
        canonical(&self.key) == canonical(&other.key)
            && self.command == other.command
            && self.control == other.control
            && self.shift == other.shift
            && self.alt == other.alt
    }
}

#[derive(Clone)]
struct Entry {
    id: String,
    first: Stage,
    second: Option<Stage>,
    when: Option<String>,
}

impl Entry {
    fn apply_override(&mut self, value: &Value) {
        let Some(first) = Stage::parse(value) else {
            return;
        };
        if self.second.is_some()
            && (self.first.key.to_lowercase() != first.key.to_lowercase()
                || self.first.mods.len() != first.mods.len()
                || !self
                    .first
                    .mods
                    .iter()
                    .all(|modifier| first.mods.contains(modifier)))
        {
            self.when = None;
        }
        self.first = first;
        self.second = value.get("chord").and_then(Stage::parse);
    }

    fn enabled(&self, context: Context) -> bool {
        match self.when.as_deref() {
            None => true,
            Some("terminalFocus") => context.terminal,
            Some("!terminalFocus") => !context.terminal,
            Some("editorTextFocus") => context.editor,
            Some("!editorTextFocus") => !context.editor,
            Some(_) => false,
        }
    }
}

struct CommandBinding {
    id: String,
    first: Stage,
    second: Option<Stage>,
    is_mac_only: bool,
}

#[derive(Clone)]
struct EditorBinding {
    entry: Entry,
    platform: Option<String>,
    overridden: bool,
}

impl CommandBinding {
    fn matches(&self, event: &KeyEvent<'_>, is_mac: bool) -> bool {
        self.second.is_none() && (is_mac || !self.is_mac_only) && self.first.matches(event, is_mac)
    }
}

struct Pending {
    candidates: Vec<usize>,
    started: Instant,
}

struct EditorPending {
    prefix: Stage,
    started: Instant,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Decision {
    None,
    Ignore,
    EnterChord,
    NoMatch,
    Dispatch(String),
    ResolveChord(String),
    ObserveEditorPrefix,
    DeferToEditor,
    /// The built-in default of an editor action the user rebound: swallowed so the editor's own
    /// fallback shortcut for that action no longer runs it, like Monaco's `-command` unbind rule.
    Unbound,
}

pub struct Keymap {
    base: Vec<Entry>,
    entries: Vec<Entry>,
    rebound: HashSet<String>,
    overrides: Option<String>,
    pending: Option<Pending>,
    editor_deferral: Option<Instant>,
    editor_prefixes: Vec<Stage>,
    editor_pending: Option<EditorPending>,
    commands: &'static command_registry::Registry,
    command_bindings: Vec<CommandBinding>,
    editor_base: Vec<EditorBinding>,
    editor_bindings: Vec<EditorBinding>,
    editor_widget_defaults: Vec<EditorBinding>,
    editor_unbound: Vec<EditorBinding>,
}

struct Window {
    map: Keymap,
    frame: u64,
    decisions: HashMap<usize, Decision>,
    editor_decisions: HashMap<(usize, bool), (Decision, bool)>,
    claimed_text: Option<(usize, egui::Key, bool)>,
    no_match_until: Option<Instant>,
}

pub use super::status_chord::ChordStatus;

fn note_chord(
    window: &mut Window,
    context: &egui::Context,
    index: usize,
    decision: &Decision,
    now: Instant,
) {
    if matches!(decision, Decision::NoMatch) {
        window.no_match_until = Some(now + NO_MATCH_DURATION);
    }
    if match decision {
        Decision::EnterChord | Decision::ObserveEditorPrefix => true,
        Decision::Dispatch(action) | Decision::ResolveChord(action) => action == SHOW_HOVER,
        _ => false,
    } {
        crate::editor_documentation::keep_hover(context, index);
    }
    if !matches!(decision, Decision::None | Decision::Ignore) {
        context.request_repaint();
    }
}

#[derive(Default)]
pub struct Windows {
    windows: HashMap<egui::ViewportId, Window>,
}

pub struct Route<'event> {
    pub context: &'event egui::Context,
    pub event: &'event egui::Event,
    pub index: usize,
    pub scope: Context,
    pub composing: bool,
    pub overrides: Option<&'event str>,
}

impl Windows {
    pub fn route(
        &mut self,
        request: Route<'_>,
        handler: impl FnMut(&Decision) -> bool,
    ) -> AppResult<bool> {
        self.route_editor(request, false, handler)
    }

    pub fn route_editor(
        &mut self,
        request: Route<'_>,
        defer_defaults: bool,
        mut handler: impl FnMut(&Decision) -> bool,
    ) -> AppResult<bool> {
        use egui::Event;
        let Route {
            context,
            event,
            index,
            scope,
            composing,
            overrides,
        } = request;
        let frame = context.cumulative_frame_nr();
        let window = match self.windows.entry(context.viewport_id()) {
            std::collections::hash_map::Entry::Occupied(entry) => entry.into_mut(),
            std::collections::hash_map::Entry::Vacant(entry) => entry.insert(Window {
                map: Keymap::new()?,
                frame,
                decisions: HashMap::new(),
                editor_decisions: HashMap::new(),
                claimed_text: None,
                no_match_until: None,
            }),
        };
        if window.frame != frame {
            window.frame = frame;
            window.decisions.clear();
            window.editor_decisions.clear();
            window.claimed_text = None;
        }
        if let Some((previous, key, is_option)) = window.claimed_text
            && let Event::Text(text) = event
            && previous.checked_add(1) == Some(index)
            && (is_option || egui::Key::from_name(text) == Some(key))
        {
            return Ok(true);
        }
        if !matches!(event, Event::Key { pressed: true, .. }) {
            return Ok(false);
        }
        window.map.update(overrides);
        let decision = match window.decisions.get(&index) {
            Some(decision) if index != usize::MAX => decision.clone(),
            _ => {
                let decision = window.map.decide_egui_for_platform(
                    event,
                    scope,
                    composing,
                    context.os().is_mac(),
                    Instant::now(),
                );
                note_chord(window, context, index, &decision, Instant::now());
                if index != usize::MAX {
                    window.decisions.insert(index, decision.clone());
                }
                decision
            }
        };
        let mut handled = handler(&decision);
        if !handled
            && scope.editor
            && window.map.pending.is_none()
            && matches!(
                decision,
                Decision::None
                    | Decision::Ignore
                    | Decision::ObserveEditorPrefix
                    | Decision::DeferToEditor
                    | Decision::Dispatch(_)
            )
        {
            let (editor, previously_handled) =
                match window.editor_decisions.get(&(index, defer_defaults)) {
                    Some(cached) if index != usize::MAX => cached.clone(),
                    _ => {
                        let decision = window.map.decide_editor_egui(
                            event,
                            composing,
                            context.os(),
                            Instant::now(),
                            defer_defaults,
                        );
                        note_chord(window, context, index, &decision, Instant::now());
                        (decision, false)
                    }
                };
            handled = previously_handled
                || (!matches!(editor, Decision::None | Decision::Ignore) && handler(&editor));
            if index != usize::MAX {
                window
                    .editor_decisions
                    .insert((index, defer_defaults), (editor, handled));
            }
        }
        if handled
            && let Event::Key { key, modifiers, .. } = event
            && !modifiers.ctrl
            && !modifiers.mac_cmd
            && !modifiers.command
            && index != usize::MAX
        {
            window.claimed_text = Some((index, *key, modifiers.alt));
        }
        Ok(handled)
    }

    pub fn retain(&mut self, mut live: impl FnMut(egui::ViewportId) -> bool) {
        self.windows.retain(|viewport, _| live(*viewport));
    }

    pub fn chord_status(&self, context: &egui::Context, now: Instant, is_mac: bool) -> ChordStatus {
        let Some(window) = self.windows.get(&context.viewport_id()) else {
            return ChordStatus::default();
        };
        let pending = window
            .map
            .pending
            .as_ref()
            .filter(|pending| now < pending.started + CHORD_TIMEOUT)
            .and_then(|pending| {
                Some((
                    catalog::stage_label(
                        &window.map.entries.get(*pending.candidates.first()?)?.first,
                        is_mac,
                    ),
                    pending.started + CHORD_TIMEOUT,
                ))
            });
        let deferral = window
            .map
            .editor_deferral
            .filter(|started| now < *started + CHORD_TIMEOUT)
            .map(|started| {
                let stage = Stage {
                    key: "k".into(),
                    mods: vec![Value::String("mod".into())],
                    command: true,
                    control: false,
                    shift: false,
                    alt: false,
                };
                (
                    catalog::stage_label(&stage, is_mac),
                    started + CHORD_TIMEOUT,
                )
            });
        let waiting = pending.or(deferral);
        let flash = window.no_match_until.filter(|deadline| now < *deadline);
        let deadline = waiting
            .as_ref()
            .map(|(_, deadline)| *deadline)
            .into_iter()
            .chain(flash)
            .min();
        if let Some(deadline) = deadline {
            context.request_repaint_after(deadline.saturating_duration_since(now));
        }
        ChordStatus {
            shortcut: waiting.map(|(label, _)| label),
            no_match: flash.is_some(),
        }
    }

    pub fn clear(&mut self) {
        self.windows.clear();
    }

    pub fn clear_chord(&mut self, viewport: egui::ViewportId) {
        if let Some(window) = self.windows.get_mut(&viewport) {
            window.map.pending = None;
            window.map.editor_pending = None;
            window.map.editor_deferral = None;
            window.decisions.clear();
            window.editor_decisions.clear();
            window.claimed_text = None;
        }
    }

    /// How many viewports still hold keymap state.
    #[cfg(any(test, feature = "inspection"))]
    pub fn inspection_window_count(&self) -> usize {
        self.windows.len()
    }
}

/// The editor-group actions whose chords the editor keymap resolves.
#[cfg(any(test, feature = "inspection"))]
pub fn inspection_editor_groups() -> &'static [&'static str] {
    &EDITOR_GROUPS
}

/// Whether the editor keymap accepts `key` as either stroke of an editor-group chord.
#[cfg(any(test, feature = "inspection"))]
pub fn inspection_editor_key(key: &str) -> bool {
    editor_key(key)
}

pub fn event_index(context: &egui::Context, event: &egui::Event, next: &mut usize) -> usize {
    context.input(|input| raw_event_index(&input.raw.events, event, next))
}

pub fn raw_event_index(raw: &[egui::Event], event: &egui::Event, next: &mut usize) -> usize {
    egui::Context::raw_event_index(raw, event, next)
}

impl Keymap {
    pub fn new() -> AppResult<Self> {
        let parsed: Value = serde_json::from_str(DEFAULTS)
            .map_err(|_| AppError::Internal("native keymap catalog is invalid".into()))?;
        let base = parsed
            .as_array()
            .ok_or_else(|| AppError::Internal("native keymap catalog is not an array".into()))?
            .iter()
            .map(|value| {
                value
                    .get("id")
                    .and_then(Value::as_str)
                    .zip(Stage::parse(value))
                    .map(|(id, first)| Entry {
                        id: id.to_owned(),
                        first,
                        second: value.get("chord").and_then(Stage::parse),
                        when: value.get("when").and_then(Value::as_str).map(str::to_owned),
                    })
                    .ok_or_else(|| AppError::Internal("native keymap entry is invalid".into()))
            })
            .collect::<AppResult<Vec<_>>>()?;
        let editor_parsed: Value = serde_json::from_str(EDITOR_DEFAULTS)
            .map_err(|_| AppError::Internal("native editor keymap is invalid".into()))?;
        let editor_parsed = if command_registry::EDITOR_FIND_AVAILABLE {
            let mut entries = editor_parsed
                .as_array()
                .cloned()
                .ok_or_else(|| AppError::Internal("native editor keymap is not an array".into()))?;
            let find: Vec<Value> =
                serde_json::from_str(include_str!("editor-find-keymap-defaults.json"))
                    .map_err(|error| AppError::Internal(error.to_string()))?;
            entries.extend(find);
            Value::Array(entries)
        } else {
            editor_parsed
        };
        let editor_parsed = if command_registry::EDITOR_SYNTAX_FOLDING_AVAILABLE {
            let mut entries = editor_parsed
                .as_array()
                .cloned()
                .ok_or_else(|| AppError::Internal("native editor keymap is not an array".into()))?;
            let folding: Vec<Value> =
                serde_json::from_str(include_str!("editor-fold-keymap-defaults.json"))
                    .map_err(|error| AppError::Internal(error.to_string()))?;
            entries.extend(folding);
            Value::Array(entries)
        } else {
            editor_parsed
        };
        let editor_parsed = if command_registry::EDITOR_LOCATIONS_AVAILABLE {
            let mut entries = editor_parsed
                .as_array()
                .cloned()
                .ok_or_else(|| AppError::Internal("native editor keymap is not an array".into()))?;
            let locations: Vec<Value> =
                serde_json::from_str(include_str!("editor-locations-keymap-defaults.json"))
                    .map_err(|error| AppError::Internal(error.to_string()))?;
            entries.extend(locations);
            Value::Array(entries)
        } else {
            editor_parsed
        };
        let editor_parsed = if command_registry::EDITOR_DOCUMENTATION_AVAILABLE {
            let mut entries = editor_parsed
                .as_array()
                .cloned()
                .ok_or_else(|| AppError::Internal("native editor keymap is not an array".into()))?;
            let documentation: Vec<Value> =
                serde_json::from_str(include_str!("editor-documentation-keymap-defaults.json"))
                    .map_err(|error| AppError::Internal(error.to_string()))?;
            entries.extend(documentation);
            Value::Array(entries)
        } else {
            editor_parsed
        };
        let editor_parsed = if command_registry::EDITOR_HIGHLIGHTS_AVAILABLE {
            let mut entries = editor_parsed
                .as_array()
                .cloned()
                .ok_or_else(|| AppError::Internal("native editor keymap is not an array".into()))?;
            let highlights: Vec<Value> =
                serde_json::from_str(include_str!("editor-highlights-keymap-defaults.json"))
                    .map_err(|error| AppError::Internal(error.to_string()))?;
            entries.extend(highlights);
            Value::Array(entries)
        } else {
            editor_parsed
        };
        let editor_parsed = if command_registry::EDITOR_FORMATTING_AVAILABLE {
            let mut entries = editor_parsed
                .as_array()
                .cloned()
                .ok_or_else(|| AppError::Internal("native editor keymap is not an array".into()))?;
            let formatting: Vec<Value> =
                serde_json::from_str(include_str!("editor-formatting-keymap-defaults.json"))
                    .map_err(|error| AppError::Internal(error.to_string()))?;
            entries.extend(formatting);
            Value::Array(entries)
        } else {
            editor_parsed
        };
        let editor_parsed = if command_registry::EDITOR_RENAME_AVAILABLE {
            let mut entries = editor_parsed
                .as_array()
                .ok_or_else(|| {
                    AppError::Internal("native editor keymap fixture is not an array".into())
                })?
                .clone();
            let rename: Vec<Value> =
                serde_json::from_str(include_str!("editor-rename-keymap-defaults.json"))
                    .map_err(|error| AppError::Internal(error.to_string()))?;
            entries.extend(rename);
            Value::Array(entries)
        } else {
            editor_parsed
        };
        let editor_parsed = if command_registry::EDITOR_CODE_ACTIONS_AVAILABLE {
            let mut entries = editor_parsed
                .as_array()
                .ok_or_else(|| {
                    AppError::Internal("native editor keymap fixture is not an array".into())
                })?
                .clone();
            let actions: Vec<Value> =
                serde_json::from_str(include_str!("editor-code-actions-keymap-defaults.json"))
                    .map_err(|error| AppError::Internal(error.to_string()))?;
            entries.extend(actions);
            Value::Array(entries)
        } else {
            editor_parsed
        };
        let editor_parsed = if command_registry::EDITOR_CONTEXT_MENU_AVAILABLE {
            let mut entries = editor_parsed
                .as_array()
                .cloned()
                .ok_or_else(|| AppError::Internal("native editor keymap is not an array".into()))?;
            let menus: Vec<Value> =
                serde_json::from_str(include_str!("editor-context-menu-keymap-defaults.json"))
                    .map_err(|error| AppError::Internal(error.to_string()))?;
            entries.extend(menus);
            Value::Array(entries)
        } else {
            editor_parsed
        };
        let editor_parsed = if command_registry::EDITOR_AI_EDIT_AVAILABLE {
            let mut entries = editor_parsed
                .as_array()
                .cloned()
                .ok_or_else(|| AppError::Internal("native editor keymap is not an array".into()))?;
            let edits: Vec<Value> =
                serde_json::from_str(include_str!("editor-ai-edit-keymap-defaults.json"))
                    .map_err(|error| AppError::Internal(error.to_string()))?;
            entries.extend(edits);
            Value::Array(entries)
        } else {
            editor_parsed
        };
        let editor_parsed = if command_registry::EDITOR_COMMANDS_AVAILABLE {
            let mut entries = editor_parsed
                .as_array()
                .cloned()
                .ok_or_else(|| AppError::Internal("native editor keymap is not an array".into()))?;
            let commands: Vec<Value> =
                serde_json::from_str(include_str!("editor-commands-keymap-defaults.json"))
                    .map_err(|error| AppError::Internal(error.to_string()))?;
            entries.extend(commands);
            Value::Array(entries)
        } else {
            editor_parsed
        };
        let editor_base = editor_bindings(&editor_parsed)?;
        let editor_widget_defaults = editor_bindings(
            &serde_json::from_str(EDITOR_WIDGET_DEFAULTS)
                .map_err(|error| AppError::Internal(error.to_string()))?,
        )?;
        Ok(Self {
            entries: base.clone(),
            base,
            rebound: HashSet::new(),
            overrides: None,
            pending: None,
            editor_deferral: None,
            editor_prefixes: Vec::new(),
            editor_pending: None,
            commands: command_registry::registry()?,
            command_bindings: Vec::new(),
            editor_bindings: editor_base.clone(),
            editor_base,
            editor_widget_defaults,
            editor_unbound: Vec::new(),
        })
    }

    pub fn update(&mut self, json: Option<&str>) {
        if self.overrides.as_deref() == json {
            return;
        }
        self.overrides = json.map(str::to_owned);
        self.entries = self.base.clone();
        self.rebound.clear();
        self.editor_prefixes.clear();
        self.command_bindings.clear();
        self.editor_bindings = self.editor_base.clone();
        self.editor_unbound.clear();
        let Some(Value::Array(overrides)) = json.and_then(|json| serde_json::from_str(json).ok())
        else {
            return;
        };
        self.editor_unbound = self.unbound_editor_defaults(&overrides);
        for entry in &mut self.entries {
            let Some(value) = overrides.iter().find(|value| {
                let id = value.get("actionId").and_then(Value::as_str);
                let id = match id {
                    Some("keybindings.open") => Some("open-keybindings-editor"),
                    id => id,
                };
                id == Some(entry.id.as_str()) && Stage::parse(value).is_some()
            }) else {
                continue;
            };
            entry.apply_override(value);
            self.rebound.insert(entry.id.clone());
        }
        for value in &overrides {
            if let Some(id) = value
                .get("actionId")
                .and_then(Value::as_str)
                .filter(|id| id.starts_with("monaco."))
                && let Some(first) = Stage::parse(value)
            {
                self.editor_bindings
                    .retain(|binding| binding.entry.id != id);
                self.editor_bindings.push(EditorBinding {
                    entry: Entry {
                        id: id.into(),
                        first,
                        second: value.get("chord").and_then(Stage::parse),
                        when: Some("editorTextFocus".into()),
                    },
                    platform: None,
                    overridden: true,
                });
            }
            if value
                .get("actionId")
                .and_then(Value::as_str)
                .is_some_and(|id| id.starts_with("monaco."))
                && value.get("chord").and_then(Stage::parse).is_some()
                && let Some(stage) = Stage::parse(value)
            {
                self.editor_prefixes.push(stage);
            }
        }
        self.command_bindings = self
            .commands
            .commands()
            .iter()
            .filter(|command| {
                command.runs_via_command() && !self.base.iter().any(|entry| entry.id == command.id)
            })
            .filter_map(|command| {
                overrides.iter().find_map(|value| {
                    if value.get("actionId").and_then(Value::as_str) != Some(command.id.as_str()) {
                        return None;
                    }
                    Some(CommandBinding {
                        id: command.id.clone(),
                        first: Stage::parse(value)?,
                        second: value.get("chord").and_then(Stage::parse),
                        is_mac_only: command.is_mac_only,
                    })
                })
            })
            .collect();
    }

    fn unbound_editor_defaults(&self, overrides: &[Value]) -> Vec<EditorBinding> {
        let rebound = overrides
            .iter()
            .filter_map(|value| value.get("actionId")?.as_str())
            .filter(|id| id.starts_with("monaco."))
            .collect::<std::collections::HashSet<_>>();
        let kept = self
            .editor_base
            .iter()
            .chain(&self.editor_widget_defaults)
            .filter(|binding| {
                binding.entry.second.is_none() && !rebound.contains(binding.entry.id.as_str())
            })
            .collect::<Vec<_>>();
        self.editor_widget_defaults
            .iter()
            .filter(|binding| rebound.contains(binding.entry.id.as_str()))
            .filter(|binding| {
                !kept.iter().any(|other| {
                    other.entry.first.same_keys(&binding.entry.first)
                        && (other.platform.is_none()
                            || binding.platform.is_none()
                            || other.platform == binding.platform)
                })
            })
            .cloned()
            .collect()
    }

    fn has_platform_key(&self, entry: &Entry, is_mac: bool) -> bool {
        is_mac || self.rebound.contains(&entry.id) || !is_mac_only_default(&entry.id)
    }

    fn yields_to_user_keys(&self, entry: &Entry) -> bool {
        is_native_addition(&entry.id) && !self.rebound.contains(&entry.id)
    }

    fn runs_in_editor(&self, id: &str, is_mac: bool) -> bool {
        self.commands
            .command(id)
            .map(|command| {
                command.is_registered(is_mac)
                    && matches!(command.execution, command_registry::Execution::Native(_))
            })
            .unwrap_or_else(|| command_registry::keymap_run(id).is_some())
    }

    fn is_saved_editor_key(&self, event: &KeyEvent<'_>, is_mac: bool, now: Instant) -> bool {
        self.editor_pending
            .as_ref()
            .is_some_and(|pending| now.saturating_duration_since(pending.started) <= CHORD_TIMEOUT)
            || self.editor_bindings.iter().any(|binding| {
                binding.overridden
                    && self.runs_in_editor(&binding.entry.id, is_mac)
                    && binding.entry.first.matches_in_editor(event, is_mac)
            })
            || self.entries.iter().any(|entry| {
                self.rebound.contains(&entry.id)
                    && is_editor_chord(entry)
                    && entry.first.matches_in_editor(event, is_mac)
            })
    }

    pub fn decide(
        &mut self,
        event: &KeyEvent<'_>,
        context: Context,
        is_mac: bool,
        now: Instant,
    ) -> Decision {
        if self
            .pending
            .as_ref()
            .is_some_and(|pending| now.saturating_duration_since(pending.started) >= CHORD_TIMEOUT)
        {
            self.pending = None;
        }
        if self
            .editor_deferral
            .is_some_and(|started| now.saturating_duration_since(started) >= CHORD_TIMEOUT)
        {
            self.editor_deferral = None;
        }
        if event.composing && !event.modifiers.meta && !event.modifiers.control {
            return Decision::Ignore;
        }
        let ignorable = event.repeat || MODIFIER_ONLY.contains(&event.key);
        if self.editor_deferral.is_some() {
            if ignorable {
                return Decision::Ignore;
            }
            self.editor_deferral = None;
            return Decision::DeferToEditor;
        }
        if self.pending.is_some() && ignorable {
            return Decision::Ignore;
        }
        if let Some(pending) = self.pending.take() {
            return pending
                .candidates
                .into_iter()
                .find_map(|index| {
                    let entry = self.entries.get(index)?;
                    entry
                        .second
                        .as_ref()?
                        .matches(event, is_mac)
                        .then(|| Decision::ResolveChord(entry.id.clone()))
                })
                .unwrap_or(Decision::NoMatch);
        }
        let matching = self
            .entries
            .iter()
            .enumerate()
            .filter(|(_, entry)| {
                entry.enabled(context)
                    && self.has_platform_key(entry, is_mac)
                    && entry.first.matches(event, is_mac)
            })
            .collect::<Vec<_>>();
        let chords = |is_yielding: bool| {
            matching
                .iter()
                .filter(|(_, entry)| {
                    !context.editor
                        && entry.second.is_some()
                        && self.yields_to_user_keys(entry) == is_yielding
                })
                .map(|(index, _)| *index)
                .collect::<Vec<_>>()
        };
        let single = |is_yielding: bool| {
            matching
                .iter()
                .find(|(_, entry)| {
                    entry.second.is_none() && self.yields_to_user_keys(entry) == is_yielding
                })
                .map(|(_, entry)| entry.id.clone())
        };
        let (saved, added) = (single(false), single(true));
        let (mut candidates, added_candidates) = (chords(false), chords(true));
        if !candidates.is_empty() {
            candidates.extend(added_candidates);
            self.pending = Some(Pending {
                candidates,
                started: now,
            });
            return Decision::EnterChord;
        }
        let editor_default = self
            .base
            .iter()
            .find(|entry| entry.id == "open-keybindings-editor");
        if context.editor
            && (editor_default.is_some_and(|entry| entry.first.matches(event, is_mac))
                || self
                    .editor_prefixes
                    .iter()
                    .any(|stage| stage.matches(event, is_mac)))
        {
            self.editor_deferral = Some(now);
            return Decision::ObserveEditorPrefix;
        }
        let saved = saved.or_else(|| {
            self.command_bindings
                .iter()
                .find(|binding| binding.matches(event, is_mac))
                .map(|binding| binding.id.clone())
        });
        if let Some(id) = saved {
            return Decision::Dispatch(id);
        }
        if context.editor && self.is_saved_editor_key(event, is_mac, now) {
            return Decision::None;
        }
        if !added_candidates.is_empty() {
            self.pending = Some(Pending {
                candidates: added_candidates,
                started: now,
            });
            return Decision::EnterChord;
        }
        added.map_or(Decision::None, Decision::Dispatch)
    }

    pub fn decide_egui(
        &mut self,
        event: &egui::Event,
        context: Context,
        composing: bool,
        now: Instant,
    ) -> Decision {
        self.decide_egui_for_platform(event, context, composing, cfg!(target_os = "macos"), now)
    }

    pub fn decide_egui_for_platform(
        &mut self,
        event: &egui::Event,
        context: Context,
        composing: bool,
        is_mac: bool,
        now: Instant,
    ) -> Decision {
        self.adapt_egui(event, composing, |map, event| {
            map.decide(event, context, is_mac, now)
        })
    }

    fn decide_editor_egui(
        &mut self,
        event: &egui::Event,
        composing: bool,
        os: egui::os::OperatingSystem,
        now: Instant,
        defer_defaults: bool,
    ) -> Decision {
        self.adapt_egui(event, composing, |map, event| {
            map.decide_editor_for_platform(
                event,
                os.is_mac(),
                os == egui::os::OperatingSystem::Nix,
                now,
                defer_defaults,
            )
        })
    }

    fn adapt_egui(
        &mut self,
        event: &egui::Event,
        composing: bool,
        action: impl FnOnce(&mut Self, &KeyEvent<'_>) -> Decision,
    ) -> Decision {
        let egui::Event::Key {
            key,
            physical_key,
            pressed: true,
            repeat,
            modifiers,
        } = event
        else {
            return Decision::None;
        };
        let code = physical_key.map(dom_code);
        action(
            self,
            &KeyEvent {
                key: dom_key(*key),
                code: code.as_deref(),
                modifiers: Modifiers {
                    meta: modifiers.mac_cmd,
                    control: modifiers.ctrl,
                    shift: modifiers.shift,
                    alt: modifiers.alt,
                },
                repeat: *repeat,
                composing,
            },
        )
    }

    pub fn decide_editor(&mut self, event: &KeyEvent<'_>, is_mac: bool, now: Instant) -> Decision {
        self.decide_editor_for_platform(
            event,
            is_mac,
            cfg!(target_os = "linux") && !is_mac,
            now,
            false,
        )
    }

    fn decide_editor_for_platform(
        &mut self,
        event: &KeyEvent<'_>,
        is_mac: bool,
        is_linux: bool,
        now: Instant,
        defer_defaults: bool,
    ) -> Decision {
        if self
            .editor_pending
            .as_ref()
            .is_some_and(|pending| now.saturating_duration_since(pending.started) > CHORD_TIMEOUT)
        {
            self.editor_pending = None;
        }
        if MODIFIER_ONLY.contains(&event.key)
            || (event.composing && !event.modifiers.meta && !event.modifiers.control)
        {
            return Decision::Ignore;
        }
        let platform = if is_mac {
            "mac"
        } else if is_linux {
            "linux"
        } else {
            "win"
        };
        let should_defer_defaults = defer_defaults && self.editor_pending.is_none();
        let editor_entries = self
            .editor_bindings
            .iter()
            .filter(|binding| !should_defer_defaults || binding.overridden)
            .filter(|binding| {
                binding
                    .platform
                    .as_deref()
                    .is_none_or(|target| target == platform)
            })
            .filter(|binding| self.runs_in_editor(&binding.entry.id, is_mac))
            .map(|binding| &binding.entry);
        let (added_groups, groups) = self
            .entries
            .iter()
            .filter(|entry| is_editor_chord(entry))
            .partition::<Vec<_>, _>(|entry| self.yields_to_user_keys(entry));
        let entries = added_groups
            .into_iter()
            .chain(editor_entries)
            .chain(groups)
            .collect::<Vec<_>>();
        let matches = |stage: &Stage| stage.matches_in_editor(event, is_mac);
        if let Some(pending) = self.editor_pending.take() {
            return entries
                .iter()
                .rev()
                .copied()
                .find(|entry| {
                    canonical(&entry.first.key) == canonical(&pending.prefix.key)
                        && entry.first.command == pending.prefix.command
                        && entry.first.control == pending.prefix.control
                        && entry.first.shift == pending.prefix.shift
                        && entry.first.alt == pending.prefix.alt
                        && entry.second.as_ref().is_some_and(&matches)
                })
                .map(|entry| Decision::ResolveChord(entry.id.clone()))
                .unwrap_or(Decision::NoMatch);
        }
        if let Some(entry) = entries.iter().rev().find(|entry| matches(&entry.first)) {
            if entry.second.is_none() {
                return Decision::Dispatch(entry.id.clone());
            }
            self.editor_pending = Some(EditorPending {
                prefix: entry.first.clone(),
                started: now,
            });
            return Decision::EnterChord;
        }
        if self
            .editor_unbound
            .iter()
            .filter(|binding| {
                binding
                    .platform
                    .as_deref()
                    .is_none_or(|target| target == platform)
            })
            .any(|binding| matches(&binding.entry.first))
        {
            return Decision::Unbound;
        }
        Decision::None
    }
}

fn editor_bindings(parsed: &Value) -> AppResult<Vec<EditorBinding>> {
    parsed
        .as_array()
        .ok_or_else(|| AppError::Internal("native editor keymap is not an array".into()))?
        .iter()
        .map(|value| {
            Ok(EditorBinding {
                entry: Entry {
                    id: value
                        .get("id")
                        .and_then(Value::as_str)
                        .ok_or_else(|| {
                            AppError::Internal("native editor keymap id is invalid".into())
                        })?
                        .into(),
                    first: Stage::parse(value).ok_or_else(|| {
                        AppError::Internal("native editor keymap stage is invalid".into())
                    })?,
                    second: value.get("chord").and_then(Stage::parse),
                    when: Some("editorTextFocus".into()),
                },
                platform: value
                    .get("platform")
                    .and_then(Value::as_str)
                    .map(str::to_owned),
                overridden: false,
            })
        })
        .collect()
}

fn is_editor_chord(entry: &Entry) -> bool {
    is_editor_group(&entry.id)
        && entry
            .second
            .as_ref()
            .is_some_and(|second| editor_key(&entry.first.key) && editor_key(&second.key))
}

fn editor_key(key: &str) -> bool {
    let key = key.to_ascii_lowercase();
    if key.len() == 1 {
        return key.as_bytes()[0].is_ascii_alphanumeric() || " ;=,-./`[\\]'".contains(&key);
    }
    matches!(
        key.as_str(),
        "backspace"
            | "tab"
            | "enter"
            | "escape"
            | "space"
            | "pageup"
            | "pagedown"
            | "end"
            | "home"
            | "arrowleft"
            | "arrowup"
            | "arrowright"
            | "arrowdown"
            | "delete"
            | "f1"
            | "f2"
            | "f3"
            | "f4"
            | "f5"
            | "f6"
            | "f7"
            | "f8"
            | "f9"
            | "f10"
            | "f11"
            | "f12"
    )
}

fn dom_key(key: egui::Key) -> &'static str {
    use egui::Key;
    match key {
        Key::ArrowUp => "ArrowUp",
        Key::ArrowDown => "ArrowDown",
        Key::ArrowLeft => "ArrowLeft",
        Key::ArrowRight => "ArrowRight",
        Key::Space => " ",
        Key::Minus => "-",
        Key::Quote => "'",
        Key::ShiftLeft | Key::ShiftRight => "Shift",
        Key::ControlLeft | Key::ControlRight => "Control",
        Key::AltLeft | Key::AltRight => "Alt",
        Key::SuperLeft | Key::SuperRight => "Meta",
        _ => key.symbol_or_name(),
    }
}

fn dom_code(key: egui::Key) -> String {
    use egui::Key;
    let name = key.name();
    if name.len() == 1 && name.as_bytes()[0].is_ascii_uppercase() {
        return format!("Key{name}");
    }
    if name.len() == 1 && name.as_bytes()[0].is_ascii_digit() {
        return format!("Digit{name}");
    }
    match key {
        Key::Space => "Space",
        Key::Minus => "Minus",
        Key::Equals => "Equal",
        Key::OpenBracket => "BracketLeft",
        Key::CloseBracket => "BracketRight",
        Key::Semicolon => "Semicolon",
        Key::Quote => "Quote",
        Key::Backtick => "Backquote",
        Key::Comma => "Comma",
        Key::Period => "Period",
        Key::Slash => "Slash",
        Key::Backslash | Key::IntlBackslash => "Backslash",
        _ => dom_key(key),
    }
    .into()
}

fn canonical(key: &str) -> String {
    if key == " " {
        return "space".into();
    }
    key.to_lowercase()
}

fn event_key(event: &KeyEvent<'_>) -> String {
    canonical(&capture_key(event))
}

fn capture_key(event: &KeyEvent<'_>) -> String {
    let bytes = event.key.as_bytes();
    if bytes.len() == 1
        && (bytes[0].is_ascii_alphanumeric() || b"-=[];'`,./\\ ".contains(&bytes[0]))
    {
        return canonical(event.key);
    }
    let code = event.code.unwrap_or_default();
    if let Some(letter) = code.strip_prefix("Key")
        && letter.len() == 1
        && letter.as_bytes()[0].is_ascii_uppercase()
    {
        return letter.to_ascii_lowercase();
    }
    if let Some(digit) = code.strip_prefix("Digit")
        && digit.len() == 1
        && digit.as_bytes()[0].is_ascii_digit()
    {
        return digit.into();
    }
    match code {
        "Space" => "space".into(),
        "Minus" => "-".into(),
        "Equal" => "=".into(),
        "BracketLeft" => "[".into(),
        "BracketRight" => "]".into(),
        "Semicolon" => ";".into(),
        "Quote" => "'".into(),
        "Backquote" => "`".into(),
        "Comma" => ",".into(),
        "Period" => ".".into(),
        "Slash" => "/".into(),
        "Backslash" => "\\".into(),
        _ if event.key.encode_utf16().count() == 1 => event.key.to_lowercase(),
        _ => event.key.to_owned(),
    }
}

#[cfg(test)]
#[path = "keymap-settings-tests.rs"]
mod settings_tests;

#[cfg(test)]
#[path = "keymap-tests.rs"]
mod tests;

#[cfg(test)]
#[path = "keymap-chord-status-tests.rs"]
mod chord_status_tests;

#[cfg(test)]
#[path = "keymap-audit-tests.rs"]
mod audit_tests;
