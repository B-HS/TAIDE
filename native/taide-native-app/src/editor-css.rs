use std::ops::Range;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, OnceLock};

use taide_lsp::native::protocol::lsp_types;
use taide_model::file::{FileSizeTier, LARGE_FILE_BYTES};
use taide_native_editor::css_colors;
use taide_native_editor::css_completion;
use taide_native_editor::css_folding;
use taide_native_editor::css_format;
use taide_native_editor::css_hover;
use taide_native_editor::css_navigation;
use taide_native_editor::css_parser;
use taide_native_editor::css_scanner::Dialect;
use taide_native_editor::css_selection;
use taide_native_editor::css_symbols;
use taide_native_editor::css_validation;
use taide_native_editor::default_colors::ColorInformation;
use taide_native_editor::diagnostics::Marker;
use taide_native_editor::document::{DocumentKey, DocumentSnapshot, Edit, EditorError};
use taide_native_editor::document_symbols::{DocumentSymbols, Symbol};
use taide_native_editor::indent::IndentOptions;
use taide_native_editor::lsp::{
    LspRange, TextEdit, byte_to_position, position_to_byte, range_to_bytes,
};
use taide_native_editor::symbol_locations::{Kind, Target};
use taide_native_editor::syntax_folding::SyntaxFolds;

use crate::editor_locations::Group;
use crate::editor_symbols::ProviderIdentity;

const MAX_TOKENS: usize = 1024 * 1024;
const MAX_DEPTH: usize = 8192;
const MAX_FOLD_RANGES: usize = 256 * 1024;
const MAX_NODES: usize = 1024 * 1024;
const MAX_PARSE_DEPTH: usize = 128;
const MAX_SELECTION_POSITIONS: usize = 1024;
const SCAN_MULTIPLIER: usize = 4;
const PARSER_LIMITS: css_parser::Limits = css_parser::Limits {
    max_bytes: LARGE_FILE_BYTES as usize,
    max_scans: MAX_TOKENS * SCAN_MULTIPLIER,
    max_nodes: MAX_NODES,
    max_depth: MAX_PARSE_DEPTH,
};
const SYMBOL_LIMITS: css_symbols::Limits = css_symbols::Limits {
    parser: PARSER_LIMITS,
    max_symbols: MAX_NODES,
    max_text_bytes: LARGE_FILE_BYTES as usize * TEXT_MULTIPLIER,
};
const SELECTION_LIMITS: css_selection::Limits = css_selection::Limits {
    parser: PARSER_LIMITS,
    max_positions: MAX_SELECTION_POSITIONS,
    max_ranges: MAX_NODES,
};
const NAVIGATION_LIMITS: css_navigation::Limits = css_navigation::Limits {
    parser: PARSER_LIMITS,
    max_results: MAX_NODES,
};
const MAX_COMPLETION_ITEMS: usize = 16 * 1024;
const COMPLETION_LIMITS: css_completion::Limits = css_completion::Limits {
    parser: PARSER_LIMITS,
    max_items: MAX_COMPLETION_ITEMS,
};
const HOVER_LIMITS: css_hover::Limits = css_hover::Limits {
    parser: PARSER_LIMITS,
};
const MAX_DIAGNOSTICS: usize = 10 * 1024;
const VALIDATION_LIMITS: css_validation::Limits = css_validation::Limits {
    parser: PARSER_LIMITS,
    max_diagnostics: MAX_DIAGNOSTICS,
};
const MAX_FORMAT_RANGES: usize = 1024;
const MAX_INDENT_WIDTH: usize = 1024;
const TEXT_MULTIPLIER: usize = 4;
const WORK_MULTIPLIER: usize = 4;
const FOLD_LIMITS: css_folding::Limits = css_folding::Limits {
    max_bytes: LARGE_FILE_BYTES as usize,
    max_tokens: MAX_TOKENS,
    max_depth: MAX_DEPTH,
    max_ranges: MAX_FOLD_RANGES,
};
const FORMAT_LIMITS: css_format::Limits = css_format::Limits {
    max_bytes: LARGE_FILE_BYTES as usize,
    max_output_bytes: LARGE_FILE_BYTES as usize * TEXT_MULTIPLIER,
    max_indent_width: MAX_INDENT_WIDTH,
};

