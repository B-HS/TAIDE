use std::collections::{HashMap, HashSet};
use std::ops::Range;

use lsp_types::{Command, CompletionItemKind};

use crate::document::EditorError;
use crate::html_data::{self, Attribute, Value};
use crate::html_parser::{self, Document};
use crate::html_scanner::{Scanner, ScannerState, TokenType};
use crate::json_parser::is_ecma_whitespace as is_js_whitespace;

const TRIGGER_SUGGEST: &str = "editor.action.triggerSuggest";
const TRIGGER_SUGGEST_TITLE: &str = "Suggest";
const DATA_ATTRIBUTE_PREFIX: &str = "data-";
const DATA_ATTRIBUTE_SNIPPET: &str = "data-$1=\"$2\"";
const ATTRIBUTE_VALUE_SNIPPET: &str = "=\"$1\"";
const VOID_VALUE_SET: &str = "v";
const HANDLER_VALUE_SET: &str = "handler";
const STYLE_ATTRIBUTE: &str = "style";
const DOCTYPE_LABEL: &str = "!DOCTYPE";
const DOCTYPE_TEXT: &str = "!DOCTYPE html>";
const DOCTYPE_DOCUMENTATION: &str = "A preamble for an HTML document.";
const TAG_CLOSE: &str = ">";

#[derive(Debug, Clone, Copy)]
pub struct Limits {
    pub parser: html_parser::Limits,
    pub max_items: usize,
}

/// A completion documentation of the HTML language service: a plain string or markdown content.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Documentation {
    Plain(String),
    Markdown(&'static str),
}

/// One completion item of `doComplete`; every item has a text edit over `range`.
#[derive(Debug, Clone, PartialEq)]
pub struct Item {
    pub label: String,
    pub kind: CompletionItemKind,
    pub documentation: Option<Documentation>,
    pub filter_text: Option<String>,
    pub insert_text: String,
    pub range: Range<usize>,
    pub snippet: bool,
    pub command: Option<Command>,
}

/// The attributes `provideAttributes` gives for `tag`: those of its tag entry, then the globals.
pub(crate) fn attributes(tag: &str) -> impl Iterator<Item = &'static Attribute> {
    let tag = tag.to_lowercase();
    html_data::TAGS
        .iter()
        .find(|entry| entry.name == tag)
        .map_or(&[][..], |entry| entry.attributes)
        .iter()
        .chain(html_data::GLOBAL_ATTRIBUTES)
}

/// The values `provideValues` gives for `attribute` of `tag`: the values and value set of every
/// attribute with that name, case-insensitively.
pub(crate) fn values(tag: &str, attribute: &str) -> Vec<&'static Value> {
    let attribute = attribute.to_lowercase();
    attributes(tag)
        .filter(|entry| entry.name.to_ascii_lowercase() == attribute)
        .flat_map(|entry| {
            let set = entry
                .value_set
                .and_then(|name| {
                    html_data::VALUE_SETS
                        .iter()
                        .find(|(set, _)| *set == name)
                        .map(|(_, values)| *values)
                })
                .unwrap_or(&[]);
            entry.values.iter().chain(set)
        })
        .collect()
}

fn is_void(tag: &str) -> bool {
    let tag = tag.to_lowercase();
    html_data::TAGS
        .iter()
        .any(|entry| entry.void && entry.name == tag)
}

fn is_followed_by(text: &str, offset: usize, state: ScannerState, expected: TokenType) -> bool {
    let mut scanner = Scanner::new(text, offset, state, false);
    let mut token = scanner.scan();
    while token == TokenType::Whitespace {
        token = scanner.scan();
    }
    token == expected
}

fn line_indent(text: &str, offset: usize) -> Option<&str> {
    for (index, character) in text[..offset].char_indices().rev() {
        if matches!(character, '\n' | '\r') {
            return Some(&text[index + character.len_utf8()..offset]);
        }
        if !is_js_whitespace(character) {
            return None;
        }
    }
    Some(&text[..offset])
}

fn word_start(text: &str, mut offset: usize, limit: usize) -> usize {
    while offset > limit {
        let Some(character) = text[..offset].chars().next_back() else {
            break;
        };
        if is_js_whitespace(character) {
            break;
        }
        offset -= character.len_utf8();
    }
    offset
}

fn word_end(text: &str, mut offset: usize, limit: usize) -> usize {
    while offset < limit {
        let Some(character) = text[offset..].chars().next() else {
            break;
        };
        if is_js_whitespace(character) {
            break;
        }
        offset += character.len_utf8();
    }
    offset
}

fn markdown(documentation: Option<&'static str>) -> Option<Documentation> {
    documentation.map(Documentation::Markdown)
}

