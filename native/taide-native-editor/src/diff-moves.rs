use std::collections::{HashMap, HashSet};

use crate::diff_refine::{
    self, LineRange, RangeMapping, SequenceDiff, Slice, TextPosition, TextRange, myers, trim_js,
};

const SIMPLE_MOVE_MIN_LINES: i64 = 3;
const SIMPLE_MOVE_MIN_SIMILARITY: f64 = 0.90;
const HASH_WINDOW_LINES: i64 = 3;
const UNCHANGED_MOVE_MIN_LINES: i64 = 3;
const SIMILAR_LINE_MAX_LENGTH: usize = 300;
const SIMILAR_LINE_MIN_RATIO: f64 = 0.6;
const SIMILAR_LINE_MIN_CHARACTERS: usize = 10;
const JOIN_MAX_DISTANCE: i64 = 2;
const MOVE_MIN_TEXT_LENGTH: usize = 15;
const MOVE_MIN_LINE_LENGTH: usize = 2;
const MOVE_MIN_LONG_LINES: usize = 2;
const MOVE_MIN_CHANGES: usize = 2;
const SPACE: u16 = 0x20;
const TAB: u16 = 0x09;
const LINE_FEED: u16 = 0x0a;

/// A changed line run on both sides (monaco `LineRangeMapping`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LineMapping {
    pub original: LineRange,
    pub modified: LineRange,
}

/// A changed line run with its character changes (monaco `DetailedLineRangeMapping`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LineChange {
    pub original: LineRange,
    pub modified: LineRange,
    pub inner: Vec<RangeMapping>,
}

/// A block of lines moved between the sides with the changes inside it (monaco `MovedText`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MovedText {
    pub original: LineRange,
    pub modified: LineRange,
    pub changes: Vec<LineChange>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Span {
    start: i64,
    end: i64,
}

impl Span {
    fn new(start: i64, end: i64) -> Self {
        Self { start, end }
    }

    fn of(range: LineRange) -> Self {
        Self::new(i64::from(range.start), i64::from(range.end_exclusive))
    }

    fn line_range(self) -> LineRange {
        LineRange {
            start: u32::try_from(self.start).unwrap_or_default(),
            end_exclusive: u32::try_from(self.end).unwrap_or_default(),
        }
    }

    fn len(self) -> i64 {
        self.end - self.start
    }

    fn is_empty(self) -> bool {
        self.start == self.end
    }

    fn delta(self, offset: i64) -> Self {
        Self::new(self.start + offset, self.end + offset)
    }

    fn join(self, other: Self) -> Self {
        Self::new(self.start.min(other.start), self.end.max(other.end))
    }

    fn intersect(self, other: Self) -> Option<Self> {
        let start = self.start.max(other.start);
        let end = self.end.min(other.end);
        (start <= end).then_some(Self::new(start, end))
    }

    fn intersects_or_touches(self, other: Self) -> bool {
        self.start <= other.end && other.start <= self.end
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Mapping {
    original: Span,
    modified: Span,
}

impl Mapping {
    fn of(mapping: &LineMapping) -> Self {
        Self {
            original: Span::of(mapping.original),
            modified: Span::of(mapping.modified),
        }
    }

    fn join(self, other: Self) -> Self {
        Self {
            original: self.original.join(other.original),
            modified: self.modified.join(other.modified),
        }
    }
}

/// monaco `findLastIdxMonotonous`: the last index in `start..end` whose item passes, or
/// `start - 1` when none does.
fn find_last_index<T>(
    items: &[T],
    predicate: impl Fn(&T) -> bool,
    start: usize,
    end: usize,
) -> isize {
    let (mut low, mut high) = (start, end);
    while low < high {
        let middle = (low + high) / 2;
        if predicate(&items[middle]) {
            low = middle + 1;
        } else {
            high = middle;
        }
    }
    low as isize - 1
}

fn find_last<T>(items: &[T], predicate: impl Fn(&T) -> bool) -> Option<usize> {
    usize::try_from(find_last_index(items, predicate, 0, items.len())).ok()
}

/// monaco `MonotonousArray`: every query searches from just after the previous answer.
struct Monotonous<'a, T> {
    items: &'a [T],
    next: usize,
}

impl<'a, T> Monotonous<'a, T> {
    fn new(items: &'a [T]) -> Self {
        Self { items, next: 0 }
    }

