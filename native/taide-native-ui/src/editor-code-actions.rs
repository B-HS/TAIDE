use std::sync::Arc;

use egui::{Color32, Event, EventFilter, FontId, Id, Key, Rect, Sense, Stroke, Ui, pos2, vec2};
use taide_model::error::AppResult;
use taide_model::theme::{ResolvedTheme, ThemeType};
use taide_native_editor::store::EditorStore;
use taide_native_editor::view::ViewId;

use crate::editor_surface::WidgetFrame;

const MESSAGE_BORDER: Color32 = Color32::from_rgb(0x00, 0x7a, 0xcc);
const LIGHTBULB_COLOR: Color32 = Color32::from_rgb(0xff, 0xcc, 0x00);
const AUTO_FIX_COLOR: Color32 = Color32::from_rgb(0x75, 0xbe, 0xff);
const LIGHTBULB_LIGHT_COLOR: Color32 = Color32::from_rgb(0xdd, 0xb1, 0x00);
const AUTO_FIX_LIGHT_COLOR: Color32 = Color32::from_rgb(0x00, 0x7a, 0xcc);
const DISABLED_DARK: [u8; 4] = [0xcc, 0xcc, 0xcc, 0x80];
const DISABLED_LIGHT: [u8; 4] = [0x61, 0x61, 0x61, 0x80];

const ROW_HEIGHT: f32 = 24.0;
const TEXT_SIZE: f32 = 13.0;
const HEADER_SIZE: f32 = 11.0;
const ICON_SIZE: f32 = 16.0;
const ROW_ICON_SIZE: f32 = 12.0;
const ROW_GAP: f32 = 6.0;
const ROW_LEFT: f32 = 6.0;
const ROW_RIGHT: f32 = 12.0;
const HEADER_OFFSET: f32 = 2.0;
const BAR_MARGIN: f32 = 4.0;
const BAR_TOP: f32 = 2.0;
const BAR_LEFT: f32 = 26.0;
const BAR_RIGHT: f32 = 8.0;
const BAR_TEXT_SIZE: f32 = 12.0;
const BAR_LINE_HEIGHT: f32 = 22.0;
const BAR_HEIGHT: f32 = BAR_MARGIN + BORDER_WIDTH + BAR_TOP + BAR_LINE_HEIGHT;
const LIGHTBULB: char = '\u{ea61}';
const MIN_WIDTH: f32 = 100.0;
const MAX_WIDTH_RATIO: f32 = 0.8;
const PADDING: i8 = 4;
const BORDER_WIDTH: f32 = 1.0;
const MENU_FILTER: EventFilter = EventFilter {
    tab: true,
    horizontal_arrows: true,
    vertical_arrows: true,
    escape: true,
};
/// The [`crate::error_boundary::paint_point_at`] name inside the code action menu's paint.
#[cfg(any(test, feature = "inspection"))]
pub const PAINT_POINT: &str = "editor.codeActions";

