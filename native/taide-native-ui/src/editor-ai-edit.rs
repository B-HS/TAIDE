use std::ops::Range;
use std::sync::Arc;

use egui::{
    Align, Align2, Area, Color32, Event, EventFilter, FontId, Frame, Id, Key, Order, Rect, Shape,
    Stroke, TextEdit, Ui, Vec2, pos2, vec2,
};
use taide_native_editor::document::{DocumentSnapshot, EditorError};
use taide_native_editor::store::EditorStore;
use taide_native_editor::view::ViewId;

use crate::editor_completion::Provider;
use crate::editor_geometry::EditorGeometry;
use crate::editor_overlay::{OverlayBounds, OverlayPreference, place_overlay};
use crate::editor_surface::EditorAppearance;
use crate::line_text::InputLine;
use crate::ui_button::{self, Size, Spec, Variant};
use crate::ui_tokens::{RADIUS_SM, Tokens};

const MIN_WIDTH: f32 = 288.0;
const INPUT_WIDTH: f32 = 288.0;
const INPUT_FONT_SIZE: f32 = 13.0;
const INPUT_LINE_HEIGHT: f32 = 19.5;
const STATUS_FONT_SIZE: f32 = 12.0;
const STATUS_LINE_HEIGHT: f32 = 18.0;
const SECONDARY_OPACITY: f32 = 0.8;
const CANCEL_TEXT: &str = "\u{d7}";
const CANCEL_PADDING: f32 = 6.0;
const CANCEL_OPACITY: f32 = 0.7;
const SPINNER_SIDE: f32 = 14.0;
const SPINNER_WIDTH: f32 = 2.0;
const SPINNER_TRACK_OPACITY: f32 = 0.3;
const SPINNER_START: f32 = -0.75 * std::f32::consts::PI;
const SPINNER_SWEEP: f32 = std::f32::consts::FRAC_PI_2;
const SPINNER_SEGMENTS: u8 = 12;
const SPINNER_TURNS_PER_SECOND: f64 = 1.0;
const LOADING_GAPS: f32 = 3.0;
const PREVIEW_INDENT: f32 = 12.0;
const SIDES: f32 = 2.0;
const HORIZONTAL_PADDING: i8 = 8;
const VERTICAL_PADDING: i8 = 6;
const GAP: f32 = 8.0;
const BORDER: f32 = 1.0;
const CORNER: u8 = 6;
const PREFERENCES: [OverlayPreference; 2] = [OverlayPreference::Above, OverlayPreference::Below];
const INPUT_FILTER: EventFilter = EventFilter {
    tab: true,
    horizontal_arrows: true,
    vertical_arrows: true,
    escape: true,
};
/// The [`crate::error_boundary::paint_point_at`] name inside the AI edit widget's paint.
#[cfg(any(test, feature = "inspection"))]
pub const PAINT_POINT: &str = "editor.aiEdit";

#[derive(Clone)]
pub struct Session {
    pub token: u128,
    pub focus: u128,
    pub range: Range<usize>,
    pub language: String,
    pub instruction: String,
    pub is_loading: bool,
    pub preview: Option<Arc<str>>,
}

#[derive(Clone, Copy)]
pub struct Colors {
    pub background: Color32,
    pub foreground: Color32,
    pub border: Color32,
    pub removed: Color32,
    pub placeholder: Color32,
    pub primary: Color32,
    pub primary_foreground: Color32,
}

impl Colors {
    fn from_ui(ui: &Ui) -> Self {
        Self {
            background: ui.visuals().extreme_bg_color,
            foreground: ui.visuals().text_color(),
            border: ui.visuals().widgets.noninteractive.bg_stroke.color,
            removed: ui.visuals().error_fg_color.gamma_multiply(0.2),
            placeholder: ui.visuals().weak_text_color(),
            primary: ui.visuals().selection.bg_fill,
            primary_foreground: ui.visuals().selection.stroke.color,
        }
    }
}

#[derive(Clone, Default)]
pub(crate) struct State {
    token: Option<u128>,
    phase: Option<(bool, bool, u128)>,
    control: Option<Id>,
    controls: Vec<Id>,
    needs_focus: bool,
    size: Option<Vec2>,
    text: String,
    composing: bool,
}