pub(crate) fn dialect(snapshot: &DocumentSnapshot) -> Option<Dialect> {
    if matches!(snapshot.key, DocumentKey::Virtual(_)) {
        return None;
    }
    symbol_dialect(snapshot)
}

/// The dialect whose built-in symbols and folds a document gets: every [`dialect`] document and a
/// diff's virtual documents too, like monaco's CSS worker answers inmemory diff models.
pub(crate) fn symbol_dialect(snapshot: &DocumentSnapshot) -> Option<Dialect> {
    if snapshot.metadata.tier != FileSizeTier::Normal
        || matches!(snapshot.key, DocumentKey::AppFile(_))
    {
        return None;
    }
    Dialect::from_language_id(&snapshot.metadata.language_id)
}

pub(crate) fn models(
    snapshot: &DocumentSnapshot,
    dialect: Dialect,
    cancelled: &AtomicBool,
) -> Result<crate::editor_json::Models, EditorError> {
    if snapshot.rope.len_bytes() > FOLD_LIMITS.max_bytes {
        return Err(EditorError::Capacity);
    }
    let text = snapshot.rope.to_string();
    let symbols = css_symbols::document_symbols(&text, dialect, SYMBOL_LIMITS)?
        .into_iter()
        .map(|symbol| Symbol {
            name: symbol.name,
            detail: String::new(),
            kind: symbol.kind,
            tags: Vec::new(),
            parent: None,
            container_label: String::new(),
            selection: symbol.bytes.clone(),
            bytes: symbol.bytes,
        })
        .collect::<Vec<_>>();
    if cancelled.load(Ordering::Acquire) {
        return Err(EditorError::StaleRevision);
    }
    let ranges = css_folding::folding_ranges(&text, dialect, FOLD_LIMITS)?;
    if cancelled.load(Ordering::Acquire) {
        return Err(EditorError::StaleRevision);
    }
    Ok(crate::editor_json::Models {
        symbols: Some(Arc::new(DocumentSymbols::from_symbols(snapshot, symbols)?)),
        folds: Arc::new(SyntaxFolds::new(snapshot, vec![ranges])),
    })
}

/// The built-in CSS diagnostics (`doValidation`) of the document, owned by its language id.
pub(crate) fn diagnostics(
    snapshot: &DocumentSnapshot,
    dialect: Dialect,
) -> Result<Vec<Marker>, EditorError> {
    if snapshot.rope.len_bytes() > PARSER_LIMITS.max_bytes {
        return Err(EditorError::Capacity);
    }
    css_validation::diagnostics(
        &snapshot.rope.to_string(),
        dialect,
        &snapshot.metadata.language_id,
        VALIDATION_LIMITS,
    )
}

pub(crate) fn selection_ranges(
    snapshot: &DocumentSnapshot,
    dialect: Dialect,
    positions: &[usize],
) -> Result<Vec<Vec<Range<usize>>>, EditorError> {
    if snapshot.rope.len_bytes() > PARSER_LIMITS.max_bytes {
        return Err(EditorError::Capacity);
    }
    css_selection::selection_ranges(
        &snapshot.rope.to_string(),
        dialect,
        positions,
        SELECTION_LIMITS,
    )
}

fn navigation<T>(
    snapshot: &DocumentSnapshot,
    query: impl FnOnce(&css_navigation::Navigation) -> Result<T, EditorError>,
) -> Result<T, EditorError> {
    let (dialect, text) = checked_text(snapshot)?;
    query(&css_navigation::Navigation::new(
        &text,
        dialect,
        NAVIGATION_LIMITS,
    )?)
}

pub(crate) fn highlights(
    snapshot: &DocumentSnapshot,
    byte: usize,
) -> Result<Vec<css_navigation::Highlight>, EditorError> {
    navigation(snapshot, |navigation| navigation.highlights(byte))
}

fn checked_text(snapshot: &DocumentSnapshot) -> Result<(Dialect, String), EditorError> {
    let dialect = dialect(snapshot).ok_or(EditorError::Refused)?;
    if snapshot.rope.len_bytes() > PARSER_LIMITS.max_bytes {
        return Err(EditorError::Capacity);
    }
    Ok((dialect, snapshot.rope.to_string()))
}