pub(crate) fn bulb_rect(anchor: Rect, gutter_left: Option<f32>) -> Rect {
    Rect::from_min_size(
        pos2(
            gutter_left.unwrap_or(anchor.left()),
            anchor.center().y - ICON_SIZE / 2.0,
        ),
        vec2(ICON_SIZE, ICON_SIZE),
    )
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Command {
    QuickFix,
    Refactor,
    Source,
    OrganizeImports,
    FixAll,
    AutoFix,
}

impl Command {
    pub fn unavailable_message(self) -> &'static str {
        match self {
            Self::QuickFix => "No code actions available",
            Self::Refactor => "No refactorings available",
            Self::Source => "No source actions available",
            Self::OrganizeImports => "No organize imports action available",
            Self::FixAll => "No fix all action available",
            Self::AutoFix => "No auto fixes available",
        }
    }

    pub fn from_action(action: &str) -> Option<Self> {
        Some(match action.strip_prefix("monaco.").unwrap_or(action) {
            "editor.action.quickFix" => Self::QuickFix,
            "editor.action.refactor" => Self::Refactor,
            "editor.action.sourceAction" => Self::Source,
            "editor.action.organizeImports" => Self::OrganizeImports,
            "editor.action.fixAll" => Self::FixAll,
            "editor.action.autoFix" => Self::AutoFix,
            _ => return None,
        })
    }

    pub fn kind(self) -> Option<&'static str> {
        match self {
            Self::QuickFix => None,
            Self::Refactor => Some("refactor"),
            Self::Source => Some("source"),
            Self::OrganizeImports => Some("source.organizeImports"),
            Self::FixAll => Some("source.fixAll"),
            Self::AutoFix => Some("quickfix"),
        }
    }

    pub fn auto_apply_single(self) -> bool {
        matches!(self, Self::OrganizeImports | Self::FixAll | Self::AutoFix)
    }

    pub fn accepts(self, action: &Action) -> bool {
        if let Some(kind) = self.kind() {
            if !action
                .kind
                .as_deref()
                .is_some_and(|actual| kind_contains(kind, actual))
            {
                return false;
            }
        } else if action
            .kind
            .as_deref()
            .is_some_and(|kind| kind_contains("source", kind))
        {
            return false;
        }
        self != Self::AutoFix || action.preferred
    }

    pub fn intersects(self, kind: &str) -> bool {
        self.kind().map_or_else(
            || !kind_contains("source", kind),
            |requested| kind_contains(requested, kind) || kind_contains(kind, requested),
        )
    }
}

pub fn kind_contains(parent: &str, child: &str) -> bool {
    parent.is_empty()
        || parent == child
        || child
            .strip_prefix(parent)
            .is_some_and(|suffix| suffix.starts_with('.'))
}

#[derive(Clone, Debug)]
pub struct Action {
    pub title: String,
    pub kind: Option<String>,
    pub preferred: bool,
    pub disabled: Option<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Group {
    QuickFix,
    Extract,
    Inline,
    Rewrite,
    Move,
    Surround,
    Source,
    Other,
}

impl Group {
    pub const ALL: [Self; 8] = [
        Self::QuickFix,
        Self::Extract,
        Self::Inline,
        Self::Rewrite,
        Self::Move,
        Self::Surround,
        Self::Source,
        Self::Other,
    ];

    pub fn of(action: &Action) -> Self {
        let Some(kind) = action.kind.as_deref() else {
            return Self::Other;
        };
        for (prefix, group) in [
            ("quickfix", Self::QuickFix),
            ("refactor.extract", Self::Extract),
            ("refactor.inline", Self::Inline),
            ("refactor.rewrite", Self::Rewrite),
            ("refactor.move", Self::Move),
            ("refactor.surround", Self::Surround),
            ("source", Self::Source),
        ] {
            if kind_contains(prefix, kind) {
                return group;
            }
        }
        Self::Other
    }

    fn title(self) -> &'static str {
        match self {
            Self::QuickFix => "Quick Fix",
            Self::Extract => "Extract",
            Self::Inline => "Inline",
            Self::Rewrite => "Rewrite",
            Self::Move => "Move",
            Self::Surround => "Surround With",
            Self::Source => "Source Action",
            Self::Other => "More Actions...",
        }
    }

    fn glyph(self) -> Option<char> {
        match self {
            Self::Extract | Self::Inline | Self::Rewrite | Self::Move => Some('\u{eb65}'),
            Self::Surround => Some('\u{ec24}'),
            Self::Source => Some('\u{eb60}'),
            Self::QuickFix | Self::Other => None,
        }
    }
}

#[derive(Clone)]
pub struct Labels {
    pub groups: [(Group, String); 8],
    pub show_disabled: String,
    pub hide_disabled: String,
    pub lightbulb: String,
}

impl Default for Labels {
    fn default() -> Self {
        Self {
            groups: Group::ALL.map(|group| (group, group.title().to_owned())),
            show_disabled: "Show Disabled".into(),
            hide_disabled: "Hide Disabled".into(),
            lightbulb: "Show Code Actions".into(),
        }
    }
}

#[derive(Clone, Copy)]
pub struct Bulb {
    pub anchor: usize,
    pub gutter: bool,
}

