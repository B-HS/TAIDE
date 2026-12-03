use std::borrow::Cow;
use std::collections::HashMap;
use std::ops::Range;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use eframe::egui::{self, Color32, Event, PointerButton, Pos2, pos2};
use taide_model::ids::ProjectId;
use taide_native_editor::decoration::{
    Decoration, DecorationKind, DecorationLayer, InlineStyle, Stickiness,
};
use taide_native_editor::document::{DocumentId, DocumentSnapshot, EditorError};
use taide_native_editor::html_links;
use taide_native_editor::store::EditorStore;
use taide_native_editor::view::{ViewId, ViewKey};
use taide_native_ui::editor_geometry::EditorGeometry;
use taide_native_ui::editor_surface::EditorTokens;
use taide_runtime::TaskSupervisor;
use tokio::sync::oneshot;

const CONTENT_CHANGE_DELAY: Duration = Duration::from_millis(1000);
const UNDERLINE_WIDTH: f32 = 1.0;
const UNDERLINE_INSET: f32 = 2.0;
const HTTP_SCHEMES: [&str; 2] = ["http://", "https://"];
const FOLLOW_LINK: &str = "Follow link";
const MAC_TRIGGER: &str = "cmd + click";
const OTHER_TRIGGER: &str = "ctrl + click";
const HTML_WORKER: &str = "native-html-links";
const FRAGMENT: char = '#';
const LINE_PREFIX: char = 'L';
const COLUMN_SEPARATOR: char = ',';
const RANGE_SEPARATOR: char = '-';

type Link = (Range<usize>, Option<String>);

struct Pending {
    revision: u64,
    computed: Vec<Link>,
    cancelled: Arc<AtomicBool>,
    receiver: oneshot::Receiver<Result<Vec<html_links::Link>, EditorError>>,
}

impl Drop for Pending {
    fn drop(&mut self) {
        self.cancelled.store(true, Ordering::Release);
    }
}

struct Entry {
    is_html: bool,
    observed_revision: u64,
    due: Option<Instant>,
    layer: DecorationLayer,
    urls: Vec<Option<String>>,
    pending: Option<Pending>,
}

impl Entry {
    fn set(&mut self, revision: u64, links: Vec<Link>) {
        let (items, urls) = links
            .into_iter()
            .map(|(bytes, url)| {
                (
                    Decoration {
                        bytes,
                        kind: DecorationKind::Inline(InlineStyle::default()),
                        stickiness: Stickiness::NeverGrowsWhenTypingAtEdges,
                    },
                    url,
                )
            })
            .unzip();
        self.layer = DecorationLayer::new(revision, 0, items);
        self.urls = urls;
    }
}

/// `LinksList._union`: the links of a later provider replace the earlier links they intersect
/// or touch.
fn union(old: Vec<Link>, new: Vec<Link>) -> Vec<Link> {
    let mut result = Vec::with_capacity(old.len() + new.len());
    let mut old = old.into_iter().peekable();
    let mut new = new.into_iter().peekable();
    while let (Some(earlier), Some(later)) = (old.peek(), new.peek()) {
        if earlier.0.end >= later.0.start && later.0.end >= earlier.0.start {
            old.next();
        } else if (earlier.0.start, earlier.0.end) < (later.0.start, later.0.end) {
            result.extend(old.next());
        } else {
            result.extend(new.next());
        }
    }
    result.extend(old);
    result.extend(new);
    result
}

fn spawn_html(
    tasks: &TaskSupervisor,
    snapshot: &DocumentSnapshot,
    computed: Vec<Link>,
    context: &egui::Context,
) -> Result<Pending, Vec<Link>> {
    let (sender, receiver) = oneshot::channel();
    let cancelled = Arc::new(AtomicBool::new(false));
    let worker_cancelled = cancelled.clone();
    let worker_snapshot = snapshot.clone();
    let repaint = context.clone();
    let spawned = tasks.spawn_blocking_transient_handle(HTML_WORKER, move || {
        if worker_cancelled.load(Ordering::Acquire) {
            return;
        }
        let result = crate::editor_html::links(&worker_snapshot);
        if !worker_cancelled.load(Ordering::Acquire) && sender.send(result).is_ok() {
            repaint.request_repaint();
        }
    });
    if spawned.is_none() {
        return Err(computed);
    }
    Ok(Pending {
        revision: snapshot.revision,
        computed,
        cancelled,
        receiver,
    })
}