fn trigger_suggest() -> Command {
    Command {
        title: TRIGGER_SUGGEST_TITLE.to_owned(),
        command: TRIGGER_SUGGEST.to_owned(),
        arguments: None,
    }
}

struct Collector<'a> {
    text: &'a str,
    offset: usize,
    document: &'a Document,
    node: usize,
    items: Vec<Item>,
    max_items: usize,
}

impl<'a> Collector<'a> {
    fn push(&mut self, item: Item) -> Result<(), EditorError> {
        if self.items.len() >= self.max_items {
            return Err(EditorError::Capacity);
        }
        self.items.push(item);
        Ok(())
    }

    fn range(&self, start: usize, end: usize) -> Range<usize> {
        start.min(self.offset)..end
    }

    fn plain(
        &mut self,
        label: String,
        documentation: Option<Documentation>,
        insert_text: String,
        range: Range<usize>,
    ) -> Result<(), EditorError> {
        self.push(Item {
            label,
            kind: CompletionItemKind::PROPERTY,
            documentation,
            filter_text: None,
            insert_text,
            range,
            snippet: false,
            command: None,
        })
    }

    fn open_tags(&mut self, after_open: usize, name_end: usize) -> Result<(), EditorError> {
        let range = self.range(after_open, name_end);
        for tag in html_data::TAGS {
            self.plain(
                tag.name.to_owned(),
                markdown(tag.documentation),
                tag.name.to_owned(),
                range.clone(),
            )?;
        }
        Ok(())
    }

    fn close_tags(
        &mut self,
        after_open: usize,
        in_open_tag: bool,
        name_end: usize,
    ) -> Result<(), EditorError> {
        let text = self.text;
        let range = self.range(after_open, name_end);
        let close = if is_followed_by(
            text,
            name_end,
            ScannerState::WithinEndTag,
            TokenType::EndTagClose,
        ) {
            ""
        } else {
            TAG_CLOSE
        };
        let nodes = &self.document.nodes;
        let mut current = if in_open_tag {
            nodes[self.node].parent
        } else {
            Some(self.node)
        };
        while let Some(index) = current {
            let node = &nodes[index];
            if let Some(tag) = &node.tag
                && (!node.closed || node.end_tag_start.is_some_and(|start| start > self.offset))
            {
                let mut item = Item {
                    label: format!("/{tag}"),
                    kind: CompletionItemKind::PROPERTY,
                    documentation: None,
                    filter_text: Some(format!("/{tag}")),
                    insert_text: format!("/{tag}{close}"),
                    range: range.clone(),
                    snippet: false,
                    command: None,
                };
                let bracket = after_open.saturating_sub(1);
                if let (Some(start_indent), Some(end_indent)) =
                    (line_indent(text, node.start), line_indent(text, bracket))
                    && start_indent != end_indent
                {
                    item.insert_text = format!("{start_indent}</{tag}{close}");
                    item.range = self.range(bracket - end_indent.len(), self.offset);
                    item.filter_text = Some(format!("{end_indent}</{tag}"));
                }
                return self.push(item);
            }
            current = node.parent;
        }
        if in_open_tag {
            return Ok(());
        }
        for tag in html_data::TAGS {
            let label = format!("/{}", tag.name);
            self.push(Item {
                label: label.clone(),
                kind: CompletionItemKind::PROPERTY,
                documentation: markdown(tag.documentation),
                filter_text: Some(format!("{label}{close}")),
                insert_text: format!("{label}{close}"),
                range: range.clone(),
                snippet: false,
                command: None,
            })?;
        }
        Ok(())
    }

    fn tags(&mut self, start: usize, end: usize) -> Result<(), EditorError> {
        self.open_tags(start, end)?;
        self.close_tags(start, true, end)
    }

    fn auto_close(&mut self, close_end: usize, tag: &str) -> Result<(), EditorError> {
        if is_void(tag) {
            return Ok(());
        }
        self.push(Item {
            label: format!("</{tag}>"),
            kind: CompletionItemKind::PROPERTY,
            documentation: None,
            filter_text: Some(format!("</{tag}>")),
            insert_text: format!("$0</{tag}>"),
            range: close_end..close_end,
            snippet: true,
            command: None,
        })
    }

