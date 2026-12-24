use std::time::Duration;

use egui::EventFilter;
use egui::{
    Align, Align2, Color32, CornerRadius, Event, FontFamily, FontId, Frame, Id, Key,
    KeyboardShortcut, Layout, Margin, Modifiers, PointerButton, Rect, Response, Sense, Stroke,
    StrokeKind, TextBuffer, TextEdit, Ui, UiBuilder, Vec2,
};
use taide_native_editor::document::{DocumentSnapshot, EditorError};
use taide_native_editor::find::FindPatternCompiler;
use taide_native_editor::language_configuration::LanguageRules;
use taide_native_editor::store::EditorStore;
use taide_native_editor::view::ViewId;

use crate::Instant;
use crate::css_motion::is_reduced_motion;
use crate::editor_find::{EditorFind, FindCommand, FindError, FindFocus, OPTIONS_REVEAL_DELAY};
use crate::editor_surface::{EditorDisplayOptions, ExtraZone, NativeEditor, SurfaceExtras};
use crate::line_text::{self, InputLine};
use crate::sash;

pub use crate::font_families::CODICON_FAMILY as ICON_FAMILY;
const INITIAL_WIDTH: f32 = 419.0;
const MIN_WIDTH: f32 = 170.0;
const NARROW_WIDTH: f32 = 257.0;
const COUNT_WIDTH: f32 = 69.0;
const EDITOR_SCROLLBAR_WIDTH: f32 = 14.0;
const EDITOR_MARGIN: f32 = 2.0 * EDITOR_SCROLLBAR_WIDTH;
const LEFT_MARGIN: f32 = 15.0;
const TOP_MARGIN: f32 = 4.0;
const ROW_SPACING: f32 = 4.0;
const PART_GAP: f32 = 3.0;
const INPUT_LEFT: f32 = 27.0;
const ACTIONS_RIGHT: f32 = 30.0;
const INPUT_HEIGHT: f32 = 25.0;
const INPUT_MAX_HEIGHT: f32 = 120.0;
const INPUT_LINE_HEIGHT: f32 = 19.0;
const INPUT_FONT_SIZE: f32 = 13.0;
const INPUT_PADDING: Margin = Margin::symmetric(6, 2);
const INPUT_RADIUS: f32 = 4.0;
const COUNT_FONT_SIZE: f32 = 12.0;
const COUNT_LINE_HEIGHT: f32 = 23.0;
const COUNT_GAP: f32 = 3.0;
const COUNT_PADDING: f32 = 2.0;
const ICON_SIZE: f32 = 16.0;
const ACTION_SIZE: f32 = 16.0;
const ACTION_GAP: f32 = 3.0;
const ACTION_RADIUS: f32 = 5.0;
const ACTION_COUNT: f32 = 2.0;
const SCOPE_SIZE: f32 = 22.0;
const SCOPE_GLYPH_OFFSET: f32 = 1.0;
const OPTION_SIZE: f32 = 20.0;
const OPTION_GAP: f32 = 2.0;
const OPTION_PITCH: f32 = OPTION_SIZE + OPTION_GAP;
const OPTION_RADIUS: f32 = 3.0;
const OPTION_COUNT: f32 = 3.0;
const OPTION_INSET: Vec2 = Vec2::new(2.0, 3.0);
const EXPAND_INSET: Vec2 = Vec2::new(6.0, 5.0);
const EXPAND_BOTTOM: f32 = 3.0;
const EXPAND_WIDTH: f32 = 18.0;
const CLOSE_INSET: Vec2 = Vec2::new(5.0, 6.0);
const RESIZE_WIDTH: f32 = 2.0;
const RESIZE_HOVER_WIDTH: f32 = (RESIZE_WIDTH + sash::SIZE) / 2.0;
const BORDER_WIDTH: f32 = 1.0;
const COLLAPSED_THRESHOLD: f32 = 50.0;
const DISABLED_OPTION_OPACITY: f32 = 0.4;
const SLIDE_SECONDS: f32 = 0.2;
const SLIDE_CLEARANCE: f32 = 10.0;
const HISTORY_DELAY: Duration = Duration::from_millis(500);
const HISTORY_LIMIT: usize = 100;
const QUICK_INPUT_WIDTH_FACTOR: f32 = 0.62;
const QUICK_INPUT_MAX_WIDTH: f32 = 600.0;
const QUICK_INPUT_PADDING: i8 = 6;
const SHADOW_OFFSET: [i8; 2] = [0, 2];
const SHADOW_BLUR: u8 = 8;
const CENTER_DIVISOR: f32 = 2.0;
const PIXEL_CENTER: f32 = 0.5;
const INPUT_EVENT_FILTER: EventFilter = EventFilter {
    tab: true,
    escape: true,
    horizontal_arrows: true,
    vertical_arrows: true,
};
const BUTTON_NAMES: [&str; 12] = [
    "case",
    "word",
    "regex",
    "preserve",
    "previous",
    "next",
    "scope",
    "close",
    "replace-one",
    "replace-all",
    "toggle",
    "resize",
];
const CASE_ICON: char = '\u{eab1}';
const WORD_ICON: char = '\u{eb7e}';
const REGEX_ICON: char = '\u{eb38}';
const PRESERVE_ICON: char = '\u{eb2e}';
const SELECTION_ICON: char = '\u{eb85}';
const PREVIOUS_ICON: char = '\u{eaa1}';
const NEXT_ICON: char = '\u{ea9a}';
const REPLACE_ICON: char = '\u{eb3d}';
const REPLACE_ALL_ICON: char = '\u{eb3c}';
const CLOSE_ICON: char = '\u{ea76}';
const COLLAPSED_ICON: char = '\u{eab6}';
const EXPANDED_ICON: char = '\u{eab4}';

#[derive(Clone)]
pub struct FindAppearance {
    pub background: Color32,
    pub border: Color32,
    pub foreground: Color32,
    pub input_background: Color32,
    pub input_foreground: Color32,
    pub input_border: Color32,
    pub focus: Color32,
    pub active_background: Color32,
    pub active_foreground: Color32,
    pub active_border: Color32,
    pub hover: Color32,
    pub error: Color32,
    pub disabled: Color32,
    pub highlight: Color32,
    pub current_match: Color32,
    /// The band behind the lines of the current match (monaco `editor.rangeHighlightBackground`).
    pub range: Color32,
    pub scope: Color32,
    pub shadow: Color32,
    pub quick_input_background: Color32,
    pub quick_input_foreground: Color32,
    pub placeholder: Color32,
    pub error_background: Color32,
    pub error_foreground: Color32,
}

/// How the find widget looks over the editor it floats on: its colors, the editor whose minimap it
/// stays clear of and the user's keybindings its tooltips name.
#[derive(Clone, Copy)]
pub struct FindLook<'a> {
    pub appearance: &'a FindAppearance,
    pub editor: &'a NativeEditor,
    pub options: &'a EditorDisplayOptions,
    pub keymap_overrides: Option<&'a str>,
}

impl FindLook<'_> {
    fn minimap_width(&self, ui: &Ui, document: &DocumentSnapshot, bounds: Rect) -> f32 {
        crate::editor_minimap::measure(
            ui,
            document,
            &self.editor.appearance,
            self.options,
            bounds,
            EDITOR_SCROLLBAR_WIDTH,
        )
        .map_or(0.0, |dimensions| dimensions.width as f32)
    }
}

#[derive(Default)]
pub struct FindHistory {
    search: Vec<String>,
    replacement: Vec<String>,
    pending: Option<(Instant, String, String)>,
}