    fn find_last(&mut self, predicate: impl Fn(&T) -> bool) -> Option<usize> {
        let index = find_last_index(self.items, predicate, self.next, self.items.len());
        self.next = (index + 1) as usize;
        usize::try_from(index).ok()
    }
}

/// monaco `LineRangeSet`: sorted ranges that neither touch nor overlap.
#[derive(Debug, Clone, Default)]
struct SpanSet {
    ranges: Vec<Span>,
}

impl SpanSet {
    fn join_bounds(&self, range: Span) -> (usize, usize) {
        let start = self.ranges.partition_point(|item| item.end < range.start);
        let end = (find_last_index(
            &self.ranges,
            |item| item.start <= range.end,
            0,
            self.ranges.len(),
        ) + 1) as usize;
        (start, end)
    }

    fn add(&mut self, range: Span) {
        if range.len() == 0 {
            return;
        }
        let (start, end) = self.join_bounds(range);
        if start == end {
            self.ranges.insert(start, range);
        } else if start + 1 == end {
            self.ranges[start] = self.ranges[start].join(range);
        } else {
            let joined = self.ranges[start].join(self.ranges[end - 1]).join(range);
            self.ranges.splice(start..end, [joined]);
        }
    }

    fn contains(&self, line: i64) -> bool {
        find_last(&self.ranges, |item| item.start <= line)
            .is_some_and(|index| self.ranges[index].end > line)
    }

    fn subtract_from(&self, range: Span) -> Self {
        let (start, end) = self.join_bounds(range);
        if start == end {
            return Self {
                ranges: vec![range],
            };
        }
        let mut ranges = Vec::new();
        let mut line = range.start;
        for item in &self.ranges[start..end] {
            if item.start > line {
                ranges.push(Span::new(line, item.start));
            }
            line = item.end;
        }
        if line < range.end {
            ranges.push(Span::new(line, range.end));
        }
        Self { ranges }
    }

    fn intersection(&self, other: &Self) -> Self {
        let mut ranges = Vec::new();
        let (mut left, mut right) = (0, 0);
        while left < self.ranges.len() && right < other.ranges.len() {
            let (a, b) = (self.ranges[left], other.ranges[right]);
            if let Some(shared) = a.intersect(b)
                && !shared.is_empty()
            {
                ranges.push(shared);
            }
            if a.end < b.end {
                left += 1;
            } else {
                right += 1;
            }
        }
        Self { ranges }
    }

    fn with_delta(&self, offset: i64) -> Self {
        Self {
            ranges: self
                .ranges
                .iter()
                .map(|range| range.delta(offset))
                .collect(),
        }
    }
}

fn units(line: &str) -> Vec<u16> {
    line.encode_utf16().collect()
}

/// monaco `LineRangeFragment`: a character histogram of a line range, a newline per line.
struct Fragment {
    range: Span,
    histogram: HashMap<u16, i64>,
    total: i64,
}

impl Fragment {
    fn new(range: Span, lines: &[&str]) -> Self {
        let mut histogram = HashMap::new();
        let mut total = 0;
        for index in range.start - 1..range.end - 1 {
            let line = usize::try_from(index)
                .ok()
                .and_then(|index| lines.get(index))
                .copied()
                .unwrap_or_default();
            for unit in line.encode_utf16() {
                total += 1;
                *histogram.entry(unit).or_insert(0) += 1;
            }
            total += 1;
            *histogram.entry(LINE_FEED).or_insert(0) += 1;
        }
        Self {
            range,
            histogram,
            total,
        }
    }