/// `doComplete` of the built-in CSS service at the byte offset.
pub(crate) fn completion(
    snapshot: &DocumentSnapshot,
    byte: usize,
) -> Result<css_completion::Completion, EditorError> {
    let (dialect, text) = checked_text(snapshot)?;
    css_completion::complete(&text, dialect, byte, COMPLETION_LIMITS)
}

/// `findDocumentColors` of the built-in CSS service.
pub(crate) fn document_colors(
    snapshot: &DocumentSnapshot,
    max_colors: usize,
) -> Result<Vec<ColorInformation>, EditorError> {
    let (dialect, text) = checked_text(snapshot)?;
    css_colors::document_colors(
        &text,
        dialect,
        css_colors::Limits {
            parser: PARSER_LIMITS,
            max_colors,
        },
    )
}

/// `doHover` of the built-in CSS service at the byte offset.
pub(crate) fn hover(
    snapshot: &DocumentSnapshot,
    byte: usize,
) -> Result<Option<css_hover::Hover>, EditorError> {
    let (dialect, text) = checked_text(snapshot)?;
    css_hover::hover(&text, dialect, byte, HOVER_LIMITS)
}

/// The identity of the built-in CSS language service among the language server providers of
/// one feature, fixed for the process like a registration that is never disposed.
pub(crate) fn provider() -> ProviderIdentity {
    static PROVIDER: OnceLock<ProviderIdentity> = OnceLock::new();
    *PROVIDER.get_or_init(|| ProviderIdentity {
        owner: crate::diagnostics::Owner::new(),
        generation: 0,
        capability_revision: 0,
    })
}

/// Whether the built-in CSS service answers `kind` for the document (`findDefinition` and
/// `findReferences`; locations are file targets, so only file documents take part).
pub(crate) fn provides_locations(snapshot: &DocumentSnapshot, kind: Kind) -> bool {
    matches!(kind, Kind::Definition | Kind::References)
        && matches!(snapshot.key, DocumentKey::File(_))
        && dialect(snapshot).is_some()
}

/// The built-in CSS group of a definition or reference request: the declaring node, or every
/// occurrence `findDocumentHighlights` reports, in the request document.
pub(crate) fn location_group(request: &crate::editor_locations::Request) -> Option<Group> {
    if !provides_locations(&request.snapshot, request.kind) {
        return None;
    }
    let DocumentKey::File(path) = &request.snapshot.key else {
        return None;
    };
    let uri: lsp_types::Uri = taide_lsp::service::workspace_folder_uri(path.to_str()?)
        .parse()
        .ok()?;
    let snapshot = &request.snapshot;
    let byte = position_to_byte(snapshot, request.position).ok()?;
    let ranges = navigation(snapshot, |navigation| match request.kind {
        Kind::Definition => Ok(navigation.definition(byte)?.into_iter().collect()),
        _ => Ok(navigation
            .highlights(byte)?
            .into_iter()
            .map(|highlight| highlight.bytes)
            .collect::<Vec<_>>()),
    })
    .ok()?;
    let targets = ranges
        .into_iter()
        .map(|bytes| {
            let range = LspRange::new(
                byte_to_position(snapshot, bytes.start)?,
                byte_to_position(snapshot, bytes.end)?,
            );
            Ok(Target::from_location(lsp_types::Location::new(
                uri.clone(),
                range,
            )))
        })
        .collect::<Result<Vec<_>, EditorError>>()
        .ok()?;
    Some(Group {
        provider: provider(),
        targets,
    })
}

/// `doRename`: one edit per occurrence `findDocumentHighlights` reports at the byte offset.
pub(crate) fn rename_edits(
    snapshot: &DocumentSnapshot,
    byte: usize,
    name: &str,
) -> Result<Vec<Edit>, EditorError> {
    let highlights = highlights(snapshot, byte)?;
    Ok(highlights
        .into_iter()
        .map(|highlight| Edit {
            bytes: highlight.bytes,
            text: name.to_owned(),
        })
        .collect())
}