impl FindHistory {
    pub fn search(&self) -> &[String] {
        &self.search
    }
    pub fn replacement(&self) -> &[String] {
        &self.replacement
    }

    fn record(&mut self, search: &str, replacement: &str, immediate: bool) {
        if immediate {
            self.commit(search, replacement);
            self.pending = None;
            return;
        }
        self.pending = Some((
            Instant::now() + HISTORY_DELAY,
            search.into(),
            replacement.into(),
        ));
    }

    fn commit(&mut self, search: &str, replacement: &str) {
        for (items, value) in [
            (&mut self.search, search),
            (&mut self.replacement, replacement),
        ] {
            if value.is_empty() {
                continue;
            }
            items.retain(|item| item != value);
            items.push(value.into());
            if items.len() > HISTORY_LIMIT {
                items.remove(0);
            }
        }
    }

    fn flush(&mut self, ui: &Ui) {
        if let Some((due, _, _)) = &self.pending {
            if *due <= Instant::now() {
                let (_, search, replacement) = self.pending.take().unwrap();
                self.commit(&search, &replacement);
            } else {
                ui.ctx()
                    .request_repaint_after(due.saturating_duration_since(Instant::now()));
            }
        }
    }
}

pub struct FindWidgetOutput {
    /// How tall the blank band above the first line is, for [`make_room`].
    pub reserved_height: f32,
    find_height: f32,
    pub request_editor_focus: bool,
    pub focused: bool,
    /// Where the widget, or its option toggles shown while it is hidden, was drawn this frame.
    pub rect: Option<Rect>,
    /// What typing into the widget's inputs asks of the editor, for [`apply_typing`].
    pub typing: FindTyping,
    /// The commands of the buttons clicked while the widget painted, for [`apply`].
    pub clicks: FindClicks,
}

impl FindWidgetOutput {
    fn closed(request_editor_focus: bool, rect: Option<Rect>, options: Vec<FindCommand>) -> Self {
        Self {
            reserved_height: 0.0,
            find_height: 0.0,
            request_editor_focus,
            focused: false,
            rect,
            typing: FindTyping::default(),
            clicks: FindClicks {
                commands: Vec::new(),
                options,
            },
        }
    }
}

/// The editor changes that typing into the find widget's inputs asks for while it paints: the
/// edited query goes into the find history and selects its first match from the cursor, and a
/// typed match number previews that match.
#[derive(Default)]
pub struct FindTyping {
    edited: bool,
    navigate: bool,
    preview_match: Option<usize>,
}

/// The commands of the find widget's buttons, and of its option toggles shown while it is
/// hidden, clicked while it painted.
#[derive(Default)]
pub struct FindClicks {
    commands: Vec<FindCommand>,
    options: Vec<FindCommand>,
}

/// The find state of one editor view and the find history the widget keeps.
pub struct FindSession<'a> {
    pub find: &'a mut EditorFind,
    pub history: &'a mut FindHistory,
}

/// How the find widget matches: the search pattern compiler and the language's word rules.
pub struct FindMatching<'a> {
    pub compiler: &'a dyn FindPatternCompiler,
    pub rules: Option<&'a dyn LanguageRules>,
}
struct Placement {
    rect: Rect,
    id: Id,
}

struct FocusOrder {
    widget: Id,
    find: Id,
    replace: Id,
    ids: Vec<Id>,
}

impl FocusOrder {
    fn is_input(&self, focus: Id) -> bool {
        focus == self.find || focus == self.replace
    }

    fn contains(&self, focus: Id) -> bool {
        self.is_input(focus)
            || BUTTON_NAMES
                .iter()
                .any(|name| self.widget.with(name) == focus)
    }
}

struct Breakpoints {
    collapsed: bool,
    narrow: bool,
    reduced: bool,
}

impl Breakpoints {
    fn new(bounds: Rect, minimap_width: f32) -> Self {
        let full = INITIAL_WIDTH + EDITOR_MARGIN + minimap_width;
        Self {
            collapsed: full - COUNT_WIDTH >= bounds.width() + COLLAPSED_THRESHOLD,
            narrow: full - COUNT_WIDTH >= bounds.width(),
            reduced: full >= bounds.width(),
        }
    }
}

fn bounds(ui: &Ui) -> Rect {
    ui.available_rect_before_wrap().intersect(ui.clip_rect())
}

fn has_scope_toggle(find: &EditorFind, store: &EditorStore, view: ViewId) -> bool {
    !find.scopes().is_empty()
        || store.views().get(view).is_some_and(|view| {
            let primary = view.selection.selections[view.selection.primary];
            primary.anchor != primary.head
        })
}

fn focus_order(ui: &Ui, find: &EditorFind, store: &EditorStore, view: ViewId) -> FocusOrder {
    let Breakpoints { collapsed, .. } = Breakpoints::new(bounds(ui), find.minimap_width);
    let id = ui.make_persistent_id(("native-find-widget", view));
    let button_id = |name: &str| id.with(name);
    let find_id = id.with("find");
    let replace_id = id.with("replace");
    let mut ids = vec![find_id];
    if find.replace_visible {
        ids.push(replace_id);
    }
    if !collapsed {
        ids.extend([button_id("case"), button_id("word"), button_id("regex")]);
    }
    if find.replace_visible {
        ids.push(button_id("preserve"));
    }
    if !collapsed && !find.results().matches.is_empty() {
        ids.extend([button_id("previous"), button_id("next")]);
    }
    if has_scope_toggle(find, store, view) {
        ids.push(button_id("scope"));
    }
    ids.push(button_id("close"));
    if find.replace_visible && !collapsed && !find.results().matches.is_empty() {
        ids.extend([button_id("replace-one"), button_id("replace-all")]);
    }
    ids.extend([button_id("toggle"), button_id("resize")]);
    FocusOrder {
        widget: id,
        find: find_id,
        replace: replace_id,
        ids,
    }
}

fn match_index(number: &str, count: usize) -> Option<usize> {
    number.parse::<isize>().ok().and_then(|number| {
        if number > 0 {
            usize::try_from(number)
                .ok()
                .filter(|number| *number <= count)
        } else if number < 0 {
            count
                .checked_sub(number.unsigned_abs())
                .map(|index| index + 1)
        } else {
            None
        }
    })
}

pub fn editor_shortcut(event: &Event, is_mac: bool, visible: bool) -> Option<FindCommand> {
    let Event::Key {
        key,
        pressed: true,
        modifiers,
        ..
    } = event
    else {
        return None;
    };
    if visible && *key == Key::Escape && !modifiers.command && !modifiers.alt && !modifiers.ctrl {
        return Some(FindCommand::Close);
    }
    if visible
        && *key == Key::Enter
        && modifiers.alt
        && !modifiers.shift
        && !modifiers.ctrl
        && !modifiers.mac_cmd
    {
        return Some(FindCommand::SelectAll);
    }
    if visible && *key == Key::Enter && modifiers.command && modifiers.alt && !modifiers.shift {
        return Some(FindCommand::ReplaceAll);
    }
    if visible && *key == Key::Num1 && modifiers.command && modifiers.shift && !modifiers.alt {
        return Some(FindCommand::ReplaceOne);
    }
    if !modifiers.alt
        || modifiers.shift
        || (is_mac != modifiers.command)
        || is_mac && modifiers.ctrl
    {
        return None;
    }
    match key {
        Key::C => Some(FindCommand::ToggleCase),
        Key::W => Some(FindCommand::ToggleWholeWord),
        Key::R => Some(FindCommand::ToggleRegex),
        Key::L => Some(FindCommand::ToggleScope),
        Key::P => Some(FindCommand::TogglePreserveCase),
        _ => None,
    }
}

