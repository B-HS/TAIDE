use std::borrow::Cow;
use std::collections::HashMap;
use std::ops::Range;
use std::time::{Duration, Instant};

use eframe::egui::{self, Color32, RichText};
use taide_native_editor::decoration::{
    Decoration, DecorationKind, DecorationLayer, InlineStyle, Stickiness,
};
use taide_native_editor::document::{DocumentId, DocumentSnapshot};
use taide_native_editor::store::EditorStore;
use taide_native_editor::syntax::TokenKind;
use taide_native_editor::unicode_highlight::{
    Highlighter, Options, Reason, is_invisible, might_contain_non_basic_ascii,
};
use taide_native_ui::command_registry::UnicodeHighlightCommand;
use taide_native_ui::editor_geometry::EditorGeometry;
use taide_native_ui::editor_surface::EditorTokens;

const UPDATE_DELAY: Duration = Duration::from_millis(250);
const BORDER_WIDTH: f32 = 1.0;
const COLLAPSED_WIDTH: f32 = BORDER_WIDTH * 2.0;
const FALLBACK_LOCALE: &str = "en";
const WORD_LANGUAGE: &str = "plaintext";
const BANNER_FONT_SIZE: f32 = 12.0;
const BANNER_BACKGROUND_ALPHA: f32 = 0.15;
const BANNER_PADDING_X: i8 = 12;
const BANNER_PADDING_Y: i8 = 6;
const BANNER_GAP: f32 = 8.0;
const CLOSE_LABEL_KEY: &str = "common.close";

struct Entry {
    highlighter: Highlighter,
    observed_revision: u64,
    due: Option<Instant>,
    ranges: Option<DecorationLayer>,
    banner: Option<UnicodeHighlightCommand>,
    is_banner_closed: bool,
}

impl Entry {
    fn new(options: Options, revision: u64, now: Instant, is_banner_closed: bool) -> Self {
        Self {
            highlighter: Highlighter::new(options),
            observed_revision: revision,
            due: Some(now + UPDATE_DELAY),
            ranges: None,
            banner: None,
            is_banner_closed,
        }
    }

    fn update(&mut self, snapshot: &DocumentSnapshot) {
        if !might_contain_non_basic_ascii(&snapshot.rope) {
            self.ranges = None;
            return;
        }
        let rules = crate::editor_syntax::language_rules(WORD_LANGUAGE);
        let word_at =
            |text: &str, byte: usize| rules.and_then(|rules| rules.word_range(text, byte));
        let highlights = self.highlighter.compute(&snapshot.rope, &word_at);
        if highlights.has_more {
            if !self.is_banner_closed {
                let most = highlights
                    .ambiguous_count
                    .max(highlights.non_basic_ascii_count)
                    .max(highlights.invisible_count);
                self.banner = Some(if highlights.non_basic_ascii_count >= most {
                    UnicodeHighlightCommand::DisableNonBasicAscii
                } else if highlights.ambiguous_count >= most {
                    UnicodeHighlightCommand::DisableAmbiguous
                } else {
                    UnicodeHighlightCommand::DisableInvisible
                });
            }
        } else {
            self.banner = None;
        }
        let items = if highlights.has_more {
            Vec::new()
        } else {
            highlights
                .ranges
                .into_iter()
                .map(|bytes| Decoration {
                    bytes,
                    kind: DecorationKind::Inline(InlineStyle::default()),
                    stickiness: Stickiness::NeverGrowsWhenTypingAtEdges,
                })
                .collect()
        };
        self.ranges = Some(DecorationLayer::new(snapshot.revision, 0, items));
    }
}

#[derive(Default)]
pub(crate) struct State {
    os_locale: Option<String>,
    options: HashMap<egui::ViewportId, Options>,
    entries: HashMap<(DocumentId, egui::ViewportId), Entry>,
}

pub(crate) struct Display {
    pub layer: DecorationLayer,
    ranges: Vec<Range<usize>>,
    border: Color32,
}

impl Display {
    pub(crate) fn paint(&self, ui: &egui::Ui, geometry: &EditorGeometry) {
        let painter = ui.painter().with_clip_rect(geometry.content_rect);
        let stroke = egui::Stroke::new(BORDER_WIDTH, self.border);
        for bytes in &self.ranges {
            let rects = geometry.range_rects(bytes.clone());
            let collapsed = rects
                .is_empty()
                .then(|| geometry.caret_rect(bytes.start))
                .flatten()
                .map(|caret| {
                    egui::Rect::from_min_size(
                        caret.left_top(),
                        egui::vec2(COLLAPSED_WIDTH, caret.height()),
                    )
                });
            for rect in rects.into_iter().chain(collapsed) {
                painter.rect_stroke(rect, 0.0, stroke, egui::StrokeKind::Inside);
            }
        }
    }

