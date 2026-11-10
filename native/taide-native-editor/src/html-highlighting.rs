use std::ops::Range;

use crate::document::EditorError;
use crate::html_parser;
use crate::html_scanner::{Scanner, ScannerState, TokenType};

fn tag_name_range(text: &str, token_type: TokenType, start: usize) -> Option<Range<usize>> {
    let mut scanner = Scanner::new(text, start, ScannerState::WithinContent, false);
    loop {
        match scanner.scan() {
            TokenType::Eos => return None,
            token if token == token_type => {
                return Some(scanner.token_offset()..scanner.token_end());
            }
            _ => {}
        }
    }
}

/// `findDocumentHighlights`: the start and end tag names of the element whose tag name holds
/// `offset`. Every highlight is a read occurrence.
pub fn document_highlights(
    text: &str,
    offset: usize,
    limits: html_parser::Limits,
) -> Result<Vec<Range<usize>>, EditorError> {
    if !text.is_char_boundary(offset) {
        return Err(EditorError::InvalidBoundary);
    }
    let document = html_parser::parse(text, limits)?;
    let node = &document.nodes[document.find_node_at(offset)];
    if node.tag.is_none() {
        return Ok(Vec::new());
    }
    let start = tag_name_range(text, TokenType::StartTag, node.start);
    let end = node
        .end_tag_start
        .and_then(|end_tag_start| tag_name_range(text, TokenType::EndTag, end_tag_start));
    let covers = |range: &Option<Range<usize>>| {
        range
            .as_ref()
            .is_some_and(|range| range.start <= offset && offset <= range.end)
    };
    if !covers(&start) && !covers(&end) {
        return Ok(Vec::new());
    }
    Ok(start.into_iter().chain(end).collect())
}
