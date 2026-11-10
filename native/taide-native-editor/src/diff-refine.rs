use std::collections::VecDeque;
use std::rc::Rc;

const DYNAMIC_PROGRAMMING_LIMIT: usize = 500;
const DIAGONAL: u8 = 3;
const HORIZONTAL: u8 = 1;
const VERTICAL: u8 = 2;
const SHIFT_LIMIT: isize = 100;
const SHORT_MATCH_GAP: isize = 2;
const WORD_EQUAL_NUMERATOR: isize = 2;
const WORD_EQUAL_DENOMINATOR: isize = 3;
const JOIN_REPEAT_LIMIT: usize = 10;
const LONG_DIFF_MAX_UNCHANGED_LINES: u32 = 5;
const LONG_DIFF_MAX_UNCHANGED_LENGTH: isize = 500;
const LONG_DIFF_MAX_UNCHANGED_TEXT: usize = 20;
const LONG_DIFF_LINE_WEIGHT: f64 = 40.0;
const LONG_DIFF_CAP: f64 = 130.0;
const LONG_DIFF_EXPONENT: f64 = 1.5;
const LONG_DIFF_THRESHOLD_FACTOR: f64 = 1.3;
const SHORT_AFFIX_MAX_TRIMMED: usize = 3;
const SHORT_AFFIX_MIN_DIFF_LENGTH: isize = 100;
const LINE_FEED: u16 = 0x0a;
const CARRIAGE_RETURN: u16 = 0x0d;
const SPACE: u16 = 0x20;
const TAB: u16 = 0x09;
const COMMA: u16 = 0x2c;
const SEMICOLON: u16 = 0x3b;
const LINE_START_SCORE: i32 = 150;
const CATEGORY_CHANGE_SCORE: i32 = 10;
const LOWER_TO_UPPER_SCORE: i32 = 1;
const WORD_SCORE: i32 = 0;
const END_SCORE: i32 = 10;
const OTHER_SCORE: i32 = 2;
const SEPARATOR_SCORE: i32 = 30;
const SPACE_SCORE: i32 = 3;
const LINE_BREAK_SCORE: i32 = 10;
const JS_WHITESPACE: [u16; 10] = [
    0x09, 0x0a, 0x0b, 0x0c, 0x0d, 0x20, 0xa0, 0x1680, 0x2028, 0x2029,
];
const JS_WHITESPACE_MORE: [u16; 4] = [0x202f, 0x205f, 0x3000, 0xfeff];
const JS_WHITESPACE_RANGE: std::ops::RangeInclusive<u16> = 0x2000..=0x200a;

/// 1-based line range with an exclusive end (monaco `LineRange`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LineRange {
    pub start: u32,
    pub end_exclusive: u32,
}

impl LineRange {
    /// One side of a libgit2 hunk header: a side with no lines names the line it follows.
    pub fn from_hunk_side(start: u32, lines: u32) -> Self {
        if lines == 0 {
            Self {
                start: start + 1,
                end_exclusive: start + 1,
            }
        } else {
            Self {
                start,
                end_exclusive: start + lines,
            }
        }
    }

    pub fn is_empty(&self) -> bool {
        self.start == self.end_exclusive
    }
}

/// 1-based line and 1-based UTF-16 column (monaco `Position`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct TextPosition {
    pub line: u32,
    pub column: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TextRange {
    pub start: TextPosition,
    pub end: TextPosition,
}

impl TextRange {
    pub fn is_empty(&self) -> bool {
        self.start == self.end
    }
}

/// A changed character range on both sides (monaco `RangeMapping`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RangeMapping {
    pub original: TextRange,
    pub modified: TextRange,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Refined {
    pub mappings: Vec<RangeMapping>,
    pub hit_timeout: bool,
}

/// Splits text into lines like a monaco text model (`\r\n`, `\r` or `\n`); the result always
/// holds at least one line.
pub fn split_lines(text: &str) -> Vec<&str> {
    let mut lines = Vec::new();
    let bytes = text.as_bytes();
    let mut start = 0;
    let mut index = 0;
    while index < bytes.len() {
        match bytes[index] {
            b'\n' => {
                lines.push(&text[start..index]);
                start = index + 1;
            }
            b'\r' => {
                lines.push(&text[start..index]);
                if bytes.get(index + 1) == Some(&b'\n') {
                    index += 1;
                }
                start = index + 1;
            }
            _ => {}
        }
        index += 1;
    }
    lines.push(&text[start..]);
    lines
}

