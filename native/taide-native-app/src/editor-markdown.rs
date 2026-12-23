use std::collections::HashMap;
use std::time::{Duration, Instant};

use eframe::egui::emath::GuiRounding;
use eframe::egui::{self, Rect, Ui};
use taide_model::error::AppError;
use taide_model::ids::{PaneId, ProjectId};
use taide_model::layout::ProjectLayout;
use taide_model::locale::ResolvedLocale;
use taide_native_editor::document::{DocumentId, DocumentKey, DocumentSnapshot};
use taide_native_editor::documentation::RichDocument;
use taide_native_editor::store::EditorStore;
use taide_native_editor::view::ViewKey;
use taide_native_ui::editor_markup::{Colors, Provider};
use taide_native_ui::editor_surface::EditorAppearance;
use taide_native_ui::lucide_icons::{self, Lucide};
use taide_native_ui::ui_tokens::{RADIUS_SM, Tokens};
use taide_runtime::AppServices;

const UPDATE_DELAY: Duration = Duration::from_millis(200);
const INITIAL_FRACTION: f32 = 0.5;
const MIN_FRACTION: f32 = 0.2;
const MAX_FRACTION: f32 = 1.0 - MIN_FRACTION;
const TOOLBAR_HEIGHT: f32 = 32.0;
const TOOLBAR_BORDER: f32 = 1.0;
const TOOLBAR_PADDING: f32 = 8.0;
const PREVIEW_PADDING: egui::Margin = egui::Margin::symmetric(24, 16);
const PREVIEW_FONT_SIZE: f32 = 14.0;
const BUTTON_SIZE: f32 = 24.0;
const ICON_SIZE: f32 = 16.0;
const PERCENT_ESCAPE_LENGTH: usize = 3;
const HEX_RADIX: u32 = 16;
const TOP_FRAGMENT: &str = "top";

type Key = (egui::ViewportId, PaneId);

struct Source {
    document: DocumentId,
    revision: u64,
    observed: Instant,
    pending: Option<DocumentSnapshot>,
    rendered: RichDocument,
    anchors: crate::editor_markdown_parse::Anchors,
    base: Option<url::Url>,
    error: Option<AppError>,
    should_reset_scroll: bool,
}

impl Source {
    fn render(&mut self, snapshot: &DocumentSnapshot) {
        let path = match &snapshot.key {
            DocumentKey::File(path) => Some(path.as_path()),
            _ => None,
        };
        self.base = path.and_then(|path| url::Url::from_file_path(path).ok());
        (self.rendered, self.anchors, self.error) =
            match crate::editor_markdown_parse::parse_with_anchors(&snapshot.rope.to_string(), path)
            {
                Ok((document, anchors)) => (document, anchors, None),
                Err(error) => (RichDocument::default(), Default::default(), Some(error)),
            };
        self.should_reset_scroll = self.error.is_some();
    }
}

fn percent_decoded(value: &str) -> String {
    let bytes = value.as_bytes();
    let mut output = Vec::with_capacity(bytes.len());
    let mut index = 0;
    while let Some(&byte) = bytes.get(index) {
        let escaped = (byte == b'%')
            .then(|| bytes.get(index + 1..index + PERCENT_ESCAPE_LENGTH))
            .flatten()
            .filter(|digits| digits.iter().all(u8::is_ascii_hexdigit))
            .and_then(|digits| std::str::from_utf8(digits).ok())
            .and_then(|digits| u8::from_str_radix(digits, HEX_RADIX).ok());
        if let Some(escaped) = escaped {
            output.push(escaped);
            index += PERCENT_ESCAPE_LENGTH;
            continue;
        }
        output.push(byte);
        index += 1;
    }
    String::from_utf8_lossy(&output).into_owned()
}