#[derive(Clone)]
pub struct Session {
    pub token: u128,
    pub anchor: usize,
    /// Where the menu opens instead of at `anchor`: the button that asked for it.
    pub menu_anchor: Option<Rect>,
    pub menu_open: bool,
    pub include_disabled: bool,
    pub show_headers: bool,
    pub actions: Arc<[Action]>,
    pub bulb: Option<Bulb>,
    pub labels: Labels,
}

pub trait Provider {
    fn current(&self, store: &EditorStore, view: ViewId) -> Option<Session>;
    fn open(&mut self, store: &EditorStore, view: ViewId, token: u128);
    fn select(
        &mut self,
        store: &EditorStore,
        view: ViewId,
        token: u128,
        index: usize,
        preview: bool,
    );
    fn close(&mut self, view: ViewId, token: u128);
}

#[derive(Clone, Copy)]
pub struct Colors {
    pub background: Color32,
    pub foreground: Color32,
    pub disabled: Color32,
    pub selected_background: Color32,
    pub selected_foreground: Color32,
    pub header: Color32,
    pub link: Color32,
    pub border: Color32,
    pub lightbulb: Color32,
    pub lightbulb_auto_fix: Color32,
    /// The inline message colors (monaco `editorHoverWidget.*` and `inputValidation.infoBorder`)
    /// [`crate::editor_message::Colors`] takes, for the unavailable notice and every other message.
    pub message_background: Color32,
    pub message_foreground: Color32,
    pub message_border: Color32,
}

#[derive(Clone, Default)]
pub(crate) struct State {
    token: Option<u128>,
    selected: Option<usize>,
    show_disabled: bool,
    composing: bool,
    reveal: bool,
}

#[derive(Default)]
pub(crate) struct Output {
    pub focus_ids: Vec<Id>,
    pub released: Vec<(usize, Event)>,
    pub effects: Vec<Effect>,
}

/// What the lightbulb or menu asks of its provider, run in order after the paint stage finished.
pub(crate) enum Effect {
    Open {
        token: u128,
    },
    Select {
        token: u128,
        index: usize,
        preview: bool,
    },
    Close {
        token: u128,
    },
}

impl Effect {
    pub(crate) fn apply(self, store: &EditorStore, view: ViewId, provider: &mut dyn Provider) {
        match self {
            Self::Open { token } => provider.open(store, view, token),
            Self::Select {
                token,
                index,
                preview,
            } => provider.select(store, view, token, index, preview),
            Self::Close { token } => provider.close(view, token),
        }
    }
}

impl Output {
    fn close(token: u128) -> Self {
        Self {
            effects: vec![Effect::Close { token }],
            ..Self::default()
        }
    }
}

pub fn focus_id(editor: Id, token: u128) -> Id {
    editor.with(("code-action-menu", token))
}
pub fn action_id(editor: Id, token: u128, index: usize) -> Id {
    focus_id(editor, token).with(("action", index))
}
pub fn bulb_id(editor: Id, token: u128) -> Id {
    editor.with(("code-action-lightbulb", token))
}

pub fn disabled_toggle_id(editor: Id, token: u128) -> Id {
    focus_id(editor, token).with("disabled-toggle")
}

#[derive(Clone, Copy)]
enum Row {
    Header(Group),
    Action(usize),
}

impl State {
    fn reset_menu(&mut self, ui: &Ui, editor: Id) {
        if self
            .token
            .is_some_and(|token| ui.memory(|memory| memory.has_focus(focus_id(editor, token))))
        {
            ui.memory_mut(|memory| memory.request_focus_with_filter(editor, MENU_FILTER));
        }
        self.token = None;
        self.selected = None;
        self.composing = false;
        self.reveal = false;
    }

    fn rows(&self, session: &Session) -> Vec<Row> {
        let has_valid = session
            .actions
            .iter()
            .any(|action| action.disabled.is_none());
        let include_disabled = session.include_disabled && (self.show_disabled || !has_valid);
        let indices = session
            .actions
            .iter()
            .enumerate()
            .filter(|(_, action)| include_disabled || action.disabled.is_none())
            .map(|(index, _)| index)
            .collect::<Vec<_>>();
        if !session.show_headers {
            return indices.into_iter().map(Row::Action).collect();
        }
        Group::ALL
            .into_iter()
            .flat_map(|group| {
                let matching = indices
                    .iter()
                    .copied()
                    .filter(|index| Group::of(&session.actions[*index]) == group)
                    .collect::<Vec<_>>();
                if matching.is_empty() {
                    return Vec::new();
                }
                std::iter::once(Row::Header(group))
                    .chain(matching.into_iter().map(Row::Action))
                    .collect()
            })
            .collect()
    }

