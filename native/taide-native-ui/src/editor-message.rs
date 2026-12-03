use std::collections::HashMap;

use egui::{
    Color32, Event, FontId, Id, Key, LayerId, Modifiers, Order, Pos2, Rect, Shape, Stroke,
    StrokeKind, Ui, pos2, vec2,
};
use taide_native_editor::document::{DocumentId, EditorError};
use taide_native_editor::store::EditorStore;
use taide_native_editor::view::ViewId;

use crate::editor_geometry::EditorGeometry;
use crate::editor_overlay::{OverlayBounds, OverlayPreference, place_overlay};

/// The message monaco's `ReadOnlyMessageController` shows when a read-only code editor refuses
/// an edit and no `readOnlyMessage` is configured.
pub const READ_ONLY_EDITOR: &str = "Cannot edit in read-only editor";

const FONT_SIZE: f32 = 13.0;
const PADDING_X: f32 = 4.0;
const PADDING_Y: f32 = 2.0;
const BORDER_WIDTH: f32 = 1.0;
const CORNER_RADIUS: u8 = 3;
const ANCHOR_SIZE: f32 = 8.0;
const ANCHOR_LEFT: f32 = 2.0;
const MARGIN_LEFT: f32 = 6.0;
const PAGE_SIDE_PADDING: f32 = 15.0;
const MOUSE_LINES: isize = 3;
const FADE_IN_SECONDS: f64 = 0.15;
const FADE_OUT_SECONDS: f64 = 0.1;
const EASE_OUT_X: [f64; 2] = [0.0, 0.58];
const EASE_OUT_Y: [f64; 2] = [0.0, 1.0];
const PREFERENCES: [OverlayPreference; 2] = [OverlayPreference::Above, OverlayPreference::Below];
const ALERT_SALTS: [&str; 2] = ["alert", "alert-repeat"];

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Colors {
    pub background: Color32,
    pub foreground: Color32,
    pub border: Color32,
}

impl From<crate::editor_code_actions::Colors> for Colors {
    fn from(colors: crate::editor_code_actions::Colors) -> Self {
        Self {
            background: colors.message_background,
            foreground: colors.message_foreground,
            border: colors.message_border,
        }
    }
}

/// Where a message was painted in its last frame.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Painted {
    /// The whole widget: the message box and the band its anchor arrow sits in.
    pub node: Rect,
    pub message: Rect,
    /// The point of the anchor arrow, on the cursor line's top edge when `above`.
    pub tip: Pos2,
    pub above: bool,
    pub opacity: f32,
}

type Cursors = (DocumentId, usize, Vec<[usize; 4]>);

#[derive(Clone)]
struct Message {
    text: String,
    alert: Id,
    anchor: usize,
    anchor_line: isize,
    cursors: Cursors,
    opened_at: Option<f64>,
    closing_at: Option<f64>,
    is_close_requested: bool,
    was_focused: bool,
    shown_frame: Option<u64>,
    mouse_lines: Option<(isize, isize)>,
    painted: Option<Painted>,
}

/// The inline message of each editor view (monaco `MessageController`), owned by the caller so
/// the paint stage only reads the editor store.
#[derive(Default, Clone)]
pub struct Messages {
    messages: HashMap<ViewId, Message>,
}

fn layer(view: ViewId) -> LayerId {
    LayerId::new(Order::Tooltip, Id::new(("native-editor-message", view)))
}

fn ease_out(progress: f32) -> f32 {
    crate::css_motion::cubic_bezier(progress.clamp(0.0, 1.0), EASE_OUT_X, EASE_OUT_Y)
}