/// Character level changes inside one changed line run (monaco
/// `DefaultLinesDiffComputer.refineDiff` without sub-word extension, as the diff editor runs it).
/// `is_valid` turns false once the computation budget is spent, like monaco `ITimeout.isValid`.
pub fn refine(
    original_lines: &[&str],
    modified_lines: &[&str],
    (original, modified): (LineRange, LineRange),
    consider_whitespace_changes: bool,
    is_valid: &mut dyn FnMut() -> bool,
) -> Refined {
    let Some((original_range, modified_range)) =
        whole_lines(original_lines, modified_lines, original, modified)
    else {
        return Refined {
            mappings: Vec::new(),
            hit_timeout: false,
        };
    };
    let slice1 = Slice::new(original_lines, original_range, consider_whitespace_changes);
    let slice2 = Slice::new(modified_lines, modified_range, consider_whitespace_changes);
    let (diffs, hit_timeout) =
        if slice1.elements.len() + slice2.elements.len() < DYNAMIC_PROGRAMMING_LIMIT {
            dynamic_programming(&slice1.elements, &slice2.elements, is_valid)
        } else {
            myers(&slice1.elements, &slice2.elements, is_valid)
        };
    let diffs = optimize_sequence_diffs(&slice1, &slice2, diffs);
    let diffs = extend_diffs_to_entire_word(&slice1, &slice2, diffs);
    let diffs = remove_short_matches(diffs);
    let diffs = remove_very_short_matching_text_between_long_diffs(&slice1, &slice2, diffs);
    Refined {
        mappings: diffs
            .iter()
            .map(|diff| RangeMapping {
                original: slice1.translate_range(diff.seq1),
                modified: slice2.translate_range(diff.seq2),
            })
            .collect(),
        hit_timeout,
    }
}

fn utf16_length(line: &str) -> u32 {
    line.encode_utf16().count() as u32
}

fn normalize(position: TextPosition, lines: &[&str]) -> TextPosition {
    if position.line < 1 {
        return TextPosition { line: 1, column: 1 };
    }
    if position.line as usize > lines.len() {
        let last = lines.last().copied().unwrap_or("");
        return TextPosition {
            line: lines.len() as u32,
            column: utf16_length(last) + 1,
        };
    }
    let length = utf16_length(lines[position.line as usize - 1]);
    if position.column > length + 1 {
        return TextPosition {
            line: position.line,
            column: length + 1,
        };
    }
    position
}

fn line_end(line: u32, lines: &[&str]) -> TextPosition {
    normalize(
        TextPosition {
            line,
            column: u32::MAX,
        },
        lines,
    )
}

