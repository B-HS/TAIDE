use std::ops::Range;

use crate::cursor_commands::word_range;
use crate::document::{DocumentSnapshot, EditorError};
use crate::editing::{Mark, Plan, SEPARATE_STEP, apply_step, line_text, view_document};
use crate::language_configuration::{LanguageRules, is_js_whitespace};
use crate::store::EditorStore;
use crate::view::{Selection, SelectionSet, ViewId};

const DEFAULT_VALUE_SETS: [&[&str]; 4] = [
    &["true", "false"],
    &["True", "False"],
    &[
        "Private",
        "Public",
        "Friend",
        "ReadOnly",
        "Partial",
        "Protected",
        "WriteOnly",
    ],
    &["public", "protected", "private"],
];
const DECIMAL_BASE: f64 = 10.0;
const INFINITY_LITERAL: &str = "Infinity";
const RADIX_PREFIXES: [(&str, u32); 6] = [
    ("0x", 16),
    ("0X", 16),
    ("0o", 8),
    ("0O", 8),
    ("0b", 2),
    ("0B", 2),
];
/// How long the replaced value keeps its outline (`inPlaceReplace.js` 99, `timeout(350)`).
pub const HIGHLIGHT_MILLISECONDS: u64 = 350;

/// `editor.action.inPlaceReplace.up` asks for the previous value and `.down` for the next one
/// (`inPlaceReplace.js` 107-148, `controller.run(id, up)` with `up` false and true).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Direction {
    Previous,
    Next,
}

impl Direction {
    pub fn from_action(action: &str) -> Option<Self> {
        match action {
            "editor.action.inPlaceReplace.up" => Some(Self::Previous),
            "editor.action.inPlaceReplace.down" => Some(Self::Next),
            _ => None,
        }
    }
}

/// The edit `InPlaceReplaceController.run` applies to the primary selection.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Replacement {
    pub bytes: Range<usize>,
    pub value: String,
    selects_value: bool,
    caret_bytes: usize,
}

/// `BasicInplaceReplace.doNavigateValueSet` (`inplaceReplaceSupport.js` 36-42): numbers step by
/// one unit of their last decimal place, then the default value sets cycle.
pub fn navigate_value_set(text: &str, direction: Direction) -> Option<String> {
    let up = direction == Direction::Next;
    number_replace(text, up).or_else(|| {
        DEFAULT_VALUE_SETS
            .iter()
            .find_map(|values| value_set_replace(values, text, up))
    })
}

fn number_replace(value: &str, up: bool) -> Option<String> {
    let units = value.encode_utf16().collect::<Vec<_>>();
    let fraction_start = units
        .iter()
        .rposition(|unit| *unit == u16::from(b'.'))
        .map_or(0, |index| index + 1);
    let precision = DECIMAL_BASE.powf((units.len() as f64) - (fraction_start as f64));
    let number = string_to_number(value);
    let parsed = parse_float(value);
    if number.is_nan() || parsed.is_nan() || number != parsed {
        return None;
    }
    if number == 0.0 && !up {
        return None;
    }
    let step = if up { precision } else { -precision };
    Some(crate::json_symbols::number_string(
        ((number * precision).floor() + step) / precision,
    ))
}

fn value_set_replace(values: &[&str], value: &str, up: bool) -> Option<String> {
    let index = values.iter().position(|candidate| *candidate == value)?;
    let next = if up {
        (index + 1) % values.len()
    } else {
        index.checked_sub(1).unwrap_or(values.len() - 1)
    };
    Some(values[next].to_owned())
}

fn decimal_literal_length(text: &str) -> Option<usize> {
    let bytes = text.as_bytes();
    let digits = |from: usize| {
        bytes.get(from..).map_or(0, |rest| {
            rest.iter().take_while(|byte| byte.is_ascii_digit()).count()
        })
    };
    let mut index = usize::from(matches!(bytes.first(), Some(b'+' | b'-')));
    if text[index..].starts_with(INFINITY_LITERAL) {
        return Some(index + INFINITY_LITERAL.len());
    }
    let integer = digits(index);
    index += integer;
    if bytes.get(index) == Some(&b'.') {
        let fraction = digits(index + 1);
        if integer == 0 && fraction == 0 {
            return None;
        }
        index += 1 + fraction;
    } else if integer == 0 {
        return None;
    }
    if matches!(bytes.get(index), Some(b'e' | b'E')) {
        let sign = usize::from(matches!(bytes.get(index + 1), Some(b'+' | b'-')));
        let exponent = digits(index + 1 + sign);
        if exponent > 0 {
            index += 1 + sign + exponent;
        }
    }
    Some(index)
}

fn decimal_value(literal: &str) -> f64 {
    literal.parse().unwrap_or(f64::NAN)
}

fn string_to_number(text: &str) -> f64 {
    let trimmed = text.trim_matches(is_js_whitespace);
    if trimmed.is_empty() {
        return 0.0;
    }
    if let Some((digits, radix)) = RADIX_PREFIXES
        .iter()
        .find_map(|(prefix, radix)| Some((trimmed.strip_prefix(prefix)?, *radix)))
    {
        if digits.is_empty() || !digits.chars().all(|digit| digit.is_digit(radix)) {
            return f64::NAN;
        }
        return digits.chars().fold(0.0, |value, digit| {
            value * f64::from(radix) + f64::from(digit.to_digit(radix).unwrap_or_default())
        });
    }
    match decimal_literal_length(trimmed) {
        Some(length) if length == trimmed.len() => decimal_value(trimmed),
        _ => f64::NAN,
    }
}

