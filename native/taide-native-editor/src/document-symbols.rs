use std::ops::Range;
use std::sync::Arc;

pub use lsp_types::SymbolKind;
use lsp_types::{DocumentSymbolResponse, SymbolTag, Uri};

use crate::change_journal::ChangesSince;
use crate::decoration::moved_marker;
use crate::document::{DocumentId, DocumentKey, DocumentSnapshot, EditorError};
use crate::lsp::{byte_to_position, range_to_bytes};
use crate::sticky_model::{StickyModel, StickyScope};

const SYMBOL_KINDS: [SymbolKind; 26] = [
    SymbolKind::FILE,
    SymbolKind::MODULE,
    SymbolKind::NAMESPACE,
    SymbolKind::PACKAGE,
    SymbolKind::CLASS,
    SymbolKind::METHOD,
    SymbolKind::PROPERTY,
    SymbolKind::FIELD,
    SymbolKind::CONSTRUCTOR,
    SymbolKind::ENUM,
    SymbolKind::INTERFACE,
    SymbolKind::FUNCTION,
    SymbolKind::VARIABLE,
    SymbolKind::CONSTANT,
    SymbolKind::STRING,
    SymbolKind::NUMBER,
    SymbolKind::BOOLEAN,
    SymbolKind::ARRAY,
    SymbolKind::OBJECT,
    SymbolKind::KEY,
    SymbolKind::NULL,
    SymbolKind::ENUM_MEMBER,
    SymbolKind::STRUCT,
    SymbolKind::EVENT,
    SymbolKind::OPERATOR,
    SymbolKind::TYPE_PARAMETER,
];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Symbol {
    pub name: String,
    pub detail: String,
    pub kind: SymbolKind,
    pub tags: Vec<SymbolTag>,
    pub parent: Option<usize>,
    pub container_label: String,
    pub bytes: Range<usize>,
    pub selection: Range<usize>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DocumentSymbols {
    document: DocumentId,
    key: DocumentKey,
    revision: u64,
    located_revision: u64,
    language: String,
    symbols: Vec<Symbol>,
    sticky: Option<Arc<StickyModel>>,
}

impl DocumentSymbols {
    pub fn new(
        document: &DocumentSnapshot,
        uri: &Uri,
        response: Option<DocumentSymbolResponse>,
    ) -> Result<Self, EditorError> {
        let mut symbols = Vec::new();
        match response {
            Some(DocumentSymbolResponse::Nested(roots)) => {
                let mut pending = roots
                    .into_iter()
                    .rev()
                    .map(|node| (node, None))
                    .collect::<Vec<_>>();
                while let Some((node, parent)) = pending.pop() {
                    let bytes = range_to_bytes(document, node.range)?;
                    let selection = range_to_bytes(document, node.selection_range)?;
                    if selection.start < bytes.start || selection.end > bytes.end {
                        return Err(EditorError::InvalidBoundary);
                    }
                    let container_label = parent.map_or_else(String::new, |index| {
                        let ancestor: &Symbol = &symbols[index];
                        if ancestor.container_label.is_empty() {
                            ancestor.name.clone()
                        } else {
                            format!("{} > {}", ancestor.container_label, ancestor.name)
                        }
                    });
                    let index = symbols.len();
                    symbols.push(Symbol {
                        name: node.name,
                        detail: node.detail.unwrap_or_default(),
                        kind: normalize_kind(node.kind),
                        tags: node.tags.unwrap_or_default(),
                        parent,
                        container_label,
                        bytes,
                        selection,
                    });
                    pending.extend(
                        node.children
                            .unwrap_or_default()
                            .into_iter()
                            .rev()
                            .map(|child| (child, Some(index))),
                    );
                }
            }
            Some(DocumentSymbolResponse::Flat(entries)) => {
                for entry in entries {
                    if entry.location.uri != *uri {
                        continue;
                    }
                    let bytes = range_to_bytes(document, entry.location.range)?;
                    symbols.push(Symbol {
                        name: entry.name,
                        detail: String::new(),
                        kind: normalize_kind(entry.kind),
                        tags: entry.tags.unwrap_or_default(),
                        parent: None,
                        container_label: String::new(),
                        selection: bytes.clone(),
                        bytes,
                    });
                }
            }
            None => {}
        }
        Self::from_symbols(document, symbols)
    }

    pub fn from_symbols(
        document: &DocumentSnapshot,
        symbols: Vec<Symbol>,
    ) -> Result<Self, EditorError> {
        for (index, symbol) in symbols.iter().enumerate() {
            if symbol.bytes.start > symbol.selection.start
                || symbol.selection.start > symbol.selection.end
                || symbol.selection.end > symbol.bytes.end
                || symbol.bytes.end > document.rope.len_bytes()
                || symbol.parent.is_some_and(|parent| parent >= index)
            {
                return Err(EditorError::InvalidBoundary);
            }
            for byte in [
                symbol.bytes.start,
                symbol.bytes.end,
                symbol.selection.start,
                symbol.selection.end,
            ] {
                byte_to_position(document, byte)?;
            }
        }
        let sticky = if symbols.is_empty() {
            None
        } else {
            let scopes = symbols
                .iter()
                .map(|symbol| {
                    Ok(StickyScope {
                        start_line: usize::try_from(
                            byte_to_position(document, symbol.selection.start)?.line,
                        )
                        .map_err(|_| EditorError::Capacity)?,
                        end_line: usize::try_from(
                            byte_to_position(document, symbol.bytes.end)?.line,
                        )
                        .map_err(|_| EditorError::Capacity)?
                        .saturating_add(1),
                    })
                })
                .collect::<Result<Vec<_>, EditorError>>()?;
            Some(Arc::new(StickyModel::new(document, &scopes)))
        };
        Ok(Self {
            document: document.id,
            key: document.key.clone(),
            revision: document.revision,
            located_revision: document.revision,
            language: document.metadata.language_id.clone(),
            symbols,
            sticky,
        })
    }

    pub fn describes(&self, document: &DocumentSnapshot) -> bool {
        self.belongs_to(document) && self.revision == document.revision
    }

    /// Whether this is an answer about `document`, possibly before its latest edits.
    pub fn belongs_to(&self, document: &DocumentSnapshot) -> bool {
        self.document == document.id
            && self.key == document.key
            && self.language == document.metadata.language_id
    }

    pub fn document(&self) -> DocumentId {
        self.document
    }

    /// The revision the symbols' bytes belong to: the answer's, or the last one they followed to.
    pub fn located_revision(&self) -> u64 {
        self.located_revision
    }

    /// Whether the symbols' bytes are places in `document`, answered or followed there.
    pub fn locates(&self, document: &DocumentSnapshot) -> bool {
        self.belongs_to(document) && self.located_revision == document.revision
    }

    /// Moves the symbols with the edits made since [`Self::located_revision`], so that they stay
    /// usable in `document` until the next answer arrives. Text typed at an edge of a symbol stays
    /// outside of it. The sticky model does not follow.
    pub fn follow(&mut self, changes: ChangesSince<'_>, document: &DocumentSnapshot) {
        let ChangesSince::Tracked(changes) = changes else {
            return;
        };
        let mut is_text_replaced = false;
        for change in changes {
            for span in change.spans.iter().rev() {
                is_text_replaced |= span.start_byte < span.old_end_byte.min(span.new_end_byte);
                for symbol in &mut self.symbols {
                    for range in [&mut symbol.bytes, &mut symbol.selection] {
                        range.start = moved_marker(range.start, false, span);
                        range.end = moved_marker(range.end, true, span).max(range.start);
                    }
                }
            }
            self.located_revision = change.revision_after;
        }
        for symbol in &mut self.symbols {
            if is_text_replaced {
                for range in [&mut symbol.bytes, &mut symbol.selection] {
                    *range = character_start(document, range.start)
                        ..character_start(document, range.end);
                }
            }
            symbol.bytes.end = symbol.bytes.end.max(symbol.selection.end);
        }
    }

    pub fn symbols(&self) -> &[Symbol] {
        &self.symbols
    }

    pub fn sticky_model(&self) -> Option<&Arc<StickyModel>> {
        self.sticky.as_ref()
    }
}

fn character_start(document: &DocumentSnapshot, byte: usize) -> usize {
    let byte = byte.min(document.rope.len_bytes());
    document.rope.char_to_byte(document.rope.byte_to_char(byte))
}

fn normalize_kind(kind: SymbolKind) -> SymbolKind {
    if SYMBOL_KINDS.contains(&kind) {
        kind
    } else {
        SymbolKind::VARIABLE
    }
}
