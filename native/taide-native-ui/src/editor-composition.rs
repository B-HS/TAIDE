use taide_native_editor::display_map::ComposedText;
use taide_native_editor::document::{DocumentSnapshot, EditorError};
use taide_native_editor::editing::composed_ranges;
use taide_native_editor::view::{Composition, Selection, SelectionSet};

/// What every selection shows while `composition` runs over the primary one, sorted by position.
pub(crate) fn texts(
    document: &DocumentSnapshot,
    selections: &SelectionSet,
    composition: Option<&Composition>,
) -> Result<Vec<ComposedText>, EditorError> {
    let Some(composition) = composition else {
        return Ok(Vec::new());
    };
    let mut ranges = composed_ranges(document, selections, &composition.replace)?;
    ranges.sort_by_key(|range| range.start);
    let mut shown_until = 0;
    ranges.retain(|range| {
        let is_apart = range.start >= shown_until;
        if is_apart {
            shown_until = range.end;
        }
        is_apart
    });
    ranges.dedup();
    Ok(ranges
        .into_iter()
        .map(|replace| ComposedText {
            replace,
            text: composition.preedit.clone(),
        })
        .collect())
}

/// The carets behind the composed text, in the order of `selections`.
pub(crate) fn carets(
    document: &DocumentSnapshot,
    selections: &SelectionSet,
    composition: &Composition,
) -> Result<SelectionSet, EditorError> {
    Ok(SelectionSet {
        primary: selections.primary,
        selections: composed_ranges(document, selections, &composition.replace)?
            .into_iter()
            .map(|range| Selection {
                anchor: range.start,
                head: range.start,
            })
            .collect(),
    })
}
