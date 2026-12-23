use egui::{Color32, FontId, RichText, Ui};
use taide_native_editor::documentation::{Alignment, Block, Inline, InputKind, RichDocument, Span};

use crate::editor_surface::EditorAppearance;

#[path = "editor-markup-preview.rs"]
mod preview;
pub(crate) use preview::text_widths;

#[path = "editor-markup-aligned.rs"]
mod aligned;

#[path = "editor-markup-code.rs"]
mod code;

#[path = "editor-markup-marks.rs"]
mod marks;

#[path = "editor-markup-text.rs"]
mod text;

const LIST_INDENT: f32 = 20.0;
const CODE_PADDING: i8 = 5;
const HEADING_SCALE: [f32; 6] = [2.0, 1.5, 1.17, 1.0, 0.83, 0.67];
const HEADING_LINE_HEIGHT: f32 = 1.1;
const INPUT_COLUMN_GLYPH: &str = "0";
const PLACEHOLDER_OPACITY: f32 = 0.5;
const RULE_WIDTH: f32 = 1.0;
const RULE_PULL: f32 = 4.0;
const RULE_BLEED: f32 = 8.0;
const RULE_OPACITY: f32 = 0.5;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Colors {
    pub background: Color32,
    pub foreground: Color32,
    pub border: Color32,
    pub highlight: Color32,
    pub link: Color32,
    pub code_background: Color32,
    pub shadow: Color32,
}

pub trait Provider {
    fn open_link(&mut self, ui: &Ui, target: &str) -> bool;
    fn image_size(
        &self,
        _source: &str,
        _dimensions: taide_native_editor::documentation::ImageDimensions,
    ) -> Option<egui::Vec2> {
        None
    }
    fn code(&mut self, _ui: &Ui, _language: &str, _text: &str) -> Option<egui::text::LayoutJob> {
        None
    }
    fn image(
        &mut self,
        _ui: &mut Ui,
        _source: &str,
        _alt: &str,
        _dimensions: taide_native_editor::documentation::ImageDimensions,
    ) -> Option<egui::Response> {
        None
    }
}

impl<T: crate::editor_documentation::Provider + ?Sized> Provider for T {
    fn open_link(&mut self, ui: &Ui, target: &str) -> bool {
        crate::editor_documentation::Provider::open_link(self, ui, target)
    }

    fn code(&mut self, ui: &Ui, language: &str, text: &str) -> Option<egui::text::LayoutJob> {
        crate::editor_documentation::Provider::code(self, ui, language, text)
    }

    fn image(
        &mut self,
        ui: &mut Ui,
        source: &str,
        alt: &str,
        dimensions: taide_native_editor::documentation::ImageDimensions,
    ) -> Option<egui::Response> {
        crate::editor_documentation::Provider::image(self, ui, source, alt, dimensions)
    }
}

pub(crate) fn keep_default_cursor(ui: &Ui, rect: egui::Rect) {
    let context = ui.ctx();
    if context
        .with_plugin(|_: &mut DefaultTextCursor| ())
        .is_none()
    {
        context.add_plugin(DefaultTextCursor::default());
    }
    let layer = ui.layer_id();
    context.with_plugin(|plugin: &mut DefaultTextCursor| plugin.regions.push((layer, rect)));
}

#[derive(Default)]
struct DefaultTextCursor {
    regions: Vec<(egui::LayerId, egui::Rect)>,
}

impl egui::plugin::Plugin for DefaultTextCursor {
    fn debug_name(&self) -> &'static str {
        "DefaultTextCursor"
    }

    fn on_begin_pass(&mut self, _: &mut Ui) {
        self.regions.clear();
    }

    fn on_end_pass(&mut self, ui: &mut Ui) {
        let context = ui.ctx();
        if context.output(|output| output.cursor_icon) != egui::CursorIcon::Text {
            return;
        }
        let Some(pointer) = context.pointer_latest_pos() else {
            return;
        };
        let layer = context.layer_id_at(pointer);
        if self
            .regions
            .iter()
            .any(|(region, rect)| layer == Some(*region) && rect.contains(pointer))
        {
            context.set_cursor_icon(egui::CursorIcon::Default);
        }
    }
}