    pub(crate) fn range_at(&self, byte: usize) -> Option<Range<usize>> {
        self.ranges
            .iter()
            .find(|bytes| bytes.start <= byte && byte < bytes.end.max(bytes.start + 1))
            .cloned()
    }
}

fn code_point_label(character: char) -> String {
    let code_point = u32::from(character);
    let hex = format!("U+{code_point:04x}");
    if is_invisible(code_point) {
        hex
    } else {
        format!("{hex} \"{character}\"")
    }
}

fn reason_message(character: char, reason: Reason) -> String {
    let label = code_point_label(character);
    match reason {
        Reason::Ambiguous {
            confusable_with, ..
        } if confusable_with.is_ascii() => format!(
            "The character {label} could be confused with the ASCII character {}, which is more common in source code.",
            code_point_label(confusable_with)
        ),
        Reason::Ambiguous {
            confusable_with, ..
        } => format!(
            "The character {label} could be confused with the character {}, which is more common in source code.",
            code_point_label(confusable_with)
        ),
        Reason::Invisible => format!("The character {label} is invisible."),
        Reason::NonBasicAscii => format!("The character {label} is not a basic ASCII character."),
    }
}

fn banner_text(command: UnicodeHighlightCommand) -> (&'static str, &'static str) {
    match command {
        UnicodeHighlightCommand::DisableNonBasicAscii => (
            "This document contains many non-basic ASCII unicode characters",
            "Disable Non ASCII Highlight",
        ),
        UnicodeHighlightCommand::DisableAmbiguous => (
            "This document contains many ambiguous unicode characters",
            "Disable Ambiguous Highlight",
        ),
        UnicodeHighlightCommand::DisableInvisible => (
            "This document contains many invisible unicode characters",
            "Disable Invisible Highlight",
        ),
    }
}

impl State {
    fn options(&mut self, viewport: egui::ViewportId) -> Options {
        let locale = self
            .os_locale
            .get_or_insert_with(|| {
                sys_locale::get_locale().unwrap_or_else(|| FALLBACK_LOCALE.to_owned())
            })
            .clone();
        self.options
            .entry(viewport)
            .or_insert_with(|| Options::standalone(&locale))
            .clone()
    }

    /// Turns one highlight kind off for the window realm, like the standalone editor's user
    /// configuration that lives as long as the window (`unicodeHighlighter.js` 501-563).
    pub(crate) fn disable(&mut self, viewport: egui::ViewportId, command: UnicodeHighlightCommand) {
        let mut options = self.options(viewport);
        match command {
            UnicodeHighlightCommand::DisableAmbiguous => options.ambiguous_characters = false,
            UnicodeHighlightCommand::DisableInvisible => options.invisible_characters = false,
            UnicodeHighlightCommand::DisableNonBasicAscii => options.non_basic_ascii = false,
        }
        self.options.insert(viewport, options);
    }

