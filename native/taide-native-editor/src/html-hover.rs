use std::ops::Range;

use crate::document::EditorError;
use crate::html_completion::{attributes, values};
use crate::html_data;
use crate::html_parser;
use crate::html_scanner::{Scanner, ScannerState, TokenType};

const ENTITY_START: u8 = b'&';
const ENTITY_END: u8 = b';';
const ENTITY_END_TEXT: &str = ";";
const UNICODE_PREFIX: &str = "U+";
const UNICODE_MIN_DIGITS: usize = 4;

/// One hover of `doHover`: markdown text over the hovered tag name, attribute, value or entity.
/// The text is empty for a known tag without documentation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Hover {
    pub contents: String,
    pub range: Range<usize>,
}

fn token_range(
    text: &str,
    offset: usize,
    token_type: TokenType,
    start: usize,
) -> Option<Range<usize>> {
    let mut scanner = Scanner::new(text, start, ScannerState::WithinContent, false);
    let mut token = scanner.scan();
    while token != TokenType::Eos
        && (scanner.token_end() < offset || scanner.token_end() == offset && token != token_type)
    {
        token = scanner.scan();
    }
    (token == token_type && offset <= scanner.token_end())
        .then(|| scanner.token_offset()..scanner.token_end())
}

fn tag_hover(tag: &str, range: Range<usize>) -> Option<Hover> {
    let tag = tag.to_lowercase();
    html_data::TAGS
        .iter()
        .find(|entry| entry.name == tag)
        .map(|entry| Hover {
            contents: entry.documentation.unwrap_or_default().to_owned(),
            range,
        })
}

fn described_hover<'a>(
    entries: impl Iterator<Item = (&'a str, bool, Option<&'static str>)>,
    name: &str,
    range: Range<usize>,
) -> Option<Hover> {
    entries
        .filter(|(entry, described, _)| *entry == name && *described)
        .last()
        .and_then(|(_, _, documentation)| documentation)
        .map(|contents| Hover {
            contents: contents.to_owned(),
            range,
        })
}

fn entity_range(text: &str, offset: usize) -> Option<Range<usize>> {
    let bytes = text.as_bytes();
    let mut start = offset;
    while start > 0 && bytes[start - 1].is_ascii_alphanumeric() {
        start -= 1;
    }
    let mut end = start;
    while bytes.get(end).is_some_and(u8::is_ascii_alphanumeric) {
        end += 1;
    }
    if start == 0 || bytes[start - 1] != ENTITY_START {
        return None;
    }
    let end = if bytes.get(end) == Some(&ENTITY_END) {
        end + 1
    } else {
        end
    };
    Some(start..end)
}

fn entity_hover(text: &str, range: Range<usize>) -> Option<Hover> {
    let name_end = range.start
        + text[range.start..]
            .bytes()
            .take_while(u8::is_ascii_alphanumeric)
            .count();
    let name = format!("{}{ENTITY_END_TEXT}", &text[range.start..name_end]);
    let (_, replacement) = html_data::ENTITIES
        .iter()
        .find(|(entity, _)| *entity == name)?;
    let unit = replacement.encode_utf16().next()?;
    Some(Hover {
        contents: format!(
            "Character entity representing '{replacement}', unicode equivalent '{UNICODE_PREFIX}{unit:0width$X}'",
            width = UNICODE_MIN_DIGITS
        ),
        range,
    })
}

fn attribute_before(text: &str, node_start: usize, value_start: usize) -> Option<&str> {
    let mut scanner = Scanner::new(text, node_start, ScannerState::WithinContent, false);
    let mut token = scanner.scan();
    let mut attribute = None;
    while token != TokenType::Eos && scanner.token_end() <= value_start {
        token = scanner.scan();
        if token == TokenType::AttributeName {
            attribute = Some(scanner.token_text());
        }
    }
    attribute
}

fn trim_quotes(value: &str) -> &str {
    let is_quote = |character: char| matches!(character, '\'' | '"');
    if value.encode_utf16().count() <= 1 {
        return if value.starts_with(is_quote) {
            ""
        } else {
            value
        };
    }
    let value = value.strip_prefix(is_quote).unwrap_or(value);
    value.strip_suffix(is_quote).unwrap_or(value)
}

/// `doHover` of the HTML language service with the default data provider: the tag of a start or
/// end tag name, an attribute name, a character entity in an element or an attribute value.
pub fn hover(
    text: &str,
    offset: usize,
    limits: html_parser::Limits,
) -> Result<Option<Hover>, EditorError> {
    if !text.is_char_boundary(offset) {
        return Err(EditorError::InvalidBoundary);
    }
    let document = html_parser::parse(text, limits)?;
    let node = &document.nodes[document.find_node_at(offset)];
    let Some(tag) = node.tag.as_deref() else {
        return Ok(None);
    };
    if let Some(end_tag_start) = node.end_tag_start
        && offset >= end_tag_start
    {
        return Ok(token_range(text, offset, TokenType::EndTag, end_tag_start)
            .and_then(|range| tag_hover(tag, range)));
    }
    if let Some(range) = token_range(text, offset, TokenType::StartTag, node.start) {
        return Ok(tag_hover(tag, range));
    }
    if let Some(range) = token_range(text, offset, TokenType::AttributeName, node.start) {
        let attribute = &text[range.clone()];
        return Ok(described_hover(
            attributes(tag).map(|entry| (entry.name, entry.described, entry.documentation)),
            attribute,
            range,
        ));
    }
    if let Some(range) = entity_range(text, offset) {
        return Ok(entity_hover(text, range));
    }
    if let Some(range) = token_range(text, offset, TokenType::AttributeValue, node.start)
        && let Some(attribute) = attribute_before(text, node.start, range.start)
    {
        let value = trim_quotes(&text[range.clone()]);
        return Ok(described_hover(
            values(tag, attribute)
                .into_iter()
                .map(|entry| (entry.name, entry.described, entry.documentation)),
            value,
            range,
        ));
    }
    Ok(None)
}