#[derive(Default)]
pub(crate) struct State {
    entries: HashMap<DocumentId, Entry>,
    geometries: HashMap<ViewId, EditorGeometry>,
    pressed: Option<(ViewId, usize, Pos2)>,
}

pub(crate) struct Runtime<'a> {
    pub tasks: &'a TaskSupervisor,
    pub context: &'a egui::Context,
}

pub(crate) struct Display {
    view: ViewId,
    links: Vec<(Range<usize>, Option<String>, Color32)>,
    active: Option<usize>,
    active_color: Color32,
    pub layer: Option<DecorationLayer>,
}

fn is_triggered(context: &egui::Context, modifiers: egui::Modifiers) -> bool {
    if context.os().is_mac() {
        modifiers.mac_cmd
    } else {
        modifiers.ctrl
    }
}

impl Display {
    fn link_at(&self, byte: usize) -> Option<usize> {
        self.links
            .iter()
            .position(|(bytes, _, _)| bytes.start <= byte && byte <= bytes.end)
    }

    pub(crate) fn paint(&self, ui: &egui::Ui, geometry: &EditorGeometry) {
        let painter = ui.painter().with_clip_rect(geometry.content_rect);
        for (index, (bytes, _, color)) in self.links.iter().enumerate() {
            let color = if self.active == Some(index) {
                self.active_color
            } else {
                *color
            };
            for rect in geometry.range_rects(bytes.clone()) {
                painter.line_segment(
                    [
                        pos2(rect.left(), rect.bottom() - UNDERLINE_INSET),
                        pos2(rect.right(), rect.bottom() - UNDERLINE_INSET),
                    ],
                    egui::Stroke::new(UNDERLINE_WIDTH, color),
                );
            }
        }
        if self.active.is_some() {
            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        }
    }

    /// The links at the end of each selection, for `editor.action.openLink` (`links.js` 356-371).
    pub(crate) fn at_selection_ends(&self, store: &EditorStore) -> Vec<String> {
        let Some(view) = store.views().get(self.view) else {
            return Vec::new();
        };
        view.selection
            .selections
            .iter()
            .filter_map(|selection| self.link_at(selection.anchor.max(selection.head)))
            .filter_map(|index| self.links[index].1.clone())
            .collect()
    }

    pub(crate) fn hover_text(&self, context: &egui::Context, byte: usize) -> Option<String> {
        self.link_at(byte)?;
        let trigger = if context.os().is_mac() {
            MAC_TRIGGER
        } else {
            OTHER_TRIGGER
        };
        Some(format!("{FOLLOW_LINK} ({trigger})"))
    }
}