pub fn show(
    ui: &mut Ui,
    FindSession { find, history }: FindSession<'_>,
    store: &mut EditorStore,
    view: ViewId,
    FindMatching { compiler, rules }: FindMatching<'_>,
    look: FindLook<'_>,
    keymap: impl FnMut(&Ui, &Event, bool) -> bool,
) -> Result<FindWidgetOutput, FindError> {
    let request_editor_focus = input(
        ui,
        FindSession { find, history },
        store,
        view,
        FindMatching { compiler, rules },
        keymap,
    )?;
    let mut output = paint(ui, find, store, view, compiler, look, request_editor_focus)?;
    apply_typing(find, history, store, view, &output.typing)?;
    let clicks = std::mem::take(&mut output.clicks);
    apply(find, history, store, view, compiler, rules, clicks)?;
    if ui.is_enabled() && find.focus == Some(FindFocus::Editor) {
        find.focus = None;
        output.request_editor_focus = true;
    }
    Ok(output)
}

/// The find widget's input stage, before it paints: keeps the find history and runs the keys
/// pressed while the widget has the keyboard focus (close, next and previous match, replace,
/// option toggles, history and go to match), so their result is painted in the same frame.
/// Returns whether the editor takes the keyboard focus back.
pub fn input(
    ui: &mut Ui,
    FindSession { find, history }: FindSession<'_>,
    store: &mut EditorStore,
    view: ViewId,
    FindMatching { compiler, rules }: FindMatching<'_>,
    mut keymap: impl FnMut(&Ui, &Event, bool) -> bool,
) -> Result<bool, FindError> {
    history.flush(ui);
    let mut request_editor_focus = ui.is_enabled() && find.focus == Some(FindFocus::Editor);
    if request_editor_focus {
        find.focus = None;
    }
    if !find.visible {
        find.input_focused = false;
        return Ok(request_editor_focus);
    }
    find.refresh(store, view, compiler)?;
    let order = focus_order(ui, find, store, view);
    let focused = ui.memory(|memory| memory.focused());
    let owns_focus = ui.is_enabled() && focused.is_some_and(|focus| order.contains(focus));
    if owns_focus && focused.is_some_and(|focus| order.is_input(focus)) {
        for event in ui.input(|input| input.events.clone()) {
            match event {
                Event::Ime(egui::ImeEvent::Preedit { text, .. }) => {
                    find.composing = !text.is_empty()
                }
                Event::Ime(egui::ImeEvent::Commit(_)) => find.composing = false,
                _ => {}
            }
        }
    } else {
        find.composing = false;
    }
    let FocusOrder {
        find: find_id,
        replace: replace_id,
        ids,
        ..
    } = order;
    let composing = find.composing;
    let mut commands = Vec::new();
    let is_mac = ui.ctx().os().is_mac();
    let mut tab_focus = None;
    let cursor = focused
        .and_then(|id| TextEdit::load_state(ui.ctx(), id))
        .and_then(|state| state.cursor.char_range())
        .map(|range| usize::from(range.primary.index));
    if owns_focus && !composing {
        let events = ui.input_mut(|input| std::mem::take(&mut input.events));
        let remaining = events
            .into_iter()
            .filter(|event| !keymap(ui, event, composing))
            .collect();
        ui.input_mut(|input| input.events = remaining);
        let focus = focused.unwrap();
        ui.input_mut(|input| {
            input.events.retain(|event| {
                let Event::Key {
                    key,
                    pressed: true,
                    modifiers,
                    ..
                } = event
                else {
                    return true;
                };
                if *key == Key::Escape && !modifiers.command && !modifiers.alt && !modifiers.ctrl {
                    commands.push(FindCommand::Close);
                    return false;
                }
                if *key == Key::Tab && !modifiers.command && !modifiers.alt && !modifiers.ctrl {
                    let index = ids.iter().position(|id| *id == focus).unwrap_or(0);
                    let next = if modifiers.shift {
                        (index + ids.len() - 1) % ids.len()
                    } else {
                        (index + 1) % ids.len()
                    };
                    tab_focus = Some(ids[next]);
                    return false;
                }
                if *key == Key::ArrowDown && modifiers.command && !modifiers.alt && !modifiers.shift
                {
                    request_editor_focus = true;
                    return false;
                }
                if *key == Key::Enter
                    && !modifiers.ctrl
                    && !modifiers.mac_cmd
                    && !modifiers.command
                    && (modifiers.alt
                        || focus == find_id
                        || focus == replace_id && !modifiers.shift)
                {
                    commands.push(if modifiers.alt {
                        FindCommand::SelectAll
                    } else if focus == replace_id {
                        FindCommand::ReplaceOne
                    } else if modifiers.shift {
                        FindCommand::Previous
                    } else {
                        FindCommand::Next
                    });
                    return false;
                }
                if *key == Key::Enter
                    && modifiers.command
                    && (modifiers.alt || focus == replace_id && is_mac)
                {
                    commands.push(FindCommand::ReplaceAll);
                    return false;
                }
                if *key == Key::Num1 && modifiers.command && modifiers.shift && !modifiers.alt {
                    commands.push(FindCommand::ReplaceOne);
                    return false;
                }
                if modifiers.alt && !modifiers.shift && (is_mac == modifiers.command) {
                    let command = match key {
                        Key::C => Some(FindCommand::ToggleCase),
                        Key::W => Some(FindCommand::ToggleWholeWord),
                        Key::R => Some(FindCommand::ToggleRegex),
                        Key::L => Some(FindCommand::ToggleScope),
                        Key::P => Some(FindCommand::TogglePreserveCase),
                        _ => None,
                    };
                    if let Some(command) = command {
                        commands.push(command);
                        return false;
                    }
                }
                if (*key == Key::ArrowUp || *key == Key::ArrowDown)
                    && *modifiers == Modifiers::NONE
                    && (focus == find_id || focus == replace_id)
                {
                    let (text, items, draft) = if focus == find_id {
                        (
                            &mut find.search,
                            &history.search,
                            &mut find.search_history_draft,
                        )
                    } else {
                        (
                            &mut find.replacement,
                            &history.replacement,
                            &mut find.replacement_history_draft,
                        )
                    };
                    let boundary = cursor.is_some_and(|cursor| {
                        if *key == Key::ArrowUp {
                            !text.chars().take(cursor).any(|character| character == '\n')
                        } else {
                            !text.chars().skip(cursor).any(|character| character == '\n')
                        }
                    });
                    if boundary && !items.is_empty() {
                        let index = items.iter().position(|value| value == text);
                        if index.is_none() && *key == Key::ArrowUp {
                            *draft = Some(text.clone());
                        }
                        let next = if *key == Key::ArrowUp {
                            index.map_or(items.len() - 1, |index| index.saturating_sub(1))
                        } else {
                            index.map_or(items.len(), |index| index + 1)
                        };
                        *text = items
                            .get(next)
                            .cloned()
                            .unwrap_or_else(|| draft.take().unwrap_or_default());
                        return false;
                    }
                }
                true
            });
        });
    }
    if let Some(focus) = tab_focus {
        ui.memory_mut(|memory| memory.request_focus_with_filter(focus, INPUT_EVENT_FILTER));
    }
    let query_changed = find.refresh(store, view, compiler)?;
    if query_changed && find.error.is_none() {
        find.navigate(store, view, true, true)?;
    }
    for command in commands {
        history.record(&find.search, &find.replacement, true);
        if let Err(error) = find.execute(command, store, view, compiler, rules) {
            find.error = Some(error.to_string());
        }
    }
    if ui.is_enabled() && find.match_number.is_some() {
        let index = find
            .match_number
            .as_deref()
            .and_then(|number| match_index(number, find.results().matches.len()));
        let escape = ui.input_mut(|input| input.consume_key(Modifiers::NONE, Key::Escape));
        let accepted = ui.input_mut(|input| input.consume_key(Modifiers::NONE, Key::Enter));
        if escape {
            find.match_number = None;
            find.focus = Some(FindFocus::Find);
        } else if accepted && let Some(index) = index {
            find.match_number = None;
            find.go_to_match(store, view, index)?;
        }
    }
    request_editor_focus |= ui.is_enabled() && find.focus == Some(FindFocus::Editor);
    if request_editor_focus {
        find.focus = None;
    }
    Ok(request_editor_focus)
}

