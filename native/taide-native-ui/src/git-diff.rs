use std::collections::{HashMap, HashSet};

use crate::diff_view::Colors;
use crate::editor_surface::{
    CursorBlinking, CursorStyle, EditorAppearance, EditorDisplayOptions, EditorPresentation,
    NativeEditor, RenderWhitespace,
};
use egui::{Color32, Event, FontFamily, FontId, Key, Ui};
use taide_model::error::AppResult;
use taide_model::git::StatusRow;
use taide_model::ids::TabId;
use taide_model::theme::{ResolvedTheme, ThemeType};
use taide_native_editor::document::{DocumentId, DocumentKey, EditorError, VirtualSide};
use taide_native_editor::indent::{IndentConfiguration, IndentOptions};
use taide_native_editor::store::EditorStore;

const DIAGONAL_FILL_DARK: Color32 = Color32::from_rgba_unmultiplied_const(0xcc, 0xcc, 0xcc, 0x33);
const DIAGONAL_FILL_LIGHT: Color32 = Color32::from_rgba_unmultiplied_const(0x22, 0x22, 0x22, 0x33);
const UNCHANGED_CODE_DARK: Color32 = Color32::from_rgba_unmultiplied_const(0x74, 0x74, 0x74, 0x29);
const UNCHANGED_CODE_LIGHT: Color32 = Color32::from_rgba_unmultiplied_const(0xb8, 0xb8, 0xb8, 0x29);
const UNCHANGED_REGION_SHADOW_DARK: Color32 = Color32::from_rgb(0x00, 0x00, 0x00);
const UNCHANGED_REGION_SHADOW_LIGHT: Color32 =
    Color32::from_rgba_unmultiplied_const(0x73, 0x73, 0x73, 0xbf);
const DISABLED_FOREGROUND_DARK: Color32 =
    Color32::from_rgba_unmultiplied_const(0xcc, 0xcc, 0xcc, 0x80);
const DISABLED_FOREGROUND_LIGHT: Color32 =
    Color32::from_rgba_unmultiplied_const(0x61, 0x61, 0x61, 0x80);
const OVERVIEW_BACKGROUND_DARK: Color32 = Color32::from_rgba_unmultiplied_const(255, 255, 255, 3);
const OVERVIEW_BACKGROUND_LIGHT: Color32 = Color32::from_rgba_unmultiplied_const(0, 0, 0, 8);
const OVERVIEW_ALPHA_FACTOR: u8 = 2;
const FONT_SIZE: f32 = 12.0;
const LINE_HEIGHT: f32 = 18.0;
const TAB_SIZE: u32 = 4;
pub const FAILED_TEXT_SIZE: f32 = 14.0;
pub const ORIGINAL_WINDOW: &str = "taide-diff-original";
pub const MODIFIED_WINDOW: &str = "taide-diff-modified";
/// The indentation of a model Monaco creates itself: guessed from its text, four spaces otherwise.
pub const INDENTATION: IndentConfiguration = IndentConfiguration {
    defaults: IndentOptions {
        tab_size: TAB_SIZE,
        insert_spaces: true,
    },
    detect_indentation: true,
};

/// The editor of a diff surface in the colors of the file editor's `appearance`. The original
/// creates its diff editors without font or display options (`diff-view.tsx`,
/// `claude-diff-pane.tsx`), so they keep Monaco's defaults and never follow the editor settings.
pub fn editor(ui: &Ui, appearance: &EditorAppearance) -> NativeEditor {
    NativeEditor {
        appearance: EditorAppearance {
            font: FontId::new(FONT_SIZE, crate::font_families::diff(ui)),
            line_height: LINE_HEIGHT,
            line_numbers: true,
            indent: " ".repeat(TAB_SIZE as usize),
            ..appearance.clone()
        },
    }
}

/// Monaco's default display options, which every diff surface keeps like its font ([`editor`]).
pub fn presentation() -> EditorPresentation {
    EditorPresentation {
        options: EditorDisplayOptions {
            render_whitespace: RenderWhitespace::Selection,
            cursor_style: CursorStyle::Line,
            cursor_blinking: CursorBlinking::Blink,
            scroll_beyond_last_line: true,
            bracket_pair_colorization: true,
            sticky_scroll: true,
            bold_family: Some(FontFamily::Name(
                crate::font_families::DIFF_BOLD_FAMILY.into(),
            )),
            ..Default::default()
        },
    }
}

/// Theme colors of the diff tab surface (`diff-pane.tsx`, monaco diff colors from `theme.ts`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Appearance {
    pub colors: Colors,
    pub background: Color32,
    pub error: Color32,
}

