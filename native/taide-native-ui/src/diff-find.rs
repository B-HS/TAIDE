use egui::{Event, Rect, Ui};
use taide_native_editor::decoration::DecorationLayer;
use taide_native_editor::document::EditorError;
use taide_native_editor::find::FindPatternCompiler;
use taide_native_editor::language_configuration::LanguageRules;
use taide_native_editor::store::EditorStore;
use taide_native_editor::view::ViewId;

use super::{Joined, Tokens, part, side_ui};
use crate::editor_find::{EditorFind, FindCommand, FindError};
use crate::editor_find_widget::{
    self, FindAppearance, FindHistory, FindLook, FindMatching, FindSession, FindWidgetOutput,
};
use crate::editor_surface::{EditorDisplayOptions, EditorOutput, ExtraZone, NativeEditor};
use crate::keymap::event_index;

/// The named paint point of the find widgets of a diff's sides, for `inject_paint_panic_at`.
#[cfg(any(test, feature = "inspection"))]
pub const FIND_PAINT_POINT: &str = "taide-diff-find";

/// What the host's keymap makes of a key pressed in a side or in its find widget.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FindKey {
    Unhandled,
    Handled,
    Run(FindCommand),
}

/// The find widget of each side, which both code editors of a monaco diff have
/// (`FindController`). A read-only side finds but does not replace.
pub struct Find<'a> {
    /// The find state of the original and the modified side.
    pub sides: [&'a mut EditorFind; 2],
    pub history: &'a mut FindHistory,
    pub appearance: &'a FindAppearance,
    pub compiler: &'a dyn FindPatternCompiler,
    pub keymap_overrides: Option<&'a str>,
    /// Commands for the side that had the keyboard focus last, such as the palette's.
    pub commands: Vec<FindCommand>,
    /// Routes a pressed key, given with its index among the frame's raw events and whether an
    /// input method is composing.
    pub keymap: &'a mut dyn FnMut(&Ui, &Event, usize, bool) -> FindKey,
}

pub(super) struct Place<'a> {
    pub view: ViewId,
    pub rect: Rect,
    pub salt: &'static str,
    pub options: &'a EditorDisplayOptions,
    pub is_active: bool,
}

struct SideFind<'a> {
    find: &'a mut EditorFind,
    view: ViewId,
    rules: Option<&'static dyn LanguageRules>,
    is_read_only: bool,
    painted: FindWidgetOutput,
    shortcuts: Vec<FindCommand>,
}

pub(super) struct Finding<'a> {
    sides: Vec<SideFind<'a>>,
    history: &'a mut FindHistory,
    appearance: &'a FindAppearance,
    compiler: &'a dyn FindPatternCompiler,
    keymap: &'a mut dyn FnMut(&Ui, &Event, usize, bool) -> FindKey,
    pub band: Option<ExtraZone>,
}

fn settled<T: Default>(result: Result<T, FindError>) -> Result<T, EditorError> {
    match result {
        Ok(value) => Ok(value),
        Err(FindError::Editor(error)) => Err(error),
        Err(FindError::Pattern(_)) => Ok(T::default()),
    }
}