/// Selects what typing into the find widget's inputs asked for while it painted: records the
/// edited query in the find history, selects its first match from the cursor and previews a
/// typed match number. Runs right after the widget painted, before the editor below it reads
/// its input, so the typed query's match is painted in the same frame.
pub fn apply_typing(
    find: &mut EditorFind,
    history: &mut FindHistory,
    store: &mut EditorStore,
    view: ViewId,
    typing: &FindTyping,
) -> Result<(), FindError> {
    if typing.edited {
        history.record(&find.search, &find.replacement, false);
    }
    if typing.navigate {
        find.navigate(store, view, true, true)?;
    }
    if let Some(index) = typing.preview_match {
        find.preview_match(store, view, index)?;
    }
    Ok(())
}

/// Runs the commands of the find widget's buttons clicked while it painted, once the editor's
/// whole pass finished painting.
pub fn apply(
    find: &mut EditorFind,
    history: &mut FindHistory,
    store: &mut EditorStore,
    view: ViewId,
    compiler: &dyn FindPatternCompiler,
    rules: Option<&dyn LanguageRules>,
    clicks: FindClicks,
) -> Result<(), FindError> {
    for command in clicks.options {
        find.execute(command, store, view, compiler, rules)?;
    }
    for command in clicks.commands {
        history.record(&find.search, &find.replacement, true);
        if let Err(error) = find.execute(command, store, view, compiler, rules) {
            find.error = Some(error.to_string());
        }
    }
    Ok(())
}

fn slide(ui: &Ui, id: Id, is_open: bool) -> f32 {
    let is_reduced = is_reduced_motion(ui.ctx());
    let seconds = if is_reduced { 0.0 } else { SLIDE_SECONDS };
    let shown = ui
        .ctx()
        .animate_bool_with_time(id.with("slide"), is_open, seconds);
    if is_reduced {
        return f32::from(u8::from(is_open));
    }
    shown
}

fn overlay(ui: &mut Ui, id: Id, rect: Rect, bounds: Rect) -> Ui {
    let covered = rect.intersect(bounds);
    let parent = ui.layer_id();
    let layer = egui::LayerId::new(parent.order, id.with("layer"));
    if covered.is_positive() {
        egui::Area::new(layer.id)
            .order(layer.order)
            .fixed_pos(covered.min)
            .constrain(false)
            .fade_in(false)
            .show(ui.ctx(), |ui| {
                let (_, backdrop) =
                    ui.allocate_exact_size(covered.size(), Sense::CLICK | Sense::DRAG);
                ui.ctx()
                    .register_pointer_preserves_keyboard_focus(backdrop.id);
            });
    }
    ui.ctx().set_sublayer(parent, layer);
    let mut overlay = ui.new_child(
        UiBuilder::new()
            .id_salt(id)
            .layer_id(layer)
            .max_rect(rect)
            .layout(Layout::top_down(Align::Min)),
    );
    overlay.set_clip_rect(covered);
    overlay
}

struct SearchOption {
    name: &'static str,
    glyph: char,
    label: &'static str,
    is_active: bool,
    command: FindCommand,
}

fn search_options(find: &EditorFind) -> [SearchOption; 3] {
    [
        SearchOption {
            name: "case",
            glyph: CASE_ICON,
            label: "Match Case",
            is_active: find.options.match_case,
            command: FindCommand::ToggleCase,
        },
        SearchOption {
            name: "word",
            glyph: WORD_ICON,
            label: "Match Whole Word",
            is_active: find.options.whole_word,
            command: FindCommand::ToggleWholeWord,
        },
        SearchOption {
            name: "regex",
            glyph: REGEX_ICON,
            label: "Use Regular Expression",
            is_active: find.options.is_regex,
            command: FindCommand::ToggleRegex,
        },
    ]
}

fn paint_options(
    ui: &mut Ui,
    find: &mut EditorFind,
    view: ViewId,
    id: Id,
    look: FindLook<'_>,
) -> (Option<Rect>, Vec<FindCommand>) {
    let mut commands = Vec::new();
    let Some(due) = find.options_until.filter(|due| *due > Instant::now()) else {
        find.options_until = None;
        return (None, commands);
    };
    let bounds = bounds(ui);
    let size = Vec2::new(OPTION_PITCH * OPTION_COUNT, OPTION_SIZE);
    let rect = Rect::from_min_size(
        egui::pos2(
            bounds.right() - EDITOR_MARGIN - find.minimap_width - size.x,
            bounds.top(),
        ),
        size,
    );
    let mut overlay = overlay(ui, id.with("options"), rect, bounds);
    overlay
        .painter()
        .rect_filled(rect, CornerRadius::ZERO, look.appearance.background);
    for (index, option) in search_options(find).into_iter().enumerate() {
        let placement = Placement {
            rect: Rect::from_min_size(
                rect.min + Vec2::new(OPTION_GAP + index as f32 * OPTION_PITCH, 0.0),
                Vec2::splat(OPTION_SIZE),
            ),
            id: ui.make_persistent_id(("find-options", view, index)),
        };
        let button = IconButton {
            kind: ButtonKind::Option,
            glyph: option.glyph,
            label: option.label,
            command: Some(option.command),
            is_active: option.is_active,
            is_enabled: true,
        };
        if icon_button(&mut overlay, placement, button, look).clicked() {
            commands.push(option.command);
        }
    }
    if overlay.rect_contains_pointer(rect) {
        find.options_until = Some(Instant::now() + OPTIONS_REVEAL_DELAY);
    }
    ui.ctx()
        .request_repaint_after(due.saturating_duration_since(Instant::now()));
    (Some(rect), commands)
}

fn count_label(find: &EditorFind, store: &EditorStore, view: ViewId) -> String {
    let matches = &find.results().matches;
    if matches.is_empty() {
        return "No results".to_owned();
    }
    let position = store.views().get(view).and_then(|view| {
        let primary = view.selection.selections[view.selection.primary];
        let selected = primary.anchor.min(primary.head)..primary.anchor.max(primary.head);
        matches.iter().position(|found| found.range == selected)
    });
    format!(
        "{} of {}{}",
        position.map_or_else(|| "?".into(), |index| (index + 1).to_string()),
        matches.len(),
        if find.results().limit_reached {
            "+"
        } else {
            ""
        }
    )
}

