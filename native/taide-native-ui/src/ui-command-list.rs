use std::sync::Arc;

use egui::text::{LayoutJob, TextFormat, TextWrapping};
use egui::{
    Align, Color32, FontId, Galley, Id, Key, Layout, Modifiers, Painter, Rect, Sense, Stroke,
    StrokeKind, Ui, UiBuilder, Vec2, pos2,
};

use crate::line_text;
use crate::lucide_icons::{self, Lucide};
use crate::ui_tokens::{BORDER_WIDTH, RADIUS_SM, Tokens};

/// `CommandInput`'s wrapper height (`h-9`), its bottom border included.
pub const INPUT_HEIGHT: f32 = 36.0;
/// `CommandList`'s `max-h-[300px]`.
pub const LIST_MAX_HEIGHT: f32 = 300.0;
/// `CommandGroup`'s `p-1`.
pub const GROUP_PADDING: f32 = 4.0;
/// A `[cmdk-group-heading]` row: one `text-xs` line inside `py-1.5`.
pub const HEADING_HEIGHT: f32 = XS_LINE_HEIGHT + HEADING_PADDING_Y * 2.0;
/// `CommandInput`'s `px-3`.
pub const INPUT_PADDING_X: f32 = 12.0;
/// `CommandInput`'s `gap-2` between the search icon and the field.
pub const INPUT_GAP: f32 = 8.0;
/// `SearchIcon`'s `size-4`.
pub const INPUT_ICON_SIZE: f32 = 16.0;
/// `SearchIcon`'s `opacity-50`.
pub const INPUT_ICON_OPACITY: f32 = 0.5;
/// `[cmdk-group-heading]`'s `px-2`.
pub const HEADING_PADDING_X: f32 = 8.0;
const HEADING_PADDING_Y: f32 = 6.0;
const EMPTY_PADDING_Y: f32 = 24.0;
const COMPACT_EMPTY_PADDING_Y: f32 = 16.0;
const SHORTCUT_LETTER_SPACING: f32 = 1.2;
const SM_FONT_SIZE: f32 = 14.0;
const SM_LINE_HEIGHT: f32 = 20.0;
const XS_FONT_SIZE: f32 = 12.0;
const XS_LINE_HEIGHT: f32 = 16.0;
const ELLIPSIS: char = '…';

/// The two text sizes cmdk lists use: `text-sm` (the default) and `text-xs`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TextSize {
    Sm,
    Xs,
}

impl TextSize {
    pub fn font_size(self) -> f32 {
        match self {
            Self::Sm => SM_FONT_SIZE,
            Self::Xs => XS_FONT_SIZE,
        }
    }

    pub fn line_height(self) -> f32 {
        match self {
            Self::Sm => SM_LINE_HEIGHT,
            Self::Xs => XS_LINE_HEIGHT,
        }
    }
}

/// Where [`paint_input`] put the search icon and where the text field goes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct InputLayout {
    pub icon: Rect,
    pub field: Rect,
}

/// `CommandInput`'s wrapper (`flex h-9 items-center gap-2 border-b px-3`) in `row`: the bottom
/// border in `separator` (the consumer's `border-b-*` color) and the 16px `SearchIcon` at 50% of
/// `foreground`, centered with the field on the content box above the border.
pub fn paint_input(
    painter: &Painter,
    row: Rect,
    separator: Color32,
    foreground: Color32,
) -> InputLayout {
    painter.hline(
        row.x_range(),
        row.bottom() - BORDER_WIDTH / 2.0,
        Stroke::new(BORDER_WIDTH, separator),
    );
    let content_center = (row.top() + row.bottom() - BORDER_WIDTH) / 2.0;
    let icon = Rect::from_center_size(
        pos2(
            row.left() + INPUT_PADDING_X + INPUT_ICON_SIZE / 2.0,
            content_center,
        ),
        Vec2::splat(INPUT_ICON_SIZE),
    );
    lucide_icons::paint(
        painter,
        icon,
        Lucide::Search,
        foreground.gamma_multiply(INPUT_ICON_OPACITY),
    );
    let field = Rect::from_min_max(
        pos2(icon.right() + INPUT_GAP, row.top()),
        pos2(row.right() - INPUT_PADDING_X, row.bottom() - BORDER_WIDTH),
    );
    InputLayout { icon, field }
}

