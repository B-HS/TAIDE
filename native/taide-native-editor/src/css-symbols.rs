use std::ops::Range;

use crate::css_nodes::{Class, Field, NodeType, Stylesheet};
use crate::css_parser;
use crate::css_scanner::Dialect;
use crate::document::EditorError;
use crate::document_symbols::SymbolKind;

const UNDEFINED_NAME: &str = "<undefined>";
const KEYFRAMES_PREFIX: &str = "@keyframes ";
const FONT_FACE_NAME: &str = "@font-face";
const MEDIA_PREFIX: &str = "@media ";

#[derive(Debug, Clone, Copy)]
pub struct Limits {
    pub parser: css_parser::Limits,
    pub max_symbols: usize,
    pub max_text_bytes: usize,
}

/// One `SymbolInformation` of `findDocumentSymbols`: Monaco shows these as a flat list whose
/// range and selection range are both the location range.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Symbol {
    pub name: String,
    pub kind: SymbolKind,
    pub bytes: Range<usize>,
}

fn clamp(input: &str, offset: isize) -> usize {
    usize::try_from(offset).map_or(0, |offset| offset.min(input.len()))
}

fn span(input: &str, start: isize, end: isize) -> Range<usize> {
    let start = clamp(input, start);
    start..clamp(input, end).max(start)
}

fn field_text<'a>(input: &'a str, stylesheet: &Stylesheet, node: usize, field: Field) -> &'a str {
    stylesheet
        .node(node)
        .field(field)
        .map_or("", |child| stylesheet.text(input, child))
}

/// `collectDocumentSymbols` over the parsed stylesheet in document order.
pub fn document_symbols(
    input: &str,
    dialect: Dialect,
    limits: Limits,
) -> Result<Vec<Symbol>, EditorError> {
    let stylesheet = css_parser::parse(input, dialect, limits.parser)?;
    let mut symbols = Vec::new();
    let mut text_bytes = 0usize;
    let mut push = |name: String, kind: SymbolKind, bytes: Range<usize>| {
        let name = if name.is_empty() {
            UNDEFINED_NAME.to_owned()
        } else {
            name
        };
        text_bytes = text_bytes
            .checked_add(name.len())
            .ok_or(EditorError::Capacity)?;
        if symbols.len() >= limits.max_symbols || text_bytes > limits.max_text_bytes {
            return Err(EditorError::Capacity);
        }
        symbols.push(Symbol { name, kind, bytes });
        Ok(())
    };
    let mut pending = vec![stylesheet.root];
    while let Some(index) = pending.pop() {
        let node = stylesheet.node(index);
        match node.kind {
            NodeType::Ruleset => {
                if let Some(selectors) = node.field(Field::Selectors) {
                    for &selector in &stylesheet.node(selectors).children {
                        if stylesheet.node(selector).kind == NodeType::Selector {
                            push(
                                stylesheet.text(input, selector).to_owned(),
                                SymbolKind::CLASS,
                                span(input, stylesheet.node(selector).offset, node.end()),
                            )?;
                        }
                    }
                }
            }
            NodeType::VariableDeclaration => push(
                field_text(input, &stylesheet, index, Field::Variable).to_owned(),
                SymbolKind::VARIABLE,
                span(input, node.offset, node.end()),
            )?,
            NodeType::MixinDeclaration => push(
                field_text(input, &stylesheet, index, Field::Identifier).to_owned(),
                SymbolKind::METHOD,
                span(input, node.offset, node.end()),
            )?,
            NodeType::FunctionDeclaration => push(
                field_text(input, &stylesheet, index, Field::Identifier).to_owned(),
                SymbolKind::FUNCTION,
                span(input, node.offset, node.end()),
            )?,
            NodeType::Keyframe => push(
                format!(
                    "{KEYFRAMES_PREFIX}{}",
                    field_text(input, &stylesheet, index, Field::Identifier)
                ),
                SymbolKind::CLASS,
                span(input, node.offset, node.end()),
            )?,
            NodeType::FontFace => push(
                FONT_FACE_NAME.to_owned(),
                SymbolKind::CLASS,
                span(input, node.offset, node.end()),
            )?,
            NodeType::Media => {
                if let Some(&list) = node.children.first()
                    && stylesheet.node(list).class == Class::Medialist
                {
                    push(
                        format!("{MEDIA_PREFIX}{}", stylesheet.text(input, list)),
                        SymbolKind::MODULE,
                        span(input, node.offset, node.end()),
                    )?;
                }
            }
            _ => {}
        }
        pending.extend(node.children.iter().rev().copied());
    }
    Ok(symbols)
}