/// The find widget's paint stage: draws the widget over the editor at its top right, sliding down
/// when it opens and up when it closes, or its option toggles for a moment after one was used while
/// it is hidden, reading the editor without changing it. The inputs' text, the widget's width and
/// the replace input's visibility are the widget's own state; the commands of the buttons clicked
/// and what typing asks of the editor come back in the output.
pub fn paint(
    ui: &mut Ui,
    find: &mut EditorFind,
    store: &EditorStore,
    view: ViewId,
    compiler: &dyn FindPatternCompiler,
    look: FindLook<'_>,
    request_editor_focus: bool,
) -> Result<FindWidgetOutput, FindError> {
    let appearance = look.appearance;
    let bounds = bounds(ui);
    let document = store.documents().snapshot(
        store
            .views()
            .get(view)
            .ok_or(EditorError::NotFound)?
            .document,
    )?;
    find.minimap_width = look.minimap_width(ui, &document, bounds);
    let id = ui.make_persistent_id(("native-find-widget", view));
    let is_open = find.visible;
    let shown = slide(ui, id, is_open);
    let (options_rect, options) = if is_open {
        find.refresh(store, view, compiler)?;
        (None, Vec::new())
    } else {
        find.input_focused = false;
        paint_options(ui, find, view, id, look)
    };
    if !is_open && shown <= 0.0 {
        return Ok(FindWidgetOutput::closed(
            request_editor_focus,
            options_rect,
            options,
        ));
    }
    let find_id = id.with("find");
    let replace_id = id.with("replace");
    let button_id = |name: &str| id.with(name);
    let read_only = document.metadata.read_only;
    let max_width = (bounds.width() - EDITOR_MARGIN - find.minimap_width - LEFT_MARGIN).max(0.0);
    let Breakpoints {
        collapsed,
        narrow,
        reduced,
    } = Breakpoints::new(bounds, find.minimap_width);
    let width = find
        .width
        .unwrap_or(INITIAL_WIDTH)
        .min(max_width)
        .min(if collapsed {
            MIN_WIDTH
        } else if narrow {
            NARROW_WIDTH
        } else {
            f32::INFINITY
        });
    let input_height_of_search = input_height(&find.search);
    let replace_height = input_height(&find.replacement);
    let find_height = ROW_SPACING + input_height_of_search + ROW_SPACING;
    let height = find_height
        + if find.replace_visible {
            ROW_SPACING + replace_height
        } else {
            0.0
        };
    let rect = Rect::from_min_size(
        egui::pos2(
            bounds.right() - EDITOR_MARGIN - find.minimap_width - width,
            bounds.top() + TOP_MARGIN - (height + SLIDE_CLEARANCE) * (1.0 - shown),
        ),
        Vec2::new(width, height),
    );
    let mut widget = overlay(ui, id, rect, bounds);
    if !is_open {
        widget.disable();
        widget.set_opacity(ui.opacity());
    }
    widget.painter().rect(
        rect,
        CornerRadius::ZERO,
        appearance.background,
        Stroke::new(BORDER_WIDTH, appearance.border),
        StrokeKind::Inside,
    );
    let inner = rect.shrink(BORDER_WIDTH);
    let resize_rect = Rect::from_min_size(
        rect.min,
        Vec2::new(BORDER_WIDTH + RESIZE_WIDTH, rect.height()),
    );
    let resize = widget.interact(resize_rect, button_id("resize"), Sense::drag());
    widget
        .ctx()
        .register_pointer_preserves_keyboard_focus(resize.id);
    if resize.dragged() {
        find.width =
            Some((width - resize.drag_delta().x).clamp(INITIAL_WIDTH.min(max_width), max_width));
    }
    if width >= INITIAL_WIDTH && crate::shell::is_divider_double_clicked(&widget, &resize) {
        find.width = Some(if width > INITIAL_WIDTH {
            INITIAL_WIDTH
        } else {
            max_width
        });
    }
    let has_no_results = find.results().matches.is_empty() && !find.search.is_empty();
    let count = count_galley(&widget, count_label(find, store, view));
    find.count_width = find
        .count_width
        .max(COUNT_WIDTH)
        .max((count.size().x + COUNT_PADDING).ceil());
    let navigation_width = if collapsed {
        0.0
    } else {
        (ACTION_GAP + ACTION_SIZE) * ACTION_COUNT
    };
    let count_width = if reduced {
        0.0
    } else {
        COUNT_GAP + find.count_width
    };
    let input_left = rect.left() + INPUT_LEFT;
    let input_right =
        rect.right() - ACTIONS_RIGHT - OPTION_GAP - SCOPE_SIZE - navigation_width - count_width;
    let input_rect = Rect::from_min_size(
        egui::pos2(input_left, rect.top() + ROW_SPACING),
        Vec2::new((input_right - input_left).max(0.0), input_height_of_search),
    );
    let replace_rect = Rect::from_min_size(
        input_rect.left_bottom() + Vec2::new(0.0, PART_GAP),
        Vec2::new(input_rect.width(), replace_height),
    );
    let controls_width = if collapsed {
        0.0
    } else {
        OPTION_PITCH * OPTION_COUNT
    };
    let action_rect = |left: f32, row: Rect, size: f32| {
        Rect::from_center_size(
            egui::pos2(
                left + size / CENTER_DIVISOR,
                row.top() + INPUT_HEIGHT / CENTER_DIVISOR,
            ),
            Vec2::splat(size),
        )
    };
    let option_rect = |input: Rect, from_right: usize| {
        Rect::from_min_size(
            egui::pos2(
                input.right() - OPTION_INSET.x - OPTION_SIZE - from_right as f32 * OPTION_PITCH,
                input.top() + OPTION_INSET.y,
            ),
            Vec2::splat(OPTION_SIZE),
        )
    };
    let order = focus_order(ui, find, store, view);
    let mut commands = Vec::new();
    let mut clicked_focus = None;
    if is_open && !read_only {
        let placement = Placement {
            rect: Rect::from_min_max(
                rect.min + EXPAND_INSET,
                egui::pos2(
                    rect.left() + EXPAND_INSET.x + EXPAND_WIDTH,
                    rect.bottom() - EXPAND_BOTTOM,
                ),
            ),
            id: button_id("toggle"),
        };
        let button = IconButton {
            kind: ButtonKind::Expand,
            glyph: if find.replace_visible {
                EXPANDED_ICON
            } else {
                COLLAPSED_ICON
            },
            label: "Toggle Replace",
            command: None,
            is_active: false,
            is_enabled: true,
        };
        let response = icon_button(&mut widget, placement, button, look);
        if response.clicked_by(PointerButton::Primary) {
            clicked_focus = Some(response.id);
        }
        if response.clicked() {
            find.replace_visible = !find.replace_visible;
        }
    }
    paint_resize_bar(&widget, inner, appearance.focus, RESIZE_WIDTH, 1.0);
    let hover_opacity = sash::opacity(&resize);
    paint_resize_bar(
        &widget,
        inner,
        appearance.focus,
        RESIZE_HOVER_WIDTH,
        hover_opacity,
    );
    if resize.hovered() || resize.dragged() {
        widget.ctx().set_cursor_icon(if widget.ctx().os().is_mac() {
            egui::CursorIcon::ResizeColumn
        } else {
            egui::CursorIcon::ResizeHorizontal
        });
    }
    let is_layer_new_to_modal = widget.memory(|memory| {
        memory.allows_interaction(ui.layer_id()) && !memory.allows_interaction(widget.layer_id())
    });
    let pending_focus = if widget.is_enabled() && !is_layer_new_to_modal {
        find.focus.take()
    } else {
        None
    };
    if widget.is_enabled() && find.focus.is_some() {
        widget.ctx().request_repaint();
    }
    let search_changed = text_input(
        &mut widget,
        Placement {
            rect: input_rect,
            id: find_id,
        },
        &mut find.search,
        "Find",
        controls_width,
        pending_focus == Some(FindFocus::Find),
        appearance,
    );
    let has_replace_row = height > find_height;
    let mut replacement_changed = false;
    if has_replace_row {
        replacement_changed = text_input(
            &mut widget,
            Placement {
                rect: replace_rect,
                id: replace_id,
            },
            &mut find.replacement,
            "Replace",
            OPTION_PITCH,
            pending_focus == Some(FindFocus::Replace),
            appearance,
        );
    }
    let mut run = |ui: &mut Ui, placement: Placement, button: IconButton, focus: Id| {
        let command = button.command;
        let response = icon_button(ui, placement, button, look);
        if response.clicked_by(PointerButton::Primary) {
            clicked_focus = Some(focus);
        }
        if response.clicked() {
            commands.extend(command);
        }
    };
    if !collapsed {
        let options = search_options(find);
        let last = options.len() - 1;
        for (index, option) in options.into_iter().enumerate() {
            run(
                &mut widget,
                Placement {
                    rect: option_rect(input_rect, last - index),
                    id: button_id(option.name),
                },
                IconButton {
                    kind: ButtonKind::Option,
                    glyph: option.glyph,
                    label: option.label,
                    command: Some(option.command),
                    is_active: option.is_active,
                    is_enabled: is_open,
                },
                find_id,
            );
        }
    }
    if has_replace_row {
        run(
            &mut widget,
            Placement {
                rect: option_rect(replace_rect, 0),
                id: button_id("preserve"),
            },
            IconButton {
                kind: ButtonKind::Option,
                glyph: PRESERVE_ICON,
                label: "Preserve Case",
                command: Some(FindCommand::TogglePreserveCase),
                is_active: find.preserve_case,
                is_enabled: is_open,
            },
            replace_id,
        );
    }
    let mut action_left = input_rect.right();
    if !reduced {
        line_text::paint(
            widget.painter(),
            egui::pos2(
                action_left + COUNT_GAP + COUNT_PADDING,
                input_rect.top() + COUNT_PADDING,
            ),
            count,
            if has_no_results {
                appearance.error
            } else {
                appearance.foreground
            },
        );
        action_left += count_width;
    }
    let has_matches = is_open && !find.results().matches.is_empty() && find.error.is_none();
    if !collapsed {
        for (name, glyph, label, command) in [
            (
                "previous",
                PREVIOUS_ICON,
                "Previous Match",
                FindCommand::Previous,
            ),
            ("next", NEXT_ICON, "Next Match", FindCommand::Next),
        ] {
            run(
                &mut widget,
                Placement {
                    rect: action_rect(action_left + ACTION_GAP, input_rect, ACTION_SIZE),
                    id: button_id(name),
                },
                IconButton::action(glyph, label, command, has_matches),
                button_id(name),
            );
            action_left += ACTION_GAP + ACTION_SIZE;
        }
    }
    run(
        &mut widget,
        Placement {
            rect: action_rect(action_left + OPTION_GAP, input_rect, SCOPE_SIZE),
            id: button_id("scope"),
        },
        IconButton {
            kind: ButtonKind::Scope,
            glyph: SELECTION_ICON,
            label: "Find in Selection",
            command: Some(FindCommand::ToggleScope),
            is_active: !find.scopes().is_empty(),
            is_enabled: is_open && has_scope_toggle(find, store, view),
        },
        button_id("scope"),
    );
    run(
        &mut widget,
        Placement {
            rect: Rect::from_min_size(
                egui::pos2(
                    rect.right() - CLOSE_INSET.x - ACTION_SIZE,
                    rect.top() + CLOSE_INSET.y,
                ),
                Vec2::splat(ACTION_SIZE),
            ),
            id: button_id("close"),
        },
        IconButton::action(CLOSE_ICON, "Close", FindCommand::Close, is_open),
        button_id("close"),
    );
    if has_replace_row && !collapsed {
        for (index, (name, glyph, label, command)) in [
            (
                "replace-one",
                REPLACE_ICON,
                "Replace",
                FindCommand::ReplaceOne,
            ),
            (
                "replace-all",
                REPLACE_ALL_ICON,
                "Replace All",
                FindCommand::ReplaceAll,
            ),
        ]
        .into_iter()
        .enumerate()
        {
            let left =
                replace_rect.right() + ACTION_GAP + index as f32 * (ACTION_SIZE + ACTION_GAP);
            run(
                &mut widget,
                Placement {
                    rect: action_rect(left, replace_rect, ACTION_SIZE),
                    id: button_id(name),
                },
                IconButton::action(
                    glyph,
                    label,
                    command,
                    is_open && !find.search.is_empty() && !read_only,
                ),
                button_id(name),
            );
        }
    }
    if let Some(focus) = clicked_focus {
        if order.is_input(focus) && find.composing {
            keep_composed_text(ui, focus);
        }
        find.composing = false;
        ui.memory_mut(|memory| memory.request_focus_with_filter(focus, INPUT_EVENT_FILTER));
    }
    if !is_open {
        return Ok(FindWidgetOutput::closed(
            request_editor_focus,
            options_rect,
            options,
        ));
    }
    let query_changed = find.refresh(store, view, compiler)?;
    let mut typing = FindTyping {
        edited: search_changed || replacement_changed,
        navigate: (search_changed || query_changed) && find.error.is_none(),
        preview_match: None,
    };
    if let Some(message) = &find.error {
        widget.painter().rect_stroke(
            input_rect,
            INPUT_RADIUS,
            Stroke::new(BORDER_WIDTH, appearance.error),
            StrokeKind::Inside,
        );
        widget
            .interact(input_rect, button_id("error"), Sense::hover())
            .on_hover_text(message);
        if widget.memory(|memory| memory.has_focus(find_id)) {
            egui::Area::new(button_id("error-message"))
                .order(egui::Order::Tooltip)
                .fixed_pos(input_rect.left_bottom())
                .show(ui.ctx(), |ui| {
                    egui::Frame::NONE
                        .fill(appearance.error_background)
                        .stroke(Stroke::new(BORDER_WIDTH, appearance.error))
                        .inner_margin(QUICK_INPUT_PADDING)
                        .show(ui, |ui| {
                            ui.set_max_width(input_rect.width());
                            ui.colored_label(appearance.error_foreground, message);
                        });
                });
        }
    }
    if ui.is_enabled()
        && let Some(mut number) = find.match_number.take()
    {
        let width = (bounds.width() * QUICK_INPUT_WIDTH_FACTOR).min(QUICK_INPUT_MAX_WIDTH);
        let popup = egui::Area::new(button_id("match-number"))
            .order(egui::Order::Foreground)
            .fixed_pos(egui::pos2(
                bounds.center().x - width / CENTER_DIVISOR,
                bounds.top(),
            ))
            .show(ui.ctx(), |ui| {
                egui::Frame::NONE
                    .fill(appearance.quick_input_background)
                    .stroke(Stroke::new(BORDER_WIDTH, appearance.border))
                    .shadow(egui::epaint::Shadow {
                        offset: SHADOW_OFFSET,
                        blur: SHADOW_BLUR,
                        spread: 0,
                        color: appearance.shadow,
                    })
                    .corner_radius(ui.visuals().window_corner_radius)
                    .inner_margin(QUICK_INPUT_PADDING)
                    .show(ui, |ui| {
                        let count = find.results().matches.len();
                        let placeholder = format!(
                            "Type a number to go to a specific match (between 1 and {count})"
                        );
                        let response = ui.add(
                            TextEdit::singleline(&mut number)
                                .id(button_id("match-number-input"))
                                .event_filter(INPUT_EVENT_FILTER)
                                .hint_text(placeholder)
                                .desired_width(width)
                                .text_color(appearance.quick_input_foreground),
                        );
                        if find.match_focus {
                            ui.memory_mut(|memory| {
                                memory.request_focus_with_filter(response.id, INPUT_EVENT_FILTER)
                            });
                            find.match_focus = false;
                        }
                        let index = match_index(&number, count);
                        if !number.is_empty() && index.is_none() {
                            ui.colored_label(
                                appearance.error,
                                format!("Please type a number between 1 and {count}"),
                            );
                        }
                        (response.changed(), index)
                    })
                    .inner
            });
        let (changed, index) = popup.inner;
        if changed && let Some(index) = index {
            typing.preview_match = Some(index);
        }
        let clicked_outside = ui.input(|input| {
            input.pointer.any_pressed()
                && input
                    .pointer
                    .interact_pos()
                    .is_some_and(|position| !popup.response.rect.contains(position))
        });
        if clicked_outside {
            find.focus = Some(FindFocus::Find);
        } else {
            find.match_number = Some(number);
        }
    }
    let focused = widget.is_enabled()
        && widget.memory(|memory| memory.focused().is_some_and(|focus| order.contains(focus)));
    find.input_focused = widget.is_enabled() && widget.memory(|memory| memory.has_focus(find_id));
    Ok(FindWidgetOutput {
        reserved_height: height,
        find_height,
        request_editor_focus,
        focused,
        rect: Some(rect.intersect(bounds)),
        typing,
        clicks: FindClicks {
            commands,
            options: Vec::new(),
        },
    })
}

