use std::borrow::Cow;
use std::ops::Range;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

use ropey::{Rope, RopeSlice};

use crate::change_journal::{ChangeSet, ChangeSpan, ChangesSince};
use crate::document::{DocumentId, DocumentSnapshot};
use crate::editing::line_content_range;
use crate::line_tokens::TokenStyle;

pub const SEMANTIC_TOKEN_FIELDS: usize = 5;
pub const TARGET_COUNT: usize = 21;

static NEXT_LAYER_GENERATION: AtomicU64 = AtomicU64::new(1);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Target {
    Namespace,
    Type,
    Class,
    Enum,
    Interface,
    Parameter,
    Variable,
    Property,
    Constant,
    Function,
    Method,
    Keyword,
    Comment,
    String,
    Number,
    Regexp,
    Operator,
    Decorator,
    Storage,
    Invalid,
    Punctuation,
}

impl Target {
    pub const ALL: [Self; TARGET_COUNT] = [
        Self::Namespace,
        Self::Type,
        Self::Class,
        Self::Enum,
        Self::Interface,
        Self::Parameter,
        Self::Variable,
        Self::Property,
        Self::Constant,
        Self::Function,
        Self::Method,
        Self::Keyword,
        Self::Comment,
        Self::String,
        Self::Number,
        Self::Regexp,
        Self::Operator,
        Self::Decorator,
        Self::Storage,
        Self::Invalid,
        Self::Punctuation,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Self::Namespace => "namespace",
            Self::Type => "type",
            Self::Class => "class",
            Self::Enum => "enum",
            Self::Interface => "interface",
            Self::Parameter => "parameter",
            Self::Variable => "variable",
            Self::Property => "property",
            Self::Constant => "constant",
            Self::Function => "function",
            Self::Method => "method",
            Self::Keyword => "keyword",
            Self::Comment => "comment",
            Self::String => "string",
            Self::Number => "number",
            Self::Regexp => "regexp",
            Self::Operator => "operator",
            Self::Decorator => "decorator",
            Self::Storage => "storage",
            Self::Invalid => "invalid",
            Self::Punctuation => "punctuation",
        }
    }

    pub fn index(self) -> usize {
        self as usize
    }
}