#[derive(Default)]
pub(crate) struct Output {
    pub focus_ids: Vec<Id>,
    pub effects: Vec<Effect>,
}

/// What the AI edit widget asks of its provider, run in order after the paint stage finished.
pub(crate) enum Effect {
    Instruction(String),
    Close,
    Submit,
    Accept,
}

#[derive(Default)]
pub(crate) struct Applied {
    pub errors: Vec<EditorError>,
    pub changed: bool,
}

pub fn focus_id(editor: Id, token: u128) -> Id {
    editor.with(("ai-edit-control", token))
}

pub fn is_control(context: &egui::Context, editor: Id, control: Id) -> bool {
    context
        .data(|data| data.get_temp::<Vec<Id>>(editor.with("ai-edit-controls")))
        .is_some_and(|ids| ids.contains(&control))
}

pub fn owns_event(context: &egui::Context, editor: Id, control: Id, event: &Event) -> bool {
    is_control(context, editor, control)
        && matches!(
            event,
            Event::Key { .. }
                | Event::Text(_)
                | Event::Paste(_)
                | Event::Copy
                | Event::Cut
                | Event::Ime(_)
        )
}

fn paint_spinner(ui: &Ui, rect: Rect, color: Color32) {
    let radius = (rect.width() - SPINNER_WIDTH) / SIDES;
    let turn =
        (ui.input(|input| input.time) * SPINNER_TURNS_PER_SECOND).fract() * std::f64::consts::TAU;
    let arc = (0..=SPINNER_SEGMENTS)
        .map(|step| {
            let progress = f32::from(step) / f32::from(SPINNER_SEGMENTS);
            rect.center()
                + Vec2::angled(SPINNER_START + SPINNER_SWEEP * progress + turn as f32) * radius
        })
        .collect();
    ui.painter().circle_stroke(
        rect.center(),
        radius,
        Stroke::new(SPINNER_WIDTH, color.gamma_multiply(SPINNER_TRACK_OPACITY)),
    );
    ui.painter()
        .add(Shape::line(arc, Stroke::new(SPINNER_WIDTH, color)));
    ui.ctx().request_repaint();
}

pub(crate) fn zone(
    session: Option<&Session>,
    document: &DocumentSnapshot,
    line_height: f32,
) -> Option<(usize, f32)> {
    let session = session?;
    let text = session.preview.as_ref()?;
    Some((
        document.rope.byte_to_line(session.range.end),
        text.split('\n').count() as f32 * line_height,
    ))
}