fn same_document_fragment(target: &str, base: Option<&url::Url>) -> Option<String> {
    if base.is_none() {
        return target.strip_prefix('#').map(str::to_owned);
    }
    let mut url = url::Url::parse(target).ok()?;
    let fragment = url.fragment()?.to_owned();
    url.set_fragment(None);
    (Some(&url) == base).then_some(fragment)
}

fn fragment_offset(
    fragment: &str,
    anchors: &crate::editor_markdown_parse::Anchors,
    block_rects: &[Option<Rect>],
) -> Option<f32> {
    if fragment.is_empty() {
        return Some(0.0);
    }
    let decoded = percent_decoded(fragment);
    let Some(block) = anchors.find(fragment).or_else(|| anchors.find(&decoded)) else {
        return decoded.eq_ignore_ascii_case(TOP_FRAGMENT).then_some(0.0);
    };
    Some(
        block_rects
            .get(block..)
            .and_then(|rects| rects.iter().flatten().next())
            .map(|rect| rect.top())
            .or_else(|| {
                block_rects
                    .iter()
                    .flatten()
                    .last()
                    .map(|rect| rect.bottom())
            })
            .unwrap_or_default(),
    )
}

struct Entry {
    #[cfg(test)]
    images: Vec<Rect>,
    #[cfg(test)]
    scroll: Option<(egui::Vec2, Rect)>,
    block_rects: Vec<Option<Rect>>,
    scroll_request: Option<f32>,
    enabled: bool,
    fraction: f32,
    source: Option<Source>,
    project: Option<ProjectId>,
    toggle: Rect,
    editor: Rect,
    preview: Option<Rect>,
    divider: Option<taide_native_ui::split::DividerPointer>,
}

impl Default for Entry {
    fn default() -> Self {
        Self {
            #[cfg(test)]
            images: Vec::new(),
            #[cfg(test)]
            scroll: None,
            block_rects: Vec::new(),
            scroll_request: None,
            enabled: false,
            fraction: INITIAL_FRACTION,
            source: None,
            project: None,
            toggle: Rect::NOTHING,
            editor: Rect::NOTHING,
            preview: None,
            divider: None,
        }
    }
}

#[derive(Default)]
pub(crate) struct State {
    entries: HashMap<Key, Entry>,
    images: crate::editor_documentation_images::Cache,
}

impl State {
    #[cfg(test)]
    pub(crate) fn scroll(&self, viewport: egui::ViewportId, pane: &PaneId) -> (egui::Vec2, Rect) {
        self.entries[&(viewport, pane.clone())].scroll.unwrap()
    }
    #[cfg(test)]
    pub(crate) fn image_rects(&self, viewport: egui::ViewportId, pane: &PaneId) -> &[Rect] {
        &self.entries[&(viewport, pane.clone())].images
    }
    #[cfg(test)]
    pub(crate) fn geometry(
        &self,
        viewport: egui::ViewportId,
        pane: &PaneId,
    ) -> (Rect, Rect, Option<Rect>) {
        let entry = &self.entries[&(viewport, pane.clone())];
        (entry.toggle, entry.editor, entry.preview)
    }

    #[cfg(test)]
    pub(crate) fn expire_update(&mut self, viewport: egui::ViewportId, pane: &PaneId) {
        let source = self
            .entries
            .get_mut(&(viewport, pane.clone()))
            .unwrap()
            .source
            .as_mut()
            .unwrap();
        assert!(source.pending.is_some());
        source.observed -= UPDATE_DELAY;
    }

