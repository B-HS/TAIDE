use std::borrow::Cow;
use std::collections::HashMap;
use std::ops::Range;
use std::time::{Duration, Instant};

use eframe::egui::{self, Color32, Event, PointerButton, Pos2, pos2};
use taide_model::ids::ProjectId;
use taide_native_editor::decoration::{
    Decoration, DecorationKind, DecorationLayer, InlineStyle, Stickiness,
};
use taide_native_editor::document::{DocumentId, DocumentSnapshot};
use taide_native_editor::store::EditorStore;
use taide_native_editor::view::{ViewId, ViewKey};
use taide_native_ui::editor_geometry::EditorGeometry;
use taide_native_ui::editor_surface::EditorTokens;

const CONTENT_CHANGE_DELAY: Duration = Duration::from_millis(1000);
const UNDERLINE_WIDTH: f32 = 1.0;
const UNDERLINE_INSET: f32 = 2.0;
const HTTP_SCHEMES: [&str; 2] = ["http://", "https://"];
const FOLLOW_LINK: &str = "Follow link";
const MAC_TRIGGER: &str = "cmd + click";
const OTHER_TRIGGER: &str = "ctrl + click";

struct Entry {
    observed_revision: u64,
    due: Option<Instant>,
    layer: DecorationLayer,
    urls: Vec<String>,
}

fn computed(snapshot: &DocumentSnapshot) -> Entry {
    let (items, urls) = taide_native_editor::link_computer::compute(&snapshot.rope)
        .into_iter()
        .map(|link| {
            (
                Decoration {
                    bytes: link.bytes,
                    kind: DecorationKind::Inline(InlineStyle::default()),
                    stickiness: Stickiness::NeverGrowsWhenTypingAtEdges,
                },
                link.url,
            )
        })
        .unzip();
    Entry {
        observed_revision: snapshot.revision,
        due: None,
        layer: DecorationLayer::new(snapshot.revision, 0, items),
        urls,
    }
}

#[derive(Default)]
pub(crate) struct State {
    entries: HashMap<DocumentId, Entry>,
    geometries: HashMap<ViewId, EditorGeometry>,
    pressed: Option<(ViewId, usize, Pos2)>,
}

pub(crate) struct Display {
    view: ViewId,
    links: Vec<(Range<usize>, String, Color32)>,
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
            .map(|index| self.links[index].1.clone())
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
    /// second after the last edit, tracked through edits in between (`links.js` 36-130).
    pub(crate) fn display(
        &mut self,
        store: &EditorStore,
        view: ViewId,
        tokens: Option<EditorTokens<'_>>,
        colors: (Color32, Color32),
        context: &egui::Context,
        now: Instant,
    ) -> Option<Display> {
        self.entries
            .retain(|candidate, _| store.documents().snapshot(*candidate).is_ok());
        self.geometries
            .retain(|candidate, _| store.views().get(*candidate).is_some());
        let document = store.views().get(view)?.document;
        let snapshot = store.documents().snapshot(document).ok()?;
        let entry = self
            .entries
            .entry(document)
            .or_insert_with(|| computed(&snapshot));
        if entry.observed_revision != snapshot.revision {
            entry.observed_revision = snapshot.revision;
            entry.due = Some(now + CONTENT_CHANGE_DELAY);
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
            Some(due) if now >= due => *entry = computed(&snapshot),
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
                opened = Some(display.links[index].1.clone());
            }
        }
        opened
    }

    #[cfg(test)]
    pub(crate) fn geometry(&self, view: ViewId) -> Option<&EditorGeometry> {
        self.geometries.get(&view)
    }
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
