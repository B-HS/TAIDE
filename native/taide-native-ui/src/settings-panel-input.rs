use egui::{
    Align, Color32, FontId, Frame, Id, Layout, Margin, Response, Stroke, TextEdit, Ui, UiBuilder,
};

use crate::line_text::InputLine;
use crate::ui_tokens::{BORDER_WIDTH, PLACEHOLDER_OPACITY, RADIUS_SM};

const PADDING_X: i8 = 8;
const PADDING_Y: i8 = 4;
const PADDING: Margin = Margin::symmetric(PADDING_X, PADDING_Y);
const TEXT_XS_SIZE: f32 = 12.0;
const TEXT_XS_LINE_HEIGHT: f32 = 16.0;
pub(crate) const INSET: Margin = Margin::symmetric(
    PADDING_X + BORDER_WIDTH as i8,
    PADDING_Y + BORDER_WIDTH as i8,
);

/// The colors of an input: `bg-panel-input-background`, `border-panel-input-border`,
/// `text-app-foreground` and the border it has while focused.
#[derive(Clone, Copy)]
pub(crate) struct Colors {
    pub foreground: Color32,
    pub background: Color32,
    pub border: Color32,
    pub focus: Color32,
}

/// An `<input>` of the settings screens and editors: `rounded-sm border px-2 py-1`, `text-xs`
/// unless `font` and `line_height` say otherwise.
pub(crate) struct PanelInput<'a> {
    pub id: Id,
    pub text: &'a mut String,
    pub placeholder: &'a str,
    pub align: Align,
    pub is_password: bool,
    pub trailing: i8,
    pub font: FontId,
    pub line_height: f32,
}

impl<'a> PanelInput<'a> {
    pub(crate) fn new(id: Id, text: &'a mut String) -> Self {
        Self {
            id,
            text,
            placeholder: "",
            align: Align::Min,
            is_password: false,
            trailing: 0,
            font: FontId::proportional(TEXT_XS_SIZE),
            line_height: TEXT_XS_LINE_HEIGHT,
        }
    }
}

/// The height of an input around one line of `line_height`, its border included.
pub(crate) const fn height(line_height: f32) -> f32 {
    line_height + (INSET.top + INSET.bottom) as f32
}

pub(crate) fn show(
    ui: &mut Ui,
    width: f32,
    PanelInput {
        id,
        text,
        placeholder,
        align,
        is_password,
        trailing,
        font,
        line_height,
    }: PanelInput<'_>,
    colors: Colors,
) -> Response {
    ui.scope(|ui| {
        ui.visuals_mut().selection.stroke.color = colors.foreground;
        let border = if ui.memory(|memory| memory.has_focus(id)) {
            colors.focus
        } else {
            colors.border
        };
        let padding = Margin {
            right: PADDING.right + trailing,
            ..PADDING
        };
        let frame = Frame::NONE
            .fill(colors.background)
            .stroke(Stroke::new(BORDER_WIDTH, border))
            .corner_radius(RADIUS_SM)
            .inner_margin(padding);
        let size = egui::vec2(width, height(line_height));
        let margin = Margin {
            right: INSET.right + trailing,
            ..INSET
        };
        let line = InputLine {
            font,
            line_height,
            color: colors.foreground,
            align,
        };
        let hint = line.placeholder(
            ui,
            placeholder,
            colors.foreground.gamma_multiply(PLACEHOLDER_OPACITY),
            width - margin.sum().x,
        );
        let mut layouter = |ui: &Ui, buffer: &dyn egui::TextBuffer, _: f32| {
            let shown = if is_password {
                egui::epaint::text::PASSWORD_REPLACEMENT_CHAR
                    .to_string()
                    .repeat(buffer.as_str().chars().count())
            } else {
                buffer.as_str().to_owned()
            };
            line.text(ui, shown)
        };
        let (_, rect) = ui.allocate_space(size);
        let layout = Layout::top_down(Align::Min);
        ui.new_child(UiBuilder::new().max_rect(rect).layout(layout))
            .add(
                TextEdit::singleline(text)
                    .id(id)
                    .password(is_password)
                    .return_key(None)
                    .font(line.font.clone())
                    .hint_text(hint)
                    .margin(margin)
                    .frame(frame)
                    .horizontal_align(align)
                    .vertical_align(Align::Center)
                    .desired_width(width)
                    .min_size(size)
                    .layouter(&mut layouter),
            )
    })
    .inner
}