    fn attribute_names(
        &mut self,
        name_start: usize,
        name_end: usize,
        tag: &str,
    ) -> Result<(), EditorError> {
        let text = self.text;
        let mut replace_end = self.offset;
        while replace_end < name_end && text.as_bytes()[replace_end] != b'<' {
            replace_end += 1;
        }
        let current = &text[name_start.min(name_end)..name_start.max(name_end)];
        let range = self.range(name_start, replace_end);
        let value = if is_followed_by(
            text,
            name_end,
            ScannerState::AfterAttributeName,
            TokenType::DelimiterAssign,
        ) {
            ""
        } else {
            ATTRIBUTE_VALUE_SNIPPET
        };
        let mut seen = HashMap::<&str, bool>::new();
        for (name, _) in self.document.nodes[self.node].attributes.iter().flatten() {
            seen.insert(name, true);
        }
        seen.insert(current, false);
        for attribute in attributes(tag) {
            if seen.get(attribute.name).copied().unwrap_or(false) {
                continue;
            }
            seen.insert(attribute.name, true);
            let mut snippet = attribute.name.to_owned();
            let mut command = None;
            if attribute.value_set != Some(VOID_VALUE_SET) && !value.is_empty() {
                snippet.push_str(value);
                if attribute.value_set.is_some() || attribute.name == STYLE_ATTRIBUTE {
                    command = Some(trigger_suggest());
                }
            }
            self.push(Item {
                label: attribute.name.to_owned(),
                kind: if attribute.value_set == Some(HANDLER_VALUE_SET) {
                    CompletionItemKind::FUNCTION
                } else {
                    CompletionItemKind::VALUE
                },
                documentation: markdown(attribute.documentation),
                filter_text: None,
                insert_text: snippet,
                range: range.clone(),
                snippet: true,
                command,
            })?;
        }
        let mut data = vec![(
            DATA_ATTRIBUTE_PREFIX.to_owned(),
            DATA_ATTRIBUTE_SNIPPET.to_owned(),
        )];
        let mut listed = HashSet::from([DATA_ATTRIBUTE_PREFIX.to_owned()]);
        for node in &self.document.nodes[1..] {
            for (name, _) in node.attributes.iter().flatten() {
                if name.starts_with(DATA_ATTRIBUTE_PREFIX)
                    && !listed.contains(name)
                    && !seen.get(name.as_str()).copied().unwrap_or(false)
                {
                    listed.insert(name.clone());
                    data.push((name.clone(), format!("{name}{ATTRIBUTE_VALUE_SNIPPET}")));
                }
            }
        }
        for (label, insert_text) in data {
            self.push(Item {
                label,
                kind: CompletionItemKind::VALUE,
                documentation: None,
                filter_text: None,
                insert_text,
                range: range.clone(),
                snippet: true,
                command: None,
            })?;
        }
        Ok(())
    }

    fn attribute_values(
        &mut self,
        value_start: usize,
        value_end: usize,
        tag: &str,
        attribute: Option<&str>,
    ) -> Result<(), EditorError> {
        let text = self.text;
        let bytes = text.as_bytes();
        let offset = self.offset;
        let quoted = offset > value_start
            && offset <= value_end
            && matches!(bytes.get(value_start), Some(b'"' | b'\''));
        let (range, add_quotes) = if quoted {
            let content_start = value_start + 1;
            let content_end =
                if value_end > value_start && bytes[value_end - 1] == bytes[value_start] {
                    value_end - 1
                } else {
                    value_end
                };
            let start = word_start(text, offset, content_start);
            let end = word_end(text, offset, content_end);
            (self.range(start, end), false)
        } else {
            (self.range(value_start, value_end), true)
        };
        let attribute = attribute.ok_or(EditorError::Refused)?;
        for value in values(tag, attribute) {
            let insert_text = if add_quotes {
                format!("\"{}\"", value.name)
            } else {
                value.name.to_owned()
            };
            self.push(Item {
                label: value.name.to_owned(),
                kind: CompletionItemKind::UNIT,
                documentation: markdown(value.documentation),
                filter_text: Some(insert_text.clone()),
                insert_text,
                range: range.clone(),
                snippet: false,
                command: None,
            })?;
        }
        self.entities()
    }

    fn entities(&mut self) -> Result<(), EditorError> {
        let bytes = self.text.as_bytes();
        let mut start = self.offset;
        while start > 0 && bytes[start - 1].is_ascii_alphanumeric() {
            start -= 1;
        }
        if start == 0 || bytes[start - 1] != b'&' {
            return Ok(());
        }
        let range = start - 1..self.offset;
        for (name, text) in html_data::ENTITIES {
            let label = format!("&{name}");
            self.push(Item {
                label: label.clone(),
                kind: CompletionItemKind::KEYWORD,
                documentation: Some(Documentation::Plain(format!(
                    "Character entity representing '{text}'"
                ))),
                filter_text: None,
                insert_text: label,
                range: range.clone(),
                snippet: false,
                command: None,
            })?;
        }
        Ok(())
    }

    fn scan_next_end(&self, scanner: &mut Scanner<'a>, next: TokenType) -> usize {
        if self.offset == scanner.token_end()
            && scanner.scan() == next
            && scanner.token_offset() == self.offset
        {
            return scanner.token_end();
        }
        self.offset
    }

