use std::ops::Range;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, OnceLock};

use taide_lsp::native::protocol::lsp_types;
use taide_model::file::{FileSizeTier, LARGE_FILE_BYTES};
use taide_native_editor::document::{DocumentKey, DocumentSnapshot, Edit, EditorError};
use taide_native_editor::document_symbols::{DocumentSymbols, Symbol, SymbolKind};
use taide_native_editor::html_completion;
use taide_native_editor::html_folding;
use taide_native_editor::html_format;
use taide_native_editor::html_highlighting;
use taide_native_editor::html_hover;
use taide_native_editor::html_links;
use taide_native_editor::html_parser;
use taide_native_editor::html_rename;
use taide_native_editor::html_selection;
use taide_native_editor::html_symbols;
use taide_native_editor::indent::IndentOptions;
use taide_native_editor::json_schema_uri;
use taide_native_editor::lsp::TextEdit;
use taide_native_editor::syntax_folding::SyntaxFolds;

use crate::editor_symbols::ProviderIdentity;

const LANGUAGE_ID: &str = "html";
const MAX_COMPLETION_ITEMS: usize = 16 * 1024;
const MAX_TOKENS: usize = 1024 * 1024;
const MAX_NODES: usize = 256 * 1024;
const MAX_DEPTH: usize = 8192;
const MAX_NESTED_DOCUMENTS: usize = 64;
const MAX_INDENT_WIDTH: usize = 1024;
const MAX_SELECTION_POSITIONS: usize = 1024;
const TEXT_MULTIPLIER: usize = 4;
const PARSER_LIMITS: html_parser::Limits = html_parser::Limits {
    max_bytes: LARGE_FILE_BYTES as usize,
    max_tokens: MAX_TOKENS,
    max_nodes: MAX_NODES,
};
const COMPLETION_LIMITS: html_completion::Limits = html_completion::Limits {
    parser: PARSER_LIMITS,
    max_items: MAX_COMPLETION_ITEMS,
};
const SYMBOL_LIMITS: html_symbols::Limits = html_symbols::Limits {
    parser: PARSER_LIMITS,
    max_text_bytes: LARGE_FILE_BYTES as usize * TEXT_MULTIPLIER,
};
const FOLD_LIMITS: html_folding::Limits = html_folding::Limits {
    max_bytes: LARGE_FILE_BYTES as usize,
    max_tokens: MAX_TOKENS,
    max_depth: MAX_DEPTH,
    max_ranges: MAX_NODES,
};
const SELECTION_LIMITS: html_selection::Limits = html_selection::Limits {
    parser: PARSER_LIMITS,
    max_positions: MAX_SELECTION_POSITIONS,
    max_ranges: MAX_NODES,
};
const FORMAT_LIMITS: html_format::Limits = html_format::Limits {
    max_bytes: LARGE_FILE_BYTES as usize,
    max_output_bytes: LARGE_FILE_BYTES as usize * TEXT_MULTIPLIER,
    max_indent_width: MAX_INDENT_WIDTH,
    max_tokens: MAX_TOKENS,
    max_depth: MAX_NESTED_DOCUMENTS,
};
const LINK_LIMITS: html_links::Limits = html_links::Limits {
    max_bytes: LARGE_FILE_BYTES as usize,
    max_tokens: MAX_TOKENS,
    uri: json_schema_uri::Limits {
        max_input_units: LARGE_FILE_BYTES as usize,
        max_output_units: LARGE_FILE_BYTES as usize,
        max_work: LARGE_FILE_BYTES as usize * TEXT_MULTIPLIER,
    },
};

pub(crate) fn is_html(snapshot: &DocumentSnapshot) -> bool {
    !matches!(snapshot.key, DocumentKey::Virtual(_)) && provides_symbols(snapshot)
}

/// HTML whose built-in symbols and folds the editor computes: every [`is_html`] document and a
/// diff's virtual documents too, like monaco's HTML worker answers inmemory diff models.
pub(crate) fn provides_symbols(snapshot: &DocumentSnapshot) -> bool {
    snapshot.metadata.tier == FileSizeTier::Normal
        && !matches!(snapshot.key, DocumentKey::AppFile(_))
        && snapshot.metadata.language_id == LANGUAGE_ID
}