fn cursors(store: &EditorStore, view: ViewId) -> Result<Cursors, EditorError> {
    let current = store.views().get(view).ok_or(EditorError::NotFound)?;
    let snapshot = store.documents().snapshot(current.document)?;
    let position = |byte: usize| {
        let line = snapshot.rope.byte_to_line(byte);
        (line, byte - snapshot.rope.line_to_byte(line))
    };
    let positions = current
        .selection
        .selections
        .iter()
        .map(|selection| {
            let (anchor_line, anchor_column) = position(selection.anchor);
            let (head_line, head_column) = position(selection.head);
            [anchor_line, anchor_column, head_line, head_column]
        })
        .collect();
    Ok((current.document, current.selection.primary, positions))
}

fn pointer_target(geometry: &EditorGeometry, position: Pos2) -> Option<usize> {
    let is_text = geometry.content_rect.contains(position);
    if !is_text && !geometry.gutter_rect.contains(position) {
        return None;
    }
    let mut shown = geometry.rows.iter().filter(|row| {
        row.origin.y + geometry.line_height > geometry.rect.top()
            && row.origin.y < geometry.rect.bottom()
    });
    let row = shown
        .clone()
        .find(|row| row.origin.y <= position.y && position.y < row.origin.y + geometry.line_height)
        .or_else(|| {
            shown
                .next_back()
                .filter(|row| position.y >= row.origin.y + geometry.line_height)
        })?;
    Some(if is_text {
        row.byte_at(position)
    } else {
        row.segment.bytes.start
    })
}

impl Message {
    fn leaves_mouse_lines(
        &mut self,
        ui: &Ui,
        store: &EditorStore,
        view: ViewId,
        geometry: &EditorGeometry,
        pointer: Option<Pos2>,
    ) -> bool {
        let moved = ui.input(|input| {
            input
                .events
                .iter()
                .any(|event| matches!(event, Event::PointerMoved(_)))
        });
        let Some(byte) = pointer
            .filter(|_| moved)
            .and_then(|position| pointer_target(geometry, position))
        else {
            return false;
        };
        let Some(snapshot) = store
            .views()
            .get(view)
            .and_then(|current| store.documents().snapshot(current.document).ok())
        else {
            return false;
        };
        let line = snapshot.rope.byte_to_line(byte);
        let is_line_start = byte == snapshot.rope.line_to_byte(line);
        let line = line as isize;
        let Some((first, last)) = self.mouse_lines else {
            let (start, end) = (self.anchor_line - MOUSE_LINES, line + MOUSE_LINES);
            self.mouse_lines = Some((start.min(end), start.max(end)));
            return false;
        };
        line < first || line > last || (line == last && !is_line_start)
    }

    fn should_close(
        &mut self,
        ui: &Ui,
        store: &EditorStore,
        view: ViewId,
        geometry: &EditorGeometry,
        has_focus: bool,
    ) -> bool {
        let frame = ui.ctx().cumulative_frame_nr();
        let was_hidden = self.shown_frame.is_some_and(|shown| frame > shown + 1);
        let has_moved = !cursors(store, view).is_ok_and(|cursors| cursors == self.cursors);
        let pointer = ui.input(|input| input.pointer.hover_pos());
        let is_hovered = self
            .painted
            .zip(pointer)
            .is_some_and(|(painted, pointer)| painted.node.contains(pointer));
        let is_focused = has_focus && ui.is_enabled() && ui.input(|input| input.raw.focused);
        let is_blurred = self.was_focused && !is_focused && !is_hovered;
        self.was_focused = is_focused;
        was_hidden
            || has_moved
            || is_blurred
            || (!is_hovered && self.leaves_mouse_lines(ui, store, view, geometry, pointer))
    }