fn whole_lines(
    original_lines: &[&str],
    modified_lines: &[&str],
    original: LineRange,
    modified: LineRange,
) -> Option<(TextRange, TextRange)> {
    let is_valid_line = |line: u32, lines: &[&str]| line >= 1 && line as usize <= lines.len();
    let at = |line: u32, column: u32| TextPosition { line, column };
    if is_valid_line(original.end_exclusive, original_lines)
        && is_valid_line(modified.end_exclusive, modified_lines)
    {
        return Some((
            TextRange {
                start: at(original.start, 1),
                end: at(original.end_exclusive, 1),
            },
            TextRange {
                start: at(modified.start, 1),
                end: at(modified.end_exclusive, 1),
            },
        ));
    }
    let last_original = line_end(original.end_exclusive.saturating_sub(1), original_lines);
    let last_modified = line_end(modified.end_exclusive.saturating_sub(1), modified_lines);
    if !original.is_empty() && !modified.is_empty() {
        return Some((
            TextRange {
                start: at(original.start, 1),
                end: last_original,
            },
            TextRange {
                start: at(modified.start, 1),
                end: last_modified,
            },
        ));
    }
    if original.start > 1 && modified.start > 1 {
        return Some((
            TextRange {
                start: line_end(original.start - 1, original_lines),
                end: last_original,
            },
            TextRange {
                start: line_end(modified.start - 1, modified_lines),
                end: last_modified,
            },
        ));
    }
    None
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct OffsetRange {
    pub(crate) start: isize,
    pub(crate) end: isize,
}

impl OffsetRange {
    fn new(start: isize, end: isize) -> Self {
        Self { start, end }
    }

    fn is_empty(self) -> bool {
        self.start == self.end
    }

    fn len(self) -> isize {
        self.end - self.start
    }

    fn delta(self, offset: isize) -> Self {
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

    fn intersects(self, other: Self) -> bool {
        self.start.max(other.start) < self.end.min(other.end)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct OffsetPair {
    offset1: isize,
    offset2: isize,
}

impl OffsetPair {
    const ZERO: Self = Self {
        offset1: 0,
        offset2: 0,
    };
    const MAX: Self = Self {
        offset1: isize::MAX,
        offset2: isize::MAX,
    };

    fn delta(self, offset: isize) -> Self {
        Self {
            offset1: self.offset1 + offset,
            offset2: self.offset2 + offset,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct SequenceDiff {
    pub(crate) seq1: OffsetRange,
    seq2: OffsetRange,
}

impl SequenceDiff {
    fn new(seq1: OffsetRange, seq2: OffsetRange) -> Self {
        Self { seq1, seq2 }
    }

    fn from_offset_pairs(start: OffsetPair, end: OffsetPair) -> Self {
        Self::new(
            OffsetRange::new(start.offset1, end.offset1),
            OffsetRange::new(start.offset2, end.offset2),
        )
    }

    fn swap(self) -> Self {
        Self::new(self.seq2, self.seq1)
    }

    fn join(self, other: Self) -> Self {
        Self::new(self.seq1.join(other.seq1), self.seq2.join(other.seq2))
    }

    fn delta(self, offset: isize) -> Self {
        Self::new(self.seq1.delta(offset), self.seq2.delta(offset))
    }

    fn delta_start(self, offset: isize) -> Self {
        Self::new(
            OffsetRange::new(self.seq1.start + offset, self.seq1.end),
            OffsetRange::new(self.seq2.start + offset, self.seq2.end),
        )
    }

    fn delta_end(self, offset: isize) -> Self {
        Self::new(
            OffsetRange::new(self.seq1.start, self.seq1.end + offset),
            OffsetRange::new(self.seq2.start, self.seq2.end + offset),
        )
    }

    fn intersect(self, other: Self) -> Option<Self> {
        Some(Self::new(
            self.seq1.intersect(other.seq1)?,
            self.seq2.intersect(other.seq2)?,
        ))
    }

    fn starts(self) -> OffsetPair {
        OffsetPair {
            offset1: self.seq1.start,
            offset2: self.seq2.start,
        }
    }

    fn end_exclusives(self) -> OffsetPair {
        OffsetPair {
            offset1: self.seq1.end,
            offset2: self.seq2.end,
        }
    }

    pub(crate) fn invert(diffs: &[Self], length1: isize) -> Vec<Self> {
        (0..=diffs.len())
            .map(|index| {
                let before = index.checked_sub(1).map(|index| diffs[index]);
                let after = diffs.get(index);
                Self::from_offset_pairs(
                    before.map_or(OffsetPair::ZERO, Self::end_exclusives),
                    after.map_or_else(
                        || OffsetPair {
                            offset1: length1,
                            offset2: before.map_or(0, |diff| diff.seq2.end - diff.seq1.end)
                                + length1,
                        },
                        |diff| diff.starts(),
                    ),
                )
            })
            .collect()
    }
}

fn is_js_whitespace(unit: u16) -> bool {
    JS_WHITESPACE.contains(&unit)
        || JS_WHITESPACE_MORE.contains(&unit)
        || JS_WHITESPACE_RANGE.contains(&unit)
}

pub(crate) fn trim_js(units: &[u16]) -> &[u16] {
    let start = units
        .iter()
        .position(|unit| !is_js_whitespace(*unit))
        .unwrap_or(units.len());
    let end = units
        .iter()
        .rposition(|unit| !is_js_whitespace(*unit))
        .map_or(start, |index| index + 1);
    &units[start..end.max(start)]
}

fn is_word_char(unit: u16) -> bool {
    u8::try_from(unit).is_ok_and(|byte| byte.is_ascii_alphanumeric())
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Category {
    WordLower,
    WordUpper,
    WordNumber,
    End,
    Other,
    Separator,
    Space,
    LineBreakCr,
    LineBreakLf,
}

impl Category {
    fn of(unit: Option<u16>) -> Self {
        let Some(unit) = unit else {
            return Self::Other;
        };
        match unit {
            LINE_FEED => Self::LineBreakLf,
            CARRIAGE_RETURN => Self::LineBreakCr,
            SPACE | TAB => Self::Space,
            unit if (b'a' as u16..=b'z' as u16).contains(&unit) => Self::WordLower,
            unit if (b'A' as u16..=b'Z' as u16).contains(&unit) => Self::WordUpper,
            unit if (b'0' as u16..=b'9' as u16).contains(&unit) => Self::WordNumber,
            COMMA | SEMICOLON => Self::Separator,
            _ => Self::Other,
        }
    }

    fn score(self) -> i32 {
        match self {
            Self::WordLower | Self::WordUpper | Self::WordNumber => WORD_SCORE,
            Self::End => END_SCORE,
            Self::Other => OTHER_SCORE,
            Self::Separator => SEPARATOR_SCORE,
            Self::Space => SPACE_SCORE,
            Self::LineBreakCr | Self::LineBreakLf => LINE_BREAK_SCORE,
        }
    }
}

pub(crate) struct Slice {
    pub(crate) elements: Vec<u16>,
    first_element_offsets: Vec<isize>,
    line_start_offsets: Vec<isize>,
    trimmed_whitespace: Vec<isize>,
    start_line: u32,
}

impl Slice {
    pub(crate) fn new(lines: &[&str], range: TextRange, consider_whitespace_changes: bool) -> Self {
        let mut slice = Self {
            elements: Vec::new(),
            first_element_offsets: vec![0],
            line_start_offsets: Vec::new(),
            trimmed_whitespace: Vec::new(),
            start_line: range.start.line,
        };
        for line_number in range.start.line..=range.end.line {
            let units = (line_number as usize)
                .checked_sub(1)
                .and_then(|index| lines.get(index))
                .map_or_else(Vec::new, |line| line.encode_utf16().collect::<Vec<_>>());
            let line_start_offset = if line_number == range.start.line && range.start.column > 1 {
                range.start.column as isize - 1
            } else {
                0
            };
            let mut line = &units[(line_start_offset as usize).min(units.len())..];
            slice.line_start_offsets.push(line_start_offset);
            let mut trimmed = 0;
            if !consider_whitespace_changes {
                let leading = line
                    .iter()
                    .position(|unit| !is_js_whitespace(*unit))
                    .unwrap_or(line.len());
                trimmed = leading as isize;
                line = trim_js(&line[leading..]);
            }
            slice.trimmed_whitespace.push(trimmed);
            let length = if line_number == range.end.line {
                (range.end.column as isize - 1 - line_start_offset - trimmed)
                    .min(line.len() as isize)
            } else {
                line.len() as isize
            };
            slice
                .elements
                .extend_from_slice(&line[..length.max(0) as usize]);
            if line_number < range.end.line {
                slice.elements.push(LINE_FEED);
                slice
                    .first_element_offsets
                    .push(slice.elements.len() as isize);
            }
        }
        slice
    }

    fn len(&self) -> isize {
        self.elements.len() as isize
    }

    fn get(&self, offset: isize) -> Option<u16> {
        usize::try_from(offset)
            .ok()
            .and_then(|offset| self.elements.get(offset).copied())
    }

    fn text(&self, range: OffsetRange) -> &[u16] {
        let start = range.start.clamp(0, self.len()) as usize;
        let end = range.end.clamp(0, self.len()) as usize;
        &self.elements[start..end.max(start)]
    }

    fn boundary_score(&self, length: isize) -> i32 {
        let previous = if length > 0 {
            Category::of(self.get(length - 1))
        } else {
            Category::End
        };
        let next = if length < self.len() {
            Category::of(self.get(length))
        } else {
            Category::End
        };
        if previous == Category::LineBreakCr && next == Category::LineBreakLf {
            return 0;
        }
        if previous == Category::LineBreakLf {
            return LINE_START_SCORE;
        }
        let mut score = 0;
        if previous != next {
            score += CATEGORY_CHANGE_SCORE;
            if previous == Category::WordLower && next == Category::WordUpper {
                score += LOWER_TO_UPPER_SCORE;
            }
        }
        score + previous.score() + next.score()
    }

    fn line_index(&self, offset: isize) -> usize {
        self.first_element_offsets
            .partition_point(|start| *start <= offset)
            .saturating_sub(1)
    }

    fn translate_offset(&self, offset: isize, prefers_left: bool) -> TextPosition {
        let index = self.line_index(offset);
        let line_offset = offset - self.first_element_offsets[index];
        let trimmed = if line_offset == 0 && prefers_left {
            0
        } else {
            self.trimmed_whitespace[index]
        };
        TextPosition {
            line: self.start_line + index as u32,
            column: (1 + self.line_start_offsets[index] + line_offset + trimmed) as u32,
        }
    }

    fn translate_range(&self, range: OffsetRange) -> TextRange {
        let start = self.translate_offset(range.start, false);
        let end = self.translate_offset(range.end, true);
        if end < start {
            return TextRange { start: end, end };
        }
        TextRange { start, end }
    }

    fn find_word_containing(&self, offset: isize) -> Option<OffsetRange> {
        if !self.get(offset).is_some_and(is_word_char) {
            return None;
        }
        let mut start = offset;
        while start > 0 && self.get(start - 1).is_some_and(is_word_char) {
            start -= 1;
        }
        let mut end = offset;
        while end < self.len() && self.get(end).is_some_and(is_word_char) {
            end += 1;
        }
        Some(OffsetRange::new(start, end))
    }

    fn count_lines_in(&self, range: OffsetRange) -> u32 {
        self.translate_offset(range.end, false).line
            - self.translate_offset(range.start, false).line
    }

    fn is_strongly_equal(&self, offset1: isize, offset2: isize) -> bool {
        self.get(offset1) == self.get(offset2)
    }

    fn extend_to_full_lines(&self, range: OffsetRange) -> OffsetRange {
        let starts = &self.first_element_offsets;
        let last = starts.partition_point(|start| *start <= range.start);
        let start = last.checked_sub(1).map_or(0, |index| starts[index]);
        let first = starts.partition_point(|start| range.end > *start);
        let end = starts.get(first).copied().unwrap_or(self.len());
        OffsetRange::new(start, end)
    }
}

fn trivial(length1: usize, length2: usize) -> Vec<SequenceDiff> {
    vec![SequenceDiff::new(
        OffsetRange::new(0, length1 as isize),
        OffsetRange::new(0, length2 as isize),
    )]
}

fn dynamic_programming(
    sequence1: &[u16],
    sequence2: &[u16],
    is_valid: &mut dyn FnMut() -> bool,
) -> (Vec<SequenceDiff>, bool) {
    let (length1, length2) = (sequence1.len(), sequence2.len());
    if length1 == 0 || length2 == 0 {
        return (trivial(length1, length2), false);
    }
    let cell = |s1: usize, s2: usize| s1 * length2 + s2;
    let mut lcs = vec![0_i64; length1 * length2];
    let mut directions = vec![0_u8; length1 * length2];
    let mut lengths = vec![0_i64; length1 * length2];
    for s1 in 0..length1 {
        for s2 in 0..length2 {
            if !is_valid() {
                return (trivial(length1, length2), true);
            }
            let horizontal = if s1 == 0 { 0 } else { lcs[cell(s1 - 1, s2)] };
            let vertical = if s2 == 0 { 0 } else { lcs[cell(s1, s2 - 1)] };
            let extended = if sequence1[s1] == sequence2[s2] {
                let mut score = if s1 == 0 || s2 == 0 {
                    0
                } else {
                    lcs[cell(s1 - 1, s2 - 1)]
                };
                if s1 > 0 && s2 > 0 && directions[cell(s1 - 1, s2 - 1)] == DIAGONAL {
                    score += lengths[cell(s1 - 1, s2 - 1)];
                }
                score + 1
            } else {
                -1
            };
            let value = horizontal.max(vertical).max(extended);
            if value == extended {
                let previous = if s1 > 0 && s2 > 0 {
                    lengths[cell(s1 - 1, s2 - 1)]
                } else {
                    0
                };
                lengths[cell(s1, s2)] = previous + 1;
                directions[cell(s1, s2)] = DIAGONAL;
            } else if value == horizontal {
                lengths[cell(s1, s2)] = 0;
                directions[cell(s1, s2)] = HORIZONTAL;
            } else {
                lengths[cell(s1, s2)] = 0;
                directions[cell(s1, s2)] = VERTICAL;
            }
            lcs[cell(s1, s2)] = value;
        }
    }
    let mut result = Vec::new();
    let (mut last1, mut last2) = (length1 as isize, length2 as isize);
    let mut report = |s1: isize, s2: isize, result: &mut Vec<SequenceDiff>| {
        if s1 + 1 != last1 || s2 + 1 != last2 {
            result.push(SequenceDiff::new(
                OffsetRange::new(s1 + 1, last1),
                OffsetRange::new(s2 + 1, last2),
            ));
        }
        last1 = s1;
        last2 = s2;
    };
    let (mut s1, mut s2) = (length1 as isize - 1, length2 as isize - 1);
    while s1 >= 0 && s2 >= 0 {
        match directions[cell(s1 as usize, s2 as usize)] {
            DIAGONAL => {
                report(s1, s2, &mut result);
                s1 -= 1;
                s2 -= 1;
            }
            HORIZONTAL => s1 -= 1,
            _ => s2 -= 1,
        }
    }
    report(-1, -1, &mut result);
    result.reverse();
    (result, false)
}

struct Snake {
    previous: Option<Rc<Snake>>,
    x: isize,
    y: isize,
    length: isize,
}

impl Drop for Snake {
    fn drop(&mut self) {
        let mut next = self.previous.take();
        while let Some(snake) = next {
            match Rc::try_unwrap(snake) {
                Ok(mut owned) => next = owned.previous.take(),
                Err(_) => break,
            }
        }
    }
}

#[derive(Default)]
struct Diagonals<T> {
    positive: Vec<T>,
    negative: Vec<T>,
}

impl<T: Clone + Default> Diagonals<T> {
    fn slot(&self, index: isize) -> (&Vec<T>, usize) {
        if index < 0 {
            (&self.negative, (-index - 1) as usize)
        } else {
            (&self.positive, index as usize)
        }
    }

    fn get(&self, index: isize) -> T {
        let (values, slot) = self.slot(index);
        values.get(slot).cloned().unwrap_or_default()
    }

    fn set(&mut self, index: isize, value: T) {
        let (values, slot) = if index < 0 {
            (&mut self.negative, (-index - 1) as usize)
        } else {
            (&mut self.positive, index as usize)
        };
        if slot >= values.len() {
            values.resize(slot + 1, T::default());
        }
        values[slot] = value;
    }
}

pub(crate) fn myers(
    sequence_x: &[u16],
    sequence_y: &[u16],
    is_valid: &mut dyn FnMut() -> bool,
) -> (Vec<SequenceDiff>, bool) {
    let (length_x, length_y) = (sequence_x.len() as isize, sequence_y.len() as isize);
    if length_x == 0 || length_y == 0 {
        return (trivial(sequence_x.len(), sequence_y.len()), false);
    }
    let after_snake = |mut x: isize, mut y: isize| {
        while x < length_x
            && y < length_y
            && usize::try_from(y)
                .ok()
                .is_some_and(|row| sequence_x[x as usize] == sequence_y[row])
        {
            x += 1;
            y += 1;
        }
        x
    };
    let mut v = Diagonals::<isize>::default();
    let mut paths = Diagonals::<Option<Rc<Snake>>>::default();
    v.set(0, after_snake(0, 0));
    let first = v.get(0);
    paths.set(
        0,
        (first != 0).then(|| {
            Rc::new(Snake {
                previous: None,
                x: 0,
                y: 0,
                length: first,
            })
        }),
    );
    let mut d = 0_isize;
    let mut k;
    'search: loop {
        d += 1;
        if !is_valid() {
            return (trivial(sequence_x.len(), sequence_y.len()), true);
        }
        let parity = d % 2;
        let lower = -d.min(length_y + parity);
        let upper = d.min(length_x + parity);
        k = lower;
        while k <= upper {
            let top = if k == upper { -1 } else { v.get(k + 1) };
            let left = if k == lower { -1 } else { v.get(k - 1) + 1 };
            let x = top.max(left).min(length_x);
            let y = x - k;
            if x > length_x || y > length_y {
                k += 2;
                continue;
            }
            let reached = after_snake(x, y);
            v.set(k, reached);
            let last = if x == top {
                paths.get(k + 1)
            } else {
                paths.get(k - 1)
            };
            paths.set(
                k,
                if reached != x {
                    Some(Rc::new(Snake {
                        previous: last,
                        x,
                        y,
                        length: reached - x,
                    }))
                } else {
                    last
                },
            );
            if v.get(k) == length_x && v.get(k) - k == length_y {
                break 'search;
            }
            k += 2;
        }
    }
    let mut path = paths.get(k);
    let mut result = Vec::new();
    let (mut last1, mut last2) = (length_x, length_y);
    loop {
        let (end_x, end_y) = path.as_ref().map_or((0, 0), |snake| {
            (snake.x + snake.length, snake.y + snake.length)
        });
        if end_x != last1 || end_y != last2 {
            result.push(SequenceDiff::new(
                OffsetRange::new(end_x, last1),
                OffsetRange::new(end_y, last2),
            ));
        }
        let Some(snake) = path else {
            break;
        };
        last1 = snake.x;
        last2 = snake.y;
        path = snake.previous.clone();
    }
    result.reverse();
    (result, false)
}

fn optimize_sequence_diffs(
    sequence1: &Slice,
    sequence2: &Slice,
    diffs: Vec<SequenceDiff>,
) -> Vec<SequenceDiff> {
    let diffs = join_sequence_diffs_by_shifting(sequence1, sequence2, diffs);
    let diffs = join_sequence_diffs_by_shifting(sequence1, sequence2, diffs);
    shift_sequence_diffs(sequence1, sequence2, diffs)
}

fn join_sequence_diffs_by_shifting(
    sequence1: &Slice,
    sequence2: &Slice,
    diffs: Vec<SequenceDiff>,
) -> Vec<SequenceDiff> {
    let Some(first) = diffs.first().copied() else {
        return diffs;
    };
    let mut result = vec![first];
    for current in diffs.iter().skip(1).copied() {
        let previous = *result.last().unwrap_or(&first);
        let mut current = current;
        if current.seq1.is_empty() || current.seq2.is_empty() {
            let length = current.seq1.start - previous.seq1.end;
            let mut d = 1;
            while d <= length {
                if sequence1.get(current.seq1.start - d) != sequence1.get(current.seq1.end - d)
                    || sequence2.get(current.seq2.start - d) != sequence2.get(current.seq2.end - d)
                {
                    break;
                }
                d += 1;
            }
            d -= 1;
            if d == length {
                let last = result.len() - 1;
                result[last] = SequenceDiff::new(
                    OffsetRange::new(previous.seq1.start, current.seq1.end - length),
                    OffsetRange::new(previous.seq2.start, current.seq2.end - length),
                );
                continue;
            }
            current = current.delta(-d);
        }
        result.push(current);
    }
    let mut joined = Vec::with_capacity(result.len());
    for index in 0..result.len().saturating_sub(1) {
        let next = result[index + 1];
        let mut current = result[index];
        if current.seq1.is_empty() || current.seq2.is_empty() {
            let length = next.seq1.start - current.seq1.end;
            let mut d = 0;
            while d < length {
                if !sequence1.is_strongly_equal(current.seq1.start + d, current.seq1.end + d)
                    || !sequence2.is_strongly_equal(current.seq2.start + d, current.seq2.end + d)
                {
                    break;
                }
                d += 1;
            }
            if d == length {
                result[index + 1] = SequenceDiff::new(
                    OffsetRange::new(current.seq1.start + length, next.seq1.end),
                    OffsetRange::new(current.seq2.start + length, next.seq2.end),
                );
                continue;
            }
            if d > 0 {
                current = current.delta(d);
            }
        }
        joined.push(current);
    }
    if let Some(last) = result.last() {
        joined.push(*last);
    }
    joined
}

fn shift_sequence_diffs(
    sequence1: &Slice,
    sequence2: &Slice,
    mut diffs: Vec<SequenceDiff>,
) -> Vec<SequenceDiff> {
    for index in 0..diffs.len() {
        let previous = index.checked_sub(1).map(|index| diffs[index]);
        let diff = diffs[index];
        let next = diffs.get(index + 1).copied();
        let valid1 = OffsetRange::new(
            previous.map_or(0, |previous| previous.seq1.end + 1),
            next.map_or(sequence1.len(), |next| next.seq1.start - 1),
        );
        let valid2 = OffsetRange::new(
            previous.map_or(0, |previous| previous.seq2.end + 1),
            next.map_or(sequence2.len(), |next| next.seq2.start - 1),
        );
        if diff.seq1.is_empty() {
            diffs[index] = shift_to_better_position(diff, sequence1, sequence2, valid1, valid2);
        } else if diff.seq2.is_empty() {
            diffs[index] =
                shift_to_better_position(diff.swap(), sequence2, sequence1, valid2, valid1).swap();
        }
    }
    diffs
}

fn shift_to_better_position(
    diff: SequenceDiff,
    sequence1: &Slice,
    sequence2: &Slice,
    valid1: OffsetRange,
    valid2: OffsetRange,
) -> SequenceDiff {
    let mut before = 1;
    while diff.seq1.start - before >= valid1.start
        && diff.seq2.start - before >= valid2.start
        && sequence2.is_strongly_equal(diff.seq2.start - before, diff.seq2.end - before)
        && before < SHIFT_LIMIT
    {
        before += 1;
    }
    before -= 1;
    let mut after = 0;
    while diff.seq1.start + after < valid1.end
        && diff.seq2.end + after < valid2.end
        && sequence2.is_strongly_equal(diff.seq2.start + after, diff.seq2.end + after)
        && after < SHIFT_LIMIT
    {
        after += 1;
    }
    if before == 0 && after == 0 {
        return diff;
    }
    let mut best_delta = 0;
    let mut best_score = -1;
    for delta in -before..=after {
        let score = sequence1.boundary_score(diff.seq1.start + delta)
            + sequence2.boundary_score(diff.seq2.start + delta)
            + sequence2.boundary_score(diff.seq2.end + delta);
        if score > best_score {
            best_score = score;
            best_delta = delta;
        }
    }
    diff.delta(best_delta)
}

fn remove_short_matches(diffs: Vec<SequenceDiff>) -> Vec<SequenceDiff> {
    let mut result: Vec<SequenceDiff> = Vec::with_capacity(diffs.len());
    for diff in diffs {
        match result.last_mut() {
            Some(last)
                if diff.seq1.start - last.seq1.end <= SHORT_MATCH_GAP
                    || diff.seq2.start - last.seq2.end <= SHORT_MATCH_GAP =>
            {
                *last = last.join(diff);
            }
            _ => result.push(diff),
        }
    }
    result
}

fn extend_diffs_to_entire_word(
    sequence1: &Slice,
    sequence2: &Slice,
    diffs: Vec<SequenceDiff>,
) -> Vec<SequenceDiff> {
    let mut equal_mappings: VecDeque<SequenceDiff> =
        SequenceDiff::invert(&diffs, sequence1.len()).into();
    let mut additional = Vec::new();
    let mut last_point = OffsetPair::ZERO;
    let mut scan_word = |pair: OffsetPair,
                         equal_mapping: SequenceDiff,
                         equal_mappings: &mut VecDeque<SequenceDiff>| {
        if pair.offset1 < last_point.offset1 || pair.offset2 < last_point.offset2 {
            return;
        }
        let (Some(word1), Some(word2)) = (
            sequence1.find_word_containing(pair.offset1),
            sequence2.find_word_containing(pair.offset2),
        ) else {
            return;
        };
        let mut word = SequenceDiff::new(word1, word2);
        let Some(equal_part) = word.intersect(equal_mapping) else {
            return;
        };
        let mut equal_chars1 = equal_part.seq1.len();
        let mut equal_chars2 = equal_part.seq2.len();
        while let Some(next) = equal_mappings.front().copied() {
            if !(next.seq1.intersects(word.seq1) || next.seq2.intersects(word.seq2)) {
                break;
            }
            let (Some(next_word1), Some(next_word2)) = (
                sequence1.find_word_containing(next.seq1.start),
                sequence2.find_word_containing(next.seq2.start),
            ) else {
                break;
            };
            let next_word = SequenceDiff::new(next_word1, next_word2);
            if let Some(equal_part) = next_word.intersect(next) {
                equal_chars1 += equal_part.seq1.len();
                equal_chars2 += equal_part.seq2.len();
            }
            word = word.join(next_word);
            if word.seq1.end >= next.seq1.end {
                equal_mappings.pop_front();
            } else {
                break;
            }
        }
        if (equal_chars1 + equal_chars2) * WORD_EQUAL_DENOMINATOR
            < (word.seq1.len() + word.seq2.len()) * WORD_EQUAL_NUMERATOR
        {
            additional.push(word);
        }
        last_point = word.end_exclusives();
    };
    while let Some(next) = equal_mappings.pop_front() {
        if next.seq1.is_empty() {
            continue;
        }
        scan_word(next.starts(), next, &mut equal_mappings);
        scan_word(next.end_exclusives().delta(-1), next, &mut equal_mappings);
    }
    merge_sequence_diffs(diffs, additional)
}

fn merge_sequence_diffs(diffs1: Vec<SequenceDiff>, diffs2: Vec<SequenceDiff>) -> Vec<SequenceDiff> {
    let mut first: VecDeque<SequenceDiff> = diffs1.into();
    let mut second: VecDeque<SequenceDiff> = diffs2.into();
    let mut result: Vec<SequenceDiff> = Vec::new();
    loop {
        let take_first = match (first.front(), second.front()) {
            (None, None) => break,
            (Some(diff1), Some(diff2)) => diff1.seq1.start < diff2.seq1.start,
            (Some(_), None) => true,
            (None, Some(_)) => false,
        };
        let next = if take_first {
            first.pop_front()
        } else {
            second.pop_front()
        };
        let Some(next) = next else {
            break;
        };
        match result.last_mut() {
            Some(last) if last.seq1.end >= next.seq1.start => *last = last.join(next),
            _ => result.push(next),
        }
    }
    result
}

fn contains_line_break(units: &[u16]) -> bool {
    units
        .iter()
        .any(|unit| *unit == LINE_FEED || *unit == CARRIAGE_RETURN)
}

fn should_join_long_diffs(
    sequence1: &Slice,
    sequence2: &Slice,
    before: SequenceDiff,
    after: SequenceDiff,
) -> bool {
    let unchanged = OffsetRange::new(before.seq1.end, after.seq1.start);
    if sequence1.count_lines_in(unchanged) > LONG_DIFF_MAX_UNCHANGED_LINES
        || unchanged.len() > LONG_DIFF_MAX_UNCHANGED_LENGTH
    {
        return false;
    }
    let text = trim_js(sequence1.text(unchanged));
    if text.len() > LONG_DIFF_MAX_UNCHANGED_TEXT || contains_line_break(text) {
        return false;
    }
    let weight = |sequence: &Slice, range: OffsetRange| {
        (sequence.count_lines_in(range) as f64 * LONG_DIFF_LINE_WEIGHT + range.len() as f64)
            .min(LONG_DIFF_CAP)
            .powf(LONG_DIFF_EXPONENT)
    };
    let side = |diff: SequenceDiff| {
        (weight(sequence1, diff.seq1) + weight(sequence2, diff.seq2)).powf(LONG_DIFF_EXPONENT)
    };
    side(before) + side(after)
        > LONG_DIFF_CAP
            .powf(LONG_DIFF_EXPONENT)
            .powf(LONG_DIFF_EXPONENT)
            * LONG_DIFF_THRESHOLD_FACTOR
}

fn remove_very_short_matching_text_between_long_diffs(
    sequence1: &Slice,
    sequence2: &Slice,
    diffs: Vec<SequenceDiff>,
) -> Vec<SequenceDiff> {
    if diffs.is_empty() {
        return diffs;
    }
    let mut diffs = diffs;
    let mut counter = 0;
    loop {
        let mut should_repeat = false;
        let mut result = vec![diffs[0]];
        for current in diffs.iter().skip(1).copied() {
            let last = result.len() - 1;
            if should_join_long_diffs(sequence1, sequence2, result[last], current) {
                should_repeat = true;
                result[last] = result[last].join(current);
            } else {
                result.push(current);
            }
        }
        diffs = result;
        let repeats = counter < JOIN_REPEAT_LIMIT && should_repeat;
        counter += 1;
        if !repeats {
            break;
        }
    }
    let mut refined: Vec<SequenceDiff> = Vec::with_capacity(diffs.len());
    for (index, current) in diffs.iter().copied().enumerate() {
        let should_mark_as_changed = |text: &[u16]| {
            !text.is_empty()
                && trim_js(text).len() <= SHORT_AFFIX_MAX_TRIMMED
                && current.seq1.len() + current.seq2.len() > SHORT_AFFIX_MIN_DIFF_LENGTH
        };
        let mut changed = current;
        let full = sequence1.extend_to_full_lines(current.seq1);
        let prefix = sequence1.text(OffsetRange::new(full.start, current.seq1.start));
        if should_mark_as_changed(prefix) {
            changed = changed.delta_start(-(prefix.len() as isize));
        }
        let suffix = sequence1.text(OffsetRange::new(current.seq1.end, full.end));
        if should_mark_as_changed(suffix) {
            changed = changed.delta_end(suffix.len() as isize);
        }
        let previous = index.checked_sub(1).map(|index| diffs[index]);
        let next = diffs.get(index + 1);
        let available = SequenceDiff::from_offset_pairs(
            previous.map_or(OffsetPair::ZERO, SequenceDiff::end_exclusives),
            next.map_or(OffsetPair::MAX, |next| next.starts()),
        );
        let Some(result) = changed.intersect(available) else {
            continue;
        };
        match refined.last_mut() {
            Some(last) if result.starts() == last.end_exclusives() => *last = last.join(result),
            _ => refined.push(result),
        }
    }
    refined
}