    fn similarity(&self, other: &Self) -> f64 {
        let keys = self
            .histogram
            .keys()
            .chain(other.histogram.keys())
            .collect::<HashSet<_>>();
        let differences = keys
            .into_iter()
            .map(|key| {
                (self.histogram.get(key).copied().unwrap_or_default()
                    - other.histogram.get(key).copied().unwrap_or_default())
                .abs()
            })
            .sum::<i64>();
        1.0 - (differences as f64 / (self.total + other.total) as f64)
    }
}

fn simple_moves(
    changes: &[Mapping],
    original_lines: &[&str],
    modified_lines: &[&str],
    is_valid: &mut dyn FnMut() -> bool,
) -> (Vec<Mapping>, HashSet<usize>) {
    let mut moves = Vec::new();
    let mut excluded = HashSet::new();
    let deletions = changes
        .iter()
        .enumerate()
        .filter(|(_, change)| {
            change.modified.is_empty() && change.original.len() >= SIMPLE_MOVE_MIN_LINES
        })
        .map(|(index, change)| (index, Fragment::new(change.original, original_lines)))
        .collect::<Vec<_>>();
    let mut insertions = changes
        .iter()
        .enumerate()
        .filter(|(_, change)| {
            change.original.is_empty() && change.modified.len() >= SIMPLE_MOVE_MIN_LINES
        })
        .map(|(index, change)| Some((index, Fragment::new(change.modified, modified_lines))))
        .collect::<Vec<_>>();
    for (deletion_index, deletion) in deletions {
        let mut highest = -1.0;
        let mut best = None;
        for (slot, insertion) in insertions.iter().enumerate() {
            let Some((_, insertion)) = insertion else {
                continue;
            };
            let similarity = deletion.similarity(insertion);
            if similarity > highest {
                highest = similarity;
                best = Some(slot);
            }
        }
        if highest > SIMPLE_MOVE_MIN_SIMILARITY
            && let Some((insertion_index, insertion)) =
                best.and_then(|slot| insertions[slot].take())
        {
            moves.push(Mapping {
                original: deletion.range,
                modified: insertion.range,
            });
            excluded.insert(deletion_index);
            excluded.insert(insertion_index);
        }
        if !is_valid() {
            return (moves, excluded);
        }
    }
    (moves, excluded)
}

fn is_space(unit: Option<&u16>) -> bool {
    matches!(unit, Some(&SPACE) | Some(&TAB))
}

/// monaco `areLinesSimilar`, including its count of the longer line over the first line's length.
fn are_lines_similar(line1: &str, line2: &str, is_valid: &mut dyn FnMut() -> bool) -> bool {
    let (units1, units2) = (units(line1), units(line2));
    if trim_js(&units1) == trim_js(&units2) {
        return true;
    }
    if units1.len() > SIMILAR_LINE_MAX_LENGTH && units2.len() > SIMILAR_LINE_MAX_LENGTH {
        return false;
    }
    let whole = |line: &str, length: usize| {
        Slice::new(
            &[line],
            TextRange {
                start: TextPosition { line: 1, column: 1 },
                end: TextPosition {
                    line: 1,
                    column: length as u32,
                },
            },
            false,
        )
    };
    let (diffs, _) = myers(
        &whole(line1, units1.len()).elements,
        &whole(line2, units2.len()).elements,
        is_valid,
    );
    let common = SequenceDiff::invert(&diffs, units1.len() as isize)
        .iter()
        .flat_map(|diff| diff.seq1.start..diff.seq1.end)
        .filter(|index| {
            !is_space(
                usize::try_from(*index)
                    .ok()
                    .and_then(|index| units1.get(index)),
            )
        })
        .count();
    let longer = if units1.len() > units2.len() {
        &units1
    } else {
        &units2
    };
    let longer_count = (0..units1.len())
        .filter(|index| !is_space(longer.get(*index)))
        .count();
    (common as f64 / longer_count as f64) > SIMILAR_LINE_MIN_RATIO
        && longer_count > SIMILAR_LINE_MIN_CHARACTERS
}

fn line_at<'a>(lines: &[&'a str], line: i64) -> Option<&'a str> {
    usize::try_from(line - 1)
        .ok()
        .and_then(|index| lines.get(index))
        .copied()
}

struct Sides<'a> {
    original: &'a [&'a str],
    modified: &'a [&'a str],
}

fn extends(
    sides: &Sides<'_>,
    sets: [&SpanSet; 2],
    (original_line, modified_line): (i64, i64),
    is_valid: &mut dyn FnMut() -> bool,
) -> bool {
    if original_line > sides.original.len() as i64 || modified_line > sides.modified.len() as i64 {
        return false;
    }
    if sets[1].contains(modified_line) || sets[0].contains(original_line) {
        return false;
    }
    let (Some(original), Some(modified)) = (
        line_at(sides.original, original_line),
        line_at(sides.modified, modified_line),
    ) else {
        return false;
    };
    are_lines_similar(original, modified, is_valid)
}