impl State {
    /// Keeps the detected links of one document: computed at once on first sight and again one
    /// second after the last edit, tracked through edits in between (`links.js` 36-130). An
    /// HTML document also asks the built-in HTML service in a worker and shows both providers'
    /// links once it answers (`getLinks.js` 111-132).
    pub(crate) fn display(
        &mut self,
        store: &EditorStore,
        view: ViewId,
        tokens: Option<EditorTokens<'_>>,
        colors: (Color32, Color32),
        Runtime { tasks, context }: Runtime<'_>,
        now: Instant,
    ) -> Option<Display> {
        self.entries
            .retain(|candidate, _| store.documents().snapshot(*candidate).is_ok());
        self.geometries
            .retain(|candidate, _| store.views().get(*candidate).is_some());
        let document = store.views().get(view)?.document;
        let snapshot = store.documents().snapshot(document).ok()?;
        let is_html = crate::editor_html::is_html(&snapshot);
        let fresh = || Entry {
            is_html,
            observed_revision: snapshot.revision,
            due: Some(now),
            layer: DecorationLayer::new(snapshot.revision, 0, Vec::new()),
            urls: Vec::new(),
            pending: None,
        };
        let entry = self.entries.entry(document).or_insert_with(fresh);
        if entry.is_html != is_html {
            *entry = fresh();
        }
        if entry.observed_revision != snapshot.revision {
            entry.observed_revision = snapshot.revision;
            entry.due = Some(now + CONTENT_CHANGE_DELAY);
        }
        if let Some(pending) = &mut entry.pending {
            let html = match pending.receiver.try_recv() {
                Ok(result) => Some(result.unwrap_or_default()),
                Err(oneshot::error::TryRecvError::Closed) => Some(Vec::new()),
                Err(oneshot::error::TryRecvError::Empty) => None,
            };
            if let Some(html) = html
                && let Some(mut pending) = entry.pending.take()
            {
                let html = html
                    .into_iter()
                    .map(|link| (link.bytes, link.target))
                    .collect();
                let computed = std::mem::take(&mut pending.computed);
                entry.set(pending.revision, union(computed, html));
            }
        }
        if entry.layer.revision() != snapshot.revision {
            match store
                .changes_since(document, entry.layer.revision())
                .ok()
                .and_then(|changes| entry.layer.tracking(changes).map(Cow::into_owned))
            {
                Some(layer) => entry.layer = layer,
                None => entry.due = Some(now),
            }
        }
        match entry.due {
            Some(due) if now >= due => {
                entry.due = None;
                entry.pending = None;
                let links = taide_native_editor::link_computer::compute(&snapshot.rope)
                    .into_iter()
                    .map(|link| (link.bytes, Some(link.url)))
                    .collect::<Vec<_>>();
                if is_html {
                    match spawn_html(tasks, &snapshot, links, context) {
                        Ok(pending) => entry.pending = Some(pending),
                        Err(links) => entry.set(snapshot.revision, links),
                    }
                } else {
                    entry.set(snapshot.revision, links);
                }
            }
            Some(due) => context.request_repaint_after(due - now),
            None => {}
        }
        if entry.layer.revision() != snapshot.revision {
            return None;
        }
        let (default_color, active_color) = colors;
        let tokens = tokens.filter(|tokens| tokens.revision == snapshot.revision);
        let links = entry
            .layer
            .items()
            .iter()
            .zip(&entry.urls)
            .filter(|(item, _)| !item.bytes.is_empty())
            .map(|(item, url)| {
                let color = tokens
                    .as_ref()
                    .and_then(|tokens| {
                        crate::editor_section_headers::token_style(
                            &snapshot,
                            tokens,
                            item.bytes.start,
                        )
                    })
                    .map_or(default_color, |style| {
                        let [red, green, blue, alpha] = style.foreground;
                        Color32::from_rgba_unmultiplied(red, green, blue, alpha)
                    });
                (item.bytes.clone(), url.clone(), color)
            })
            .collect::<Vec<_>>();
        if links.is_empty() {
            return None;
        }
        let modifiers = context.input(|input| input.modifiers);
        let pointer = context.input(|input| input.pointer.hover_pos());
        let mut display = Display {
            view,
            links,
            active: None,
            active_color,
            layer: None,
        };
        display.active = pointer
            .filter(|_| is_triggered(context, modifiers))
            .zip(self.geometries.get(&view))
            .and_then(|(point, geometry)| geometry.content_byte_at(point))
            .and_then(|byte| display.link_at(byte));
        display.layer = display.active.map(|index| {
            DecorationLayer::new(
                snapshot.revision,
                0,
                vec![Decoration {
                    bytes: display.links[index].0.clone(),
                    kind: DecorationKind::Inline(InlineStyle {
                        foreground: Some(active_color.to_srgba_unmultiplied()),
                        ..Default::default()
                    }),
                    stickiness: Stickiness::NeverGrowsWhenTypingAtEdges,
                }],
            )
        });
        Some(display)
    }

    /// Follows a link on a trigger-modifier click without drag, like the click link gesture
    /// (`links.js` 55-64, 183-192); returns the link to open.
    pub(crate) fn input(
        &mut self,
        ui: &egui::Ui,
        geometry: &EditorGeometry,
        display: Option<&Display>,
        view: ViewId,
    ) -> Option<String> {
        self.geometries.insert(view, geometry.clone());
        let display = display?;
        let events = ui.input(|input| input.raw.events.clone());
        let mut opened = None;
        for event in events {
            let Event::PointerButton {
                pos,
                button: PointerButton::Primary,
                pressed,
                modifiers,
            } = event
            else {
                continue;
            };
            let link = geometry
                .content_byte_at(pos)
                .filter(|_| is_triggered(ui.ctx(), modifiers))
                .and_then(|byte| display.link_at(byte));
            if pressed {
                self.pressed = link.map(|index| (view, index, pos));
            } else if let Some((pressed_view, index, origin)) = self.pressed.take()
                && pressed_view == view
                && link == Some(index)
                && origin.distance(pos)
                    <= ui
                        .ctx()
                        .options(|options| options.input_options.max_click_dist)
            {
                opened.clone_from(&display.links[index].1);
            }
        }
        opened
    }

    #[cfg(test)]
    pub(crate) fn geometry(&self, view: ViewId) -> Option<&EditorGeometry> {
        self.geometries.get(&view)
    }

