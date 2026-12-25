use crate::editor_geometry::Row;
use egui::{Color32, Modifiers, Painter, Pos2, Rangef, Rect, pos2};
use std::ops::Range;
use taide_native_editor::bracket_navigation::bracket_pairs;
use taide_native_editor::display_layout::VerticalLayout;
use taide_native_editor::document::DocumentSnapshot;
use taide_native_editor::editing::{line_content_range, mouse_word_range};
use taide_native_editor::language_configuration::Language;
use taide_native_editor::syntax::TokenKind;
use taide_native_editor::view::{Selection, SelectionSet};

const WORD_CLICK: usize = 2;
const LINE_CLICK: usize = 3;
const ALL_CLICK: usize = 4;
const NEAR_OUTSIDE_UNITS: f32 = 1.5;
const FAR_OUTSIDE_UNITS: f32 = 3.0;
const NEAR_DRAG_SCROLL: DragScroll = DragScroll::new(30.0, 1.0);
const MIDDLE_DRAG_SCROLL: DragScroll = DragScroll::new(60.0, 2.0);
const FAR_DRAG_SCROLL: DragScroll = DragScroll::new(200.0, 7.0);
const TEXT_MARKER_WIDTH: f32 = 2.0;
const TEXT_MARKER_DOT_PERIOD: f32 = 4.0;
const TEXT_MARKER_LIGHT: Color32 = Color32::BLACK;
const TEXT_MARKER_DARK: Color32 = Color32::from_rgb(0xAE, 0xAF, 0xAD);
const RTL_RANGES: [(u32, u32); 46] = [
    (0x5BE, 0x5BE),
    (0x5C0, 0x5C0),
    (0x5C3, 0x5C3),
    (0x5C6, 0x5C6),
    (0x5D0, 0x5F4),
    (0x608, 0x608),
    (0x60B, 0x60B),
    (0x60D, 0x60D),
    (0x61B, 0x64A),
    (0x66D, 0x66F),
    (0x671, 0x6D5),
    (0x6E5, 0x6E6),
    (0x6EE, 0x6EF),
    (0x6FA, 0x710),
    (0x712, 0x72F),
    (0x74D, 0x7A5),
    (0x7B1, 0x7EA),
    (0x7F4, 0x7F5),
    (0x7FA, 0x7FA),
    (0x7FE, 0x815),
    (0x81A, 0x81A),
    (0x824, 0x824),
    (0x828, 0x828),
    (0x830, 0x858),
    (0x85E, 0x88E),
    (0x8A0, 0x8C9),
    (0x200F, 0x200F),
    (0xFB1D, 0xFB1D),
    (0xFB1F, 0xFB28),
    (0xFB2A, 0xFD3D),
    (0xFD50, 0xFDC7),
    (0xFDF0, 0xFDFC),
    (0xFE70, 0xFEFC),
    (0x10800, 0x1091B),
    (0x10920, 0x10A00),
    (0x10A10, 0x10A35),
    (0x10A40, 0x10AE4),
    (0x10AEB, 0x10B35),
    (0x10B40, 0x10D23),
    (0x10E80, 0x10EA9),
    (0x10EAD, 0x10F45),
    (0x10F51, 0x10F81),
    (0x10F86, 0x10FF6),
    (0x1E800, 0x1E8CF),
    (0x1E900, 0x1E943),
    (0x1E94B, 0x1EEBB),
];

#[derive(Clone, Copy)]
enum DragUnit {
    Character,
    Word,
    Line,
    Column,
}

struct DragScroll {
    minimum: f32,
    viewports: f32,
}