/// Lets the find widget float over the editor without hiding its first lines for good (monaco
/// `_showViewZone` and `_removeViewZone`): a blank band as tall as the widget goes above the first
/// line, and the scroll position moves by the same amount so the lines stay where they are on the
/// screen. Only a selection the widget would open over moves down below it. Runs after [`paint`] and
/// before the editor, which takes the band returned as its `EditorAdditions::extras`.
pub fn make_room(
    find: &mut EditorFind,
    store: &mut EditorStore,
    view: ViewId,
    painted: &FindWidgetOutput,
) -> Result<SurfaceExtras, EditorError> {
    let height = painted.reserved_height;
    reserve_band(find, store, view, painted, height)?;
    Ok(SurfaceExtras {
        zones: band(height).into_iter().collect(),
        ..SurfaceExtras::default()
    })
}

/// [`make_room`] for editors that scroll together, such as both sides of a diff, whose lines have
/// to stay level: every editor takes a band as tall as the tallest widget, and all of them scroll by
/// the same amount. Returns the band every editor adds.
pub(crate) fn make_shared_room(
    store: &mut EditorStore,
    editors: &mut [(&mut EditorFind, ViewId, &FindWidgetOutput)],
) -> Result<Option<ExtraZone>, EditorError> {
    let scroll_of = |store: &EditorStore, view: ViewId| {
        Ok(store
            .views()
            .get(view)
            .ok_or(EditorError::NotFound)?
            .scroll
            .y)
    };
    let height = editors
        .iter()
        .map(|(_, _, painted)| painted.reserved_height)
        .fold(0.0, f32::max);
    let mut moves = Vec::with_capacity(editors.len());
    for (find, view, painted) in editors {
        let before = scroll_of(store, *view)?;
        reserve_band(find, store, *view, painted, height)?;
        moves.push((*view, before, scroll_of(store, *view)? - before));
    }
    let shared = moves
        .iter()
        .map(|(_, _, moved)| *moved)
        .fold(f32::INFINITY, f32::min);
    for (view, before, _) in moves.into_iter().filter(|(_, _, moved)| *moved != shared) {
        let current = store
            .views()
            .get(view)
            .ok_or(EditorError::NotFound)?
            .clone();
        let mut scroll = current.scroll;
        scroll.y = (before + shared).max(0.0);
        store.set_view_state(view, current.selection, scroll, current.folds)?;
    }
    Ok(band(height))
}

