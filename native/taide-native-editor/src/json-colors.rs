use std::collections::HashSet;

use crate::color::DocumentColor;
use crate::color_picker::Presentation;
use crate::default_colors::ColorInformation;
use crate::document::EditorError;
use crate::json_completion::{Environment, text};
use crate::json_parser::{self, Kind, Value};
use crate::json_schema_document;
use crate::json_schema_evaluation::{self, SchemaView, Selection};

const CHANNEL_MAX: f64 = 255.0;
const SHORT_HEX_FACTOR: f64 = 17.0;
const HEX_BASE: f64 = 16.0;
const HEX_RADIX: u32 = 16;
const HASH: u16 = b'#' as u16;
const QUOTE: char = '"';
const COLOR_FORMATS: [&str; 2] = ["color", "color-hex"];

#[derive(Clone, Copy, Debug)]
pub struct Limits {
    pub document: json_schema_document::Limits,
    pub max_colors: usize,
}

fn hex_digit(unit: u16) -> f64 {
    char::from_u32(u32::from(unit))
        .filter(char::is_ascii)
        .and_then(|character| character.to_digit(HEX_RADIX))
        .map_or(0.0, f64::from)
}

/// `colorFromHex` of the JSON language service over the UTF-16 units of a string value.
pub fn color_from_hex(units: &[u16]) -> Option<DocumentColor> {
    if units.first() != Some(&HASH) {
        return None;
    }
    let short = |index: usize| hex_digit(units[index]) * SHORT_HEX_FACTOR / CHANNEL_MAX;
    let long = |index: usize| {
        (hex_digit(units[index]) * HEX_BASE + hex_digit(units[index + 1])) / CHANNEL_MAX
    };
    match units.len() {
        4 => Some(DocumentColor {
            red: short(1),
            green: short(2),
            blue: short(3),
            alpha: 1.0,
        }),
        5 => Some(DocumentColor {
            red: short(1),
            green: short(2),
            blue: short(3),
            alpha: short(4),
        }),
        7 => Some(DocumentColor {
            red: long(1),
            green: long(3),
            blue: long(5),
            alpha: 1.0,
        }),
        9 => Some(DocumentColor {
            red: long(1),
            green: long(3),
            blue: long(5),
            alpha: long(7),
        }),
        _ => None,
    }
}

/// `findDocumentColors`: the string values whose matching schema has the `color` or `color-hex`
/// format and hold a hex color, in matching order, each node once.
pub fn document_colors(
    input: &str,
    environment: Environment<'_>,
    limits: Limits,
) -> Result<Vec<ColorInformation>, EditorError> {
    let document = json_parser::parse(input, true, limits.document.policy.syntax.parser)?;
    let resolved = json_schema_document::document_schema(
        &document,
        environment.resource,
        environment.contributions,
        environment.associations,
        limits.document,
        environment.cancelled,
    )?
    .resolved;
    let Some(resolved) = resolved else {
        return Ok(Vec::new());
    };
    let schema = &resolved.schema;
    let Some(root) = schema.root() else {
        return Ok(Vec::new());
    };
    let matching = json_schema_evaluation::matching_schemas(
        &document,
        schema,
        root,
        environment.patterns,
        Selection::default(),
        limits.document.policy.evaluation,
    )?;
    let formats = COLOR_FORMATS.map(|format| format.encode_utf16().collect::<Vec<_>>());
    let mut visited = HashSet::new();
    let mut result = Vec::new();
    for matched in matching {
        let node = &document.nodes[matched.node];
        if matched.inverted
            || matched.view != SchemaView::Source
            || node.kind != Kind::String
            || !text(schema, matched.schema, "format")
                .is_some_and(|format| formats.iter().any(|candidate| candidate == format))
            || !visited.insert(matched.node)
        {
            continue;
        }
        let Value::String(value) = &node.value else {
            continue;
        };
        if let Some(color) = color_from_hex(value) {
            if result.len() >= limits.max_colors {
                return Err(EditorError::Capacity);
            }
            result.push(ColorInformation {
                bytes: node.bytes.clone(),
                color,
            });
        }
    }
    if (environment.cancelled)() {
        return Err(EditorError::StaleRevision);
    }
    Ok(result)
}

/// `getColorPresentations`: the hex label and its JSON string text edit.
pub fn color_presentation(color: DocumentColor) -> Presentation {
    let hex = |value: f64| format!("{:02x}", (value * CHANNEL_MAX).round() as u32);
    let mut label = format!("#{}{}{}", hex(color.red), hex(color.green), hex(color.blue));
    if color.alpha != 1.0 {
        label.push_str(&hex(color.alpha));
    }
    Presentation {
        text: Some(format!("{QUOTE}{label}{QUOTE}")),
        label,
    }
}