    pub(crate) fn display(
        &mut self,
        store: &EditorStore,
        document: DocumentId,
        tokens: Option<EditorTokens<'_>>,
        colors: &crate::editor_highlights::Colors,
        context: &egui::Context,
        now: Instant,
    ) -> Option<Display> {
        self.entries
            .retain(|(candidate, _), _| store.documents().snapshot(*candidate).is_ok());
        let snapshot = store.documents().snapshot(document).ok()?;
        let viewport = context.viewport_id();
        let options = self.options(viewport);
        let key = (document, viewport);
        if !options.is_enabled() {
            if let Some(entry) = self.entries.get_mut(&key) {
                entry.ranges = None;
                entry.banner = None;
                entry.due = None;
            }
            return None;
        }
        let entry = self
            .entries
            .entry(key)
            .or_insert_with(|| Entry::new(options.clone(), snapshot.revision, now, false));
        if entry.highlighter.options() != &options {
            *entry = Entry::new(
                options.clone(),
                snapshot.revision,
                now,
                entry.is_banner_closed,
            );
        }
        if entry.observed_revision != snapshot.revision {
            entry.observed_revision = snapshot.revision;
            entry.due = Some(now + UPDATE_DELAY);
        }
        if let Some(layer) = entry.ranges.as_ref()
            && layer.revision() != snapshot.revision
        {
            entry.ranges = store
                .changes_since(document, layer.revision())
                .ok()
                .and_then(|changes| layer.tracking(changes).map(Cow::into_owned));
        }
        match entry.due {
            Some(due) if now >= due => {
                entry.due = None;
                entry.update(&snapshot);
            }
            Some(due) => context.request_repaint_after(due - now),
            None => {}
        }
        let layer = entry.ranges.as_ref()?;
        let tokens = tokens.filter(|tokens| tokens.revision == snapshot.revision);
        let ranges = layer
            .items()
            .iter()
            .map(|item| item.bytes.clone())
            .filter(|bytes| {
                let kind = tokens.as_ref().and_then(|tokens| {
                    crate::editor_section_headers::token_style(&snapshot, tokens, bytes.start)
                        .map(|style| style.kind)
                });
                !(kind == Some(TokenKind::Comment) && !options.include_comments
                    || kind == Some(TokenKind::String) && !options.include_strings)
            })
            .collect::<Vec<_>>();
        if ranges.is_empty() {
            return None;
        }
        let background = colors.unicode_background.to_srgba_unmultiplied();
        let items = ranges
            .iter()
            .map(|bytes| Decoration {
                bytes: bytes.clone(),
                kind: DecorationKind::Inline(InlineStyle {
                    background: Some(background),
                    ..Default::default()
                }),
                stickiness: Stickiness::NeverGrowsWhenTypingAtEdges,
            })
            .collect();
        Some(Display {
            layer: DecorationLayer::new(layer.revision(), 0, items),
            ranges,
            border: colors.unicode_border,
        })
    }

    /// The hover line for one highlighted character (`UnicodeHighlighterHoverParticipant`).
    pub(crate) fn hover(
        &self,
        document: DocumentId,
        viewport: egui::ViewportId,
        character: char,
    ) -> Option<String> {
        let entry = self.entries.get(&(document, viewport))?;
        let reason = entry.highlighter.reason(character)?;
        Some(reason_message(character, reason))
    }

    /// Shows the "many characters" banner above the editor and returns what was clicked, for
    /// [`Self::apply_banner`] once the editor's paint stage finished.
    pub(crate) fn show_banner(
        &self,
        ui: &mut egui::Ui,
        document: DocumentId,
        locale: &taide_model::locale::ResolvedLocale,
        warning: Color32,
    ) -> Option<BannerChoice> {
        let viewport = ui.ctx().viewport_id();
        let entry = self.entries.get(&(document, viewport))?;
        let command = entry.banner?;
        let (message, action) = banner_text(command);
        let mut clicked = None;
        let width = ui.available_width();
        egui::Frame::NONE
            .fill(warning.gamma_multiply(BANNER_BACKGROUND_ALPHA))
            .inner_margin(egui::Margin::symmetric(BANNER_PADDING_X, BANNER_PADDING_Y))
            .show(ui, |ui| {
                ui.set_min_width((width - f32::from(BANNER_PADDING_X) * 2.0).max(0.0));
                ui.spacing_mut().item_spacing.x = BANNER_GAP;
                ui.horizontal(|ui| {
                    ui.label(RichText::new(message).size(BANNER_FONT_SIZE).color(warning));
                    if ui
                        .link(RichText::new(action).size(BANNER_FONT_SIZE))
                        .clicked()
                    {
                        clicked = Some(BannerChoice::Disable(command));
                    }
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let close =
                            taide_native_ui::presentation::message(locale, CLOSE_LABEL_KEY, &[]);
                        if ui
                            .add(
                                egui::Button::new(
                                    RichText::new(close).size(BANNER_FONT_SIZE).color(warning),
                                )
                                .frame(false),
                            )
                            .clicked()
                        {
                            clicked = Some(BannerChoice::Close);
                        }
                    });
                });
            });
        clicked
    }

    /// Runs a banner click: a disable command turns that kind off for the window, and closing
    /// keeps the banner hidden for this document in this window.
    pub(crate) fn apply_banner(
        &mut self,
        viewport: egui::ViewportId,
        document: DocumentId,
        choice: BannerChoice,
    ) {
        match choice {
            BannerChoice::Disable(command) => self.disable(viewport, command),
            BannerChoice::Close => {
                if let Some(entry) = self.entries.get_mut(&(document, viewport)) {
                    entry.is_banner_closed = true;
                    entry.banner = None;
                }
            }
        }
    }
}

/// A click on the "many characters" banner.
#[derive(Clone, Copy)]
pub(crate) enum BannerChoice {
    Disable(UnicodeHighlightCommand),
    Close,
}

#[cfg(test)]
#[path = "editor-unicode-highlight-tests.rs"]
mod tests;
