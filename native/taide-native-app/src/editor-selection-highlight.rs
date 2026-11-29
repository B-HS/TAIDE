use std::cmp::Ordering;
use std::collections::HashMap;
use std::ops::Range;
use std::time::Duration;

use taide_native_editor::decoration::{
    Decoration, DecorationKind, DecorationLayer, InlineStyle, OverviewLane, Stickiness,
};
use taide_native_editor::document::{DocumentId, DocumentSnapshot};
use taide_native_editor::find::{FindOptions, FindQuery};
use taide_native_editor::store::EditorStore;
use taide_native_editor::view::{Selection, SelectionSet, ViewId};

const MAX_SEARCH_TEXT_UTF16_LENGTH: usize = 200;
const MATCH_LIMIT: usize = 999;
const SEARCH_TIMEOUT: Duration = Duration::from_secs(1);
const BACKGROUND_OPACITY: f32 = 0.5;

pub(crate) struct Find<'a> {
    pub search: &'a str,
    pub options: &'a FindOptions,
    pub visible: bool,
    pub focused: bool,
}

#[derive(Clone, PartialEq)]
struct Key {
    document: DocumentId,
    revision: u64,
    selection: SelectionSet,
    word_session: Option<String>,
    search: String,
    options: FindOptions,
    visible: bool,
    focused: bool,
}

struct Search {
    text: String,
    match_case: bool,
    whole_word: bool,
}

#[derive(Default)]
pub(crate) struct State {
    entries: HashMap<ViewId, (Key, Vec<Range<usize>>)>,
}

fn bytes(selection: &Selection) -> Range<usize> {
    selection.anchor.min(selection.head)..selection.anchor.max(selection.head)
}

fn fold_case(text: String, match_case: bool) -> String {
    if match_case {
        text
    } else {
        text.to_lowercase()
    }
}

fn search(
    snapshot: &DocumentSnapshot,
    selection: &SelectionSet,
    word_session: Option<&str>,
    find: &Find<'_>,
) -> Option<Search> {
    let primary = bytes(&selection.selections[selection.primary]);
    if snapshot.rope.byte_to_line(primary.start) != snapshot.rope.byte_to_line(primary.end) {
        return None;
    }
    let word_session = word_session.filter(|_| !find.focused);
    let text = |range: Range<usize>| snapshot.rope.byte_slice(range).to_string();
    if word_session.is_none() && selection.selections.len() > 1 {
        let match_case = find.options.match_case;
        let primary_text = fold_case(text(primary.clone()), match_case);
        let same_text = selection
            .selections
            .iter()
            .enumerate()
            .filter(|(index, _)| *index != selection.primary)
            .all(|(_, other)| {
                let other = bytes(other);
                !other.is_empty() && fold_case(text(other), match_case) == primary_text
            });
        if !same_text {
            return None;
        }
    }
    let search = match word_session {
        Some(session) => Search {
            text: session.to_owned(),
            match_case: true,
            whole_word: true,
        },
        None if find.focused && find.visible && !find.search.is_empty() => Search {
            text: find.search.to_owned(),
            match_case: find.options.match_case,
            whole_word: find.options.whole_word,
        },
        None if primary.is_empty() => return None,
        None => Search {
            text: text(primary).replace("\r\n", "\n"),
            match_case: find.options.match_case,
            whole_word: find.options.whole_word,
        },
    };
    if search
        .text
        .chars()
        .all(|character| matches!(character, ' ' | '\t'))
        || search.text.encode_utf16().count() > MAX_SEARCH_TEXT_UTF16_LENGTH
    {
        return None;
    }
    let match_case = find.options.match_case;
    if find.visible
        && !find.options.is_regex
        && search.match_case == match_case
        && search.whole_word == find.options.whole_word
        && fold_case(find.search.to_owned(), match_case)
            == fold_case(search.text.clone(), match_case)
    {
        return None;
    }
    Some(search)
}