    pub(crate) fn show(
        &mut self,
        ui: &mut Ui,
        WidgetFrame {
            store,
            view,
            editor,
            geometry,
        }: WidgetFrame<'_>,
        colors: Colors,
        provider: &dyn Provider,
    ) -> Output {
        let Some(session) = provider.current(store, view) else {
            self.reset_menu(ui, editor);
            return Output::default();
        };
        if !ui.is_enabled() || !ui.input(|input| input.raw.focused) {
            self.reset_menu(ui, editor);
            return Output::close(session.token);
        }
        if !session.menu_open {
            self.reset_menu(ui, editor);
            if ui.memory(|memory| memory.has_focus(editor))
                && session
                    .actions
                    .iter()
                    .any(|action| action.disabled.is_none())
                && let Some(bulb) = session.bulb
                && let Some(anchor) = geometry.caret_rect(bulb.anchor)
            {
                let rect = bulb_rect(anchor, bulb.gutter.then_some(geometry.gutter_rect.left()));
                let preferred = session.actions.iter().any(|action| {
                    action.disabled.is_none()
                        && action.preferred
                        && Group::of(action) == Group::QuickFix
                });
                ui.painter().text(
                    rect.center(),
                    egui::Align2::CENTER_CENTER,
                    if preferred { '\u{eb13}' } else { LIGHTBULB },
                    FontId::new(ICON_SIZE, crate::font_families::codicons(ui)),
                    if preferred {
                        colors.lightbulb_auto_fix
                    } else {
                        colors.lightbulb
                    },
                );
                let response = ui
                    .interact(rect, bulb_id(editor, session.token), Sense::CLICK)
                    .on_hover_text(&session.labels.lightbulb)
                    .on_hover_cursor(egui::CursorIcon::PointingHand);
                ui.ctx()
                    .register_pointer_preserves_keyboard_focus(response.id);
                if response.clicked() {
                    ui.ctx().request_repaint();
                    return Output {
                        effects: vec![Effect::Open {
                            token: session.token,
                        }],
                        ..Output::default()
                    };
                }
            }
            return Output::default();
        }
        let fresh = self.token != Some(session.token);
        let id = focus_id(editor, session.token);
        if !fresh && !ui.memory(|memory| memory.has_focus(id)) {
            self.reset_menu(ui, editor);
            return Output::close(session.token);
        }
        let rows = self.rows(&session);
        let enabled = rows
            .iter()
            .filter_map(|row| match row {
                Row::Action(index) if session.actions[*index].disabled.is_none() => Some(*index),
                _ => None,
            })
            .collect::<Vec<_>>();
        if fresh {
            self.token = Some(session.token);
            self.selected = enabled.first().copied();
            self.composing = false;
            self.reveal = true;
            ui.memory_mut(|memory| memory.request_focus_with_filter(id, MENU_FILTER));
        }
        if rows.is_empty() {
            self.reset_menu(ui, editor);
            return Output::close(session.token);
        }
        let mut selection = None;
        let mut close = false;
        let mut released = Vec::new();
        let pointer_moved = ui.input(|input| {
            input
                .raw
                .events
                .iter()
                .any(|event| matches!(event, Event::PointerMoved(_)))
        });
        for (index, event) in ui
            .input(|input| input.raw.events.clone())
            .into_iter()
            .enumerate()
        {
            if !is_keyboard(&event) {
                continue;
            }
            if selection.is_some() || close {
                released.push((index, event));
                continue;
            }
            match &event {
                Event::Ime(egui::ImeEvent::Preedit { text, .. }) => {
                    self.composing = !text.is_empty()
                }
                Event::Ime(egui::ImeEvent::Commit(_)) => self.composing = false,
                Event::Key {
                    key,
                    pressed: true,
                    modifiers,
                    ..
                } if !modifiers.alt => {
                    let is_mac = ui.ctx().os().is_mac();
                    let previous =
                        *key == Key::ArrowUp || (is_mac && modifiers.ctrl && *key == Key::P);
                    let next =
                        *key == Key::ArrowDown || (is_mac && modifiers.ctrl && *key == Key::N);
                    if (previous || next) && !modifiers.shift && !enabled.is_empty() {
                        let position = self
                            .selected
                            .and_then(|selected| {
                                enabled.iter().position(|index| *index == selected)
                            })
                            .unwrap_or(0);
                        let target = if previous {
                            (position + enabled.len() - 1) % enabled.len()
                        } else {
                            (position + 1) % enabled.len()
                        };
                        self.selected = Some(enabled[target]);
                        self.reveal = true;
                    } else if *key == Key::Escape
                        && !modifiers.ctrl
                        && !modifiers.command
                        && !modifiers.mac_cmd
                    {
                        close = true;
                    } else if !self.composing
                        && !modifiers.shift
                        && (*key == Key::Enter
                            || (*key == Key::Space
                                && !modifiers.ctrl
                                && !modifiers.command
                                && !modifiers.mac_cmd)
                            || (*key == Key::Period && modifiers.command))
                        && let Some(selected) =
                            self.selected.filter(|selected| enabled.contains(selected))
                    {
                        selection = Some((
                            selected,
                            *key == Key::Enter && (modifiers.command || modifiers.mac_cmd),
                        ));
                    }
                }
                _ => (),
            }
        }
        ui.input_mut(|input| input.events.retain(|event| !is_keyboard(event)));
        let Some(anchor) = session
            .menu_anchor
            .or_else(|| geometry.caret_rect(session.anchor))
        else {
            self.reset_menu(ui, editor);
            return Output {
                released,
                ..Output::close(session.token)
            };
        };
        let screen = ui.ctx().content_rect();
        let font = FontId::proportional(TEXT_SIZE);
        let chrome = (f32::from(PADDING) + BORDER_WIDTH) * 2.0;
        let text_width = session
            .actions
            .iter()
            .map(|action| {
                ui.fonts_mut(|fonts| {
                    fonts
                        .layout_no_wrap(action.title.clone(), font.clone(), colors.foreground)
                        .size()
                        .x
                })
            })
            .fold(0.0, f32::max);
        let width = (ROW_LEFT + ROW_ICON_SIZE + ROW_GAP + text_width + ROW_RIGHT + chrome)
            .max(MIN_WIDTH)
            .min(screen.width() * MAX_WIDTH_RATIO);
        let can_toggle = session.include_disabled
            && !enabled.is_empty()
            && session
                .actions
                .iter()
                .any(|action| action.disabled.is_some());
        let bar_height = if can_toggle { BAR_HEIGHT } else { 0.0 };
        let height = rows.len() as f32 * ROW_HEIGHT + bar_height + chrome;
        let below = (screen.bottom() - anchor.bottom()).max(0.0);
        let above = (anchor.top() - screen.top()).max(0.0);
        let available = if height <= below || below >= above {
            below
        } else {
            above
        };
        let top = if height <= below || below >= above {
            anchor.bottom()
        } else {
            anchor.top() - height.min(above)
        };
        let left = anchor
            .left()
            .min((screen.right() - width).max(screen.left()))
            .max(screen.left());
        let mut menu_rect = Rect::NOTHING;
        egui::Area::new(editor.with("code-action-box"))
            .fade_in(false)
            .order(egui::Order::Foreground)
            .fixed_pos(pos2(left, top))
            .movable(false)
            .show(ui.ctx(), |ui| {
                egui::Frame::NONE
                    .fill(colors.background)
                    .stroke(Stroke::new(BORDER_WIDTH, colors.border))
                    .inner_margin(PADDING)
                    .show(ui, |ui| {
                        ui.set_width(width - chrome);
                        ui.spacing_mut().item_spacing.y = 0.0;
                        egui::ScrollArea::vertical()
                            .id_salt(("code-action-scroll", session.token))
                            .max_height((available - chrome - bar_height).max(ROW_HEIGHT))
                            .show(ui, |ui| {
                                for (position, row) in rows.iter().enumerate() {
                                    let (_, rect) =
                                        ui.allocate_space(vec2(ui.available_width(), ROW_HEIGHT));
                                    match *row {
                                        Row::Header(group) => {
                                            let label = session
                                                .labels
                                                .groups
                                                .iter()
                                                .find(|(current, _)| *current == group)
                                                .map_or(group.title(), |(_, label)| label.as_str());
                                            let offset =
                                                if position > 0 { HEADER_OFFSET } else { 0.0 };
                                            ui.painter().text(
                                                rect.left_center() + vec2(ROW_LEFT, offset),
                                                egui::Align2::LEFT_CENTER,
                                                label,
                                                FontId::new(
                                                    HEADER_SIZE,
                                                    crate::font_families::medium(ui),
                                                ),
                                                colors.header,
                                            );
                                        }
                                        Row::Action(index) => {
                                            let action = &session.actions[index];
                                            let response = ui.interact(
                                                rect,
                                                action_id(editor, session.token, index),
                                                Sense::CLICK,
                                            );
                                            ui.ctx().register_pointer_preserves_keyboard_focus(
                                                response.id,
                                            );
                                            if pointer_moved
                                                && response.hovered()
                                                && action.disabled.is_none()
                                            {
                                                self.selected = Some(index);
                                            }
                                            let selected = self.selected == Some(index)
                                                && action.disabled.is_none();
                                            if selected {
                                                ui.painter().rect_filled(
                                                    rect,
                                                    0.0,
                                                    colors.selected_background,
                                                );
                                            }
                                            let foreground = if action.disabled.is_some() {
                                                colors.disabled
                                            } else if selected {
                                                colors.selected_foreground
                                            } else {
                                                colors.foreground
                                            };
                                            let (glyph, glyph_color) = session
                                                .show_headers
                                                .then(|| Group::of(action).glyph())
                                                .flatten()
                                                .map_or((LIGHTBULB, colors.lightbulb), |glyph| {
                                                    (glyph, foreground)
                                                });
                                            ui.painter().text(
                                                rect.left_center()
                                                    + vec2(ROW_LEFT + ROW_ICON_SIZE / 2.0, 0.0),
                                                egui::Align2::CENTER_CENTER,
                                                glyph,
                                                FontId::new(
                                                    ROW_ICON_SIZE,
                                                    crate::font_families::codicons(ui),
                                                ),
                                                glyph_color,
                                            );
                                            ui.painter().with_clip_rect(rect).text(
                                                rect.left_center()
                                                    + vec2(ROW_LEFT + ROW_ICON_SIZE + ROW_GAP, 0.0),
                                                egui::Align2::LEFT_CENTER,
                                                &action.title,
                                                font.clone(),
                                                foreground,
                                            );
                                            if self.reveal && selected {
                                                response.scroll_to_me(Some(egui::Align::Center));
                                            }
                                            let clicked = response.clicked();
                                            if let Some(reason) = &action.disabled {
                                                response.on_hover_text(reason);
                                            } else {
                                                response.on_hover_cursor(
                                                    egui::CursorIcon::PointingHand,
                                                );
                                            }
                                            if clicked && action.disabled.is_none() {
                                                selection = Some((index, false));
                                            }
                                        }
                                    }
                                }
                            });
                        if can_toggle {
                            let label = if self.show_disabled {
                                &session.labels.hide_disabled
                            } else {
                                &session.labels.show_disabled
                            };
                            let (_, bar) =
                                ui.allocate_space(vec2(ui.available_width(), BAR_HEIGHT));
                            ui.painter().rect_filled(
                                Rect::from_min_size(
                                    bar.min + vec2(0.0, BAR_MARGIN),
                                    vec2(bar.width(), BORDER_WIDTH),
                                ),
                                0.0,
                                colors.border,
                            );
                            let label = ui.painter().layout_no_wrap(
                                label.clone(),
                                FontId::proportional(BAR_TEXT_SIZE),
                                colors.link,
                            );
                            let rect = Rect::from_min_size(
                                pos2(bar.left() + BAR_LEFT, bar.bottom() - BAR_LINE_HEIGHT),
                                vec2(
                                    label.size().x.min(bar.width() - BAR_LEFT - BAR_RIGHT),
                                    BAR_LINE_HEIGHT,
                                ),
                            );
                            let response = ui.interact(
                                rect,
                                disabled_toggle_id(editor, session.token),
                                Sense::CLICK,
                            );
                            ui.ctx()
                                .register_pointer_preserves_keyboard_focus(response.id);
                            ui.painter().with_clip_rect(rect).galley(
                                pos2(rect.left(), rect.center().y - label.size().y / 2.0),
                                label,
                                colors.link,
                            );
                            let response = response.on_hover_cursor(egui::CursorIcon::PointingHand);
                            if response.clicked() {
                                self.show_disabled = !self.show_disabled;
                                ui.memory_mut(|memory| {
                                    memory.request_focus_with_filter(id, MENU_FILTER)
                                });
                                ui.ctx().request_repaint();
                            }
                        }
                        ui.interact(ui.min_rect(), id, Sense::focusable_noninteractive());
                        menu_rect = ui.min_rect().expand(chrome / 2.0);
                        if fresh {
                            ui.memory_mut(|memory| {
                                memory.request_focus_with_filter(id, MENU_FILTER)
                            });
                        }
                    });
            });
        self.reveal = false;
        if !fresh
            && ui.input(|input| {
                input.pointer.any_pressed()
                    && input
                        .pointer
                        .interact_pos()
                        .is_some_and(|position| !menu_rect.contains(position))
            })
        {
            close = true;
        }
        let effects = selection
            .map(|(index, preview)| Effect::Select {
                token: session.token,
                index,
                preview,
            })
            .into_iter()
            .chain(close.then_some(Effect::Close {
                token: session.token,
            }))
            .collect::<Vec<_>>();
        let focus_ids = if effects.is_empty() {
            vec![id]
        } else {
            self.reset_menu(ui, editor);
            ui.memory_mut(|memory| memory.request_focus_with_filter(editor, MENU_FILTER));
            Vec::new()
        };
        #[cfg(any(test, feature = "inspection"))]
        crate::error_boundary::paint_point_at(ui.ctx(), PAINT_POINT);
        Output {
            focus_ids,
            released,
            effects,
        }
    }
}

