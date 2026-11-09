use egui::{Color32, FontId, RichText, Ui};
use taide_native_editor::documentation::{Alignment, Block, Inline, RichDocument};

use crate::editor_surface::EditorAppearance;

#[path = "editor-markup-preview.rs"]
mod preview;

#[path = "editor-markup-aligned.rs"]
mod aligned;

const LIST_INDENT: f32 = 20.0;
const CODE_PADDING: i8 = 5;
const HEADING_SCALE: [f32; 6] = [2.0, 1.5, 1.17, 1.0, 0.83, 0.67];
const HEADING_LINE_HEIGHT: f32 = 1.1;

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
        }
    }
    (job, images)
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
                ui.fonts_mut(|fonts| fonts.layout_job(job).size().x) + f32::from(CODE_PADDING) * 2.0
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
    for (index, block) in contents.iter().enumerate() {
        ui.push_id(index, |ui| match block {
            Block::Inline(contents) | Block::Paragraph(contents) => inlines(
                ui,
                contents,
                appearance,
                colors,
                provider,
                appearance.font.size,
                false,
                false,
                TextWeight::Normal,
                false,
            ),
            Block::Heading { level, contents } => inlines(
                ui,
                contents,
                appearance,
                colors,
                provider,
                appearance.font.size
                    * HEADING_SCALE
                        .get(usize::from(level.saturating_sub(1)))
                        .copied()
                        .unwrap_or(1.0),
                true,
                false,
                TextWeight::Bold,
                false,
            ),
            Block::Quote(contents) => {
                egui::Frame::new()
                    .inner_margin(CODE_PADDING)
                    .show(ui, |ui| {
                        ui.indent("quote", |ui| {
                            blocks(ui, contents, appearance, colors, provider)
                        });
                    });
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
                                ui.add_enabled(
                                    false,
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
                egui::Frame::new()
                    .fill(colors.code_background)
                    .inner_margin(CODE_PADDING)
                    .show(ui, |ui| {
                        if let Some(job) = provider.code(ui, language, text) {
                            ui.add(egui::Label::new(code_job(ui, job, *style)).selectable(true));
                        } else {
                            ui.add(
                                egui::Label::new(
                                    RichText::new(text)
                                        .font(FontId::new(
                                            appearance.font.size,
                                            if style.bold {
                                                crate::font_families::editor_bold(ui)
                                            } else {
                                                appearance.font.family.clone()
                                            },
                                        ))
                                        .color(colors.foreground),
                                )
                                .selectable(true),
                            );
                        }
                    });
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
                                    appearance.font.size,
                                    row_index == 0,
                                    false,
                                    if row_index == 0 {
                                        TextWeight::Bold
                                    } else {
                                        TextWeight::Normal
                                    },
                                    false,
                                )
                            });
                        }
                        ui.end_row();
                    }
                });
            }
            Block::Rule => {
                ui.separator();
            }
        });
    }
}

fn inlines(
    ui: &mut Ui,
    contents: &[Inline],
    appearance: &EditorAppearance,
    colors: Colors,
    provider: &mut (impl Provider + ?Sized),
    size: f32,
    heading: bool,
    code_frame: bool,
    weight: TextWeight,
    is_preview: bool,
) {
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing.x = 0.0;
        let line_height = if heading {
            size * HEADING_LINE_HEIGHT
        } else {
            appearance.line_height
        };
        let mut grouped_until = 0;
        let mut is_row_empty = true;
        for (index, inline) in contents.iter().enumerate() {
            if index < grouped_until { continue; }
            if code_frame && let Inline::Text(span) = inline && span.style.code && let Some(element) = span.code_element {
                let count = contents[index..].iter().take_while(|inline| matches!(inline, Inline::Text(span) if span.code_element == Some(element))).count();
                if count > 1 {
                    egui::Frame::new().fill(colors.code_background).corner_radius(preview::CORNER_RADIUS).inner_margin(preview::INLINE_CODE_PADDING).show(ui, |ui| inlines(ui, &contents[index..index+count], appearance, colors, provider, size, heading, false, weight, true));
                    grouped_until = index + count;
                    is_row_empty = false;
                    continue;
                }
            }
            match inline {
                Inline::Text(span) => {
                    let mut text = RichText::new(&span.text)
                        .font(inline_font(
                            ui, span.style, appearance, size, weight, is_preview,
                        ))
                        .color(colors.foreground)
                        .line_height(Some(line_height));
                    if span.style.italic {
                        text = text.italics();
                    }
                    if span.style.strike {
                        text = text.strikethrough();
                    }
                    if span.style.code && !code_frame && !is_preview {
                        text = text.background_color(colors.code_background);
                    }
                    let label = match &span.link {
                        Some(_) => egui::Label::new(text.color(colors.link).underline())
                            .selectable(true)
                            .sense(egui::Sense::click()),
                        None => egui::Label::new(text).selectable(true),
                    };
                    let response = if span.style.code
                        && code_frame
                        && (span.code_element.is_some() || !is_preview)
                    {
                        egui::Frame::new()
                            .fill(colors.code_background)
                            .corner_radius(preview::CORNER_RADIUS)
                            .inner_margin(preview::INLINE_CODE_PADDING)
                            .show(ui, |ui| ui.add(label))
                            .inner
                    } else {
                        ui.add(label)
                    };
                    if let Some(link) = &span.link {
                        ui.ctx()
                            .register_pointer_preserves_keyboard_focus(response.id);
                        if response.clicked() {
                            provider.open_link(ui, &link.target);
                        }
                        if !link.title.is_empty() {
                            response.on_hover_text(&link.title);
                        }
                    }
                }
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
                                        .selectable(true)
                                        .sense(egui::Sense::click()),
                                )
                            });
                    ui.ctx()
                        .register_pointer_preserves_keyboard_focus(response.id);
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