impl DragScroll {
    const fn new(minimum: f32, viewports: f32) -> Self {
        Self { minimum, viewports }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Edge {
    Above,
    Below,
    Left,
    Right,
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct Outside {
    pub edge: Edge,
    distance: f32,
}

impl Outside {
    pub(crate) fn of(pointer: Pos2, editor: Rect, text: Rangef) -> Option<Self> {
        let (edge, distance) = if pointer.y < editor.top() {
            (Edge::Above, editor.top() - pointer.y)
        } else if pointer.y > editor.bottom() {
            (Edge::Below, pointer.y - editor.bottom())
        } else if pointer.x <= text.min {
            (Edge::Left, text.min - pointer.x)
        } else if pointer.x >= text.max {
            (Edge::Right, pointer.x - text.max)
        } else {
            return None;
        };
        Some(Self { edge, distance })
    }

    pub(crate) fn speed(&self, viewport: f32, unit: f32) -> f32 {
        let distance = self.distance / unit;
        let scroll = if distance <= NEAR_OUTSIDE_UNITS {
            NEAR_DRAG_SCROLL
        } else if distance <= FAR_OUTSIDE_UNITS {
            MIDDLE_DRAG_SCROLL
        } else {
            FAR_DRAG_SCROLL
        };
        (viewport / unit * (scroll.viewports + distance)).max(scroll.minimum)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum PointerReveal {
    Nothing,
    Line,
    Cursor,
}

pub(crate) struct PointerUpdate {
    pub selection: SelectionSet,
    pub reveal: PointerReveal,
}

impl PointerUpdate {
    fn unrevealed(selection: SelectionSet) -> Self {
        Self {
            selection,
            reveal: PointerReveal::Nothing,
        }
    }
}

#[derive(Clone)]
struct Drag {
    revision: u64,
    selections: SelectionSet,
    active: usize,
    unit: DragUnit,
    initial: Range<usize>,
    row: usize,
    x: f32,
    reveal: PointerReveal,
    position: Pos2,
    has_moved: bool,
    scrolled_at: Option<f64>,
}

#[derive(Clone)]
struct TextDrag {
    revision: u64,
    grabbed: Option<Range<usize>>,
    was_grabbed: bool,
    marker: Option<usize>,
    reveal: Option<usize>,
    target: Option<usize>,
    position: Pos2,
    focused: bool,
}

#[derive(Default, Clone)]
pub(crate) struct PointerSelection {
    previous: Option<(f64, Pos2, usize)>,
    drag: Option<Drag>,
    text_drag: Option<TextDrag>,
}

pub(crate) struct PointerInput {
    pub pressed: bool,
    pub down: bool,
    pub head: usize,
    pub row: usize,
    pub position: Pos2,
    pub modifiers: Modifiers,
    pub time: f64,
    pub max_click_dist: f32,
    pub max_double_click_delay: f64,
    pub gutter: bool,
    pub on_text: bool,
    pub drag_target: Option<usize>,
    pub drop_target: Option<usize>,
    pub focused: bool,
    pub is_outside: bool,
}

pub(crate) enum TextDrop {
    Move {
        selection: Range<usize>,
        target: usize,
        copy: bool,
    },
    Select(SelectionSet),
}

pub(crate) fn paint_text_marker(
    painter: &Painter,
    rows: &[Row],
    byte: usize,
    line_height: f32,
    dark_mode: bool,
) {
    let Some(row) = rows
        .iter()
        .find(|row| row.segment.bytes.contains(&byte) || row.segment.bytes.end == byte)
    else {
        return;
    };
    let left = row.caret_rect(byte).left();
    let bottom = row.origin.y + line_height;
    let color = if dark_mode {
        TEXT_MARKER_DARK
    } else {
        TEXT_MARKER_LIGHT
    };
    let mut top = row.origin.y;
    while top < bottom {
        painter.rect_filled(
            Rect::from_min_max(
                pos2(left, top),
                pos2(
                    left + TEXT_MARKER_WIDTH,
                    (top + TEXT_MARKER_WIDTH).min(bottom),
                ),
            ),
            0.0,
            color,
        );
        top += TEXT_MARKER_DOT_PERIOD;
    }
}

pub(crate) fn is_text_copy(modifiers: Modifiers, is_mac: bool) -> bool {
    if is_mac {
        modifiers.alt
    } else {
        modifiers.ctrl
    }
}

pub(crate) struct ZonePositions {
    pub before: Option<usize>,
    pub after: Option<usize>,
    pub is_overlay: bool,
}

impl ZonePositions {
    pub(crate) fn jump(&self, anchor: usize) -> Option<usize> {
        let (Some(before), Some(after)) = (self.before, self.after) else {
            return None;
        };
        Some(if before < anchor { before } else { after })
    }
}

pub(crate) fn zone_positions(
    layout: &VerticalLayout,
    row_count: usize,
    offset: f32,
    segment: impl Fn(usize) -> Range<usize>,
) -> Option<ZonePositions> {
    let row = layout.row_at(offset);
    if row_count == 0
        || offset >= layout.content_height()
        || (layout.row_top(row)..layout.row_bottom(row)).contains(&offset)
    {
        return None;
    }
    let previous = if offset < layout.row_top(row) {
        row.checked_sub(1)
    } else {
        Some(row)
    };
    let next = previous.map_or(Some(0), |previous| {
        Some(previous + 1).filter(|next| *next < row_count)
    });
    Some(ZonePositions {
        before: previous.map(|row| segment(row).end),
        after: next.map(|row| segment(row).start),
        is_overlay: layout.zone().is_some_and(|zone| zone.contains(&offset)),
    })
}

fn contains(range: &Range<usize>, byte: usize) -> bool {
    range.start <= byte && byte <= range.end
}

fn ordered(selection: &Selection) -> Range<usize> {
    selection.anchor.min(selection.head)..selection.anchor.max(selection.head)
}

fn released(
    text_drag: TextDrag,
    selection: &SelectionSet,
    shift: bool,
    copy: bool,
) -> Option<TextDrop> {
    let target = text_drag.target?;
    let Some(grabbed) = text_drag.grabbed else {
        if shift {
            return Some(TextDrop::Select(SelectionSet {
                primary: 0,
                selections: vec![Selection {
                    anchor: selection.selections[selection.primary].anchor,
                    head: target,
                }],
            }));
        }
        let mut collapsed = selection.clone();
        for selection in &mut collapsed.selections {
            if contains(&ordered(selection), target) {
                *selection = Selection {
                    anchor: target,
                    head: target,
                };
            }
        }
        return Some(TextDrop::Select(collapsed.normalized()));
    };
    let is_beside = copy && (target == grabbed.start || target == grabbed.end);
    (!contains(&grabbed, target) || is_beside).then_some(TextDrop::Move {
        selection: grabbed,
        target,
        copy,
    })
}

fn line_range(document: &DocumentSnapshot, byte: usize) -> Range<usize> {
    let line = document.rope.byte_to_line(byte);
    let end = if line + 1 < document.rope.len_lines() {
        document.rope.line_to_byte(line + 1)
    } else {
        document.rope.len_bytes()
    };
    document.rope.line_to_byte(line)..end
}

fn block_range(
    document: &DocumentSnapshot,
    byte: usize,
    language: Option<Language<'_>>,
) -> Option<Range<usize>> {
    let language = language?;
    if let Some(pair) = bracket_pairs(document, language)
        .iter()
        .find(|pair| pair.open.end == byte || pair.close.start == byte)
    {
        return Some(pair.open.end..pair.close.start);
    }
    let line = document.rope.byte_to_line(byte);
    let range = line_content_range(document, line);
    let text = document.rope.byte_slice(range.clone()).to_string();
    let tokens = language.syntax.accurate_tokens(document, line)?;
    let offset = byte.saturating_sub(range.start);
    let index = tokens
        .partition_point(|token| token.start_byte <= offset)
        .saturating_sub(1);
    if tokens.get(index)?.kind != TokenKind::String {
        return None;
    }
    let mut first = index;
    let mut last = index;
    while first > 0 && tokens[first - 1].kind == TokenKind::String {
        first -= 1;
    }
    while tokens
        .get(last + 1)
        .is_some_and(|token| token.kind == TokenKind::String)
    {
        last += 1;
    }
    let start = tokens[first].start_byte;
    let end = tokens
        .get(last + 1)
        .map_or(text.len(), |token| token.start_byte);
    let content = text.get(start..end)?;
    if content.chars().any(|character| {
        RTL_RANGES
            .iter()
            .any(|(first, last)| (*first..=*last).contains(&u32::from(character)))
    }) {
        return None;
    }
    let quote = content.chars().next()?;
    if !matches!(quote, '\'' | '"' | '`')
        || !content.ends_with(quote)
        || end < start + 2
        || offset != start + 1 && offset != end - 1
    {
        return None;
    }
    Some(range.start + start + 1..range.start + end - 1)
}

impl PointerSelection {
    pub(crate) fn text_marker(&self) -> Option<usize> {
        self.text_drag.as_ref()?.marker
    }

    pub(crate) fn is_moving_text(&self) -> bool {
        self.text_drag
            .as_ref()
            .is_some_and(|text_drag| text_drag.grabbed.is_some())
    }

    pub(crate) fn take_text_reveal(&mut self) -> Option<usize> {
        self.text_drag.as_mut()?.reveal.take()
    }

    pub(crate) fn has_grabbed_text(&self) -> bool {
        self.text_drag
            .as_ref()
            .is_some_and(|text_drag| text_drag.was_grabbed)
    }

    pub(crate) fn is_dragging(&self) -> bool {
        self.drag.is_some()
    }

    pub(crate) fn finish_drag(&mut self) {
        self.drag = None;
    }

    pub(crate) fn is_selecting(&self, position: Pos2) -> bool {
        self.drag
            .as_ref()
            .is_some_and(|drag| drag.has_moved || drag.position != position)
    }

    pub(crate) fn scroll_seconds(&mut self, time: f64) -> f32 {
        self.drag
            .as_mut()
            .and_then(|drag| drag.scrolled_at.replace(time))
            .map_or(0.0, |previous| (time - previous) as f32)
    }

    pub(crate) fn stop_scrolling(&mut self) {
        if let Some(drag) = &mut self.drag {
            drag.scrolled_at = None;
        }
    }

    pub(crate) fn has_text_drag(&self) -> bool {
        self.text_drag.is_some()
    }

    pub(crate) fn cancel_text_drag(&mut self) {
        self.text_drag = None;
    }

    pub(crate) fn finish_text_drag(
        &mut self,
        document: &DocumentSnapshot,
        selection: &SelectionSet,
        shift: bool,
        copy: bool,
    ) -> Option<TextDrop> {
        let text_drag = self
            .text_drag
            .take()
            .filter(|text_drag| text_drag.revision == document.revision)?;
        released(text_drag, selection, shift, copy)
    }

    pub(crate) fn update(
        &mut self,
        document: &DocumentSnapshot,
        selection: &SelectionSet,
        input: PointerInput,
        row_at: impl Fn(usize) -> Row,
        row_of: impl Fn(usize) -> usize,
        language: Option<Language<'_>>,
    ) -> Option<PointerUpdate> {
        if input.pressed {
            self.text_drag = None;
            if input.modifiers.alt && (input.modifiers.ctrl || input.modifiers.mac_cmd) {
                self.drag = None;
                return None;
            }
            let count = self
                .previous
                .filter(|(time, position, _)| {
                    input.time - time < input.max_double_click_delay
                        && position.distance(input.position) < input.max_click_dist
                })
                .map_or(1, |(_, _, count)| count + 1);
            self.previous = Some((input.time, input.position, count));
            let primary = ordered(&selection.selections[selection.primary]);
            if count == 1
                && !input.modifiers.alt
                && !document.metadata.read_only
                && input.on_text
                && !primary.is_empty()
                && contains(&primary, input.head)
            {
                self.drag = None;
                let text_drag = TextDrag {
                    revision: document.revision,
                    grabbed: None,
                    was_grabbed: false,
                    marker: None,
                    reveal: None,
                    target: input.drop_target,
                    position: input.position,
                    focused: input.focused,
                };
                if input.down {
                    self.text_drag = Some(text_drag);
                    return None;
                }
                return match released(text_drag, selection, input.modifiers.shift, false)? {
                    TextDrop::Select(selection) => Some(PointerUpdate::unrevealed(selection)),
                    TextDrop::Move { .. } => None,
                };
            }
            if count >= ALL_CLICK {
                self.drag = None;
                return Some(PointerUpdate::unrevealed(SelectionSet {
                    primary: 0,
                    selections: vec![Selection {
                        anchor: 0,
                        head: document.rope.len_bytes(),
                    }],
                }));
            }
            let unit = if input.gutter || count == LINE_CLICK {
                DragUnit::Line
            } else if count == WORD_CLICK {
                DragUnit::Word
            } else if input.modifiers.alt && input.modifiers.shift {
                DragUnit::Column
            } else {
                DragUnit::Character
            };
            let mut selections = selection.clone();
            let initial = match unit {
                DragUnit::Word => (!input.modifiers.alt)
                    .then(|| block_range(document, input.head, language))
                    .flatten()
                    .unwrap_or_else(|| mouse_word_range(document, input.head, false)),
                DragUnit::Line => line_range(document, input.head),
                DragUnit::Column => {
                    let anchor = selection.selections[selection.primary].anchor;
                    anchor..anchor
                }
                DragUnit::Character if input.modifiers.shift => {
                    let anchor = selection.selections[selection.primary].anchor;
                    anchor..anchor
                }
                DragUnit::Character => input.head..input.head,
            };
            let active = if input.modifiers.alt && !input.modifiers.shift {
                if count == 1 {
                    if selections.selections.len() > 1
                        && let Some(index) = selections.selections.iter().position(|s| {
                            s.anchor.min(s.head) <= input.head && input.head <= s.anchor.max(s.head)
                        })
                    {
                        selections.selections.remove(index);
                        selections.primary = selections
                            .primary
                            .saturating_sub(usize::from(index < selections.primary))
                            .min(selections.selections.len() - 1);
                        self.drag = None;
                        return Some(PointerUpdate::unrevealed(selections));
                    }
                    selections.selections.push(Selection {
                        anchor: input.head,
                        head: input.head,
                    });
                }
                selections.selections.len() - 1
            } else {
                selections = SelectionSet::default();
                0
            };
            let origin_row = row_of(initial.start);
            let origin = row_at(origin_row);
            let origin_x = origin.caret_rect(initial.start).left() - origin.origin.x;
            self.drag = Some(Drag {
                revision: document.revision,
                selections,
                active,
                unit,
                initial,
                row: origin_row,
                x: origin_x,
                reveal: match unit {
                    DragUnit::Character | DragUnit::Word if input.modifiers.alt => {
                        PointerReveal::Nothing
                    }
                    DragUnit::Character | DragUnit::Word | DragUnit::Column => {
                        PointerReveal::Cursor
                    }
                    DragUnit::Line => PointerReveal::Line,
                },
                position: input.position,
                has_moved: false,
                scrolled_at: None,
            });
        }
        if let Some(text_drag) = self.text_drag.as_mut() {
            if text_drag.revision != document.revision {
                self.text_drag = None;
                return None;
            }
            if text_drag.focused && !input.focused {
                text_drag.grabbed = None;
                text_drag.marker = None;
            }
            text_drag.focused = input.focused;
            text_drag.target = input.drop_target;
            if !input.down || input.position == text_drag.position {
                return None;
            }
            text_drag.position = input.position;
            let position = input.drag_target?;
            if text_drag.grabbed.is_none() {
                let mut containing = selection
                    .selections
                    .iter()
                    .map(ordered)
                    .filter(|range| contains(range, position));
                let (Some(grabbed), None) = (containing.next(), containing.next()) else {
                    return None;
                };
                text_drag.grabbed = Some(grabbed);
                text_drag.was_grabbed = true;
            }
            let is_inside = text_drag
                .grabbed
                .as_ref()
                .is_some_and(|grabbed| contains(grabbed, position));
            text_drag.marker = (!is_inside).then_some(position);
            text_drag.reveal = text_drag.marker;
            return None;
        }
        let drag = self.drag.as_mut()?;
        if drag.revision != document.revision {
            self.drag = None;
            return None;
        }
        let has_moved = input.position != drag.position;
        if !input.pressed && !has_moved && !(input.is_outside && input.down) {
            if !input.down {
                self.drag = None;
            }
            return None;
        }
        drag.position = input.position;
        drag.has_moved |= has_moved;
        let reveal = if input.is_outside {
            PointerReveal::Nothing
        } else {
            drag.reveal
        };
        let mut result = drag.selections.clone();
        match drag.unit {
            DragUnit::Column => {
                let lines: Vec<_> = if input.row >= drag.row {
                    (drag.row..=input.row).collect()
                } else {
                    (input.row..=drag.row).rev().collect()
                };
                let from = drag.x + row_at(drag.row).origin.x;
                let to = input.position.x;
                let mut selections = Vec::new();
                for line in &lines {
                    let row = row_at(*line);
                    let anchor = row.byte_at(Pos2::new(from, row.origin.y));
                    let head = row.byte_at(Pos2::new(to, row.origin.y));
                    let start = row.caret_rect(anchor).left();
                    let end = row.caret_rect(head).left();
                    if from < to && (start > to || end < from)
                        || from > to && (end > from || start < to)
                    {
                        continue;
                    }
                    selections.push(Selection { anchor, head });
                }
                if selections.is_empty() {
                    selections = lines
                        .into_iter()
                        .map(|line| {
                            let byte = row_at(line).segment.bytes.end;
                            Selection {
                                anchor: byte,
                                head: byte,
                            }
                        })
                        .collect();
                }
                result = SelectionSet {
                    primary: 0,
                    selections,
                };
            }
            DragUnit::Character => {
                result.selections[drag.active] = Selection {
                    anchor: drag.initial.start,
                    head: input.head,
                }
            }
            DragUnit::Word | DragUnit::Line => {
                let target = if matches!(drag.unit, DragUnit::Word) {
                    mouse_word_range(document, input.head, true)
                } else {
                    line_range(document, input.head)
                };
                result.selections[drag.active] = if input.head < drag.initial.start {
                    Selection {
                        anchor: drag.initial.end,
                        head: target.start,
                    }
                } else {
                    Selection {
                        anchor: drag.initial.start,
                        head: target.end.max(drag.initial.end),
                    }
                };
            }
        }
        if !input.down {
            self.drag = None;
        }
        Some(PointerUpdate {
            selection: result.normalized(),
            reveal,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const LINE_HEIGHT: f32 = 20.0;
    const ROWS: [Range<usize>; 3] = [0..7, 8..15, 16..23];

    fn positions(
        layout: &VerticalLayout,
        offset: f32,
    ) -> Option<(Option<usize>, Option<usize>, bool)> {
        zone_positions(layout, ROWS.len(), offset, |row| ROWS[row].clone())
            .map(|zone| (zone.before, zone.after, zone.is_overlay))
    }

    #[test]
    fn 끌기_위치가_view_zone이면_앞뒤_줄_위치를_내고_선택_시작_앞이면_앞으로_건너뛴다() {
        let after_first = VerticalLayout::new(LINE_HEIGHT, ROWS.len())
            .with_additional_zones([(0, 2.0 * LINE_HEIGHT)]);
        assert_eq!(positions(&after_first, 0.5 * LINE_HEIGHT), None);
        assert_eq!(
            positions(&after_first, 1.5 * LINE_HEIGHT),
            Some((Some(7), Some(8), false))
        );
        assert_eq!(positions(&after_first, 3.5 * LINE_HEIGHT), None);
        assert_eq!(positions(&after_first, 5.0 * LINE_HEIGHT), None);
        let zone = zone_positions(&after_first, ROWS.len(), 1.5 * LINE_HEIGHT, |row| {
            ROWS[row].clone()
        })
        .unwrap();
        assert_eq!(zone.jump(12), Some(7));
        assert_eq!(zone.jump(7), Some(8));
        assert_eq!(zone.jump(4), Some(8));

        let before_first =
            VerticalLayout::new(LINE_HEIGHT, ROWS.len()).with_before_zones([(0, LINE_HEIGHT)]);
        assert_eq!(
            positions(&before_first, 0.5 * LINE_HEIGHT),
            Some((None, Some(0), false))
        );
        let after_last =
            VerticalLayout::new(LINE_HEIGHT, ROWS.len()).with_additional_zones([(2, LINE_HEIGHT)]);
        assert_eq!(
            positions(&after_last, 3.5 * LINE_HEIGHT),
            Some((Some(23), None, false))
        );
        let lone = zone_positions(&after_last, ROWS.len(), 3.5 * LINE_HEIGHT, |row| {
            ROWS[row].clone()
        })
        .unwrap();
        assert_eq!(lone.jump(0), None);

        let widget = VerticalLayout::new(LINE_HEIGHT, ROWS.len()).with_zone(1, 2.0 * LINE_HEIGHT);
        assert_eq!(
            positions(&widget, 2.5 * LINE_HEIGHT),
            Some((Some(15), Some(16), true))
        );
    }
}
