use std::ops::Range;

use egui::{
    Color32, Event, EventFilter, FontId, Id, Key, Rect, Stroke, StrokeKind, TextEdit, Ui, UiBuilder,
};
use taide_native_editor::store::EditorStore;
use taide_native_editor::view::ViewId;

use crate::editor_surface::{EditorAppearance, WidgetFrame};

const MIN_COLUMNS: f32 = 20.0;
const COLUMN_FACTOR: f32 = 1.1;
const MIN_WIDTH: f32 = 200.0;
const PADDING: f32 = 3.0;
const RIGHT_GAP: f32 = 8.0;
const CORNER_RADIUS: u8 = 4;
const BORDER_WIDTH: f32 = 1.0;
const SHADOW_BLUR: u8 = 8;
const SHADOW_SPREAD: u8 = 2;
const INPUT_FILTER: EventFilter = EventFilter {
    tab: true,
    horizontal_arrows: true,
    vertical_arrows: true,
    escape: true,
};
/// The [`crate::error_boundary::paint_point_at`] name inside the rename input's paint.
#[cfg(any(test, feature = "inspection"))]
pub const PAINT_POINT: &str = "editor.rename";

#[derive(Clone)]
pub struct Session {
    pub token: u128,
    pub range: Range<usize>,
    pub name: String,
    pub selection: Range<usize>,
    pub columns: usize,
}

pub trait Provider {
    fn current(&self, store: &EditorStore, view: ViewId) -> Option<Session>;
    fn accept(&mut self, store: &EditorStore, view: ViewId, token: u128, name: String);
    fn cancel(&mut self, view: ViewId, token: u128);
}

#[derive(Clone, Copy)]
pub struct Colors {
    pub widget_background: Color32,
    pub widget_border: Color32,
    pub background: Color32,
    pub foreground: Color32,
    pub border: Color32,
    pub focus: Color32,
    pub shadow: Color32,
}

impl From<&crate::editor_find_widget::FindAppearance> for Colors {
    fn from(appearance: &crate::editor_find_widget::FindAppearance) -> Self {
        Self {
            widget_background: appearance.background,
            widget_border: appearance.border,
            background: appearance.input_background,
            foreground: appearance.input_foreground,
            border: appearance.input_border,
            focus: appearance.focus,
            shadow: appearance.shadow,
        }
    }
}

#[derive(Clone, Default)]
pub(crate) struct State {
    token: Option<u128>,
    text: String,
    composing: bool,
}

#[derive(Default)]
pub(crate) struct Output {
    pub focus_ids: Vec<Id>,
    pub released: Vec<(usize, Event)>,
    pub effect: Option<Effect>,
}

/// What the rename input asks of its provider, run after the paint stage finished.
pub(crate) enum Effect {
    Accept { token: u128, name: String },
    Cancel { token: u128 },
}

impl Effect {
    fn cancel(token: u128) -> Output {
        Output {
            effect: Some(Self::Cancel { token }),
            ..Output::default()
        }
    }

    pub(crate) fn apply(self, store: &EditorStore, view: ViewId, provider: &mut dyn Provider) {
        match self {
            Self::Accept { token, name } => provider.accept(store, view, token, name),
            Self::Cancel { token } => provider.cancel(view, token),
        }
    }
}

pub fn focus_id(editor: Id, token: u128) -> Id {
    editor.with(("rename-input", token))
}