fn window_key(hashes: &[u32], line: i64) -> [Option<u32>; 3] {
    [0, 1, 2].map(|offset| {
        usize::try_from(line - 1 + offset)
            .ok()
            .and_then(|index| hashes.get(index))
            .copied()
    })
}

fn unchanged_moves(
    mut changes: Vec<Mapping>,
    hashes: [&[u32]; 2],
    sides: &Sides<'_>,
    is_valid: &mut dyn FnMut() -> bool,
) -> Vec<Mapping> {
    let mut moves = Vec::new();
    let mut windows = HashMap::<[Option<u32>; 3], Vec<Span>>::new();
    for change in &changes {
        for line in change.original.start..change.original.end - (HASH_WINDOW_LINES - 1) {
            windows
                .entry(window_key(hashes[0], line))
                .or_default()
                .push(Span::new(line, line + HASH_WINDOW_LINES));
        }
    }
    let mut possible = Vec::<Mapping>::new();
    changes.sort_by_key(|change| change.modified.start);
    for change in &changes {
        let mut last = Vec::<usize>::new();
        for line in change.modified.start..change.modified.end - (HASH_WINDOW_LINES - 1) {
            let current = Span::new(line, line + HASH_WINDOW_LINES);
            let mut next = Vec::new();
            for range in windows
                .get(&window_key(hashes[1], line))
                .map(Vec::as_slice)
                .unwrap_or_default()
            {
                let extended = last.iter().copied().find(|index| {
                    let mapping = possible[*index];
                    mapping.original.end + 1 == range.end && mapping.modified.end + 1 == current.end
                });
                if let Some(index) = extended {
                    let mapping = &mut possible[index];
                    mapping.original = Span::new(mapping.original.start, range.end);
                    mapping.modified = Span::new(mapping.modified.start, current.end);
                    next.push(index);
                    continue;
                }
                possible.push(Mapping {
                    modified: current,
                    original: *range,
                });
                next.push(possible.len() - 1);
            }
            last = next;
        }
        if !is_valid() {
            return Vec::new();
        }
    }
    possible.sort_by(|a, b| b.modified.len().cmp(&a.modified.len()));
    let mut modified_set = SpanSet::default();
    let mut original_set = SpanSet::default();
    for mapping in &possible {
        let offset = mapping.modified.start - mapping.original.start;
        let sections = modified_set.subtract_from(mapping.modified);
        let translated = original_set
            .subtract_from(mapping.original)
            .with_delta(offset);
        for section in sections.intersection(&translated).ranges {
            if section.len() < UNCHANGED_MOVE_MIN_LINES {
                continue;
            }
            let original = section.delta(-offset);
            moves.push(Mapping {
                original,
                modified: section,
            });
            modified_set.add(section);
            original_set.add(original);
        }
    }
    moves.sort_by_key(|mapping| mapping.original.start);
    let mut monotonous = Monotonous::new(&changes);
    for index in 0..moves.len() {
        let moved = moves[index];
        let first_original =
            monotonous.find_last(|change| change.original.start <= moved.original.start);
        let first_modified = find_last(&changes, |change| {
            change.modified.start <= moved.modified.start
        });
        let last_original =
            monotonous.find_last(|change| change.original.start < moved.original.end);
        let last_modified = find_last(&changes, |change| {
            change.modified.start < moved.modified.end
        });
        let (Some(first_original), Some(first_modified), Some(last_original), Some(last_modified)) =
            (first_original, first_modified, last_original, last_modified)
        else {
            continue;
        };
        let lines_above = (moved.original.start - changes[first_original].original.start)
            .max(moved.modified.start - changes[first_modified].modified.start);
        let lines_below = (changes[last_original].original.end - moved.original.end)
            .max(changes[last_modified].modified.end - moved.modified.end);
        let mut top = 0;
        while top < lines_above
            && moved.original.start - top - 1 >= 1
            && moved.modified.start - top - 1 >= 1
            && extends(
                sides,
                [&original_set, &modified_set],
                (
                    moved.original.start - top - 1,
                    moved.modified.start - top - 1,
                ),
                is_valid,
            )
        {
            top += 1;
        }
        if top > 0 {
            original_set.add(Span::new(moved.original.start - top, moved.original.start));
            modified_set.add(Span::new(moved.modified.start - top, moved.modified.start));
        }
        let mut bottom = 0;
        while bottom < lines_below
            && extends(
                sides,
                [&original_set, &modified_set],
                (moved.original.end + bottom, moved.modified.end + bottom),
                is_valid,
            )
        {
            bottom += 1;
        }
        if bottom > 0 {
            original_set.add(Span::new(moved.original.end, moved.original.end + bottom));
            modified_set.add(Span::new(moved.modified.end, moved.modified.end + bottom));
        }
        if top > 0 || bottom > 0 {
            moves[index] = Mapping {
                original: Span::new(moved.original.start - top, moved.original.end + bottom),
                modified: Span::new(moved.modified.start - top, moved.modified.end + bottom),
            };
        }
    }
    moves
}