impl Appearance {
    pub fn new(theme: &ResolvedTheme) -> AppResult<Self> {
        let color = |key| crate::presentation::color(theme, key);
        let overview = |key| {
            let [red, green, blue, alpha] = color(key)?.to_srgba_unmultiplied();
            AppResult::Ok(Color32::from_rgba_unmultiplied(
                red,
                green,
                blue,
                alpha.saturating_mul(OVERVIEW_ALPHA_FACTOR),
            ))
        };
        Ok(Self {
            colors: Colors {
                inserted_line: color("diff.insertedLineBackground")?,
                removed_line: color("diff.removedLineBackground")?,
                diagonal_fill: match theme.theme_type {
                    ThemeType::Dark => DIAGONAL_FILL_DARK,
                    ThemeType::Light => DIAGONAL_FILL_LIGHT,
                },
                border: color("diff.border")?,
                stage: color("git.staged")?,
                foreground: color("editor.foreground")?,
                unchanged_code: match theme.theme_type {
                    ThemeType::Dark => UNCHANGED_CODE_DARK,
                    ThemeType::Light => UNCHANGED_CODE_LIGHT,
                },
                unchanged_region: color("appSidebar.background")?,
                unchanged_region_foreground: color("app.foreground")?,
                inserted_text: color("diff.insertedBackground")?,
                removed_text: color("diff.removedBackground")?,
                gutter_separator: color("menu.separator")?,
                toolbar_hover: color("list.hoverBackground")?,
                focus_border: color("app.focusBorder")?,
                unchanged_region_shadow: match theme.theme_type {
                    ThemeType::Dark => UNCHANGED_REGION_SHADOW_DARK,
                    ThemeType::Light => UNCHANGED_REGION_SHADOW_LIGHT,
                },
                disabled_foreground: match theme.theme_type {
                    ThemeType::Dark => DISABLED_FOREGROUND_DARK,
                    ThemeType::Light => DISABLED_FOREGROUND_LIGHT,
                },
                toggled_background: color("button.primaryBackground")?,
                inserted_overview: overview("diff.insertedBackground")?,
                removed_overview: overview("diff.removedBackground")?,
                overview_background: match theme.theme_type {
                    ThemeType::Dark => OVERVIEW_BACKGROUND_DARK,
                    ThemeType::Light => OVERVIEW_BACKGROUND_LIGHT,
                },
                viewport: color("scrollbar.thumb")?,
                viewport_hover: color("scrollbar.thumbHover")?,
                editor_shadow: color("app.shadow")?,
                message: crate::editor_code_actions::colors(theme)?.into(),
            },
            background: color("editor.background")?,
            error: color("statusIndicator.error")?,
        })
    }
}

/// `diff-stageability.ts` `isDiffHunkStageable`: no file compare, and the path is not a conflict
/// row under either of its path forms.
pub fn is_stageable(compare_with: Option<&str>, path: &str, rows: &[StatusRow]) -> bool {
    compare_with.is_none()
        && !rows
            .iter()
            .any(|row| (row.abs_path == path || row.path == path) && row.is_conflicted)
}

/// Consumes Alt + the physical Backslash key (`event.code === 'Backslash'`).
pub fn take_side_by_side_toggle(ui: &Ui) -> bool {
    ui.input_mut(|input| {
        let before = input.events.len();
        input.events.retain(|event| {
            !matches!(
                event,
                Event::Key {
                    key,
                    physical_key,
                    pressed: true,
                    modifiers,
                    ..
                } if modifiers.alt && physical_key.unwrap_or(*key) == Key::Backslash
            )
        });
        input.events.len() != before
    })
}

/// Per-tab render mode (`renderSideBySide`, true when the pane mounts) and which diff tabs drew in
/// the last frame; a tab that stops drawing loses its mode and its documents, like the unmounted
/// pane.
#[derive(Default)]
pub struct Tabs {
    side_by_side: HashMap<TabId, bool>,
    shown: HashSet<TabId>,
}

impl Tabs {
    pub fn is_side_by_side(&self, tab: &TabId) -> bool {
        self.side_by_side.get(tab).copied().unwrap_or(true)
    }

    pub fn shown(&mut self, tab: TabId) {
        self.side_by_side.entry(tab.clone()).or_insert(true);
        self.shown.insert(tab);
    }

    pub fn toggle(&mut self, tab: &TabId) {
        if let Some(side_by_side) = self.side_by_side.get_mut(tab) {
            *side_by_side = !*side_by_side;
        }
    }

    /// Ends a frame: forgets tabs that did not draw and returns the ones that did.
    pub fn finish_frame(&mut self) -> HashSet<TabId> {
        let shown = std::mem::take(&mut self.shown);
        self.side_by_side.retain(|tab, _| shown.contains(tab));
        shown
    }
}

/// Detaches and releases every diff document whose tab did not draw.
pub fn release_hidden(store: &mut EditorStore, shown: &HashSet<TabId>) -> Result<(), EditorError> {
    let hidden = store
        .documents()
        .snapshots()
        .filter_map(|snapshot| match &snapshot.key {
            DocumentKey::Virtual(key) if !shown.contains(&key.owner) => Some(snapshot.id),
            _ => None,
        })
        .collect::<Vec<DocumentId>>();
    for document in hidden {
        let views = store
            .views()
            .for_document(document)
            .map(|view| view.id)
            .collect::<Vec<_>>();
        for view in views {
            store.detach_view(view)?;
        }
        store.release_document(document)?;
    }
    Ok(())
}

pub fn window(side: VirtualSide) -> &'static str {
    match side {
        VirtualSide::Original => ORIGINAL_WINDOW,
        VirtualSide::Modified => MODIFIED_WINDOW,
    }
}

#[cfg(test)]
#[path = "git-diff-tests.rs"]
mod tests;