fn occurrences(
    snapshot: &DocumentSnapshot,
    selection: &SelectionSet,
    search: Search,
) -> Vec<Range<usize>> {
    let Ok(query) = FindQuery::new(
        &search.text,
        FindOptions {
            match_case: search.match_case,
            whole_word: search.whole_word,
            ..Default::default()
        },
        &taide_native_syntax::MonacoFindPatternCompiler,
    ) else {
        return Vec::new();
    };
    let Ok(found) = query.find_matches(&snapshot.rope, &[], MATCH_LIMIT, Some(SEARCH_TIMEOUT))
    else {
        return Vec::new();
    };
    if found.timed_out {
        return Vec::new();
    }
    let mut selections = selection.selections.iter().map(bytes).collect::<Vec<_>>();
    selections.sort_by_key(|range| (range.start, range.end));
    let mut kept = Vec::new();
    let mut next = 0;
    let mut matches = found
        .matches
        .into_iter()
        .map(|found| found.range)
        .peekable();
    while let Some(range) = matches.peek().cloned() {
        let Some(selected) = selections.get(next) else {
            kept.push(range);
            matches.next();
            continue;
        };
        match (range.start, range.end).cmp(&(selected.start, selected.end)) {
            Ordering::Less => {
                if selected.is_empty() || range.end <= selected.start || selected.end <= range.start
                {
                    kept.push(range);
                }
                matches.next();
            }
            Ordering::Greater => next += 1,
            Ordering::Equal => {
                matches.next();
                next += 1;
            }
        }
    }
    kept
}

impl State {
    pub(crate) fn display(
        &mut self,
        store: &EditorStore,
        view: ViewId,
        find: Find<'_>,
        has_semantic_highlights: bool,
        colors: crate::editor_highlights::Colors,
    ) -> Option<DecorationLayer> {
        self.entries
            .retain(|candidate, _| store.views().get(*candidate).is_some());
        let state = store.views().get(view)?;
        let snapshot = store.documents().snapshot(state.document).ok()?;
        let key = Key {
            document: snapshot.id,
            revision: snapshot.revision,
            selection: state.selection.clone(),
            word_session: state
                .word_match_session(snapshot.revision)
                .map(str::to_owned),
            search: find.search.to_owned(),
            options: find.options.clone(),
            visible: find.visible,
            focused: find.focused,
        };
        if self
            .entries
            .get(&view)
            .is_none_or(|(cached, _)| cached != &key)
        {
            let ranges = crate::editor_highlights::is_highlight_model(&snapshot)
                .then(|| {
                    search(
                        &snapshot,
                        &state.selection,
                        key.word_session.as_deref(),
                        &find,
                    )
                })
                .flatten()
                .map(|search| occurrences(&snapshot, &state.selection, search))
                .unwrap_or_default();
            self.entries.insert(view, (key, ranges));
        }
        let (_, ranges) = self.entries.get(&view)?;
        if ranges.is_empty() {
            return None;
        }
        let [red, green, blue, alpha] = colors.selection.to_srgba_unmultiplied();
        let background = [
            red,
            green,
            blue,
            (f32::from(alpha) * BACKGROUND_OPACITY).round() as u8,
        ];
        let items = ranges
            .iter()
            .flat_map(|bytes| {
                let overview = (!has_semantic_highlights).then(|| Decoration {
                    bytes: bytes.clone(),
                    kind: DecorationKind::Overview {
                        lane: OverviewLane::Center,
                        color: colors.selection_overview.to_srgba_unmultiplied(),
                        minimap: Some(colors.minimap.to_srgba_unmultiplied()),
                    },
                    stickiness: Stickiness::NeverGrowsWhenTypingAtEdges,
                });
                std::iter::once(Decoration {
                    bytes: bytes.clone(),
                    kind: DecorationKind::Inline(InlineStyle {
                        background: Some(background),
                        ..Default::default()
                    }),
                    stickiness: Stickiness::NeverGrowsWhenTypingAtEdges,
                })
                .chain(overview)
            })
            .collect();
        Some(DecorationLayer::new(snapshot.revision, 0, items))
    }

    #[cfg(test)]
    pub(crate) fn ranges(&self, view: ViewId) -> Option<&[Range<usize>]> {
        self.entries.get(&view).map(|(_, ranges)| ranges.as_slice())
    }
}

#[cfg(test)]
#[path = "editor-selection-highlight-tests.rs"]
mod tests;