    fn paint(
        &self,
        ui: &Ui,
        view: ViewId,
        geometry: &EditorGeometry,
        colors: Colors,
        opacity: f32,
    ) -> Option<Painted> {
        let caret = geometry.caret_rect(self.anchor)?;
        let window = ui.ctx().content_rect();
        let inset = vec2(PADDING_X + BORDER_WIDTH, PADDING_Y + BORDER_WIDTH);
        let wrap_width = (window.width() - 2.0 * (PAGE_SIDE_PADDING + inset.x)).max(0.0);
        let galley = ui.fonts_mut(|fonts| {
            fonts.layout(
                self.text.clone(),
                FontId::proportional(FONT_SIZE),
                colors.foreground,
                wrap_width,
            )
        });
        let message_size = galley.size() + 2.0 * inset;
        let node_size = message_size + vec2(0.0, ANCHOR_SIZE);
        let placement = place_overlay(
            caret,
            node_size,
            &PREFERENCES,
            OverlayBounds::Page {
                editor: geometry.rect,
                window,
            },
        )?;
        let above = placement.preference == OverlayPreference::Above;
        let node = Rect::from_min_size(placement.position - vec2(MARGIN_LEFT, 0.0), node_size);
        let message = if above {
            Rect::from_min_size(node.min, message_size)
        } else {
            Rect::from_min_size(node.min + vec2(0.0, ANCHOR_SIZE), message_size)
        };
        let anchor_left = node.left() + ANCHOR_LEFT;
        let (base, tip) = if above {
            (message.bottom(), message.bottom() + ANCHOR_SIZE)
        } else {
            (message.top(), message.top() - ANCHOR_SIZE)
        };
        let tip = pos2(anchor_left + ANCHOR_SIZE, tip);
        let mut painter = ui.ctx().layer_painter(layer(view));
        painter.set_opacity(opacity);
        painter.rect_filled(message, CORNER_RADIUS, colors.background);
        painter.rect_stroke(
            message,
            CORNER_RADIUS,
            Stroke::new(BORDER_WIDTH, colors.border),
            StrokeKind::Inside,
        );
        painter.galley(message.min + inset, galley, colors.foreground);
        painter.add(Shape::convex_polygon(
            vec![
                pos2(anchor_left, base),
                pos2(anchor_left + 2.0 * ANCHOR_SIZE, base),
                tip,
            ],
            colors.border,
            Stroke::NONE,
        ));
        Some(Painted {
            node,
            message,
            tip,
            above,
            opacity,
        })
    }
}

impl Messages {
    /// Shows `text` at the primary cursor of `view`, replacing the message it shows, and centers
    /// the cursor line when it is outside the viewport (monaco `MessageController.showMessage`).
    pub fn open(
        &mut self,
        store: &mut EditorStore,
        view: ViewId,
        text: String,
    ) -> Result<(), EditorError> {
        self.messages
            .retain(|owner, _| store.views().get(*owner).is_some());
        let current = store.views().get(view).ok_or(EditorError::NotFound)?;
        let anchor = current.selection.selections[current.selection.primary].head;
        let anchor_line = store
            .documents()
            .snapshot(current.document)?
            .rope
            .byte_to_line(anchor) as isize;
        let cursors = cursors(store, view)?;
        store.request_selection_reveal(view, anchor..anchor, true)?;
        let [first, repeat] = ALERT_SALTS.map(|salt| layer(view).id.with(salt));
        let alert = match self.messages.get(&view) {
            Some(replaced) if replaced.alert == first => repeat,
            _ => first,
        };
        self.messages.insert(
            view,
            Message {
                text,
                alert,
                anchor,
                anchor_line,
                cursors,
                opened_at: None,
                closing_at: None,
                is_close_requested: false,
                was_focused: false,
                shown_frame: None,
                mouse_lines: None,
                painted: None,
            },
        );
        Ok(())
    }

    /// Drops `view`'s message without its fade-out, as when its editor is discarded.
    pub fn remove(&mut self, view: ViewId) {
        self.messages.remove(&view);
    }

    /// Closes `view`'s message, which fades out from its next paint, as a consumer does before it
    /// asks again (monaco `MessageController.closeMessage`).
    pub fn close(&mut self, view: ViewId) {
        if let Some(message) = self.messages.get_mut(&view) {
            message.is_close_requested = true;
        }
    }