pub fn show(
    ui: &mut Ui,
    document: &RichDocument,
    appearance: &EditorAppearance,
    colors: Colors,
    provider: &mut (impl Provider + ?Sized),
) {
    blocks(ui, &document.blocks, appearance, colors, provider);
}

pub fn show_preview(
    ui: &mut Ui,
    document: &RichDocument,
    appearance: &EditorAppearance,
    colors: Colors,
    provider: &mut (impl Provider + ?Sized),
) {
    show_preview_blocks(ui, document, appearance, colors, provider);
}

/// Shows a Markdown preview and returns the rect of every top-level block in
/// `document.blocks` order; blocks that collapse to nothing get [`egui::Rect::NOTHING`].
pub fn show_preview_blocks(
    ui: &mut Ui,
    document: &RichDocument,
    appearance: &EditorAppearance,
    colors: Colors,
    provider: &mut (impl Provider + ?Sized),
) -> Vec<egui::Rect> {
    preview::show(ui, document, appearance, colors, provider)
}

pub(crate) fn unwrapped_width(
    ui: &Ui,
    document: &RichDocument,
    appearance: &EditorAppearance,
    provider: &mut (impl Provider + ?Sized),
) -> f32 {
    block_width(ui, &document.blocks, appearance, provider)
}

#[derive(Clone, Copy)]
enum TextWeight {
    Normal,
    Semibold,
    Bold,
}

struct InlineStyle {
    size: f32,
    weight: TextWeight,
    heading: bool,
    code_frame: bool,
    is_preview: bool,
}

fn inline_font(
    ui: &Ui,
    style: taide_native_editor::documentation::Style,
    appearance: &EditorAppearance,
    size: f32,
    weight: TextWeight,
    is_preview: bool,
) -> FontId {
    let weight = if style.bold { TextWeight::Bold } else { weight };
    let family = if style.code {
        if is_preview {
            match weight {
                TextWeight::Normal => egui::FontFamily::Monospace,
                TextWeight::Semibold => crate::font_families::code_semibold(ui),
                TextWeight::Bold => crate::font_families::code_bold(ui),
            }
        } else {
            match weight {
                TextWeight::Normal => appearance.font.family.clone(),
                _ => crate::font_families::editor_bold(ui),
            }
        }
    } else {
        match weight {
            TextWeight::Normal => egui::FontFamily::Proportional,
            TextWeight::Semibold => crate::font_families::semibold(ui),
            TextWeight::Bold => crate::font_families::bold(ui),
        }
    };
    FontId::new(size, family)
}

fn inline_job(
    ui: &Ui,
    contents: &[Inline],
    appearance: &EditorAppearance,
    size: f32,
    weight: TextWeight,
    is_preview: bool,
) -> (egui::text::LayoutJob, f32) {
    let mut job = egui::text::LayoutJob::default();
    let mut images = 0.0;
    for inline in contents {
        match inline {
            Inline::Text(span) => job.append(
                &span.text,
                0.0,
                egui::TextFormat {
                    font_id: inline_font(ui, span.style, appearance, size, weight, is_preview),
                    italics: span.style.italic,
                    ..Default::default()
                },
            ),
            Inline::Break => job.append("\n", 0.0, egui::TextFormat::default()),
            Inline::Image { dimensions, .. } => {
                images += dimensions.width.unwrap_or_default() as f32;
            }
            Inline::Input {
                kind,
                value,
                size: columns,
                ..
            } => {
                images += input_width(
                    ui,
                    *kind,
                    value,
                    *columns,
                    inline_font(ui, Default::default(), appearance, size, weight, is_preview),
                    is_preview,
                );
            }
        }
    }
    (job, images)
}

fn input_width(
    ui: &Ui,
    kind: InputKind,
    value: &str,
    columns: u32,
    font: FontId,
    is_preview: bool,
) -> f32 {
    let text_width = |text: &str| {
        ui.fonts_mut(|fonts| {
            fonts
                .layout_no_wrap(text.into(), font.clone(), Color32::PLACEHOLDER)
                .size()
                .x
        })
    };
    match kind {
        InputKind::Text => columns as f32 * text_width(INPUT_COLUMN_GLYPH),
        InputKind::Button => text_width(value),
        InputKind::Checkbox if is_preview => marks::CHECKBOX_SIZE,
        InputKind::Radio if is_preview => preview::RADIO_SIZE,
        InputKind::Checkbox | InputKind::Radio => ui.spacing().icon_width,
    }
}