    pub(crate) fn reconcile(
        &mut self,
        context: &egui::Context,
        layouts: &HashMap<ProjectId, ProjectLayout>,
        store: &EditorStore,
    ) {
        self.entries.retain(|(viewport, pane), entry| {
            if !context.input(|input| input.raw.viewports.contains_key(viewport)) {
                return false;
            }
            let has_pane = layouts.values().any(|layout| {
                taide_layout::service::all_roots(layout)
                    .any(|root| taide_layout::service::find_leaf(root, pane).is_some())
            });
            if entry.source.as_ref().is_some_and(|source| {
                !store.views().for_document(source.document).any(|view| {
                    &view.key.pane == pane
                        && layouts.values().any(|layout| {
                            taide_layout::service::all_roots(layout).any(|root| {
                                taide_native_ui::snapshot::active_tab(root, pane)
                                    .is_some_and(|tab| tab.id == view.key.tab)
                            })
                        })
                })
            }) {
                entry.source = None;
                entry.preview = None;
            }
            has_pane
        });
        self.images.retain_documents(
            self.entries.values().filter_map(|entry| {
                Some((entry.project.as_ref()?, &entry.source.as_ref()?.rendered))
            }),
        );
    }

    /// Forgets the pane's preview toggle, split and rendered source in every window, like the
    /// `EditorPane` state a remount starts over (`use-editor-markdown-preview.ts` 12-13).
    pub(crate) fn remount(&mut self, pane: &PaneId) {
        self.entries.retain(|(_, candidate), _| candidate != pane);
    }

    #[cfg(test)]
    pub(crate) fn is_enabled(&self, viewport: egui::ViewportId, pane: &PaneId) -> bool {
        self.entries
            .get(&(viewport, pane.clone()))
            .is_some_and(|entry| entry.enabled)
    }

    /// The row above a Markdown editor (`editor-pane.tsx` 548-564) and the tooltip its preview
    /// toggle owns.
    pub(crate) fn toolbar(
        &mut self,
        ui: &mut Ui,
        pane: &PaneId,
        language: &str,
        label: &str,
        colors: Colors,
    ) -> Option<crate::tooltips::Trigger> {
        let key = (ui.ctx().viewport_id(), pane.clone());
        if language != "markdown" {
            if let Some(entry) = self.entries.get_mut(&key) {
                entry.source = None;
                entry.preview = None;
                entry.toggle = Rect::NOTHING;
            }
            return None;
        }
        ui.spacing_mut().item_spacing.y = 0.0;
        let id = ui.id().with(("markdown-toggle", &key));
        let entry = self.entries.entry(key).or_default();
        let (row, _) = ui.allocate_exact_size(
            egui::vec2(ui.available_width(), TOOLBAR_HEIGHT),
            egui::Sense::hover(),
        );
        ui.painter().rect_filled(
            Rect::from_min_max(
                egui::pos2(row.left(), row.bottom() - TOOLBAR_BORDER),
                row.max,
            ),
            egui::CornerRadius::ZERO,
            colors.border,
        );
        let button = Rect::from_min_size(
            egui::pos2(
                row.right() - TOOLBAR_PADDING - BUTTON_SIZE,
                row.top() + (TOOLBAR_HEIGHT - TOOLBAR_BORDER - BUTTON_SIZE) / 2.0,
            ),
            egui::Vec2::splat(BUTTON_SIZE),
        )
        .round_to_pixels(ui.pixels_per_point());
        let response = ui.interact(button, id, egui::Sense::click());
        response.widget_info(|| {
            egui::WidgetInfo::selected(
                egui::WidgetType::Button,
                ui.is_enabled(),
                entry.enabled,
                label,
            )
        });
        let tokens = Tokens::resolve(ui.ctx());
        let color = if response.hovered() {
            ui.painter()
                .rect_filled(button, RADIUS_SM, colors.code_background);
            tokens.foreground
        } else {
            tokens.muted_foreground
        };
        lucide_icons::paint(
            ui.painter(),
            Rect::from_center_size(button.center(), egui::Vec2::splat(ICON_SIZE)),
            Lucide::Columns2,
            color,
        );
        taide_native_ui::ui_focus::paint_outline(ui, &response, button, RADIUS_SM, tokens.ring);
        entry.toggle = button;
        if response.clicked() {
            entry.enabled = !entry.enabled;
            if !entry.enabled {
                entry.source = None;
            }
        }
        Some(crate::tooltips::Trigger {
            response,
            label: label.to_owned(),
            align: egui::RectAlign::BOTTOM,
            focus_target: None,
        })
    }