    fn run(&mut self) -> Result<(), EditorError> {
        let text = self.text;
        let offset = self.offset;
        let mut scanner = Scanner::new(
            text,
            self.document.nodes[self.node].start,
            ScannerState::WithinContent,
            false,
        );
        let mut current_tag = "";
        let mut current_attribute = None::<&str>;
        let mut token = scanner.scan();
        while token != TokenType::Eos && scanner.token_offset() <= offset {
            let within = scanner.token_offset() <= offset && offset <= scanner.token_end();
            match token {
                TokenType::StartTagOpen if scanner.token_end() == offset => {
                    let end = self.scan_next_end(&mut scanner, TokenType::StartTag);
                    if !text[..offset].contains(['\n', '\r']) {
                        let range = self.range(offset, end);
                        self.plain(
                            DOCTYPE_LABEL.to_owned(),
                            Some(Documentation::Plain(DOCTYPE_DOCUMENTATION.to_owned())),
                            DOCTYPE_TEXT.to_owned(),
                            range,
                        )?;
                    }
                    return self.tags(offset, end);
                }
                TokenType::StartTag => {
                    if within {
                        return self.open_tags(scanner.token_offset(), scanner.token_end());
                    }
                    current_tag = scanner.token_text();
                }
                TokenType::AttributeName => {
                    if within {
                        return self.attribute_names(
                            scanner.token_offset(),
                            scanner.token_end(),
                            current_tag,
                        );
                    }
                    current_attribute = Some(scanner.token_text());
                }
                TokenType::DelimiterAssign if scanner.token_end() == offset => {
                    let end = self.scan_next_end(&mut scanner, TokenType::AttributeValue);
                    return self.attribute_values(offset, end, current_tag, current_attribute);
                }
                TokenType::AttributeValue if within => {
                    return self.attribute_values(
                        scanner.token_offset(),
                        scanner.token_end(),
                        current_tag,
                        current_attribute,
                    );
                }
                TokenType::Whitespace if offset <= scanner.token_end() => match scanner.state() {
                    ScannerState::AfterOpeningStartTag => {
                        let start = scanner.token_offset();
                        let end = self.scan_next_end(&mut scanner, TokenType::StartTag);
                        return self.tags(start, end);
                    }
                    ScannerState::WithinTag | ScannerState::AfterAttributeName => {
                        return self.attribute_names(scanner.token_end(), offset, current_tag);
                    }
                    ScannerState::BeforeAttributeValue => {
                        return self.attribute_values(
                            scanner.token_end(),
                            offset,
                            current_tag,
                            current_attribute,
                        );
                    }
                    ScannerState::AfterOpeningEndTag => {
                        return self.close_tags(scanner.token_offset() - 1, false, offset);
                    }
                    ScannerState::WithinContent => return self.entities(),
                    _ => {}
                },
                TokenType::EndTagOpen if offset <= scanner.token_end() => {
                    let after_open = scanner.token_offset() + 1;
                    let end = self.scan_next_end(&mut scanner, TokenType::EndTag);
                    return self.close_tags(after_open, false, end);
                }
                TokenType::EndTag if offset <= scanner.token_end() => {
                    for (index, character) in text[..scanner.token_offset()].char_indices().rev() {
                        if character == '/' {
                            return self.close_tags(index, false, scanner.token_end());
                        }
                        if !is_js_whitespace(character) {
                            break;
                        }
                    }
                }
                TokenType::StartTagClose
                    if offset <= scanner.token_end() && !current_tag.is_empty() =>
                {
                    return self.auto_close(scanner.token_end(), current_tag);
                }
                TokenType::Content if offset <= scanner.token_end() => return self.entities(),
                TokenType::StartTagOpen
                | TokenType::DelimiterAssign
                | TokenType::AttributeValue
                | TokenType::Whitespace
                | TokenType::EndTagOpen
                | TokenType::EndTag
                | TokenType::StartTagClose
                | TokenType::Content => {}
                _ if offset <= scanner.token_end() => return Ok(()),
                _ => {}
            }
            token = scanner.scan();
        }
        Ok(())
    }
}

/// `doComplete` of the HTML language service with the default data provider and the Monaco HTML
/// defaults (no participants, double-quoted attribute values, auto-close proposals).
pub fn complete(text: &str, offset: usize, limits: Limits) -> Result<Vec<Item>, EditorError> {
    if !text.is_char_boundary(offset) {
        return Err(EditorError::InvalidBoundary);
    }
    let document = html_parser::parse(text, limits.parser)?;
    let mut collector = Collector {
        text,
        offset,
        node: document.find_node_before(offset),
        document: &document,
        items: Vec::new(),
        max_items: limits.max_items,
    };
    collector.run()?;
    Ok(collector.items)
}