fn band(height: f32) -> Option<ExtraZone> {
    (height > 0.0).then_some(ExtraZone {
        after_line: None,
        height,
    })
}

fn reserve_band(
    find: &mut EditorFind,
    store: &mut EditorStore,
    view: ViewId,
    painted: &FindWidgetOutput,
    height: f32,
) -> Result<(), EditorError> {
    let current = store
        .views()
        .get(view)
        .ok_or(EditorError::NotFound)?
        .clone();
    let zone = (height > 0.0).then_some((current.document, height));
    let before = std::mem::replace(&mut find.zone, zone);
    let previous = before
        .filter(|(document, _)| *document == current.document)
        .map_or(0.0, |(_, height)| height);
    if previous != height {
        let has_moved_lines = before.is_none()
            && painted
                .rect
                .is_some_and(|rect| find.is_selection_behind(rect.left(), painted.find_height));
        let kept = if has_moved_lines {
            painted.find_height
        } else {
            0.0
        };
        let mut scroll = current.scroll;
        scroll.y = (scroll.y + height - previous - kept).max(0.0);
        store.set_view_state(view, current.selection, scroll, current.folds)?;
        if has_moved_lines {
            store.request_scroll_restore(view, None, 0.0)?;
        }
    }
    Ok(())
}

fn paint_resize_bar(ui: &Ui, inner: Rect, color: Color32, width: f32, opacity: f32) {
    if opacity <= 0.0 {
        return;
    }
    ui.painter().rect_filled(
        Rect::from_min_size(inner.min, Vec2::new(width, inner.height())),
        CornerRadius::ZERO,
        color.gamma_multiply(opacity),
    );
}

fn count_galley(ui: &Ui, text: String) -> std::sync::Arc<egui::Galley> {
    let mut job = egui::text::LayoutJob::simple_singleline(
        text,
        FontId::proportional(COUNT_FONT_SIZE),
        Color32::PLACEHOLDER,
    );
    for section in &mut job.sections {
        section.format.line_height = Some(COUNT_LINE_HEIGHT);
    }
    ui.fonts_mut(|fonts| fonts.layout_job(job))
}

fn input_height(text: &str) -> f32 {
    (text.split('\n').count() as f32 * INPUT_LINE_HEIGHT
        + INPUT_PADDING.sum().y
        + 2.0 * BORDER_WIDTH)
        .clamp(INPUT_HEIGHT, INPUT_MAX_HEIGHT)
}

fn input_galley(ui: &Ui, line: &InputLine, text: &str) -> std::sync::Arc<egui::Galley> {
    if !text.contains('\n') {
        return line.text(ui, text.to_owned());
    }
    let mut job = egui::text::LayoutJob::simple(
        text.to_owned(),
        line.font.clone(),
        line.color,
        f32::INFINITY,
    );
    job.keep_trailing_whitespace = true;
    for section in &mut job.sections {
        section.format.line_height = Some(line.line_height);
    }
    line_text::centered(ui.fonts_mut(|fonts| fonts.layout_job(job)))
}

fn keep_composed_text(ui: &Ui, input: Id) {
    if let Some(mut state) = TextEdit::load_state(ui.ctx(), input)
        && let Some(range) = state.cursor.char_range()
    {
        state
            .cursor
            .set_char_range(Some(egui::text::CCursorRange::one(range.primary)));
        state.store(ui.ctx(), input);
    }
}