fn parse_float(text: &str) -> f64 {
    let trimmed = text.trim_start_matches(is_js_whitespace);
    decimal_literal_length(trimmed).map_or(f64::NAN, |length| decimal_value(&trimmed[..length]))
}

fn utf16_length(text: &str) -> usize {
    text.encode_utf16().count()
}

fn byte_at_utf16(text: &str, units: usize) -> usize {
    let mut counted = 0;
    for (byte, character) in text.char_indices() {
        if counted >= units {
            return byte;
        }
        counted += character.len_utf16();
    }
    text.len()
}

/// `EditorWorker.$navigateValueSet` (`editorWebWorker.js` 257-279) and the selection rules of
/// `InPlaceReplaceController.run` and `InPlaceReplaceCommand` (`inPlaceReplace.js` 45-102,
/// `inPlaceReplaceCommand.js` 13-23) for one selection.
pub fn replacement(
    document: &DocumentSnapshot,
    selection: Selection,
    direction: Direction,
    word_rules: Option<&dyn LanguageRules>,
) -> Option<Replacement> {
    let start = selection.anchor.min(selection.head);
    let end = selection.anchor.max(selection.head);
    let line = document.rope.byte_to_line(start);
    if document.rope.byte_to_line(end) != line {
        return None;
    }
    let content = line_text(document, line);
    let start_offset = start - content.start;
    let end_offset = (end - content.start).min(content.text.len());
    let probe_end = if start == end {
        content.text[start_offset..]
            .chars()
            .next()
            .map_or(start_offset, |character| {
                start_offset + character.len_utf8()
            })
    } else {
        end_offset
    };
    let word = word_range(document, start, word_rules)?;
    let probe = &content.text[start_offset..probe_end];
    let word_text = document.rope.byte_slice(word.clone()).to_string();
    let (bytes, value) = (!probe.is_empty())
        .then(|| navigate_value_set(probe, direction))
        .flatten()
        .map(|value| {
            (
                content.start + start_offset..content.start + probe_end,
                value,
            )
        })
        .or_else(|| {
            (!word_text.is_empty())
                .then(|| navigate_value_set(&word_text, direction))
                .flatten()
                .map(|value| (word, value))
        })?;
    if value.is_empty() {
        return None;
    }
    let value_units = utf16_length(&value);
    let selection_units = utf16_length(&content.text[start_offset..end_offset]);
    let selects_value = start != end || value_units > selection_units + 1;
    let edit_units = utf16_length(&content.text[..bytes.start - content.start]);
    let head_units =
        utf16_length(&content.text[..(selection.head - content.start).min(content.text.len())]);
    let caret_units = head_units
        .min(edit_units + value_units)
        .saturating_sub(edit_units);
    Some(Replacement {
        caret_bytes: byte_at_utf16(&value, caret_units),
        bytes,
        value,
        selects_value,
    })
}

/// Replaces the primary selection's value, dropping the secondary cursors as
/// `Cursor.executeCommand` does (`cursor.js` 498-507), and returns the inserted range, which the
/// editor outlines for [`HIGHLIGHT_MILLISECONDS`].
pub fn run(
    store: &mut EditorStore,
    view: ViewId,
    direction: Direction,
    word_rules: Option<&dyn LanguageRules>,
) -> Result<Option<Range<usize>>, EditorError> {
    let (current, document) = view_document(store, view)?;
    if document.metadata.read_only {
        return Err(EditorError::ReadOnly);
    }
    let primary = current.selection.selections[current.selection.primary];
    let Some(replacement) = replacement(&document, primary, direction, word_rules) else {
        return Ok(None);
    };
    let selection = SelectionSet {
        primary: 0,
        selections: vec![primary],
    };
    store.set_view_state(view, selection.clone(), current.scroll, current.folds)?;
    let mut plan = Plan::new(&selection);
    let Some(edit) = plan.edit(replacement.bytes.clone(), replacement.value.clone()) else {
        return Ok(None);
    };
    plan.marks[selection.primary] = if replacement.selects_value {
        (Mark::InEdit { edit, bytes: 0 }, Mark::AfterEdit(edit))
    } else {
        let caret = Mark::InEdit {
            edit,
            bytes: replacement.caret_bytes,
        };
        (caret, caret)
    };
    store.set_composition(view, None)?;
    if !apply_step(
        store,
        view,
        plan.transaction(&document, view),
        SEPARATE_STEP,
    )? {
        return Ok(None);
    }
    let selection = &store
        .views()
        .get(view)
        .ok_or(EditorError::NotFound)?
        .selection;
    let Selection { anchor, head } = selection.selections[selection.primary];
    store.request_selection_reveal(view, head..head, false)?;
    let inserted = if replacement.selects_value {
        anchor
    } else {
        head - replacement.caret_bytes
    };
    Ok(Some(inserted..inserted + replacement.value.len()))
}