/// `CommandPrimitive.Input` (`bg-transparent outline-hidden`): a frameless single line that
/// leaves Enter to the list, in `size` and `foreground`.
pub fn field<'t>(
    text: &'t mut String,
    id: Id,
    size: TextSize,
    foreground: Color32,
    placeholder: &str,
) -> egui::TextEdit<'t> {
    let font = FontId::proportional(size.font_size());
    egui::TextEdit::singleline(text)
        .id(id)
        .frame(egui::Frame::NONE)
        .margin(egui::Margin::ZERO)
        .return_key(None)
        .vertical_align(Align::Center)
        .font(font.clone())
        .text_color(foreground)
        .hint_text(egui::RichText::new(placeholder).font(font))
}

/// Shows a [`field`] filling the [`InputLayout::field`] rect of an already allocated input row,
/// its placeholder in `muted` (`placeholder:text-muted-foreground`; the text edit paints the hint
/// in the weak text color).
pub fn show_field(
    ui: &mut Ui,
    rect: Rect,
    edit: egui::TextEdit<'_>,
    muted: Color32,
) -> egui::Response {
    let mut field_ui = ui.new_child(
        UiBuilder::new()
            .max_rect(rect)
            .layout(Layout::left_to_right(Align::Center)),
    );
    field_ui.style_mut().visuals.weak_text_color = Some(muted);
    edit.min_size(Vec2::new(0.0, rect.height()))
        .desired_width(rect.width())
        .show(&mut field_ui)
        .response
        .response
}

/// `CommandEmpty`: `py-6 text-center text-sm` by default, or the `py-4 text-center text-xs`
/// override the font picker and the project icon picker give it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Empty {
    Default,
    Compact,
}

/// Draws the empty state across the available width, its text wrapped and centered in `color`,
/// and returns the allocated rect.
pub fn empty(ui: &mut Ui, text: &str, style: Empty, color: Color32) -> Rect {
    let (size, padding_y) = match style {
        Empty::Default => (TextSize::Sm, EMPTY_PADDING_Y),
        Empty::Compact => (TextSize::Xs, COMPACT_EMPTY_PADDING_Y),
    };
    let width = ui.available_width();
    let mut job = LayoutJob::single_section(
        text.to_owned(),
        TextFormat {
            font_id: FontId::proportional(size.font_size()),
            line_height: Some(size.line_height()),
            color,
            ..Default::default()
        },
    );
    job.wrap.max_width = width;
    job.halign = Align::Center;
    let galley = ui.fonts_mut(|fonts| fonts.layout_job(job));
    let (rect, _) = ui.allocate_exact_size(
        Vec2::new(
            width,
            galley.size().y.max(size.line_height()) + padding_y * 2.0,
        ),
        Sense::hover(),
    );
    line_text::paint(
        ui.painter(),
        pos2(rect.center().x, rect.top() + padding_y),
        galley,
        color,
    );
    rect
}

/// Text in the `[cmdk-group-heading]` style (`text-xs font-medium`), truncated to `max_width`.
/// Content a heading carries along (the palette's refreshing label) uses it too, painted with
/// [`line_text::paint`].
pub fn heading_text(ui: &Ui, text: &str, max_width: f32, color: Color32) -> Arc<Galley> {
    let mut job = LayoutJob::single_section(
        text.to_owned(),
        TextFormat {
            font_id: FontId::new(XS_FONT_SIZE, crate::font_families::medium(ui)),
            line_height: Some(XS_LINE_HEIGHT),
            color,
            ..Default::default()
        },
    );
    job.wrap = truncation(max_width);
    ui.fonts_mut(|fonts| fonts.layout_job(job))
}

/// `[cmdk-group-heading]` (`px-2 py-1.5 text-xs font-medium text-muted-foreground`) in `rect`, a
/// [`HEADING_HEIGHT`] row, with `color` as the muted foreground. Returns the line's free space
/// right of the title, for what the heading carries after it.
pub fn paint_heading(ui: &Ui, rect: Rect, text: &str, color: Color32) -> Rect {
    let line = Rect::from_min_max(
        pos2(
            rect.left() + HEADING_PADDING_X,
            rect.top() + HEADING_PADDING_Y,
        ),
        pos2(
            rect.right() - HEADING_PADDING_X,
            rect.bottom() - HEADING_PADDING_Y,
        ),
    );
    let title = heading_text(ui, text, line.width(), color);
    let title_right = (line.left() + title.size().x).min(line.right());
    line_text::paint(ui.painter(), line.min, title, color);
    Rect::from_min_max(pos2(title_right, line.top()), line.max)
}