fn text_input(
    ui: &mut Ui,
    Placement { rect, id }: Placement,
    text: &mut String,
    label: &str,
    controls: f32,
    focus: bool,
    appearance: &FindAppearance,
) -> bool {
    ui.painter().rect(
        rect,
        INPUT_RADIUS,
        appearance.input_background,
        Stroke::new(BORDER_WIDTH, appearance.input_border),
        StrokeKind::Inside,
    );
    if focus {
        ui.memory_mut(|memory| memory.request_focus_with_filter(id, INPUT_EVENT_FILTER));
        let mut state = TextEdit::load_state(ui.ctx(), id).unwrap_or_default();
        state
            .cursor
            .set_char_range(Some(egui::text::CCursorRange::two(
                egui::text::CCursor::new(0),
                egui::text::CCursor::new(text.chars().count()),
            )));
        state.store(ui.ctx(), id);
    }
    let newline = KeyboardShortcut::new(Modifiers::CTRL, Key::Enter);
    let is_multiline = text.contains('\n')
        || ui.input(|input| {
            input.events.iter().any(|event| match event {
                Event::Paste(text) => text.contains('\n'),
                Event::Key {
                    key,
                    pressed: true,
                    modifiers,
                    ..
                } => *key == newline.logical_key && modifiers.matches_logically(newline.modifiers),
                _ => false,
            })
        });
    let field = rect.shrink(BORDER_WIDTH);
    let field = field.with_max_x((field.right() - controls).max(field.left()));
    let mut child = ui.new_child(UiBuilder::new().id_salt(id).max_rect(field));
    child.set_clip_rect(field.intersect(ui.clip_rect()));
    let line = InputLine {
        font: FontId::proportional(INPUT_FONT_SIZE),
        line_height: INPUT_LINE_HEIGHT,
        color: appearance.input_foreground,
        align: Align::Min,
    };
    let placeholder = line.placeholder(
        &child,
        label,
        appearance.placeholder,
        field.width() - INPUT_PADDING.sum().x,
    );
    let mut layouter =
        |ui: &Ui, text: &dyn TextBuffer, _: f32| input_galley(ui, &line, text.as_str());
    let edit = if is_multiline {
        TextEdit::multiline(text)
    } else {
        TextEdit::singleline(text)
    };
    let output = edit
        .id(id)
        .hint_text(placeholder)
        .text_color(appearance.input_foreground)
        .frame(Frame::NONE.inner_margin(INPUT_PADDING))
        .layouter(&mut layouter)
        .desired_rows(1)
        .desired_width(field.width())
        .min_size(field.size())
        .event_filter(INPUT_EVENT_FILTER)
        .return_key(newline)
        .show(&mut child);
    output.response.widget_info(|| {
        egui::WidgetInfo::text_edit(ui.is_enabled(), text.as_str(), text.as_str(), label)
    });
    if output.response.has_focus() {
        ui.painter().rect_stroke(
            rect,
            INPUT_RADIUS,
            Stroke::new(BORDER_WIDTH, appearance.focus),
            StrokeKind::Inside,
        );
    }
    output.response.changed()
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum ButtonKind {
    Action,
    Expand,
    Option,
    Scope,
}

impl ButtonKind {
    fn radius(self) -> f32 {
        match self {
            Self::Action | Self::Scope => ACTION_RADIUS,
            Self::Option => OPTION_RADIUS,
            Self::Expand => 0.0,
        }
    }

    fn glyph_offset(self) -> Vec2 {
        Vec2::splat(if self == Self::Scope {
            SCOPE_GLYPH_OFFSET
        } else {
            0.0
        })
    }

    fn disabled_color(self, appearance: &FindAppearance) -> Color32 {
        match self {
            Self::Action | Self::Expand => appearance.disabled,
            Self::Option | Self::Scope => appearance
                .foreground
                .gamma_multiply(DISABLED_OPTION_OPACITY),
        }
    }
}

struct IconButton {
    kind: ButtonKind,
    glyph: char,
    label: &'static str,
    command: Option<FindCommand>,
    is_active: bool,
    is_enabled: bool,
}

impl IconButton {
    fn action(glyph: char, label: &'static str, command: FindCommand, is_enabled: bool) -> Self {
        Self {
            kind: ButtonKind::Action,
            glyph,
            label,
            command: Some(command),
            is_active: false,
            is_enabled,
        }
    }
}

fn icon_button(
    ui: &mut Ui,
    Placement { rect, id }: Placement,
    button: IconButton,
    look: FindLook<'_>,
) -> Response {
    let IconButton {
        kind,
        glyph,
        label,
        command,
        is_active,
        is_enabled,
    } = button;
    let appearance = look.appearance;
    let has_focus = ui.memory(|memory| memory.has_focus(id));
    let response = ui.interact(
        rect,
        id,
        if is_enabled {
            Sense::click()
        } else if has_focus {
            Sense::focusable_noninteractive()
        } else {
            Sense::hover()
        },
    );
    ui.ctx().register_pointer_preserves_keyboard_focus(id);
    if has_focus {
        ui.memory_mut(|memory| memory.set_focus_lock_filter(id, INPUT_EVENT_FILTER));
    }
    let fill = if is_active {
        appearance.active_background
    } else if response.hovered() && is_enabled {
        appearance.hover
    } else {
        Color32::TRANSPARENT
    };
    let border = if is_active {
        appearance.active_border
    } else if response.has_focus() {
        appearance.focus
    } else {
        Color32::TRANSPARENT
    };
    ui.painter().rect(
        rect,
        kind.radius(),
        fill,
        Stroke::new(BORDER_WIDTH, border),
        StrokeKind::Inside,
    );
    let color = if !is_enabled {
        kind.disabled_color(appearance)
    } else if is_active {
        appearance.active_foreground
    } else {
        appearance.foreground
    };
    let half = Vec2::splat(ICON_SIZE / CENTER_DIVISOR);
    let pixels_per_point = ui.ctx().pixels_per_point();
    let corner = rect.center() + kind.glyph_offset() - half;
    let corner = egui::pos2(
        (corner.x * pixels_per_point + PIXEL_CENTER).floor() / pixels_per_point,
        (corner.y * pixels_per_point + PIXEL_CENTER).floor() / pixels_per_point,
    );
    ui.painter().text(
        corner + half,
        Align2::CENTER_CENTER,
        glyph,
        FontId::new(ICON_SIZE, FontFamily::Name(ICON_FAMILY.into())),
        color,
    );
    response.widget_info(|| {
        egui::WidgetInfo::labeled(
            egui::WidgetType::Button,
            is_enabled && ui.is_enabled(),
            label,
        )
    });
    if !is_enabled && kind == ButtonKind::Scope {
        return response;
    }
    let shortcut_id = response.id.with("shortcut");
    let response = response.on_hover_ui(|ui| {
        let is_mac = ui.ctx().os().is_mac();
        let known = ui
            .data(|data| data.get_temp::<(Option<String>, Option<String>)>(shortcut_id))
            .filter(|(overrides, _)| overrides.as_deref() == look.keymap_overrides);
        let (_, shortcut) = known.unwrap_or_else(|| {
            let found = (
                look.keymap_overrides.map(str::to_owned),
                command.and_then(|command| command.shortcut(look.keymap_overrides, is_mac)),
            );
            ui.data_mut(|data| data.insert_temp(shortcut_id, found.clone()));
            found
        });
        let title = shortcut.map_or_else(
            || label.to_owned(),
            |shortcut| format!("{label} ({shortcut})"),
        );
        ui.set_max_width(ui.spacing().tooltip_width);
        ui.label(title);
    });
    if !is_enabled {
        return response;
    }
    response.on_hover_cursor(egui::CursorIcon::PointingHand)
}
