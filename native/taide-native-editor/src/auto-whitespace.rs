use std::ops::Range;

use ropey::{Rope, RopeSlice};

use crate::document::Edit;
use crate::editing::rope_line_content_range;
use crate::store::Transaction;
use crate::view::SelectionSet;

const LINE_BREAKS: [char; 2] = ['\n', '\r'];

/// The lines that hold nothing but indentation the editor inserted by itself at `revision`
/// (monaco `TextModel._trimAutoWhitespaceLines`).
pub(crate) struct AutoWhitespace {
    revision: u64,
    lines: Vec<usize>,
}

/// What a transaction also removes from the lines of [`AutoWhitespace`], in the offsets it would
/// produce without those removals.
#[derive(Default)]
pub struct AutoWhitespaceTrims(Vec<Range<usize>>);

impl AutoWhitespaceTrims {
    /// Where `offset`, computed from the transaction's own edits, really ends up.
    pub fn shifted(&self, offset: usize) -> usize {
        let removed = self
            .0
            .iter()
            .map(|range| offset.clamp(range.start, range.end) - range.start)
            .sum::<usize>();
        offset - removed
    }
}

struct TouchedLines<'a> {
    first: usize,
    last: usize,
    edit: &'a Edit,
}

impl TouchedLines<'_> {
    fn inserts_beside(&self, content: &Range<usize>) -> bool {
        let Edit { bytes, text } = self.edit;
        bytes.is_empty()
            && (bytes.start == content.end && text.starts_with(LINE_BREAKS)
                || bytes.start == content.start && text.ends_with(LINE_BREAKS))
    }
}

fn touching<'a, 'b>(
    touched: &'a [TouchedLines<'b>],
    first: usize,
    last: usize,
) -> impl Iterator<Item = &'a TouchedLines<'b>> {
    let start = touched.partition_point(|lines| lines.last < first);
    touched[start..]
        .iter()
        .take_while(move |lines| lines.first <= last)
}

pub(crate) fn is_blank(mut characters: impl Iterator<Item = char>) -> bool {
    characters.all(|character| matches!(character, ' ' | '\t'))
}

fn line_content(rope: &Rope, line: usize) -> RopeSlice<'_> {
    rope.byte_slice(rope_line_content_range(rope, line))
}

impl AutoWhitespace {
    /// Finds the lines the next edit may empty. `inserted` holds the start of every edit whose
    /// whitespace the editor chose (monaco `isAutoWhitespaceEdit`).
    pub(crate) fn recorded(
        (before, after): (&Rope, &Rope),
        revision: u64,
        edits: &[Edit],
        inserted: &[usize],
    ) -> Option<Self> {
        let mut inserted = inserted.to_vec();
        inserted.sort_unstable();
        let mut edits = edits.iter().collect::<Vec<_>>();
        edits.sort_by_key(|edit| edit.bytes.start);
        let mut lines = Vec::new();
        let mut added_before = 0;
        let mut removed_before = 0;
        for edit in edits {
            let first = before.byte_to_line(edit.bytes.start);
            let removed = before.byte_to_line(edit.bytes.end) - first;
            let added = Rope::from_str(&edit.text).len_lines() - 1;
            if edit.bytes.is_empty() && inserted.binary_search(&edit.bytes.start).is_ok() {
                let line = first + added_before - removed_before;
                let split = line_content(before, first);
                lines.extend((line..=line + added).filter(|candidate| {
                    let content = line_content(after, *candidate);
                    let was_already_there =
                        *candidate == line && (content == split || !is_blank(split.chars()));
                    content.len_bytes() > 0 && is_blank(content.chars()) && !was_already_there
                }));
            }
            added_before += added;
            removed_before += removed;
        }
        lines.sort_unstable();
        lines.dedup();
        (!lines.is_empty()).then_some(Self { revision, lines })
    }

    /// Adds the removal of every recorded line that `transaction` leaves alone, when the edit is
    /// next to all the cursors in `selections` (`textModel.js` 988-1053).
    pub(crate) fn trim(
        &self,
        rope: &Rope,
        selections: Option<&SelectionSet>,
        transaction: &mut Transaction,
    ) -> AutoWhitespaceTrims {
        let is_applicable = self.revision == transaction.revision
            && !transaction.edits.is_empty()
            && transaction.edits.iter().all(|Edit { bytes, .. }| {
                bytes.start <= bytes.end && bytes.end <= rope.len_bytes()
            });
        if !is_applicable {
            return AutoWhitespaceTrims::default();
        }
        let mut touched = transaction
            .edits
            .iter()
            .map(|edit| TouchedLines {
                first: rope.byte_to_line(edit.bytes.start),
                last: rope.byte_to_line(edit.bytes.end),
                edit,
            })
            .collect::<Vec<_>>();
        touched.sort_by_key(|lines| lines.edit.bytes.start);
        let is_near_cursors = selections.is_none_or(|set| {
            set.selections.iter().all(|selection| {
                let first = rope.byte_to_line(selection.anchor.min(selection.head));
                let last = rope.byte_to_line(selection.anchor.max(selection.head));
                touching(&touched, first, last).next().is_some()
            })
        });
        if !is_near_cursors {
            return AutoWhitespaceTrims::default();
        }
        let mut earlier = touched.iter().peekable();
        let mut inserted = 0;
        let mut removed = 0;
        let mut trims = Vec::new();
        let mut edits = Vec::new();
        for line in &self.lines {
            let content = rope_line_content_range(rope, *line);
            if !touching(&touched, *line, *line).all(|lines| lines.inserts_beside(&content)) {
                continue;
            }
            while let Some(lines) = earlier.next_if(|lines| lines.edit.bytes.end <= content.start) {
                inserted += lines.edit.text.len();
                removed += lines.edit.bytes.len();
            }
            let start = content.start + inserted - removed;
            trims.push(start..start + content.len());
            edits.push(Edit {
                bytes: content,
                text: String::new(),
            });
        }
        let trims = AutoWhitespaceTrims(trims);
        transaction.edits.extend(edits);
        if let Some(selections) = &mut transaction.selection_after {
            for selection in &mut selections.selections {
                selection.anchor = trims.shifted(selection.anchor);
                selection.head = trims.shifted(selection.head);
            }
        }
        trims
    }
}