impl<'a> Finding<'a> {
    pub(super) fn begin<Skipped>(
        ui: &mut Ui,
        store: &mut EditorStore,
        editor: &NativeEditor,
        find: Find<'a>,
        places: [Option<Place<'_>>; 2],
        tokens: &mut dyn Tokens,
        joined: Joined<Skipped>,
    ) -> Result<Result<Self, Skipped>, EditorError>
    where
        Skipped: Copy,
    {
        let Find {
            sides,
            history,
            appearance,
            compiler,
            keymap_overrides,
            mut commands,
            keymap,
        } = find;
        let mut found = Vec::with_capacity(sides.len());
        for (find, place) in sides.into_iter().zip(places) {
            let Some(place) = place else {
                find.zone = None;
                continue;
            };
            let view = place.view;
            let document = store
                .views()
                .get(view)
                .ok_or(EditorError::NotFound)?
                .document;
            let metadata = store.documents().snapshot(document)?.metadata;
            let rules = tokens.rules(&metadata.language_id);
            let mut child = side_ui(ui, place.salt, place.rect);
            child.set_clip_rect(place.rect.intersect(ui.clip_rect()));
            if place.is_active && child.is_enabled() {
                for command in std::mem::take(&mut commands) {
                    if !command.requires_write() || !metadata.read_only {
                        settled(find.execute(command, store, view, compiler, rules))?;
                    }
                }
            }
            let mut pressed = Vec::new();
            let mut next = 0;
            let request_editor_focus = settled(editor_find_widget::input(
                &mut child,
                FindSession {
                    find: &mut *find,
                    history: &mut *history,
                },
                store,
                view,
                FindMatching { compiler, rules },
                |ui, event, composing| {
                    let index = event_index(ui.ctx(), event, &mut next);
                    match keymap(ui, event, index, composing) {
                        FindKey::Unhandled => false,
                        FindKey::Handled => true,
                        FindKey::Run(command) => {
                            pressed.push(command);
                            true
                        }
                    }
                },
            ))?;
            for command in pressed {
                if !command.requires_write() || !metadata.read_only {
                    settled(find.execute(command, store, view, compiler, rules))?;
                }
            }
            let painted = part(
                ui,
                joined,
                #[cfg(any(test, feature = "inspection"))]
                FIND_PAINT_POINT,
                || {
                    editor_find_widget::paint(
                        &mut child,
                        find,
                        store,
                        view,
                        compiler,
                        FindLook {
                            appearance,
                            editor,
                            options: place.options,
                            keymap_overrides,
                        },
                        request_editor_focus,
                    )
                },
            );
            let painted = match painted {
                Ok(Ok(painted)) => painted,
                Ok(Err(FindError::Editor(error))) => return Err(error),
                Ok(Err(FindError::Pattern(_))) => continue,
                Err(skipped) => return Ok(Err(skipped)),
            };
            settled(editor_find_widget::apply_typing(
                find,
                history,
                store,
                view,
                &painted.typing,
            ))?;
            found.push(SideFind {
                find,
                view,
                rules,
                is_read_only: metadata.read_only,
                painted,
                shortcuts: Vec::new(),
            });
        }
        let mut editors = found
            .iter_mut()
            .map(|side| (&mut *side.find, side.view, &side.painted))
            .collect::<Vec<_>>();
        let band = editor_find_widget::make_shared_room(store, &mut editors)?;
        Ok(Ok(Self {
            sides: found,
            history,
            appearance,
            compiler,
            keymap,
            band,
        }))
    }

    fn side(&self, view: ViewId) -> Option<&SideFind<'a>> {
        self.sides.iter().find(|side| side.view == view)
    }

    pub(super) fn is_focused(&self, view: ViewId) -> bool {
        self.side(view).is_some_and(|side| side.painted.focused)
    }

    pub(super) fn requests_editor_focus(&self, view: ViewId) -> bool {
        self.side(view)
            .is_some_and(|side| side.painted.request_editor_focus)
    }

    pub(super) fn cover(&self, view: ViewId, options: &mut EditorDisplayOptions) {
        if let Some(side) = self.side(view) {
            options.bracket_widget_focus = side.painted.focused;
            options.overlay_widgets = side.painted.rect.into_iter().collect();
        }
    }

    pub(super) fn layers(
        &self,
        store: &EditorStore,
        view: ViewId,
        options: &EditorDisplayOptions,
    ) -> Result<Vec<DecorationLayer>, EditorError> {
        let Some(side) = self.side(view) else {
            return Ok(Vec::new());
        };
        let selection = &store
            .views()
            .get(view)
            .ok_or(EditorError::NotFound)?
            .selection;
        let marks = options
            .overview_colors
            .and_then(|colors| side.find.scroll_decorations(colors));
        Ok(side
            .find
            .decorations(selection, self.appearance)
            .into_iter()
            .chain(marks)
            .collect())
    }

    pub(super) fn key(
        &mut self,
        view: ViewId,
        ui: &Ui,
        event: &Event,
        next: &mut usize,
        composing: bool,
    ) -> bool {
        let Some(side) = self.sides.iter_mut().find(|side| side.view == view) else {
            return false;
        };
        let index = event_index(ui.ctx(), event, next);
        let command = match (self.keymap)(ui, event, index, composing) {
            FindKey::Handled => return true,
            FindKey::Run(command) => Some(command),
            FindKey::Unhandled if composing => None,
            FindKey::Unhandled => editor_find_widget::editor_shortcut(
                event,
                ui.ctx().os().is_mac(),
                side.find.visible,
            ),
        };
        let Some(command) = command else {
            return false;
        };
        if !command.requires_write() || !side.is_read_only {
            side.shortcuts.push(command);
            ui.ctx().request_repaint();
        }
        true
    }

    pub(super) fn finish(
        self,
        store: &mut EditorStore,
        outputs: [Option<(ViewId, &EditorOutput)>; 2],
    ) -> Result<(), EditorError> {
        for side in self.sides {
            let SideFind {
                find,
                view,
                rules,
                painted,
                shortcuts,
                ..
            } = side;
            settled(editor_find_widget::apply(
                find,
                self.history,
                store,
                view,
                self.compiler,
                rules,
                painted.clicks,
            ))?;
            for command in shortcuts {
                settled(find.execute(command, store, view, self.compiler, rules))?;
            }
            let output = outputs
                .iter()
                .flatten()
                .find_map(|(owner, output)| (*owner == view).then_some(output));
            if let Some(output) = output {
                find.observe_selection(store, view, &output.geometry)?;
            }
        }
        Ok(())
    }
}