fn input(
    ui: &mut Ui,
    contents: (InputKind, bool, &str, &str, u32),
    font: FontId,
    colors: Colors,
    line_height: f32,
    is_preview: bool,
) {
    let (kind, checked, value, placeholder, columns) = contents;
    if is_preview && kind == InputKind::Checkbox {
        marks::checkbox(ui, checked);
        return;
    }
    if matches!(kind, InputKind::Checkbox | InputKind::Radio) {
        ui.scope(|ui| {
            if is_preview {
                ui.spacing_mut().icon_width = preview::RADIO_SIZE;
                ui.spacing_mut().interact_size.y = preview::RADIO_SIZE;
            }
            if kind == InputKind::Checkbox {
                crate::ui_tokens::add_disabled(
                    ui,
                    egui::Checkbox::without_text(&mut checked.clone()),
                );
            } else {
                crate::ui_tokens::add_disabled(ui, egui::RadioButton::new(checked, ()));
            }
        });
        return;
    }
    let width = input_width(ui, kind, value, columns, font.clone(), is_preview);
    let (rect, response) =
        ui.allocate_exact_size(egui::vec2(width, line_height), egui::Sense::hover());
    let (label, color) = if value.is_empty() {
        (
            placeholder,
            colors.foreground.gamma_multiply(PLACEHOLDER_OPACITY),
        )
    } else {
        (value, colors.foreground)
    };
    if !label.is_empty() {
        let galley = ui.fonts_mut(|fonts| fonts.layout_no_wrap(label.into(), font, color));
        let position = if kind == InputKind::Button {
            egui::Align2::CENTER_CENTER.anchor_size(rect.center(), galley.size())
        } else {
            egui::Align2::LEFT_CENTER.anchor_size(rect.left_center(), galley.size())
        };
        ui.painter()
            .with_clip_rect(rect.intersect(ui.clip_rect()))
            .galley(position.min, galley, color);
    }
    response.widget_info(|| match kind {
        InputKind::Button => egui::WidgetInfo::labeled(egui::WidgetType::Button, false, value),
        _ => egui::WidgetInfo::text_edit(false, "", value, placeholder),
    });
}

fn code_job(
    ui: &Ui,
    mut job: egui::text::LayoutJob,
    style: taide_native_editor::documentation::Style,
) -> egui::text::LayoutJob {
    if !style.bold {
        return job;
    }
    for section in &mut job.sections {
        section.format.font_id.family = crate::font_families::editor_bold(ui)
    }
    job
}

fn inline_width(
    ui: &Ui,
    contents: &[Inline],
    appearance: &EditorAppearance,
    size: f32,
    heading: bool,
) -> f32 {
    let (job, images) = inline_job(
        ui,
        contents,
        appearance,
        size,
        if heading {
            TextWeight::Bold
        } else {
            TextWeight::Normal
        },
        false,
    );
    ui.fonts_mut(|fonts| fonts.layout_job(job).size().x) + images
}