pub(crate) fn models(
    snapshot: &DocumentSnapshot,
    cancelled: &AtomicBool,
) -> Result<crate::editor_json::Models, EditorError> {
    if snapshot.rope.len_bytes() > PARSER_LIMITS.max_bytes {
        return Err(EditorError::Capacity);
    }
    let text = snapshot.rope.to_string();
    let symbols = html_symbols::document_symbols(&text, SYMBOL_LIMITS)?
        .into_iter()
        .map(|symbol| Symbol {
            name: symbol.name,
            detail: String::new(),
            kind: SymbolKind::FIELD,
            tags: Vec::new(),
            parent: None,
            container_label: symbol.container,
            selection: symbol.bytes.clone(),
            bytes: symbol.bytes,
        })
        .collect::<Vec<_>>();
    if cancelled.load(Ordering::Acquire) {
        return Err(EditorError::StaleRevision);
    }
    let folds = html_folding::folding_ranges(&text, FOLD_LIMITS)?;
    if cancelled.load(Ordering::Acquire) {
        return Err(EditorError::StaleRevision);
    }
    Ok(crate::editor_json::Models {
        symbols: Some(Arc::new(DocumentSymbols::from_symbols(snapshot, symbols)?)),
        folds: Arc::new(SyntaxFolds::new(snapshot, vec![folds])),
    })
}

pub(crate) fn selection_ranges(
    snapshot: &DocumentSnapshot,
    positions: &[usize],
) -> Result<Vec<Vec<Range<usize>>>, EditorError> {
    if snapshot.rope.len_bytes() > PARSER_LIMITS.max_bytes {
        return Err(EditorError::Capacity);
    }
    html_selection::selection_ranges(&snapshot.rope.to_string(), positions, SELECTION_LIMITS)
}

fn checked_text(snapshot: &DocumentSnapshot) -> Result<String, EditorError> {
    if !is_html(snapshot) {
        return Err(EditorError::Refused);
    }
    if snapshot.rope.len_bytes() > PARSER_LIMITS.max_bytes {
        return Err(EditorError::Capacity);
    }
    Ok(snapshot.rope.to_string())
}

/// The identity of the built-in HTML language service among the language server providers of
/// one feature, fixed for the process like a registration that is never disposed.
pub(crate) fn provider() -> ProviderIdentity {
    static PROVIDER: OnceLock<ProviderIdentity> = OnceLock::new();
    *PROVIDER.get_or_init(|| ProviderIdentity {
        owner: crate::diagnostics::Owner::new(),
        generation: 0,
        capability_revision: 0,
    })
}

/// `doComplete` of the built-in HTML service at the byte offset.
pub(crate) fn completion(
    snapshot: &DocumentSnapshot,
    byte: usize,
) -> Result<Vec<html_completion::Item>, EditorError> {
    html_completion::complete(&checked_text(snapshot)?, byte, COMPLETION_LIMITS)
}

/// `doHover` of the built-in HTML service at the byte offset.
pub(crate) fn hover(
    snapshot: &DocumentSnapshot,
    byte: usize,
) -> Result<Option<html_hover::Hover>, EditorError> {
    html_hover::hover(&checked_text(snapshot)?, byte, PARSER_LIMITS)
}

/// `findDocumentLinks` of the built-in HTML service against the document's model URI.
pub(crate) fn links(snapshot: &DocumentSnapshot) -> Result<Vec<html_links::Link>, EditorError> {
    let text = checked_text(snapshot)?;
    let uri = crate::editor_json_validation::resource_uri(&snapshot.key)?;
    html_links::document_links(&text, &uri, LINK_LIMITS)
}

/// `findDocumentHighlights`: the start and end tag names of the element named at the byte offset.
pub(crate) fn highlights(
    snapshot: &DocumentSnapshot,
    byte: usize,
) -> Result<Vec<Range<usize>>, EditorError> {
    html_highlighting::document_highlights(&checked_text(snapshot)?, byte, PARSER_LIMITS)
}

/// `doRename`: the start and end tag names of the element named at the byte offset.
pub(crate) fn rename_edits(
    snapshot: &DocumentSnapshot,
    byte: usize,
    name: &str,
) -> Result<Vec<Edit>, EditorError> {
    html_rename::rename_edits(&checked_text(snapshot)?, byte, name, PARSER_LIMITS)
}

pub(crate) fn is_format_eligible(snapshot: &DocumentSnapshot) -> bool {
    is_html(snapshot) && !snapshot.metadata.read_only
}

pub(crate) fn format(
    snapshot: &DocumentSnapshot,
    kind: &crate::editor_formatting::Kind,
    options: &lsp_types::FormattingOptions,
) -> Result<Vec<TextEdit>, EditorError> {
    if !is_format_eligible(snapshot) {
        return Err(EditorError::Refused);
    }
    let options = html_format::Options {
        indentation: IndentOptions {
            tab_size: options.tab_size,
            insert_spaces: options.insert_spaces,
        },
    };
    crate::editor_css::format_ranges(snapshot, kind, FORMAT_LIMITS.max_bytes, |text, range| {
        html_format::format(text, range, options, FORMAT_LIMITS)
    })
}