pub(crate) fn is_format_eligible(snapshot: &DocumentSnapshot) -> bool {
    dialect(snapshot).is_some() && !snapshot.metadata.read_only
}

pub(crate) fn format(
    snapshot: &DocumentSnapshot,
    kind: &crate::editor_formatting::Kind,
    options: &lsp_types::FormattingOptions,
) -> Result<Vec<TextEdit>, EditorError> {
    if !is_format_eligible(snapshot) {
        return Err(EditorError::Refused);
    }
    let options = css_format::Options {
        indentation: IndentOptions {
            tab_size: options.tab_size,
            insert_spaces: options.insert_spaces,
        },
    };
    format_ranges(snapshot, kind, FORMAT_LIMITS.max_bytes, |text, range| {
        css_format::format(text, range, options, FORMAT_LIMITS)
    })
}

pub(crate) fn format_ranges(
    snapshot: &DocumentSnapshot,
    kind: &crate::editor_formatting::Kind,
    max_bytes: usize,
    mut format: impl FnMut(&str, Option<Range<usize>>) -> Result<Vec<Edit>, EditorError>,
) -> Result<Vec<TextEdit>, EditorError> {
    if snapshot.rope.len_bytes() > max_bytes {
        return Err(EditorError::Refused);
    }
    let text = snapshot.rope.to_string();
    let mut work_bytes = 0usize;
    let mut compute = |range: Option<Range<usize>>| {
        let work = range.as_ref().map_or(text.len(), |range| {
            let start = snapshot
                .rope
                .line_to_byte(snapshot.rope.byte_to_line(range.start));
            let line = snapshot.rope.byte_to_line(range.end);
            let end = snapshot
                .rope
                .try_line_to_byte(line + 1)
                .unwrap_or(text.len());
            end - start
        });
        work_bytes = work_bytes.checked_add(work).ok_or(EditorError::Capacity)?;
        if work_bytes > max_bytes * WORK_MULTIPLIER {
            return Err(EditorError::Capacity);
        }
        format(&text, range)
    };
    let edits = match kind {
        crate::editor_formatting::Kind::Document => compute(None)?,
        crate::editor_formatting::Kind::Ranges(ranges) => {
            if ranges.len() > MAX_FORMAT_RANGES {
                return Err(EditorError::Capacity);
            }
            let mut ranges = ranges
                .iter()
                .map(|range| range_to_bytes(snapshot, *range))
                .collect::<Result<Vec<_>, _>>()?;
            ranges.sort_by_key(|range| (range.start, range.end));
            let mut merged = Vec::<Range<usize>>::with_capacity(ranges.len());
            for range in ranges {
                match merged.last_mut() {
                    Some(last) if range.start <= last.end => last.end = last.end.max(range.end),
                    _ => merged.push(range),
                }
            }
            let mut results = merged
                .iter()
                .map(|range| compute(Some(range.clone())))
                .collect::<Result<Vec<_>, _>>()?;
            while let Some((first, second)) = (0..results.len()).find_map(|first| {
                (first + 1..results.len())
                    .find(|&second| {
                        results[first].iter().any(|left| {
                            results[second].iter().any(|right| {
                                left.bytes.start.max(right.bytes.start)
                                    <= left.bytes.end.min(right.bytes.end)
                            })
                        })
                    })
                    .map(|second| (first, second))
            }) {
                let range = merged[first].start.min(merged[second].start)
                    ..merged[first].end.max(merged[second].end);
                let edits = compute(Some(range.clone()))?;
                merged.remove(second);
                merged.remove(first);
                results.remove(second);
                results.remove(first);
                merged.push(range);
                results.push(edits);
            }
            results.into_iter().flatten().collect()
        }
        crate::editor_formatting::Kind::OnType { .. } => return Err(EditorError::Refused),
    };
    edits
        .into_iter()
        .map(|edit| {
            Ok(TextEdit::new(
                LspRange::new(
                    byte_to_position(snapshot, edit.bytes.start)?,
                    byte_to_position(snapshot, edit.bytes.end)?,
                ),
                edit.text,
            ))
        })
        .collect()
}