fn block_width(
    ui: &Ui,
    blocks: &[Block],
    appearance: &EditorAppearance,
    provider: &mut (impl Provider + ?Sized),
) -> f32 {
    blocks
        .iter()
        .map(|block| match block {
            Block::Inline(contents) | Block::Paragraph(contents) => {
                inline_width(ui, contents, appearance, appearance.font.size, false)
            }
            Block::Heading { level, contents } => inline_width(
                ui,
                contents,
                appearance,
                appearance.font.size
                    * HEADING_SCALE
                        .get(usize::from(level.saturating_sub(1)))
                        .copied()
                        .unwrap_or(1.0),
                true,
            ),
            Block::Quote(blocks) => {
                block_width(ui, blocks, appearance, provider)
                    + LIST_INDENT
                    + f32::from(CODE_PADDING) * 2.0
            }
            Block::Aligned { blocks, .. } => block_width(ui, blocks, appearance, provider),
            Block::Details { summary, body, .. } => {
                inline_width(ui, summary, appearance, appearance.font.size, false)
                    .max(block_width(ui, body, appearance, provider))
            }
            Block::List { items, .. } => {
                items
                    .iter()
                    .map(|item| block_width(ui, &item.blocks, appearance, provider))
                    .fold(0.0, f32::max)
                    + LIST_INDENT
            }
            Block::Code {
                language,
                text,
                style,
            } => {
                let mut job = provider.code(ui, language, text).unwrap_or_else(|| {
                    egui::text::LayoutJob::simple(
                        text.clone(),
                        FontId::new(
                            appearance.font.size,
                            if style.bold {
                                crate::font_families::editor_bold(ui)
                            } else {
                                appearance.font.family.clone()
                            },
                        ),
                        ui.visuals().text_color(),
                        f32::INFINITY,
                    )
                });
                job = code_job(ui, job, *style);
                job.wrap.max_width = f32::INFINITY;
                ui.fonts_mut(|fonts| fonts.layout_job(job).size().x)
            }
            Block::Table { header, rows, .. } => {
                let mut widths = vec![0.0f32; header.len()];
                for (row_index, row) in std::iter::once(header).chain(rows).enumerate() {
                    for (index, cell) in row.iter().enumerate() {
                        if let Some(width) = widths.get_mut(index) {
                            *width = width.max(inline_width(
                                ui,
                                cell,
                                appearance,
                                appearance.font.size,
                                row_index == 0,
                            ));
                        }
                    }
                }
                widths.iter().sum::<f32>()
                    + ui.spacing().item_spacing.x * widths.len().saturating_sub(1) as f32
            }
            Block::Rule => 0.0,
        })
        .fold(0.0, f32::max)
}

fn blocks(
    ui: &mut Ui,
    contents: &[Block],
    appearance: &EditorAppearance,
    colors: Colors,
    provider: &mut (impl Provider + ?Sized),
) {
    let mut rules = Vec::new();
    for (index, block) in contents.iter().enumerate() {
        if matches!(block, Block::Rule) {
            let (_, rule) = ui.allocate_space(egui::vec2(0.0, RULE_WIDTH));
            ui.add_space(-RULE_PULL);
            rules.push(rule);
            continue;
        }
        ui.push_id(index, |ui| match block {
            Block::Inline(contents) | Block::Paragraph(contents) => inlines(
                ui,
                contents,
                appearance,
                colors,
                provider,
                InlineStyle {
                    size: appearance.font.size,
                    weight: TextWeight::Normal,
                    heading: false,
                    code_frame: false,
                    is_preview: false,
                },
            ),
            Block::Heading { level, contents } => inlines(
                ui,
                contents,
                appearance,
                colors,
                provider,
                InlineStyle {
                    size: appearance.font.size
                        * HEADING_SCALE
                            .get(usize::from(level.saturating_sub(1)))
                            .copied()
                            .unwrap_or(1.0),
                    weight: TextWeight::Bold,
                    heading: true,
                    code_frame: false,
                    is_preview: false,
                },
            ),
            Block::Aligned {
                blocks: contents, ..
            } => blocks(ui, contents, appearance, colors, provider),
            Block::Quote(contents) => {
                egui::Frame::new()
                    .inner_margin(CODE_PADDING)
                    .show(ui, |ui| {
                        ui.indent("quote", |ui| {
                            blocks(ui, contents, appearance, colors, provider)
                        });
                    });
            }
            Block::Details {
                summary,
                body,
                open,
            } => {
                inlines(
                    ui,
                    summary,
                    appearance,
                    colors,
                    provider,
                    InlineStyle {
                        size: appearance.font.size,
                        weight: TextWeight::Normal,
                        heading: false,
                        code_frame: false,
                        is_preview: false,
                    },
                );
                if *open {
                    blocks(ui, body, appearance, colors, provider)
                }
            }
            Block::List {
                start,
                items,
                style,
            } => {
                for (index, item) in items.iter().enumerate() {
                    ui.push_id(index, |ui| {
                        ui.horizontal_top(|ui| {
                            if let Some(checked) = item.checked {
                                crate::ui_tokens::add_disabled(
                                    ui,
                                    egui::Checkbox::without_text(&mut checked.clone()),
                                );
                            } else if let Some(marker) = item.marker(*start, index) {
                                ui.label(RichText::new(marker).family(if style.bold {
                                    crate::font_families::bold(ui)
                                } else {
                                    egui::FontFamily::Proportional
                                }));
                            }
                            ui.vertical(|ui| {
                                ui.set_max_width((ui.available_width() - LIST_INDENT).max(0.0));
                                blocks(ui, &item.blocks, appearance, colors, provider);
                            });
                        })
                    });
                }
            }
            Block::Code {
                language,
                text,
                style,
            } => {
                if let Some(job) = provider.code(ui, language, text) {
                    ui.add(
                        crate::line_text::Label::new(code_job(ui, job, *style)).selectable(true),
                    );
                } else {
                    ui.add(
                        crate::line_text::Label::new(
                            RichText::new(text)
                                .font(FontId::new(
                                    appearance.font.size,
                                    if style.bold {
                                        crate::font_families::editor_bold(ui)
                                    } else {
                                        appearance.font.family.clone()
                                    },
                                ))
                                .line_height(Some(appearance.line_height))
                                .color(colors.foreground),
                        )
                        .selectable(true),
                    );
                }
            }
            Block::Table {
                columns,
                header,
                rows,
                ..
            } => {
                egui::Grid::new("table").striped(false).show(ui, |ui| {
                    for (row_index, row) in std::iter::once(header).chain(rows.iter()).enumerate() {
                        for (column, contents) in row.iter().enumerate() {
                            let align = match columns.get(column) {
                                Some(Alignment::Center) => egui::Align::Center,
                                Some(Alignment::Right) => egui::Align::Max,
                                _ => egui::Align::Min,
                            };
                            ui.with_layout(egui::Layout::top_down(align), |ui| {
                                inlines(
                                    ui,
                                    contents,
                                    appearance,
                                    colors,
                                    provider,
                                    InlineStyle {
                                        size: appearance.font.size,
                                        weight: if row_index == 0 {
                                            TextWeight::Bold
                                        } else {
                                            TextWeight::Normal
                                        },
                                        heading: row_index == 0,
                                        code_frame: false,
                                        is_preview: false,
                                    },
                                )
                            });
                        }
                        ui.end_row();
                    }
                });
            }
            Block::Rule => {}
        });
    }
    let width = ui.min_rect().x_range().expand(RULE_BLEED);
    for rule in rules {
        ui.painter().rect_filled(
            egui::Rect::from_x_y_ranges(width, rule.y_range()),
            0.0,
            colors.border.gamma_multiply(RULE_OPACITY),
        );
    }
}

