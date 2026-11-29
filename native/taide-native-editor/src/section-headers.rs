use crate::change_journal::ChangesSince;
use crate::decoration::{Stickiness, moved_marker};
use crate::document::DocumentSnapshot;
use crate::json_parser::is_ecma_whitespace;
use crate::language_configuration::LanguageRules;

const CHUNK_SIZE: usize = 100;
const MAX_SECTION_LINES: usize = 5;
const MARK: &str = "MARK:";
const SEPARATOR: char = '-';

/// A minimap section header found like Monaco `findSectionHeaders` with the default options.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SectionHeader {
    pub line: usize,
    pub end_line: usize,
    pub start_byte: usize,
    pub text: String,
    pub has_separator: bool,
    pub should_be_in_comments: bool,
}

struct MarkMatch {
    start: usize,
    end: usize,
    label: std::ops::Range<usize>,
    has_separator: bool,
}

fn header_text(text: &str) -> (String, bool) {
    let text = text.trim_matches(is_ecma_whitespace);
    let has_separator = text.starts_with(SEPARATOR);
    (
        text.trim_start_matches(SEPARATOR)
            .trim_end_matches(SEPARATOR)
            .to_owned(),
        has_separator,
    )
}

fn is_line_terminator(character: char) -> bool {
    matches!(character, '\n' | '\r' | '\u{2028}' | '\u{2029}')
}

fn skip_whitespace(text: &str, from: usize) -> usize {
    text[from..]
        .char_indices()
        .find(|(_, character)| !is_ecma_whitespace(*character))
        .map_or(text.len(), |(offset, _)| from + offset)
}

fn find_mark(text: &str, from: usize) -> Option<MarkMatch> {
    let mut search = from;
    loop {
        let start = search + text[search..].find(MARK)?;
        search = start + MARK.len();
        if text[..start]
            .chars()
            .next_back()
            .is_some_and(|character| character.is_ascii_alphanumeric() || character == '_')
        {
            continue;
        }
        let mut cursor = skip_whitespace(text, search);
        let has_separator = text[cursor..].starts_with(SEPARATOR);
        if has_separator {
            cursor += SEPARATOR.len_utf8();
        }
        let label_start = skip_whitespace(text, cursor);
        let label_end = text[label_start..]
            .char_indices()
            .find(|(_, character)| is_line_terminator(*character))
            .map_or(text.len(), |(offset, _)| label_start + offset);
        return Some(MarkMatch {
            start,
            end: label_end,
            label: label_start..label_end,
            has_separator,
        });
    }
}

fn region_headers(
    snapshot: &DocumentSnapshot,
    lines: &[String],
    rules: &dyn LanguageRules,
) -> Vec<SectionHeader> {
    lines
        .iter()
        .enumerate()
        .filter_map(|(line, content)| {
            let length = rules.region_marker_length(content)?;
            let rest = content.get(length..).filter(|rest| !rest.is_empty())?;
            let (text, has_separator) = header_text(rest);
            (!text.is_empty() || has_separator).then(|| SectionHeader {
                line,
                end_line: line,
                start_byte: snapshot.rope.line_to_byte(line) + length,
                text,
                has_separator,
                should_be_in_comments: false,
            })
        })
        .collect()
}

fn mark_headers(snapshot: &DocumentSnapshot, lines: &[String]) -> Vec<SectionHeader> {
    let mut headers: Vec<SectionHeader> = Vec::new();
    let mut first = 0;
    while first < lines.len() {
        let text = lines[first..(first + CHUNK_SIZE).min(lines.len())].join("\n");
        let mut from = 0;
        while let Some(found) = find_mark(&text, from) {
            let line = first + text[..found.start].matches('\n').count();
            let end_line = line + text[found.start..found.end].matches('\n').count();
            let label = &text[found.label.clone()];
            if (!label.is_empty() || found.has_separator)
                && headers.last().is_none_or(|last| last.end_line < line)
            {
                let line_start = text[..found.start].rfind('\n').map_or(0, |index| index + 1);
                headers.push(SectionHeader {
                    line,
                    end_line,
                    start_byte: snapshot.rope.line_to_byte(line) + found.start - line_start,
                    text: label.to_owned(),
                    has_separator: found.has_separator,
                    should_be_in_comments: true,
                });
            }
            from = found.end;
        }
        first += CHUNK_SIZE - MAX_SECTION_LINES;
    }
    headers
}

/// Region headers first, then `MARK:` headers, like Monaco `findSectionHeaders`. Nothing is
/// computed when the language has neither comment tokens nor folding markers.
pub fn find(snapshot: &DocumentSnapshot, rules: &dyn LanguageRules) -> Vec<SectionHeader> {
    if rules.comments().is_none() && !rules.has_region_markers() {
        return Vec::new();
    }
    let lines = (0..snapshot.rope.len_lines())
        .map(|line| {
            snapshot
                .rope
                .byte_slice(crate::editing::line_content_range(snapshot, line))
                .to_string()
        })
        .collect::<Vec<_>>();
    let mut headers = region_headers(snapshot, &lines, rules);
    headers.extend(mark_headers(snapshot, &lines));
    headers
}

/// Moves header starts through `changes` like Monaco section header decorations
/// (`GrowsOnlyWhenTypingAfter`), or returns `None` when the journal cannot replay them.
pub fn track(
    headers: &[SectionHeader],
    changes: ChangesSince<'_>,
    current: &DocumentSnapshot,
) -> Option<Vec<SectionHeader>> {
    let ChangesSince::Tracked(changes) = changes else {
        return None;
    };
    let sticks = Stickiness::GrowsOnlyWhenTypingAfter.start_sticks_to_previous_character();
    let mut starts = headers
        .iter()
        .map(|header| header.start_byte)
        .collect::<Vec<_>>();
    for span in changes.flat_map(|set| set.spans.iter().rev()) {
        for start in &mut starts {
            *start = moved_marker(*start, sticks, span);
        }
    }
    Some(
        headers
            .iter()
            .zip(starts)
            .map(|(header, start_byte)| {
                let line = current
                    .rope
                    .byte_to_line(start_byte.min(current.rope.len_bytes()));
                SectionHeader {
                    line,
                    end_line: line + (header.end_line - header.line),
                    start_byte,
                    ..header.clone()
                }
            })
            .collect(),
    )
}