    pub(crate) fn regions(
        &mut self,
        ui: &mut Ui,
        pane: &PaneId,
        language: &str,
        thickness: f32,
        (border, ring): (egui::Color32, egui::Color32),
    ) -> (Rect, Option<Rect>) {
        let rect = ui.available_rect_before_wrap();
        let key = (ui.ctx().viewport_id(), pane.clone());
        let Some(entry) = self.entries.get_mut(&key) else {
            return (rect, None);
        };
        if !entry.enabled || language != "markdown" {
            entry.editor = rect;
            entry.preview = None;
            entry.divider = None;
            return (rect, None);
        }
        let gap = thickness.max(0.0).min(rect.width());
        let extent = (rect.width() - gap).max(0.0);
        let center = rect.left() + extent * entry.fraction + gap * INITIAL_FRACTION;
        let hit = Rect::from_center_size(
            egui::pos2(center, rect.center().y),
            egui::vec2(taide_native_ui::split::RESIZE_HIT_SIZE, rect.height()),
        );
        let handle = egui::Id::new(("markdown-divider", &key));
        let response = ui.interact(hit, handle, egui::Sense::focusable_noninteractive());
        let (pointer, raised) = taide_native_ui::split::divider_pointer(
            ui,
            handle,
            hit,
            taide_native_ui::split::divider_cursor(taide_model::layout::SplitDir::Horizontal),
        );
        entry.divider = Some(raised);
        if pointer.dragged() && extent > 0.0 {
            entry.fraction = (entry.fraction + pointer.drag_delta().x / extent)
                .clamp(MIN_FRACTION, MAX_FRACTION);
        }
        let is_double_clicked = pointer.contains_pointer()
            && ui.input(|input| {
                input
                    .pointer
                    .button_double_clicked(egui::PointerButton::Primary)
            });
        if is_double_clicked {
            entry.fraction = INITIAL_FRACTION;
        }
        if response.has_focus() && extent > 0.0 {
            let delta = ui.input_mut(|input| {
                if input.consume_key(egui::Modifiers::NONE, egui::Key::ArrowLeft) {
                    -taide_native_ui::split::KEYBOARD_RESIZE_STEP
                } else if input.consume_key(egui::Modifiers::NONE, egui::Key::ArrowRight) {
                    taide_native_ui::split::KEYBOARD_RESIZE_STEP
                } else {
                    0.0
                }
            });
            entry.fraction = (entry.fraction + delta / extent).clamp(MIN_FRACTION, MAX_FRACTION);
        }
        let edge = rect.left() + extent * entry.fraction;
        let line = Rect::from_min_max(
            egui::pos2(edge, rect.top()),
            egui::pos2(edge + gap, rect.bottom()),
        );
        ui.painter().vline(
            line.center().x,
            rect.y_range(),
            egui::Stroke::new(
                gap,
                if taide_native_ui::split::is_divider_ring(&pointer, line) {
                    ring
                } else {
                    border
                },
            ),
        );
        entry.editor = Rect::from_min_max(rect.min, egui::pos2(edge, rect.bottom()));
        entry.preview = Some(Rect::from_min_max(
            egui::pos2(edge + gap, rect.top()),
            rect.max,
        ));
        (entry.editor, entry.preview)
    }

    pub(crate) fn raise_divider(&self, ui: &Ui, pane: &PaneId) {
        if let Some(divider) = self
            .entries
            .get(&(ui.ctx().viewport_id(), pane.clone()))
            .and_then(|entry| entry.divider)
        {
            divider.raise(ui);
        }
    }