    /// The text of `view`'s message while it is shown and not closing (monaco `messageVisible`).
    pub fn visible_text(&self, view: ViewId) -> Option<&str> {
        self.messages
            .get(&view)
            .filter(|message| message.closing_at.is_none() && !message.is_close_requested)
            .map(|message| message.text.as_str())
    }

    /// Where `view`'s message was painted last, including while it fades out.
    pub fn painted(&self, view: ViewId) -> Option<Painted> {
        self.messages.get(&view).and_then(|message| message.painted)
    }

    /// The accessibility node that announces `view`'s message while it shows (monaco
    /// `aria.alert`, a `role="alert"` region). A message that replaces another one takes the
    /// other of two nodes, so a repeated text is announced again like monaco's second alert
    /// container.
    pub fn alert_id(&self, view: ViewId) -> Option<Id> {
        self.messages.get(&view).map(|message| message.alert)
    }

    /// Closes `view`'s message on Escape while the editor `body` has focus, taking the key before
    /// the editor sees it (monaco `leaveEditorMessage`, weight `EditorContrib + 30`).
    pub fn close_on_escape(&mut self, ui: &Ui, view: ViewId, body: Option<Id>) {
        if self.visible_text(view).is_none() || !ui.is_enabled() {
            return;
        }
        let has_focus = body.is_some_and(|body| ui.memory(|memory| memory.has_focus(body)));
        if !has_focus || !ui.input_mut(|input| input.consume_key(Modifiers::NONE, Key::Escape)) {
            return;
        }
        let now = ui.input(|input| input.time);
        if let Some(message) = self.messages.get_mut(&view) {
            message.closing_at = Some(now);
        }
    }

    /// Paints `view`'s message over or under its cursor line, announcing it through the alert node
    /// [`Self::alert_id`] until it closes, and starts its fade-out when the cursors move, the editor
    /// text loses focus (or its `Ui` is disabled) while the pointer is off the message, the
    /// pointer leaves the lines around it, or the editor was not shown in the previous frame.
    pub fn show(
        &mut self,
        ui: &Ui,
        store: &EditorStore,
        view: ViewId,
        geometry: &EditorGeometry,
        has_focus: bool,
        colors: Colors,
    ) {
        let Some(message) = self.messages.get_mut(&view) else {
            return;
        };
        let now = ui.input(|input| input.time);
        if message.closing_at.is_none()
            && (message.is_close_requested
                || message.should_close(ui, store, view, geometry, has_focus))
        {
            message.closing_at = Some(now);
        }
        message.shown_frame = Some(ui.ctx().cumulative_frame_nr());
        let opacity = match message.closing_at {
            Some(closing_at) => {
                let progress = ((now - closing_at) / FADE_OUT_SECONDS) as f32;
                if progress >= 1.0 {
                    self.messages.remove(&view);
                    return;
                }
                1.0 - ease_out(progress)
            }
            None => {
                let opened_at = *message.opened_at.get_or_insert(now);
                ease_out(((now - opened_at) / FADE_IN_SECONDS) as f32)
            }
        };
        if message.closing_at.is_some() || opacity < 1.0 {
            ui.ctx().request_repaint();
        }
        message.painted = message.paint(ui, view, geometry, colors, opacity);
        if message.closing_at.is_some() {
            return;
        }
        let Some(painted) = message.painted else {
            return;
        };
        ui.ctx().accesskit_node_builder(message.alert, |node| {
            node.set_role(egui::accesskit::Role::Alert);
            node.set_live(egui::accesskit::Live::Assertive);
            node.set_label(message.text.clone());
            node.set_bounds(egui::accesskit::Rect {
                x0: painted.message.min.x.into(),
                y0: painted.message.min.y.into(),
                x1: painted.message.max.x.into(),
                y1: painted.message.max.y.into(),
            });
        });
    }
}