fn span_text(
    ui: &Ui,
    span: &Span,
    appearance: &EditorAppearance,
    colors: Colors,
    (size, line_height, weight): (f32, f32, TextWeight),
    code_frame: bool,
    is_preview: bool,
) -> RichText {
    let mut text = RichText::new(&span.text)
        .font(inline_font(
            ui, span.style, appearance, size, weight, is_preview,
        ))
        .color(colors.foreground)
        .line_height(Some(line_height));
    if span.style.italic {
        text = text.italics();
    }
    if span.style.strike && !is_preview {
        text = text.strikethrough();
    }
    if span.style.code && !code_frame && !is_preview {
        text = text.background_color(colors.code_background);
    }
    if span.link.is_some() {
        text = text.color(colors.link);
        if !is_preview {
            text = text.underline();
        }
    }
    text
}

fn show_span(ui: &mut Ui, span: &Span, text: RichText, provider: &mut (impl Provider + ?Sized)) {
    let label = crate::line_text::Label::new(text).selectable(true);
    let Some(link) = &span.link else {
        ui.add(label.sense(egui::Sense::hover()));
        return;
    };
    let response = ui.add(label.sense(egui::Sense::click()));
    follow_link(ui, link, response, provider);
}

fn show_preview_span(
    ui: &mut Ui,
    span: &Span,
    text: RichText,
    size: f32,
    colors: Colors,
    provider: &mut (impl Provider + ?Sized),
) -> Vec<egui::Rect> {
    let flow = text::Flow::new(ui, code::wrapped_job(ui, &text));
    let decoration = text::Decoration::new(span, colors);
    let placed = (span.style.code || decoration.is_drawn()).then(|| {
        let origin = egui::pos2(ui.max_rect().left(), ui.cursor().top());
        let galley = ui.fonts_mut(|fonts| fonts.layout_job(flow.job.clone()));
        let characters = flow.range(0..span.text.chars().count());
        (
            origin,
            crate::line_text::centered_at(galley, origin.y),
            characters,
        )
    });
    let mut label = crate::line_text::Label::new(flow.job)
        .selectable(false)
        .name(&span.text);
    if span.link.is_some() {
        label = label.sense(egui::Sense::click());
    }
    let response = ui.add(label);
    if let Some(link) = &span.link {
        follow_link(ui, link, response, provider);
    }
    let Some((origin, galley, characters)) = placed else {
        return Vec::new();
    };
    text::paint_decorations(ui, origin, &galley, size, &[(characters, decoration)]);
    code::rows(origin, &galley, 0..usize::MAX)
}