    /// The preview's input before it paints: the source follows `snapshot` after the update delay
    /// and its images start loading or adopt finished loads.
    pub(crate) fn prepare(
        &mut self,
        context: &egui::Context,
        pane: &PaneId,
        project: Option<&ProjectId>,
        snapshot: &DocumentSnapshot,
        services: &AppServices,
    ) {
        let key = (context.viewport_id(), pane.clone());
        let Some(entry) = self.entries.get_mut(&key) else {
            return;
        };
        if entry.preview.is_none() {
            return;
        }
        let now = Instant::now();
        entry.project = project.cloned();
        if entry
            .source
            .as_ref()
            .is_none_or(|source| source.document != snapshot.id)
        {
            let mut source = Source {
                document: snapshot.id,
                revision: snapshot.revision,
                observed: now,
                pending: None,
                rendered: RichDocument::default(),
                anchors: Default::default(),
                base: None,
                error: None,
                should_reset_scroll: false,
            };
            source.render(snapshot);
            entry.source = Some(source);
        }
        let source = entry
            .source
            .as_mut()
            .expect("preview source was initialized");
        if source.revision != snapshot.revision {
            source.revision = snapshot.revision;
            source.observed = now;
            source.pending = Some(snapshot.clone());
        }
        if let Some(pending) = source.pending.take() {
            let elapsed = now.saturating_duration_since(source.observed);
            if elapsed >= UPDATE_DELAY {
                source.render(&pending);
            } else {
                source.pending = Some(pending);
                context.request_repaint_after(UPDATE_DELAY - elapsed);
            }
        }
        self.images.prepare(
            context,
            services,
            self.entries.values().filter_map(|entry| {
                Some((entry.project.as_ref()?, &entry.source.as_ref()?.rendered))
            }),
        );
    }

    /// Paints the pane's prepared preview into the rect [`Self::regions`] gave it. It changes only
    /// the pane's preview view state and the image display cache, and returns what its links
    /// asked for so the host runs it once the editor's paint stage finished.
    pub(crate) fn paint(
        &mut self,
        ui: &mut Ui,
        pane: &PaneId,
        owner: &ViewKey,
        project: Option<&ProjectId>,
        PreviewStyle {
            appearance,
            colors,
            locale,
        }: PreviewStyle<'_>,
    ) -> PreviewOutput {
        let mut painted = PreviewOutput::default();
        let key = (ui.ctx().viewport_id(), pane.clone());
        let Some(entry) = self.entries.get_mut(&key) else {
            return painted;
        };
        let Some(rect) = entry.preview else {
            return painted;
        };
        #[cfg(test)]
        entry.images.clear();
        let Some(source) = entry.source.as_mut() else {
            return painted;
        };
        let should_reset_scroll = std::mem::take(&mut source.should_reset_scroll);
        let scroll_request = entry.scroll_request.take();
        let mut preview_ui = ui.new_child(
            egui::UiBuilder::new()
                .id_salt(("markdown-preview", &key))
                .max_rect(rect),
        );
        preview_ui.set_clip_rect(rect.intersect(ui.clip_rect()));
        preview_ui
            .painter()
            .rect_filled(rect, egui::CornerRadius::ZERO, appearance.background);
        let mut preview_appearance = appearance.clone();
        preview_appearance.font.size = PREVIEW_FONT_SIZE;
        preview_appearance.font.family = egui::FontFamily::Monospace;
        let colors = Colors {
            background: appearance.background,
            foreground: appearance.foreground,
            ..colors
        };
        let mut provider = PreviewProvider {
            #[cfg(test)]
            rendered_images: &mut entry.images,
            images: &mut self.images,
            project,
            owner,
            viewport: key.0,
            output: &mut painted,
            anchors: &source.anchors,
            base: source.base.as_ref(),
            block_rects: &entry.block_rects,
            scroll_request: &mut entry.scroll_request,
        };
        let scroll = egui::ScrollArea::both().auto_shrink([false, false]);
        let scroll = match (should_reset_scroll, scroll_request) {
            (true, _) => scroll.scroll_offset(egui::Vec2::ZERO),
            (false, Some(offset)) => scroll.vertical_scroll_offset(offset),
            (false, None) => scroll,
        };
        let salt = ("markdown-scroll", &key);
        let tracks = taide_native_ui::ui_scroll::Orientation::Both;
        let output =
            taide_native_ui::ui_scroll::show(&mut preview_ui, salt, tracks, scroll, |ui| {
                let origin = ui.max_rect().min.to_vec2();
                egui::Frame::new()
                    .inner_margin(PREVIEW_PADDING)
                    .show(ui, |ui| {
                        if let Some(error) = &source.error {
                            ui.colored_label(
                                ui.visuals().error_fg_color,
                                crate::toast::describe_error(locale, error),
                            );
                            return Vec::new();
                        }
                        taide_native_ui::editor_markup::show_preview_blocks(
                            ui,
                            &source.rendered,
                            &preview_appearance,
                            colors,
                            &mut provider,
                        )
                        .into_iter()
                        .map(|rect| rect.is_finite().then(|| rect.translate(-origin)))
                        .collect()
                    })
                    .inner
            });
        #[cfg(test)]
        {
            entry.scroll = Some((output.state.offset, output.inner_rect));
        }
        entry.block_rects = output.inner;
        painted
    }
}

