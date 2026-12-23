use taide_native_editor::decoration::{
    Decoration, DecorationKind, DecorationLayer, OverviewLane, Stickiness,
};
use taide_native_editor::document::{DocumentSnapshot, EditorError};
use taide_native_editor::editing::line_content_range;
use taide_native_editor::store::EditorStore;
use taide_native_editor::view::{ScrollPosition, ViewId};
use taide_native_ui::command_palette_query::LineTarget;

const PREVIEW_Z_ORDER: u8 = 0;
const RULER_COLOR: [u8; 4] = [0, 122, 204, 153];

/// What the go to line palette asks of the editor behind it.
pub(crate) enum LineRequest {
    Show(Option<LineTarget>),
    Accept,
    Cancel,
}

/// The line the go to line command shows while its number is typed, as monaco
/// `editorNavigationQuickAccess.js` does: the editor scrolls to it without moving the cursor and goes
/// back when the palette closes without going there.
pub(crate) struct LinePreview {
    view: ViewId,
    scroll: ScrollPosition,
    target: Option<LineTarget>,
}

/// The byte `target` names in `document`, on its last line when it has fewer.
pub(crate) fn target_byte(
    document: &DocumentSnapshot,
    target: LineTarget,
) -> Result<usize, EditorError> {
    let last = document.rope.len_lines().saturating_sub(1);
    let line = (target.line as usize).saturating_sub(1).min(last);
    let position = taide_native_editor::lsp::Position::new(
        u32::try_from(line).unwrap_or(u32::MAX),
        (target.column as u32).saturating_sub(1),
    );
    taide_native_editor::lsp::position_to_byte(document, position)
}

impl LinePreview {
    pub(crate) fn begin(store: &EditorStore, view: ViewId) -> Option<Self> {
        Some(Self {
            view,
            scroll: store.views().get(view)?.scroll.clone(),
            target: None,
        })
    }

    pub(crate) fn update(
        &mut self,
        store: &mut EditorStore,
        target: Option<LineTarget>,
    ) -> Result<(), EditorError> {
        if self.target == target {
            return Ok(());
        }
        self.target = target;
        let Some((target, view)) = target.zip(store.views().get(self.view)) else {
            return Ok(());
        };
        let document = store.documents().snapshot(view.document)?;
        let byte = target_byte(&document, target)?;
        store.request_centered_reveal(self.view, byte..byte)
    }

    pub(crate) fn cancel(self, store: &mut EditorStore) -> Result<(), EditorError> {
        let Some(view) = store.views().get(self.view).cloned() else {
            return Ok(());
        };
        store.take_selection_reveal(self.view)?;
        store.set_view_state(self.view, view.selection, self.scroll, view.folds)
    }

    /// The band over the shown line and its mark in the overview ruler (monaco `rangeHighlight` and
    /// `editorOverviewRuler.rangeHighlightForeground`).
    pub(crate) fn decoration(
        &self,
        store: &EditorStore,
        view: ViewId,
        color: [u8; 4],
    ) -> Option<DecorationLayer> {
        let target = self.target.filter(|_| view == self.view)?;
        let document = store
            .documents()
            .snapshot(store.views().get(view)?.document)
            .ok()?;
        let byte = target_byte(&document, target).ok()?;
        let bytes = line_content_range(&document, document.rope.byte_to_line(byte));
        let decorations = [
            DecorationKind::LineBackground(color),
            DecorationKind::Overview {
                lane: OverviewLane::Full,
                color: RULER_COLOR,
                minimap: None,
            },
        ]
        .map(|kind| Decoration {
            bytes: bytes.clone(),
            kind,
            stickiness: Stickiness::default(),
        });
        Some(DecorationLayer::new(
            document.revision,
            PREVIEW_Z_ORDER,
            decorations.to_vec(),
        ))
    }
}
