use std::ops::Range;

use crate::css_nodes::{NodeType, Stylesheet};
use crate::css_parser;
use crate::css_scanner::Dialect;
use crate::document::EditorError;

#[derive(Debug, Clone, Copy)]
pub struct Limits {
    pub parser: css_parser::Limits,
    pub max_positions: usize,
    pub max_ranges: usize,
}

fn position_at(input: &str, offset: isize) -> usize {
    usize::try_from(offset).map_or(0, |offset| offset.min(input.len()))
}

fn applicable_ranges(input: &str, stylesheet: &Stylesheet, offset: usize) -> Vec<Range<usize>> {
    let target = offset as isize;
    let mut result = Vec::new();
    let mut current = stylesheet.find_child_at_offset(stylesheet.root, target, true);
    while let Some(index) = current {
        let node = stylesheet.node(index);
        if let Some(parent) = node.parent.map(|parent| stylesheet.node(parent))
            && node.offset == parent.offset
            && node.end() == parent.end()
        {
            current = node.parent;
            continue;
        }
        if node.kind == NodeType::Declarations && target > node.offset && target < node.end() {
            result.push(position_at(input, node.offset + 1)..position_at(input, node.end() - 1));
        }
        result.push(position_at(input, node.offset)..position_at(input, node.end()));
        current = node.parent;
    }
    result
}

/// `getSelectionRanges` of the CSS language service: for each byte position, the ranges from the
/// innermost enclosing node outward, or the empty range at the position when none applies.
pub fn selection_ranges(
    input: &str,
    dialect: Dialect,
    positions: &[usize],
    limits: Limits,
) -> Result<Vec<Vec<Range<usize>>>, EditorError> {
    if positions.len() > limits.max_positions {
        return Err(EditorError::Capacity);
    }
    if positions
        .iter()
        .any(|&byte| byte > input.len() || !input.is_char_boundary(byte))
    {
        return Err(EditorError::InvalidBoundary);
    }
    let stylesheet = css_parser::parse(input, dialect, limits.parser)?;
    let mut count = 0usize;
    let mut result = Vec::with_capacity(positions.len());
    for &offset in positions {
        let mut ranges = applicable_ranges(input, &stylesheet, offset);
        if ranges.is_empty() {
            ranges.push(offset..offset);
        }
        count = count
            .checked_add(ranges.len())
            .ok_or(EditorError::Capacity)?;
        if count > limits.max_ranges {
            return Err(EditorError::Capacity);
        }
        result.push(ranges);
    }
    Ok(result)
}