fn join_close_moves(mut moves: Vec<Mapping>) -> Vec<Mapping> {
    if moves.is_empty() {
        return moves;
    }
    moves.sort_by_key(|mapping| mapping.original.start);
    let mut result = vec![moves[0]];
    for current in moves.into_iter().skip(1) {
        let Some(last) = result.last_mut() else {
            continue;
        };
        let original_distance = current.original.start - last.original.end;
        let modified_distance = current.modified.start - last.modified.end;
        if original_distance >= 0
            && modified_distance >= 0
            && original_distance + modified_distance <= JOIN_MAX_DISTANCE
        {
            *last = last.join(current);
            continue;
        }
        result.push(current);
    }
    result
}

fn is_long_enough(mapping: &Mapping, original_lines: &[&str]) -> bool {
    let lines = (mapping.original.start..mapping.original.end)
        .filter_map(|line| line_at(original_lines, line))
        .map(|line| trim_js(&units(line)).len())
        .collect::<Vec<_>>();
    let text_length = lines.iter().sum::<usize>() + lines.len().saturating_sub(1);
    text_length >= MOVE_MIN_TEXT_LENGTH
        && lines
            .iter()
            .filter(|length| **length >= MOVE_MIN_LINE_LENGTH)
            .count()
            >= MOVE_MIN_LONG_LINES
}

fn remove_moves_in_same_diff(changes: &[Mapping], moves: Vec<Mapping>) -> Vec<Mapping> {
    let mut monotonous = Monotonous::new(changes);
    moves
        .into_iter()
        .filter(|moved| {
            let original =
                monotonous.find_last(|change| change.original.start < moved.original.end);
            let modified = find_last(changes, |change| change.modified.start < moved.modified.end);
            match (original, modified) {
                (Some(original), Some(modified)) => original != modified,
                _ => true,
            }
        })
        .collect()
}

/// monaco `computeMovedLines`: blocks a diff deleted on one side and inserted on the other,
/// over `changes` (here libgit2 hunks). `is_valid` turns false once the budget is spent.
pub fn moved_lines(
    original_lines: &[&str],
    modified_lines: &[&str],
    changes: &[LineMapping],
    is_valid: &mut dyn FnMut() -> bool,
) -> Vec<LineMapping> {
    let mut hashes = HashMap::<Vec<u16>, u32>::new();
    let mut hash = |line: &&str| {
        let next = hashes.len() as u32;
        *hashes.entry(trim_js(&units(line)).to_vec()).or_insert(next)
    };
    let original_hashes = original_lines.iter().map(&mut hash).collect::<Vec<_>>();
    let modified_hashes = modified_lines.iter().map(&mut hash).collect::<Vec<_>>();
    let changes = changes.iter().map(Mapping::of).collect::<Vec<_>>();
    let (mut moves, excluded) = simple_moves(&changes, original_lines, modified_lines, is_valid);
    if !is_valid() {
        return Vec::new();
    }
    let remaining = changes
        .iter()
        .enumerate()
        .filter(|(index, _)| !excluded.contains(index))
        .map(|(_, change)| *change)
        .collect::<Vec<_>>();
    moves.extend(unchanged_moves(
        remaining,
        [&original_hashes, &modified_hashes],
        &Sides {
            original: original_lines,
            modified: modified_lines,
        },
        is_valid,
    ));
    let moves = join_close_moves(moves)
        .into_iter()
        .filter(|mapping| is_long_enough(mapping, original_lines))
        .collect();
    remove_moves_in_same_diff(&changes, moves)
        .into_iter()
        .map(|mapping| LineMapping {
            original: mapping.original.line_range(),
            modified: mapping.modified.line_range(),
        })
        .collect()
}