    #[cfg(test)]
    pub(crate) fn links(&self, document: DocumentId) -> Option<Vec<Link>> {
        let entry = self.entries.get(&document)?;
        if entry.pending.is_some() {
            return None;
        }
        Some(
            entry
                .layer
                .items()
                .iter()
                .map(|item| item.bytes.clone())
                .zip(entry.urls.iter().cloned())
                .collect(),
        )
    }

    #[cfg(test)]
    pub(crate) fn has_document(&self, document: DocumentId) -> bool {
        self.entries.contains_key(&document)
    }
}

fn fragment_number(text: &str) -> Option<(u32, &str)> {
    let end = text.bytes().take_while(u8::is_ascii_digit).count();
    if end == 0 {
        return None;
    }
    let value = text[..end]
        .parse::<u64>()
        .ok()
        .and_then(|value| u32::try_from(value).ok())
        .unwrap_or(u32::MAX);
    Some((value, &text[end..]))
}

fn fragment_position(text: &str) -> Option<((u32, u32), &str)> {
    let text = text.strip_prefix(LINE_PREFIX).unwrap_or(text);
    let (line, rest) = fragment_number(text)?;
    match rest
        .strip_prefix(COLUMN_SEPARATOR)
        .and_then(fragment_number)
    {
        Some((column, rest)) => Some(((line, column), rest)),
        None => Some(((line, 1), rest)),
    }
}

fn position_byte(
    snapshot: &DocumentSnapshot,
    (line, column): (u32, u32),
) -> Result<usize, EditorError> {
    let position = |character| taide_native_editor::lsp::Position {
        line: line.max(1) - 1,
        character,
    };
    let character = column.max(1) - 1;
    match taide_native_editor::lsp::position_to_byte(snapshot, position(character)) {
        Err(EditorError::InvalidBoundary) if character > 0 => {
            taide_native_editor::lsp::position_to_byte(snapshot, position(character - 1))
        }
        result => result,
    }
}

/// Follows a link into the view's own document inside that view, like Monaco for a link to the
/// editor's model (`openerService.js` `extractSelection`, `standaloneCodeEditorService.js`
/// `doOpenEditor`); `false` when the link names another resource.
pub(crate) fn reveal_own(
    store: &mut EditorStore,
    view: ViewId,
    url: &str,
) -> Result<bool, EditorError> {
    let Some(state) = store.views().get(view).cloned() else {
        return Ok(false);
    };
    let snapshot = store.documents().snapshot(state.document)?;
    let Ok(resource) = crate::editor_json_validation::resource_uri(&snapshot.key) else {
        return Ok(false);
    };
    let Some(rest) = url.strip_prefix(resource.as_str()) else {
        return Ok(false);
    };
    let Some(fragment) = rest.strip_prefix(FRAGMENT) else {
        return Ok(rest.is_empty());
    };
    let Some((start, rest)) = fragment_position(fragment) else {
        return Ok(false);
    };
    let start = position_byte(&snapshot, start)?;
    let end = match rest
        .strip_prefix(RANGE_SEPARATOR)
        .and_then(fragment_position)
    {
        Some((end, _)) => position_byte(&snapshot, end)?,
        None => start,
    };
    store.set_view_state(
        view,
        taide_native_editor::view::SelectionSet {
            primary: 0,
            selections: vec![taide_native_editor::view::Selection {
                anchor: start,
                head: end,
            }],
        },
        state.scroll,
        state.folds,
    )?;
    taide_native_editor::folding::reveal_carets(store, view)?;
    store.request_selection_reveal(view, start.min(end)..start.max(end), true)?;
    Ok(true)
}

/// Opens a detected link: `http(s)` goes through the same external URL check as the original's
/// new-window guard, `file` opens the file in the editor.
pub(crate) fn open(
    ui: &egui::Ui,
    url: &str,
    project: Option<&ProjectId>,
    owner: &ViewKey,
    viewport: egui::ViewportId,
    commands: &mut Vec<crate::host::HostCommand>,
) -> bool {
    let is_http = HTTP_SCHEMES.iter().any(|scheme| {
        url.get(..scheme.len())
            .is_some_and(|prefix| prefix.eq_ignore_ascii_case(scheme))
    });
    let url = if is_http {
        match taide_infra::external_url::validate_external_url(url) {
            Ok(url) => url,
            Err(_) => return false,
        }
    } else {
        url.to_owned()
    };
    crate::editor_documentation::open_link(ui, &url, project, owner, viewport, commands)
}

#[cfg(test)]
#[path = "editor-links-tests.rs"]
mod tests;