fn is_keyboard(event: &Event) -> bool {
    matches!(
        event,
        Event::Key { .. }
            | Event::Text(_)
            | Event::Paste(_)
            | Event::Copy
            | Event::Cut
            | Event::Ime(_)
    )
}

pub fn colors(theme: &ResolvedTheme) -> AppResult<Colors> {
    let color = |key: &str| crate::presentation::color(theme, key);
    let dark = theme.theme_type == ThemeType::Dark;
    let [red, green, blue, alpha] = if dark { DISABLED_DARK } else { DISABLED_LIGHT };
    let optional = |key: &str, fallback| {
        theme
            .colors
            .get(key)
            .map(|value| crate::presentation::parse_color(value, key))
            .transpose()
            .map(|value| value.unwrap_or(fallback))
    };
    Ok(Colors {
        background: color("menu.background")?,
        foreground: color("app.foreground")?,
        disabled: Color32::from_rgba_unmultiplied(red, green, blue, alpha),
        selected_background: color("list.hoverBackground")?,
        selected_foreground: color("list.foreground")?,
        header: color("panel.sectionHeader")?,
        link: color("app.accent")?,
        border: color("editor.widgetBorder")?,
        lightbulb: if dark {
            LIGHTBULB_COLOR
        } else {
            LIGHTBULB_LIGHT_COLOR
        },
        lightbulb_auto_fix: if dark {
            AUTO_FIX_COLOR
        } else {
            AUTO_FIX_LIGHT_COLOR
        },
        message_background: optional(
            "editorHoverWidget.background",
            color("editor.hoverBackground")?,
        )?,
        message_foreground: optional("editorHoverWidget.foreground", color("editor.foreground")?)?,
        message_border: optional("inputValidation.infoBorder", MESSAGE_BORDER)?,
    })
}