fn utf16_length(lines: &[&str], line: u32) -> i64 {
    (line as usize)
        .checked_sub(1)
        .and_then(|index| lines.get(index))
        .map_or(0, |line| line.encode_utf16().count() as i64)
}

/// monaco `getLineRangeMapping`: the lines a character change touches, without a line it only
/// reaches at column 1 or only leaves at its end.
fn changed_lines(
    mapping: &RangeMapping,
    original_lines: &[&str],
    modified_lines: &[&str],
) -> (Span, Span) {
    let (original, modified) = (mapping.original, mapping.modified);
    let mut start_delta = 0;
    let mut end_delta = 0;
    if modified.end.column == 1
        && original.end.column == 1
        && original.start.line <= original.end.line
        && modified.start.line <= modified.end.line
    {
        end_delta = -1;
    }
    if i64::from(modified.start.column) - 1 >= utf16_length(modified_lines, modified.start.line)
        && i64::from(original.start.column) - 1 >= utf16_length(original_lines, original.start.line)
        && i64::from(original.start.line) <= i64::from(original.end.line) + end_delta
        && i64::from(modified.start.line) <= i64::from(modified.end.line) + end_delta
    {
        start_delta = 1;
    }
    let span = |range: TextRange| {
        Span::new(
            i64::from(range.start.line) + start_delta,
            i64::from(range.end.line) + 1 + end_delta,
        )
    };
    (span(original), span(modified))
}

/// monaco `lineRangeMappingFromRangeMappings`: character changes grouped into line changes where
/// their lines touch on either side.
fn line_changes(
    mappings: &[RangeMapping],
    original_lines: &[&str],
    modified_lines: &[&str],
) -> Vec<LineChange> {
    let mut groups = Vec::<(Span, Span, Vec<RangeMapping>)>::new();
    let mut last = None::<(Span, Span)>;
    for mapping in mappings {
        let (original, modified) = changed_lines(mapping, original_lines, modified_lines);
        let joins = last.is_some_and(|(last_original, last_modified)| {
            last_original.intersects_or_touches(original)
                || last_modified.intersects_or_touches(modified)
        });
        match groups.last_mut() {
            Some(group) if joins => {
                group.0 = group.0.join(original);
                group.1 = group.1.join(modified);
                group.2.push(*mapping);
            }
            _ => groups.push((original, modified, vec![*mapping])),
        }
        last = Some((original, modified));
    }
    groups
        .into_iter()
        .map(|(original, modified, inner)| LineChange {
            original: original.line_range(),
            modified: modified.line_range(),
            inner,
        })
        .collect()
}

/// monaco `DefaultLinesDiffComputer.computeMoves` with the `computeDiff` shortcuts that skip it:
/// the moved blocks over `changes`, each refined into its own line and character changes. Fewer
/// than two changes skip the search, as every block found inside a single change is a move within
/// the same diff that monaco drops.
pub fn moved_texts(
    original_lines: &[&str],
    modified_lines: &[&str],
    changes: &[LineMapping],
    consider_whitespace_changes: bool,
    is_valid: &mut dyn FnMut() -> bool,
) -> Vec<MovedText> {
    let is_single_empty = |lines: &[&str]| lines.len() == 1 && lines[0].is_empty();
    if changes.len() < MOVE_MIN_CHANGES
        || (original_lines.len() <= 1 && original_lines == modified_lines)
        || is_single_empty(original_lines)
        || is_single_empty(modified_lines)
    {
        return Vec::new();
    }
    moved_lines(original_lines, modified_lines, changes, is_valid)
        .into_iter()
        .map(|moved| {
            let refined = diff_refine::refine(
                original_lines,
                modified_lines,
                (moved.original, moved.modified),
                consider_whitespace_changes,
                is_valid,
            );
            MovedText {
                original: moved.original,
                modified: moved.modified,
                changes: line_changes(&refined.mappings, original_lines, modified_lines),
            }
        })
        .collect()
}