/// `CommandShortcut` (`text-xs tracking-widest`), truncated to `max_width`, in `color` (the muted
/// foreground, faded with a disabled row).
pub fn shortcut(ui: &Ui, text: &str, max_width: f32, color: Color32) -> Arc<Galley> {
    let mut job = LayoutJob::single_section(
        text.to_owned(),
        TextFormat {
            font_id: FontId::proportional(XS_FONT_SIZE),
            extra_letter_spacing: SHORTCUT_LETTER_SPACING,
            line_height: Some(XS_LINE_HEIGHT),
            color,
            ..Default::default()
        },
    );
    job.wrap = truncation(max_width);
    ui.fonts_mut(|fonts| fonts.layout_job(job))
}

/// Paints a [`shortcut`] at the right end of an item's `content` (`ml-auto`), vertically centered,
/// and returns where it went.
pub fn paint_shortcut(
    painter: &Painter,
    content: Rect,
    galley: Arc<Galley>,
    color: Color32,
) -> Rect {
    let rect = Rect::from_min_size(
        pos2(
            content.right() - galley.size().x,
            content.center().y - galley.size().y / 2.0,
        ),
        galley.size(),
    );
    line_text::paint(painter, rect.min, galley, color);
    rect
}

fn truncation(max_width: f32) -> TextWrapping {
    TextWrapping {
        max_width: max_width.max(0.0),
        max_rows: 1,
        break_anywhere: true,
        overflow_character: Some(ELLIPSIS),
    }
}

/// A key of a cmdk list, after the keymap translated modifiers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Navigation {
    Next,
    Previous,
    First,
    Last,
    Activate,
    Dismiss,
}

/// The cmdk list keys: arrows (with Cmd jumping to an end), the `⌃N`/`⌃J` and `⌃P`/`⌃K` vim
/// bindings, Home/End, Enter and Escape.
pub fn navigation(key: Key, modifiers: Modifiers) -> Option<Navigation> {
    let is_vim_binding = modifiers.ctrl && !modifiers.shift;
    let forward = if modifiers.mac_cmd {
        Navigation::Last
    } else {
        Navigation::Next
    };
    let backward = if modifiers.mac_cmd {
        Navigation::First
    } else {
        Navigation::Previous
    };
    match key {
        Key::ArrowDown => Some(forward),
        Key::N | Key::J if is_vim_binding => Some(forward),
        Key::ArrowUp => Some(backward),
        Key::P | Key::K if is_vim_binding => Some(backward),
        Key::Home => Some(Navigation::First),
        Key::End => Some(Navigation::Last),
        Key::Enter => Some(Navigation::Activate),
        Key::Escape => Some(Navigation::Dismiss),
        _ => None,
    }
}

/// Removes the pressed list keys that `accepts` takes from this frame's input, in order, so the
/// search field drawn after this call never sees them.
pub fn take(context: &egui::Context, accepts: impl Fn(Navigation) -> bool) -> Vec<Navigation> {
    let mut steps = Vec::new();
    context.input_mut(|input| {
        input.events.retain(|event| {
            let egui::Event::Key {
                key,
                pressed: true,
                modifiers,
                ..
            } = event
            else {
                return true;
            };
            match navigation(*key, *modifiers).filter(|step| accepts(*step)) {
                Some(step) => {
                    steps.push(step);
                    false
                }
                None => true,
            }
        })
    });
    steps
}

/// The row a move selects among `len` enabled rows. cmdk does not `loop` (no consumer sets it), so
/// moving past either end selects nothing new.
pub fn target(current: Option<usize>, len: usize, navigation: Navigation) -> Option<usize> {
    let last = len.checked_sub(1)?;
    match navigation {
        Navigation::Next => {
            Some(current.map_or(0, |index| index + 1)).filter(|index| *index <= last)
        }
        Navigation::Previous => current.and_then(|index| index.checked_sub(1)),
        Navigation::First => Some(0),
        Navigation::Last => Some(last),
        Navigation::Activate | Navigation::Dismiss => None,
    }
}

/// The `data-[selected=true]` cue of `CommandItem`: `bg-list-active-background` plus the 1px inset
/// `ring-app-accent`, on the `rounded-sm` row. `opacity` fades both, as for a disabled row.
pub fn paint_selected(painter: &Painter, rect: Rect, opacity: f32, tokens: &Tokens) {
    painter.rect(
        rect,
        RADIUS_SM,
        tokens.list_active_background.gamma_multiply(opacity),
        Stroke::new(BORDER_WIDTH, tokens.accent_ring.gamma_multiply(opacity)),
        StrokeKind::Inside,
    );
}

#[cfg(test)]
#[path = "ui-command-list-tests.rs"]
mod tests;