/// Maps a server legend type name to its theme target, like `lookupSemanticTokenTypeMapping`
/// (`semantic-token-map.ts` 32-123): exact match only, unknown names are dropped.
pub fn target(server_type: &str) -> Option<Target> {
    Some(match server_type {
        "namespace" | "toolModule" => Target::Namespace,
        "type" | "typeParameter" | "builtinType" | "typeAlias" | "union" | "generic"
        | "concept" => Target::Type,
        "class" | "struct" => Target::Class,
        "enum" => Target::Enum,
        "interface" => Target::Interface,
        "parameter" => Target::Parameter,
        "variable" => Target::Variable,
        "property" | "event" => Target::Property,
        "enumMember" | "boolean" | "constParameter" | "const" | "static" => Target::Constant,
        "function" | "macro" | "macroBang" | "procMacro" => Target::Function,
        "method" => Target::Method,
        "keyword" | "modifier" | "selfKeyword" | "selfTypeKeyword" | "label" => Target::Keyword,
        "comment" => Target::Comment,
        "string" | "character" => Target::String,
        "number" => Target::Number,
        "regexp" | "formatSpecifier" | "escapeSequence" => Target::Regexp,
        "operator" | "arithmetic" | "bitwise" | "comparison" | "logical" | "negation" => {
            Target::Operator
        }
        "decorator" | "attribute" | "attributeBracket" | "builtinAttribute" | "derive"
        | "deriveHelper" => Target::Decorator,
        "lifetime" => Target::Storage,
        "invalidEscapeSequence" => Target::Invalid,
        "brace" | "bracket" | "parenthesis" | "comma" | "colon" | "semicolon" | "dot" | "angle"
        | "punctuation" => Target::Punctuation,
        _ => return None,
    })
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Failure {
    Malformed,
    Capacity,
    InvalidEdit,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Limits {
    pub max_tokens: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DeltaEdit<'a> {
    pub start: u32,
    pub delete_count: u32,
    pub data: &'a [u32],
}

/// Applies `full/delta` edits whose offsets all refer to the original `base`, last edit first,
/// like `applySemanticTokensDeltaEdits` (`semantic-tokens.ts` 85-86).
pub fn apply_delta(base: &[u32], edits: &[DeltaEdit<'_>]) -> Result<Vec<u32>, Failure> {
    let mut data = base.to_vec();
    for edit in edits.iter().rev() {
        let start = usize::try_from(edit.start).map_err(|_| Failure::InvalidEdit)?;
        let end = usize::try_from(edit.delete_count)
            .ok()
            .and_then(|count| start.checked_add(count))
            .filter(|end| *end <= base.len())
            .ok_or(Failure::InvalidEdit)?;
        data.splice(start..end, edit.data.iter().copied());
    }
    if !data.len().is_multiple_of(SEMANTIC_TOKEN_FIELDS) {
        return Err(Failure::InvalidEdit);
    }
    Ok(data)
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Token {
    pub bytes: Range<usize>,
    pub target: Target,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Layer {
    document: DocumentId,
    revision: u64,
    generation: u64,
    tokens: Vec<Token>,
}

struct LineText<'a> {
    line: usize,
    start: usize,
    slice: RopeSlice<'a>,
}

fn utf16_byte(text: &LineText<'_>, units: u64, rounds_up: bool) -> usize {
    let available = text.slice.len_utf16_cu();
    let units = usize::try_from(units).map_or(available, |units| units.min(available));
    let mut scalar = text.slice.utf16_cu_to_char(units);
    if rounds_up && text.slice.char_to_utf16_cu(scalar) < units {
        scalar += 1;
    }
    text.start + text.slice.char_to_byte(scalar)
}

/// Decodes a relative 5-tuple stream into byte ranges of `snapshot`, dropping tokens whose type
/// has no target, empty tokens, and tokens overlapping the previous kept one on the same line
/// (`semanticTokensProviderStyling.js` 145-180). Tokens stop at their line end.
pub fn decode(
    data: &[u32],
    legend: &[Option<Target>],
    snapshot: &DocumentSnapshot,
    limits: Limits,
) -> Result<Layer, Failure> {
    let (chunks, rest) = data.as_chunks::<SEMANTIC_TOKEN_FIELDS>();
    if !rest.is_empty() {
        return Err(Failure::Malformed);
    }
    if chunks.len() > limits.max_tokens {
        return Err(Failure::Capacity);
    }
    let rope = &snapshot.rope;
    let mut line = 0u64;
    let mut character = 0u64;
    let mut previous: Option<(u64, u64)> = None;
    let mut text: Option<LineText<'_>> = None;
    let mut tokens = Vec::new();
    for [delta_line, delta_start, length, kind, _] in chunks {
        line += u64::from(*delta_line);
        character = if *delta_line == 0 {
            character + u64::from(*delta_start)
        } else {
            u64::from(*delta_start)
        };
        let Some(target) = usize::try_from(*kind)
            .ok()
            .and_then(|kind| legend.get(kind).copied().flatten())
        else {
            continue;
        };
        let end = character + u64::from(*length);
        if *length == 0
            || previous
                .is_some_and(|(kept_line, kept_end)| kept_line == line && kept_end > character)
        {
            continue;
        }
        previous = Some((line, end));
        let Some(line_index) = usize::try_from(line)
            .ok()
            .filter(|line| *line < rope.len_lines())
        else {
            continue;
        };
        if text.as_ref().is_none_or(|text| text.line != line_index) {
            let range = line_content_range(snapshot, line_index);
            text = Some(LineText {
                line: line_index,
                start: range.start,
                slice: rope.byte_slice(range),
            });
        }
        let Some(text) = text.as_ref() else {
            continue;
        };
        let start = utf16_byte(text, character, false);
        let stop = utf16_byte(text, end, true);
        if start < stop {
            tokens.push(Token {
                bytes: start..stop,
                target,
            });
        }
    }
    Ok(Layer::new(snapshot.id, snapshot.revision, tokens))
}

fn deleted(token: &mut Range<usize>, deletion: Range<usize>) -> bool {
    let length = deletion.end - deletion.start;
    if token.end <= deletion.start {
        return true;
    }
    if token.start < deletion.start {
        token.end = if token.end > deletion.end {
            token.end - length
        } else {
            deletion.start
        };
        return true;
    }
    if token.start == deletion.start || token.start < deletion.end {
        if token.end <= deletion.end {
            return false;
        }
        token.end = deletion.start + (token.end - deletion.end);
        token.start = deletion.start;
        return true;
    }
    token.start -= length;
    token.end -= length;
    true
}

struct Insertion {
    at: usize,
    length: usize,
    has_line_break: bool,
    is_one_word_character: bool,
}

fn inserted(token: &mut Range<usize>, insertion: &Insertion) {
    if insertion.length == 0 || token.end < insertion.at {
        return;
    }
    if token.end == insertion.at {
        if insertion.is_one_word_character {
            token.end += 1;
        }
        return;
    }
    if token.start < insertion.at {
        token.end = if insertion.has_line_break {
            insertion.at
        } else {
            token.end + insertion.length
        };
        return;
    }
    if token.start == insertion.at && insertion.is_one_word_character {
        return;
    }
    token.start += insertion.length;
    token.end += insertion.length;
}

fn accept_span(tokens: &mut Vec<Token>, span: &ChangeSpan, after: Option<(&Rope, usize)>) {
    let insertion = Insertion {
        at: span.start_byte,
        length: span.new_end_byte - span.start_byte,
        has_line_break: span.new_end.line > span.start.line,
        is_one_word_character: span.new_end_byte - span.start_byte == 1
            && span.new_end.line == span.start.line
            && after
                .and_then(|(rope, at)| rope.get_byte(at))
                .is_some_and(|byte| byte.is_ascii_alphanumeric()),
    };
    tokens.retain_mut(|token| {
        if !deleted(&mut token.bytes, span.start_byte..span.old_end_byte) {
            return false;
        }
        inserted(&mut token.bytes, &insertion);
        true
    });
}

impl Layer {
    pub fn new(document: DocumentId, revision: u64, mut tokens: Vec<Token>) -> Self {
        tokens.sort_by_key(|token| token.bytes.start);
        Self {
            document,
            revision,
            generation: NEXT_LAYER_GENERATION.fetch_add(1, Ordering::Relaxed),
            tokens,
        }
    }

    pub fn document(&self) -> DocumentId {
        self.document
    }

    pub fn revision(&self) -> u64 {
        self.revision
    }

    pub fn generation(&self) -> u64 {
        self.generation
    }

    pub fn tokens(&self) -> &[Token] {
        &self.tokens
    }

    pub fn intersecting(&self, bytes: Range<usize>) -> impl Iterator<Item = &Token> {
        let first = self
            .tokens
            .partition_point(|token| token.bytes.end <= bytes.start);
        self.tokens[first..]
            .iter()
            .take_while(move |token| token.bytes.start < bytes.end)
    }

    pub fn target_at(&self, byte: usize) -> Option<Target> {
        self.intersecting(byte..byte + 1)
            .next()
            .map(|token| token.target)
    }

    /// Moves tokens through one change set like `SparseMultilineTokens.acceptEdit`
    /// (`sparseMultilineTokens.js` 75-78, 285-507). `after` is the text right after this change
    /// set when known; it decides whether one inserted word character grows a token.
    pub fn apply(&mut self, changes: &ChangeSet, after: Option<&Rope>) -> bool {
        if changes.revision_before != self.revision {
            return false;
        }
        let mut shift = 0isize;
        let positions = changes
            .spans
            .iter()
            .map(|span| {
                let at = span.start_byte.saturating_add_signed(shift);
                shift += span.new_end_byte as isize - span.old_end_byte as isize;
                at
            })
            .collect::<Vec<_>>();
        for (span, at) in changes.spans.iter().zip(positions).rev() {
            accept_span(&mut self.tokens, span, after.map(|rope| (rope, at)));
        }
        self.revision = changes.revision_after;
        true
    }

    pub fn tracking(&self, changes: ChangesSince<'_>, current: &Rope) -> Option<Cow<'_, Self>> {
        let ChangesSince::Tracked(changes) = changes else {
            return None;
        };
        let mut layer = Cow::Borrowed(self);
        let mut changes = changes.peekable();
        while let Some(set) = changes.next() {
            let after = changes.peek().is_none().then_some(current);
            if !layer.to_mut().apply(set, after) {
                return None;
            }
        }
        Some(layer)
    }
}

/// A decoded layer with the theme styles of its targets, as the editor surface paints it.
#[derive(Debug, Clone)]
pub struct Overlay {
    pub layer: Arc<Layer>,
    pub styles: Arc<[TokenStyle; TARGET_COUNT]>,
    pub style_generation: u64,
}

impl Overlay {
    pub fn style(&self, target: Target) -> TokenStyle {
        self.styles[target.index()]
    }
}

impl PartialEq for Overlay {
    fn eq(&self, other: &Self) -> bool {
        self.layer.generation == other.layer.generation
            && self.layer.revision == other.layer.revision
            && self.style_generation == other.style_generation
    }
}