struct PreviewProvider<'a> {
    #[cfg(test)]
    rendered_images: &'a mut Vec<Rect>,
    images: &'a mut crate::editor_documentation_images::Cache,
    project: Option<&'a ProjectId>,
    owner: &'a ViewKey,
    viewport: egui::ViewportId,
    output: &'a mut PreviewOutput,
    anchors: &'a crate::editor_markdown_parse::Anchors,
    base: Option<&'a url::Url>,
    block_rects: &'a [Option<Rect>],
    scroll_request: &'a mut Option<f32>,
}

/// What a preview's links asked for while it painted: file opens for the host and web or mail
/// links for the platform, both run once the editor's paint stage finished.
#[derive(Default)]
pub(crate) struct PreviewOutput {
    pub(crate) commands: Vec<crate::host::HostCommand>,
    pub(crate) urls: Vec<String>,
}

pub(crate) struct PreviewStyle<'a> {
    pub appearance: &'a EditorAppearance,
    pub colors: Colors,
    pub locale: &'a ResolvedLocale,
}

impl Provider for PreviewProvider<'_> {
    fn image_size(
        &self,
        source: &str,
        dimensions: taide_native_editor::documentation::ImageDimensions,
    ) -> Option<egui::Vec2> {
        self.images.size(self.project?, source, dimensions)
    }
    fn open_link(&mut self, ui: &Ui, target: &str) -> bool {
        if let Some(fragment) = same_document_fragment(target, self.base) {
            if let Some(offset) = fragment_offset(&fragment, self.anchors, self.block_rects) {
                *self.scroll_request = Some(offset);
                ui.ctx().request_repaint();
            }
            return true;
        }
        if let Ok(uri) = url::Url::parse(target)
            && matches!(uri.scheme(), "http" | "https" | "mailto")
        {
            self.output.urls.push(uri.into());
            return true;
        }
        crate::editor_documentation::open_link(
            ui,
            target,
            self.project,
            self.owner,
            self.viewport,
            &mut self.output.commands,
        )
    }

    fn image(
        &mut self,
        ui: &mut Ui,
        source: &str,
        alt: &str,
        dimensions: taide_native_editor::documentation::ImageDimensions,
    ) -> Option<egui::Response> {
        let response = self.images.show_with_max_width(
            ui,
            self.project?,
            source,
            alt,
            dimensions,
            Some(ui.available_width().max(0.0)),
        )?;
        #[cfg(test)]
        if ui.is_visible() {
            self.rendered_images.push(response.rect);
        }
        Some(response)
    }
}

#[cfg(test)]
#[path = "editor-markdown-tests.rs"]
mod tests;