impl State {
    pub(crate) fn owns_input(&self, ui: &Ui, session: &Session) -> bool {
        self.needs_focus
            || self.token != Some(session.token)
            || self.controls.iter().any(|id| {
                ui.memory(|memory| memory.has_focus(*id))
                    || ui.ctx().keyboard_focus_before_events() == Some(*id)
            })
    }
    pub(crate) fn show(
        &mut self,
        ui: &mut Ui,
        store: &EditorStore,
        view: ViewId,
        editor: Id,
        geometry: &EditorGeometry,
        provider: &mut dyn Provider,
    ) -> Output {
        let Some(session) = provider.inline_edit(store, view) else {
            ui.ctx()
                .data_mut(|data| data.remove::<Vec<Id>>(editor.with("ai-edit-controls")));
            *self = Self::default();
            return Output::default();
        };
        if !ui.is_enabled() {
            *self = Self::default();
            return Output {
                effects: vec![Effect::Close],
                ..Output::default()
            };
        }
        let fresh = self.token != Some(session.token);
        let phase = (session.preview.is_some(), session.is_loading, session.focus);
        if fresh {
            self.token = Some(session.token);
            self.text = session.instruction.clone();
            self.composing = false;
        }
        let focus = focus_id(editor, session.token);
        self.needs_focus |= fresh || self.phase != Some(phase);
        let request_focus = self.needs_focus;
        self.phase = Some(phase);
        let Some(anchor) = geometry.caret_rect(session.range.start) else {
            return Output {
                focus_ids: vec![focus],
                ..Default::default()
            };
        };
        if request_focus && !session.is_loading && session.preview.is_none() {
            ui.memory_mut(|memory| memory.request_focus_with_filter(focus, INPUT_FILTER));
        }
        let control = self.control.unwrap_or(focus);
        let owned = request_focus
            || self.owns_input(ui, &session)
            || ui.memory(|memory| memory.has_focus(control))
            || ui.ctx().keyboard_focus_before_events() == Some(control);
        let mut accept = false;
        let mut submit = false;
        let mut close = false;
        if owned {
            ui.input_mut(|input| {
                input.events.retain(|event| {
                    match event {
                        Event::Ime(egui::ImeEvent::Preedit { text, .. }) => {
                            self.composing = !text.is_empty()
                        }
                        Event::Ime(egui::ImeEvent::Commit(_)) => self.composing = false,
                        Event::Key {
                            key: Key::Enter | Key::Escape,
                            ..
                        } if self.composing => return false,
                        Event::Key {
                            key: Key::Escape,
                            pressed: true,
                            modifiers,
                            ..
                        } if !self.composing && !modifiers.any() => {
                            close = true;
                            return false;
                        }
                        Event::Key {
                            key: Key::Enter,
                            pressed: true,
                            modifiers,
                            ..
                        } if !self.composing && !modifiers.alt && !modifiers.shift => {
                            if session.preview.is_some()
                                && (modifiers.command || modifiers.ctrl || modifiers.mac_cmd)
                            {
                                accept = true;
                                return false;
                            }
                            if !session.is_loading && session.preview.is_none() && !modifiers.any()
                            {
                                submit = true;
                                return false;
                            }
                        }
                        _ => (),
                    }
                    true
                })
            });
        }
        let colors = provider
            .inline_edit_colors()
            .unwrap_or_else(|| Colors::from_ui(ui));
        let is_input = !session.is_loading && session.preview.is_none();
        let row_height = if is_input {
            INPUT_LINE_HEIGHT
        } else {
            ui_button::Size::Plain.height()
        };
        let size = self.size.unwrap_or_else(|| {
            vec2(
                MIN_WIDTH,
                row_height + (f32::from(VERTICAL_PADDING) + BORDER) * SIDES,
            )
        });
        let bounds = OverlayBounds::Page {
            editor: geometry.rect,
            window: ui.ctx().content_rect(),
        };
        let Some(placement) = place_overlay(anchor, size, &PREFERENCES, bounds) else {
            return Output {
                focus_ids: vec![focus],
                ..Default::default()
            };
        };
        let (pivot, position) = if placement.preference == OverlayPreference::Above {
            (
                Align2::LEFT_BOTTOM,
                pos2(placement.position.x, anchor.top()),
            )
        } else {
            (Align2::LEFT_TOP, placement.position)
        };
        let label = provider.inline_edit_label("ai.inlineEditLabel");
        let placeholder = provider.inline_edit_label("ai.inlineEditPlaceholder");
        let generating = provider.inline_edit_label("ai.inlineEditGenerating");
        let cancel = provider.inline_edit_label("common.cancel");
        let reject = provider.inline_edit_label("ai.inlineEditReject");
        let accept_label = provider.inline_edit_label("ai.inlineEditAccept");
        self.controls.clear();
        let base = Tokens::resolve(ui.ctx());
        let tokens = Tokens {
            primary: colors.primary,
            primary_foreground: colors.primary_foreground,
            ring: Color32::TRANSPARENT,
            ..base
        };
        let button = |ui: &mut Ui, id: Id, name: &str, spec: Spec<'_>, hover: Color32| {
            let tokens = Tokens {
                accent_foreground: hover,
                ..tokens
            };
            let response = ui_button::show_with_id(ui, id, name, spec, &tokens);
            crate::ui_focus::paint_outline(ui, &response, response.rect, RADIUS_SM, base.ring);
            response
        };
        let secondary = colors.foreground.gamma_multiply(SECONDARY_OPACITY);
        let previous = self.size;
        let shown = Area::new(editor.with(("ai-edit-widget", session.token)))
            .order(Order::Foreground)
            .pivot(pivot)
            .fixed_pos(position)
            .constrain(false)
            .show(ui.ctx(), |ui| {
                Frame::new()
                    .fill(colors.background)
                    .stroke(Stroke::new(BORDER, colors.border))
                    .corner_radius(CORNER)
                    .inner_margin(egui::Margin::symmetric(
                        HORIZONTAL_PADDING,
                        VERTICAL_PADDING,
                    ))
                    .shadow(ui.visuals().popup_shadow)
                    .show(ui, |ui| {
                        ui.spacing_mut().item_spacing.x = GAP;
                        ui.spacing_mut().interact_size.y = 0.0;
                        let min_width =
                            MIN_WIDTH - (f32::from(HORIZONTAL_PADDING) + BORDER) * SIDES;
                        if is_input {
                            let line = InputLine {
                                font: FontId::proportional(INPUT_FONT_SIZE),
                                line_height: INPUT_LINE_HEIGHT,
                                color: colors.foreground,
                                align: Align::LEFT,
                            };
                            let hint =
                                line.placeholder(ui, &placeholder, colors.placeholder, INPUT_WIDTH);
                            let mut layouter = |ui: &Ui, buffer: &dyn egui::TextBuffer, _: f32| {
                                line.text(ui, buffer.as_str().to_owned())
                            };
                            let response = ui.add(
                                TextEdit::singleline(&mut self.text)
                                    .id(focus)
                                    .event_filter(INPUT_FILTER)
                                    .font(line.font.clone())
                                    .hint_text(hint)
                                    .frame(Frame::NONE)
                                    .margin(egui::Margin::ZERO)
                                    .layouter(&mut layouter)
                                    .desired_width(INPUT_WIDTH),
                            );
                            self.control = Some(response.id);
                            self.controls.push(response.id);
                            if request_focus {
                                response.request_focus();
                            }
                            if ui.is_visible() && response.has_focus() {
                                self.needs_focus = false;
                            }
                            response.widget_info(|| {
                                egui::WidgetInfo::labeled(
                                    egui::WidgetType::TextEdit,
                                    true,
                                    label.as_str(),
                                )
                            });
                            return;
                        }
                        let status = session.preview.is_none().then(|| {
                            ui.painter().layout_no_wrap(
                                generating.clone(),
                                FontId::proportional(STATUS_FONT_SIZE),
                                secondary,
                            )
                        });
                        let cancel_width = ui
                            .painter()
                            .layout_no_wrap(
                                CANCEL_TEXT.into(),
                                FontId::proportional(STATUS_FONT_SIZE),
                                colors.foreground,
                            )
                            .size()
                            .x
                            + CANCEL_PADDING * SIDES;
                        let width = status.as_ref().map_or(min_width, |status| {
                            (SPINNER_SIDE + status.size().x + cancel_width + GAP * LOADING_GAPS)
                                .max(min_width)
                        });
                        ui.allocate_ui_with_layout(
                            vec2(width, row_height),
                            egui::Layout::right_to_left(Align::Center),
                            |ui| {
                                ui.set_min_width(width);
                                if session.preview.is_some() {
                                    let response = button(
                                        ui,
                                        focus.with("accept"),
                                        &accept_label,
                                        Spec::new(&accept_label, Variant::Default, Size::Plain),
                                        colors.primary_foreground,
                                    );
                                    self.control = Some(response.id);
                                    self.controls.push(response.id);
                                    if request_focus {
                                        response.request_focus();
                                    }
                                    if ui.is_visible() && response.has_focus() {
                                        self.needs_focus = false;
                                    }
                                    accept |= response.clicked();
                                    let response = button(
                                        ui,
                                        focus.with("reject"),
                                        &reject,
                                        Spec::new(&reject, Variant::Ghost, Size::Plain)
                                            .color(Some(secondary)),
                                        secondary,
                                    );
                                    self.controls.push(response.id);
                                    close |= response.clicked();
                                    return;
                                }
                                let response = button(
                                    ui,
                                    focus.with("cancel"),
                                    &cancel,
                                    Spec::new(CANCEL_TEXT, Variant::Ghost, Size::Plain)
                                        .padding(CANCEL_PADDING)
                                        .color(Some(
                                            colors.foreground.gamma_multiply(CANCEL_OPACITY),
                                        )),
                                    colors.foreground,
                                );
                                self.control = Some(response.id);
                                self.controls.push(response.id);
                                if request_focus {
                                    response.request_focus();
                                }
                                if ui.is_visible() && response.has_focus() {
                                    self.needs_focus = false;
                                }
                                close |= response.clicked();
                                response.on_hover_text(&cancel);
                                ui.with_layout(egui::Layout::left_to_right(Align::Center), |ui| {
                                    let (_, ring) = ui.allocate_space(Vec2::splat(SPINNER_SIDE));
                                    paint_spinner(ui, ring, colors.foreground);
                                    ui.add(
                                        crate::line_text::Label::new(
                                            egui::RichText::new(&generating)
                                                .size(STATUS_FONT_SIZE)
                                                .line_height(Some(STATUS_LINE_HEIGHT))
                                                .color(secondary),
                                        )
                                        .extend()
                                        .selectable(false),
                                    );
                                });
                            },
                        );
                    });
            })
            .response
            .rect
            .size();
        self.size = Some(shown);
        if previous.is_some_and(|previous| previous != shown) {
            ui.ctx().request_repaint();
        }
        ui.ctx().data_mut(|data| {
            data.insert_temp(editor.with("ai-edit-controls"), self.controls.clone())
        });
        let mut output = Output {
            focus_ids: self.controls.clone(),
            effects: vec![Effect::Instruction(self.text.clone())],
        };
        if close {
            output.effects.push(Effect::Close);
            ui.memory_mut(|memory| memory.request_focus(editor));
            *self = Self::default();
        }
        if submit && !close {
            output.effects.push(Effect::Submit);
            ui.ctx().request_repaint();
        }
        if accept && !close {
            output.effects.push(Effect::Accept);
        }
        #[cfg(any(test, feature = "inspection"))]
        crate::error_boundary::paint_point_at(ui.ctx(), PAINT_POINT);
        output
    }

    pub(crate) fn apply(
        &mut self,
        ui: &Ui,
        store: &mut EditorStore,
        view: ViewId,
        editor: Id,
        provider: &mut dyn Provider,
        effects: Vec<Effect>,
    ) -> Applied {
        let mut applied = Applied::default();
        for effect in effects {
            match effect {
                Effect::Instruction(instruction) => {
                    provider.set_inline_edit_instruction(view, instruction)
                }
                Effect::Close => provider.close_inline_edit(view),
                Effect::Submit => provider.submit_inline_edit(store, view),
                Effect::Accept => match provider.accept_inline_edit(store, view) {
                    Ok(changed) => {
                        applied.changed = changed;
                        ui.memory_mut(|memory| memory.request_focus(editor));
                        *self = Self::default();
                    }
                    Err(error) => applied.errors.push(error),
                },
            }
        }
        applied
    }
}

pub(crate) fn paint_preview(
    ui: &Ui,
    session: &Session,
    rect: Rect,
    scroll_x: f32,
    appearance: &EditorAppearance,
    provider: &mut dyn Provider,
) {
    let Some(text) = session.preview.as_ref() else {
        return;
    };
    let mut job = provider
        .code(ui, &session.language, text)
        .unwrap_or_else(|| {
            egui::text::LayoutJob::simple(
                text.to_string(),
                appearance.font.clone(),
                appearance.foreground,
                f32::INFINITY,
            )
        });
    for section in &mut job.sections {
        section.format.line_height = Some(appearance.line_height);
    }
    job.wrap.max_width = f32::INFINITY;
    let galley = ui.painter().layout_job(job);
    let painter = ui.painter().with_clip_rect(rect.intersect(ui.clip_rect()));
    painter.rect_filled(rect, 0.0, appearance.background);
    painter.galley(
        pos2(rect.left() + PREVIEW_INDENT - scroll_x, rect.top()),
        galley,
        appearance.foreground,
    );
}