impl State {
    pub(crate) fn show(
        &mut self,
        ui: &mut Ui,
        WidgetFrame {
            store,
            view,
            editor,
            geometry,
        }: WidgetFrame<'_>,
        appearance: &EditorAppearance,
        colors: Colors,
        provider: &dyn Provider,
    ) -> Output {
        let Some(session) = provider.current(store, view) else {
            *self = Self::default();
            return Output::default();
        };
        if !ui.is_enabled() {
            ui.memory_mut(|memory| memory.surrender_focus(focus_id(editor, session.token)));
            *self = Self::default();
            return Effect::cancel(session.token);
        }
        let fresh = self.token != Some(session.token);
        if fresh {
            self.token = Some(session.token);
            self.text = session.name.clone();
            self.composing = false;
        }
        let Some(anchor) = geometry.caret_rect(session.range.start) else {
            *self = Self::default();
            return Effect::cancel(session.token);
        };
        let id = focus_id(editor, session.token);
        if !fresh
            && (!ui.input(|input| input.raw.focused) || !ui.memory(|memory| memory.has_focus(id)))
        {
            *self = Self::default();
            return Effect::cancel(session.token);
        }
        if fresh {
            ui.memory_mut(|memory| memory.request_focus_with_filter(id, INPUT_FILTER));
            let mut state = TextEdit::load_state(ui.ctx(), id).unwrap_or_default();
            state
                .cursor
                .set_char_range(Some(egui::text::CCursorRange::two(
                    egui::text::CCursor::new(session.selection.start),
                    egui::text::CCursor::new(session.selection.end),
                )));
            state.store(ui.ctx(), id);
        }
        let mut action = None;
        let mut released = Vec::new();
        ui.input_mut(|input| {
            let raw = input.raw.events.clone();
            let mut next = 0;
            input.events.retain(|event| {
                let index = egui::Context::raw_event_index(&raw, event, &mut next);
                if action.is_some() && is_keyboard(event) {
                    released.push((index, event.clone()));
                    return false;
                }
                match event {
                    Event::Ime(egui::ImeEvent::Preedit { text, .. }) => {
                        self.composing = !text.is_empty()
                    }
                    Event::Ime(egui::ImeEvent::Commit(_)) => self.composing = false,
                    Event::Key {
                        key: Key::Escape,
                        pressed: true,
                        modifiers,
                        ..
                    } if !modifiers.alt
                        && !modifiers.ctrl
                        && !modifiers.command
                        && !modifiers.mac_cmd =>
                    {
                        action = Some(false);
                        return false;
                    }
                    Event::Key {
                        key: Key::Enter,
                        pressed: true,
                        modifiers,
                        ..
                    } if !modifiers.alt && !modifiers.shift => {
                        if !self.composing {
                            action = Some(true);
                        }
                        return false;
                    }
                    _ => (),
                }
                true
            });
        });
        let font: FontId = appearance.font.clone();
        let column_width = ui.fonts_mut(|fonts| fonts.glyph_width(&font, '0'));
        let columns = (session.columns as f32 * COLUMN_FACTOR)
            .trunc()
            .max(MIN_COLUMNS);
        let input_inset = PADDING + BORDER_WIDTH;
        let width = (columns * column_width + (input_inset + BORDER_WIDTH) * 2.0).max(MIN_WIDTH);
        let height = appearance.line_height + (input_inset + BORDER_WIDTH) * 2.0;
        let screen = ui.ctx().content_rect();
        let top = if anchor.bottom() + height <= screen.bottom() {
            anchor.bottom()
        } else {
            (anchor.top() - height).max(screen.top())
        };
        let left = anchor
            .left()
            .min((screen.right() - width).max(screen.left()))
            .max(screen.left());
        let rect = Rect::from_min_size(
            egui::pos2(left, top),
            egui::vec2(width.min(screen.width()), height),
        );
        egui::Area::new(editor.with("rename-box"))
            .fade_in(false)
            .order(egui::Order::Foreground)
            .fixed_pos(rect.min)
            .movable(false)
            .show(ui.ctx(), |ui| {
                ui.allocate_exact_size(rect.size(), egui::Sense::hover());
                let shadow = egui::epaint::Shadow {
                    offset: [0, 0],
                    blur: SHADOW_BLUR,
                    spread: SHADOW_SPREAD,
                    color: colors.shadow,
                };
                ui.painter().add(shadow.as_shape(rect, CORNER_RADIUS));
                ui.painter().rect(
                    rect,
                    CORNER_RADIUS,
                    colors.widget_background,
                    Stroke::new(BORDER_WIDTH, colors.widget_border),
                    StrokeKind::Inside,
                );
                let inner = rect.shrink(BORDER_WIDTH);
                let input = inner.with_max_x(inner.right() - RIGHT_GAP);
                let is_focused = ui.memory(|memory| memory.has_focus(id));
                ui.painter().rect(
                    input,
                    CORNER_RADIUS,
                    colors.background,
                    Stroke::new(
                        BORDER_WIDTH,
                        if is_focused {
                            colors.focus
                        } else {
                            colors.border
                        },
                    ),
                    StrokeKind::Inside,
                );
                let content = input.shrink(input_inset);
                let line = crate::line_text::InputLine {
                    font,
                    line_height: appearance.line_height,
                    color: colors.foreground,
                    align: egui::Align::Min,
                };
                let output = ui
                    .scope_builder(UiBuilder::new().max_rect(content), |ui| {
                        TextEdit::singleline(&mut self.text)
                            .id(id)
                            .layouter(&mut |ui: &Ui, text: &dyn egui::TextBuffer, _: f32| {
                                line.text(ui, text.as_str().to_owned())
                            })
                            .font(line.font.clone())
                            .text_color(colors.foreground)
                            .frame(egui::Frame::NONE)
                            .margin(egui::Margin::ZERO)
                            .desired_width((content.width() - RIGHT_GAP).max(0.0))
                            .event_filter(INPUT_FILTER)
                            .show(ui)
                    })
                    .inner;
                if fresh {
                    ui.memory_mut(|memory| memory.request_focus_with_filter(id, INPUT_FILTER));
                }
                if output.response.lost_focus() && action.is_none() {
                    action = Some(false);
                }
            });
        ui.input_mut(|input| input.events.retain(|event| !is_keyboard(event)));
        let output = match action {
            Some(accept) => {
                let effect = if accept {
                    Effect::Accept {
                        token: session.token,
                        name: self.text.clone(),
                    }
                } else {
                    Effect::Cancel {
                        token: session.token,
                    }
                };
                ui.memory_mut(|memory| memory.request_focus_with_filter(editor, INPUT_FILTER));
                *self = Self::default();
                Output {
                    focus_ids: Vec::new(),
                    released,
                    effect: Some(effect),
                }
            }
            None => Output {
                focus_ids: vec![id],
                released,
                effect: None,
            },
        };
        #[cfg(any(test, feature = "inspection"))]
        crate::error_boundary::paint_point_at(ui.ctx(), PAINT_POINT);
        output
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
