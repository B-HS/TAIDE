use std::ops::Range;

use crate::document::{Edit, EditorError};
use crate::html_parser;

const START_TAG_OPEN_UNITS: usize = 1;
const END_TAG_OPEN_UNITS: usize = 2;

fn advance_units(text: &str, start: usize, units: usize) -> Option<usize> {
    let mut byte = start;
    let mut remaining = units;
    let mut characters = text.get(start..)?.chars();
    while remaining > 0 {
        let character = characters.next()?;
        remaining = remaining.checked_sub(character.len_utf16())?;
        byte += character.len_utf8();
    }
    Some(byte)
}

fn name_range(text: &str, open: usize, open_units: usize, tag: &str) -> Option<Range<usize>> {
    let start = advance_units(text, open, open_units)?;
    let end = advance_units(text, start, tag.encode_utf16().count())?;
    Some(start..end)
}

/// `doRename`: replaces the start and end tag names of the element whose tag name holds `offset`
/// with `name`, as the language service counts the names from the tag openers. No edits where
/// the language service has no rename.
pub fn rename_edits(
    text: &str,
    offset: usize,
    name: &str,
    limits: html_parser::Limits,
) -> Result<Vec<Edit>, EditorError> {
    if !text.is_char_boundary(offset) {
        return Err(EditorError::InvalidBoundary);
    }
    let document = html_parser::parse(text, limits)?;
    let node = &document.nodes[document.find_node_at(offset)];
    let Some(tag) = &node.tag else {
        return Ok(Vec::new());
    };
    let start =
        name_range(text, node.start, START_TAG_OPEN_UNITS, tag).ok_or(EditorError::Refused)?;
    let end = node
        .end_tag_start
        .map(|end_tag_start| {
            name_range(text, end_tag_start, END_TAG_OPEN_UNITS, tag).ok_or(EditorError::Refused)
        })
        .transpose()?;
    let within = |range: &Range<usize>| range.start <= offset && offset <= range.end;
    if !within(&start) && !end.as_ref().is_some_and(within) {
        return Ok(Vec::new());
    }
    Ok(std::iter::once(start)
        .chain(end)
        .map(|bytes| Edit {
            bytes,
            text: name.to_owned(),
        })
        .collect())
}