fn follow_link(
    ui: &Ui,
    link: &taide_native_editor::documentation::Link,
    response: egui::Response,
    provider: &mut (impl Provider + ?Sized),
) {
    let response = response.on_hover_cursor(egui::CursorIcon::PointingHand);
    ui.ctx()
        .register_pointer_preserves_keyboard_focus(response.id);
    if response.clicked() {
        provider.open_link(ui, &link.target);
    }
    if !link.title.is_empty() {
        response.on_hover_text(&link.title);
    }
}

fn inlines(
    ui: &mut Ui,
    contents: &[Inline],
    appearance: &EditorAppearance,
    colors: Colors,
    provider: &mut (impl Provider + ?Sized),
    InlineStyle {
        size,
        weight,
        heading,
        code_frame,
        is_preview,
    }: InlineStyle,
) {
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing.x = 0.0;
        let line_height = if heading {
            size * HEADING_LINE_HEIGHT
        } else {
            appearance.line_height
        };
        let parents = code::parents(contents);
        let mut grouped_until = 0;
        let mut is_row_empty = true;
        for (index, inline) in contents.iter().enumerate() {
            if index < grouped_until {
                continue;
            }
            if code_frame
                && let Inline::Text(span) = inline
                && span.style.code
                && let Some(element) = span.code_element
                && let Some(&root) = code::chain(&parents, element).last()
            {
                let count = code::group_len(&parents, &contents[index..], root).max(1);
                let mut show_code_span = |ui: &mut Ui, span: &Span| {
                    let text = span_text(
                        ui,
                        span,
                        appearance,
                        colors,
                        (size, line_height, weight),
                        code_frame,
                        is_preview,
                    );
                    show_preview_span(ui, span, text, size, colors, provider)
                };
                code::show(
                    ui,
                    &contents[index..index + count],
                    root,
                    &parents,
                    colors.code_background,
                    &mut show_code_span,
                );
                grouped_until = index + count;
                is_row_empty = false;
                continue;
            }
            match inline {
                Inline::Text(span) => {
                    let text = span_text(
                        ui,
                        span,
                        appearance,
                        colors,
                        (size, line_height, weight),
                        code_frame,
                        is_preview,
                    );
                    if is_preview {
                        show_preview_span(ui, span, text, size, colors, provider);
                    } else {
                        show_span(ui, span, text, provider);
                    }
                }
                Inline::Input {
                    kind,
                    checked,
                    value,
                    placeholder,
                    size: columns,
                } => input(
                    ui,
                    (*kind, *checked, value, placeholder, *columns),
                    inline_font(ui, Default::default(), appearance, size, weight, is_preview),
                    colors,
                    line_height,
                    is_preview,
                ),
                Inline::Image {
                    source,
                    title,
                    alt,
                    link,
                    dimensions,
                } => {
                    let response =
                        provider
                            .image(ui, source, alt, *dimensions)
                            .unwrap_or_else(|| {
                                ui.add(
                                    egui::Label::new(alt)
                                        .selectable(!is_preview)
                                        .sense(egui::Sense::click()),
                                )
                            });
                    ui.ctx()
                        .register_pointer_preserves_keyboard_focus(response.id);
                    let response = if link.is_some() {
                        response.on_hover_cursor(egui::CursorIcon::PointingHand)
                    } else {
                        response
                    };
                    if let Some(link) = link
                        && response.clicked()
                    {
                        provider.open_link(ui, &link.target);
                    }
                    if !title.is_empty() {
                        response.on_hover_text(title);
                    }
                }
                Inline::Break => {
                    if is_row_empty {
                        ui.allocate_exact_size(egui::vec2(0.0, line_height), egui::Sense::hover());
                    }
                    ui.end_row();
                }
            }
            is_row_empty = matches!(inline, Inline::Break);
        }
    });
}

#[cfg(test)]
#[path = "editor-markup-tests.rs"]
mod tests;
