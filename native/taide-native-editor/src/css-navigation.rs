use std::collections::HashMap;
use std::ops::Range;

use crate::css_nodes::{Field, NodeType, Stylesheet};
use crate::css_parser::{self, reference};
use crate::css_scanner::Dialect;
use crate::document::EditorError;

const GLOBAL_SCOPE: usize = 0;
const DETACHED: isize = -1;
const ANIMATION_PROPERTIES: [&str; 2] = ["animation", "animation-name"];

#[derive(Debug, Clone, Copy)]
pub struct Limits {
    pub parser: css_parser::Limits,
    pub max_results: usize,
}

/// The `DocumentHighlightKind` the CSS language service reports for one occurrence.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HighlightKind {
    Read,
    Write,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Highlight {
    pub bytes: Range<usize>,
    pub kind: HighlightKind,
}

struct Scope {
    offset: isize,
    length: isize,
    first: HashMap<(String, u16), usize>,
    parent: Option<usize>,
    children: Vec<usize>,
}

impl Scope {
    fn new(offset: isize, length: isize, parent: Option<usize>) -> Self {
        Self {
            offset,
            length,
            first: HashMap::new(),
            parent,
            children: Vec::new(),
        }
    }

    fn end(&self) -> isize {
        self.offset.saturating_add(self.length)
    }
}

pub(crate) struct Symbol {
    pub(crate) node: usize,
    pub(crate) name: String,
    pub(crate) value: Option<String>,
    kind: u16,
}

/// The parsed stylesheet with the symbol scopes of `cssSymbolScope.js`, answering the navigation
/// requests of `cssNavigation.js` by byte offset.
pub struct Navigation<'a> {
    input: &'a str,
    stylesheet: Stylesheet,
    scopes: Vec<Scope>,
    symbols: Vec<Symbol>,
    max_results: usize,
}

fn is_body_declaration(kind: NodeType) -> bool {
    matches!(
        kind,
        NodeType::Ruleset
            | NodeType::CustomPropertySet
            | NodeType::If
            | NodeType::For
            | NodeType::Each
            | NodeType::While
            | NodeType::Else
            | NodeType::FunctionDeclaration
            | NodeType::ViewPort
            | NodeType::FontFace
            | NodeType::NestedProperties
            | NodeType::Keyframe
            | NodeType::KeyframeSelector
            | NodeType::Media
            | NodeType::Supports
            | NodeType::Layer
            | NodeType::PropertyAtRule
            | NodeType::Document
            | NodeType::Container
            | NodeType::Page
            | NodeType::PageBoxMarginBox
            | NodeType::MixinContentDeclaration
            | NodeType::MixinDeclaration
            | NodeType::UnknownAtRule
    )
}

fn find_first(scopes: &[Scope], children: &[usize], end: isize) -> usize {
    let mut low = 0;
    let mut high = children.len();
    while low < high {
        let middle = (low + high) / 2;
        if scopes[children[middle]].offset > end {
            high = middle;
        } else {
            low = middle + 1;
        }
    }
    low
}

impl<'a> Navigation<'a> {
    pub fn new(input: &'a str, dialect: Dialect, limits: Limits) -> Result<Self, EditorError> {
        let stylesheet = css_parser::parse(input, dialect, limits.parser)?;
        let mut navigation = Self {
            input,
            stylesheet,
            scopes: vec![Scope::new(0, isize::MAX, None)],
            symbols: Vec::new(),
            max_results: limits.max_results,
        };
        navigation.build_scopes();
        Ok(navigation)
    }

    fn text(&self, node: usize) -> &'a str {
        self.stylesheet.text(self.input, node)
    }

    fn field(&self, node: usize, field: Field) -> Option<usize> {
        self.stylesheet.node(node).field(field)
    }

    fn field_text(&self, node: usize, field: Field) -> &'a str {
        self.field(node, field).map_or("", |child| self.text(child))
    }

    fn get_parent(&self, node: usize) -> Option<usize> {
        self.stylesheet.get_parent(node)
    }

    fn matches(&self, node: usize, text: &str) -> bool {
        self.stylesheet.node(node).bytes().is_some() && self.text(node) == text
    }

    fn utf16_length(&self, node: usize) -> isize {
        let node = self.stylesheet.node(node);
        match node.bytes().and_then(|bytes| self.input.get(bytes)) {
            Some(text) => text.encode_utf16().count() as isize,
            None => node.length,
        }
    }

    fn find_scope(&self, scope: usize, offset: isize, length: isize) -> Option<usize> {
        let current = &self.scopes[scope];
        let encloses = current.offset <= offset && current.end() > offset.saturating_add(length);
        (encloses || (current.offset == offset && current.length == length))
            .then(|| self.find_in_scope(scope, offset, length))
    }

    fn find_in_scope(&self, scope: usize, offset: isize, length: isize) -> usize {
        let end = offset.saturating_add(length);
        let mut current = scope;
        loop {
            let children = &self.scopes[current].children;
            let index = find_first(&self.scopes, children, end);
            if index == 0 {
                return current;
            }
            let candidate = &self.scopes[children[index - 1]];
            if candidate.offset <= offset && candidate.end() >= end {
                current = children[index - 1];
            } else {
                return current;
            }
        }
    }

    fn push_symbol(
        &mut self,
        scope: usize,
        node: usize,
        name: &str,
        value: Option<&str>,
        kind: u16,
    ) {
        let symbol = self.symbols.len();
        self.symbols.push(Symbol {
            node,
            name: name.to_owned(),
            value: value.map(str::to_owned),
            kind,
        });
        self.scopes[scope]
            .first
            .entry((name.to_owned(), kind))
            .or_insert(symbol);
    }

    fn add_symbol(&mut self, node: usize, name: &str, value: Option<&str>, kind: u16) {
        let target = self.stylesheet.node(node);
        if target.offset == DETACHED {
            return;
        }
        if let Some(scope) = self.find_scope(GLOBAL_SCOPE, target.offset, target.length) {
            self.push_symbol(scope, node, name, value, kind);
        }
    }

    fn add_scope(&mut self, node: usize) -> Option<usize> {
        let target = self.stylesheet.node(node);
        if target.offset == DETACHED {
            return None;
        }
        let (offset, length) = (target.offset, target.length);
        let current = self.find_scope(GLOBAL_SCOPE, offset, length)?;
        if self.scopes[current].offset == offset && self.scopes[current].length == length {
            return Some(current);
        }
        let scope = self.scopes.len();
        self.scopes.push(Scope::new(offset, length, Some(current)));
        self.scopes[current].children.push(scope);
        Some(scope)
    }

    fn add_symbol_to_child_scope(&mut self, scope_node: usize, node: usize, kind: u16) {
        if self.stylesheet.node(scope_node).offset == DETACHED {
            return;
        }
        let name = self.text(node);
        if let Some(scope) = self.add_scope(scope_node) {
            self.push_symbol(scope, node, name, None, kind);
        }
    }

    fn build_scopes(&mut self) {
        let mut pending = vec![self.stylesheet.root];
        while let Some(index) = pending.pop() {
            self.visit(index);
            pending.extend(self.stylesheet.node(index).children.iter().rev().copied());
        }
    }

    fn visit(&mut self, index: usize) {
        match self.stylesheet.node(index).kind {
            NodeType::Keyframe => {
                let name = self.field_text(index, Field::Identifier);
                self.add_symbol(index, name, None, reference::KEYFRAME);
            }
            NodeType::CustomPropertyDeclaration => {
                if let Some(property) = self.field(index, Field::Property)
                    && self.stylesheet.node(property).offset != DETACHED
                {
                    let name = self.stylesheet.property_name(self.input, property);
                    let value = self.field_text(index, Field::Value);
                    self.push_symbol(
                        GLOBAL_SCOPE,
                        property,
                        name,
                        Some(value),
                        reference::VARIABLE,
                    );
                }
            }
            NodeType::VariableDeclaration => {
                let name = self.field_text(index, Field::Variable);
                let value = self
                    .field(index, Field::Value)
                    .map(|value| self.text(value));
                self.add_symbol(index, name, value, reference::VARIABLE);
            }
            NodeType::Ruleset => {
                let node = self.stylesheet.node(index);
                let Some(scope) = self.find_scope(GLOBAL_SCOPE, node.offset, node.length) else {
                    return;
                };
                let selectors = self
                    .field(index, Field::Selectors)
                    .map(|list| self.stylesheet.node(list).children.clone())
                    .unwrap_or_default();
                for selector in selectors {
                    let node = self.stylesheet.node(selector);
                    if node.kind == NodeType::Selector && node.children.len() == 1 {
                        let name = self.text(node.children[0]);
                        self.push_symbol(scope, selector, name, None, reference::RULE);
                    }
                }
            }
            NodeType::MixinDeclaration => {
                let name = self.field_text(index, Field::Identifier);
                self.add_symbol(index, name, None, reference::MIXIN);
            }
            NodeType::FunctionDeclaration => {
                let name = self.field_text(index, Field::Identifier);
                self.add_symbol(index, name, None, reference::FUNCTION);
            }
            NodeType::FunctionParameter => {
                if let Some(scope_node) = self
                    .get_parent(index)
                    .and_then(|parent| self.field(parent, Field::Declarations))
                {
                    let name = self.field_text(index, Field::Identifier);
                    let value = self
                        .field(index, Field::DefaultValue)
                        .map(|value| self.text(value));
                    if self.stylesheet.node(scope_node).offset != DETACHED
                        && let Some(scope) = self.add_scope(scope_node)
                    {
                        self.push_symbol(scope, index, name, value, reference::VARIABLE);
                    }
                }
            }
            NodeType::Declarations => {
                self.add_scope(index);
            }
            NodeType::For => {
                if let Some(scope_node) = self.field(index, Field::Declarations)
                    && let Some(variable) = self.field(index, Field::Variable)
                {
                    self.add_symbol_to_child_scope(scope_node, variable, reference::VARIABLE);
                }
            }
            NodeType::Each => {
                if let Some(scope_node) = self.field(index, Field::Declarations) {
                    let variables = self
                        .field(index, Field::Variables)
                        .map(|list| self.stylesheet.node(list).children.clone())
                        .unwrap_or_default();
                    for variable in variables {
                        self.add_symbol_to_child_scope(scope_node, variable, reference::VARIABLE);
                    }
                }
            }
            _ => {}
        }
    }

    fn find_parent(&self, node: usize, kinds: &[NodeType]) -> Option<usize> {
        let mut current = Some(node);
        while let Some(index) = current {
            if kinds.contains(&self.stylesheet.node(index).kind) {
                return Some(index);
            }
            current = self.stylesheet.node(index).parent;
        }
        None
    }

    fn parent_declaration(&self, node: usize) -> Option<usize> {
        let declaration = self.find_parent(node, &[NodeType::Declaration])?;
        let value = self.stylesheet.node(self.field(declaration, Field::Value)?);
        let target = self.stylesheet.node(node);
        (value.offset <= target.offset && value.end() >= target.end()).then_some(declaration)
    }

    fn reference_types(&self, index: usize) -> Option<u16> {
        let node = self.stylesheet.node(index);
        match node.kind {
            NodeType::Identifier => {
                if node.references != 0 {
                    return Some(node.references);
                }
                if node.is_custom_property {
                    return Some(reference::VARIABLE);
                }
                if let Some(declaration) = self.parent_declaration(index)
                    && ANIMATION_PROPERTIES.contains(
                        &self
                            .stylesheet
                            .non_prefixed_property_name(self.input, declaration)
                            .as_str(),
                    )
                    && self
                        .field(declaration, Field::Value)
                        .is_some_and(|value| self.stylesheet.node(value).offset == node.offset)
                {
                    return Some(reference::KEYFRAME);
                }
            }
            NodeType::VariableName => return Some(reference::VARIABLE),
            _ => {}
        }
        self.find_parent(index, &[NodeType::Selector, NodeType::ExtendsReference])
            .map(|_| reference::RULE)
    }

    fn lookup(&self, scope_node: usize, name: &str, types: u16) -> Option<usize> {
        let node = self.stylesheet.node(scope_node);
        let mut scope = self.find_scope(GLOBAL_SCOPE, node.offset, node.length);
        while let Some(current) = scope {
            for bit in 0..u16::BITS {
                let kind = 1u16 << bit;
                if types & kind != 0
                    && let Some(&symbol) = self.scopes[current].first.get(&(name.to_owned(), kind))
                {
                    return Some(symbol);
                }
            }
            scope = self.scopes[current].parent;
        }
        None
    }

    fn internal_find_symbol(&self, index: usize, types: u16) -> Option<usize> {
        let mut scope_node = Some(index);
        if let Some(parent) = self.stylesheet.node(index).parent {
            let owner = self.get_parent(parent);
            match self.stylesheet.node(parent).kind {
                NodeType::FunctionParameter => {
                    if let Some(owner) =
                        owner.filter(|owner| is_body_declaration(self.stylesheet.node(*owner).kind))
                    {
                        scope_node = self.field(owner, Field::Declarations);
                    }
                }
                NodeType::FunctionArgument => {
                    if let Some(function) = owner
                        .filter(|owner| self.stylesheet.node(*owner).kind == NodeType::Function)
                        && let Some(identifier) = self.field(function, Field::Identifier)
                        && let Some(symbol) =
                            self.internal_find_symbol(identifier, reference::FUNCTION)
                    {
                        scope_node = self.field(self.symbols[symbol].node, Field::Declarations);
                    }
                }
                _ => {}
            }
        }
        self.lookup(scope_node?, self.text(index), types)
    }

    fn skip_interpolation(&self, mut index: usize) -> Option<usize> {
        while self.stylesheet.node(index).kind == NodeType::Interpolation {
            index = self.get_parent(index)?;
        }
        Some(index)
    }

    fn find_symbol_from_node(&self, index: usize) -> Option<usize> {
        let index = self.skip_interpolation(index)?;
        let types = self.reference_types(index)?;
        self.internal_find_symbol(index, types)
    }

    fn matches_symbol(&self, candidate: usize, symbol: usize) -> bool {
        let Some(index) = self.skip_interpolation(candidate) else {
            return false;
        };
        let Symbol { name, kind, .. } = &self.symbols[symbol];
        if !self.matches(index, name) {
            return false;
        }
        let Some(types) = self
            .reference_types(index)
            .filter(|types| types & kind != 0)
        else {
            return false;
        };
        self.internal_find_symbol(index, types) == Some(symbol)
    }

    fn node_at_offset(&self, offset: usize) -> Option<usize> {
        let offset = isize::try_from(offset).ok()?;
        let root = self.stylesheet.node(self.stylesheet.root);
        if offset < root.offset || offset > root.end() {
            return None;
        }
        let mut candidate: Option<(usize, isize)> = None;
        let mut pending = vec![self.stylesheet.root];
        while let Some(index) = pending.pop() {
            let node = self.stylesheet.node(index);
            let descend = if node.offset == DETACHED && node.length == DETACHED {
                true
            } else if node.offset <= offset && node.end() >= offset {
                let length = self.utf16_length(index);
                if candidate.is_none_or(|(_, shortest)| length <= shortest) {
                    candidate = Some((index, length));
                }
                true
            } else {
                false
            };
            if descend {
                pending.extend(node.children.iter().rev().copied());
            }
        }
        candidate.map(|(index, _)| index)
    }

    pub(crate) fn stylesheet(&self) -> &Stylesheet {
        &self.stylesheet
    }

    pub(crate) fn symbol(&self, index: usize) -> &Symbol {
        &self.symbols[index]
    }

    /// `getNodePath`: the nodes from the root down to the shortest node at the byte offset.
    pub(crate) fn node_path(&self, offset: usize) -> Vec<usize> {
        let mut path = Vec::new();
        let mut current = self.node_at_offset(offset);
        while let Some(index) = current {
            path.push(index);
            current = self.stylesheet.node(index).parent;
        }
        path.reverse();
        path
    }

    /// `findSymbolsAtOffset`: the symbols of `kind` in the scopes around the byte offset, the
    /// innermost scope first and only the first symbol of each name.
    pub(crate) fn symbols_at(&self, offset: usize, kind: u16) -> Vec<usize> {
        let offset = isize::try_from(offset).unwrap_or(isize::MAX);
        let mut names = std::collections::HashSet::new();
        let mut result = Vec::new();
        let mut scope = self.find_scope(GLOBAL_SCOPE, offset, 0);
        while let Some(current) = scope {
            let mut symbols = self.scopes[current]
                .first
                .iter()
                .filter(|((_, symbol_kind), _)| *symbol_kind == kind)
                .map(|(_, symbol)| *symbol)
                .collect::<Vec<_>>();
            symbols.sort_unstable();
            for symbol in symbols {
                if names.insert(self.symbols[symbol].name.as_str()) {
                    result.push(symbol);
                }
            }
            scope = self.scopes[current].parent;
        }
        result
    }

    fn highlight_node(&self, offset: usize) -> Option<usize> {
        let index = self.node_at_offset(offset)?;
        let node = self.stylesheet.node(index);
        if matches!(node.kind, NodeType::Stylesheet | NodeType::Declarations) {
            return None;
        }
        if node.kind == NodeType::Identifier
            && let Some(parent) = node.parent
            && self.stylesheet.node(parent).kind == NodeType::ClassSelector
        {
            return Some(parent);
        }
        Some(index)
    }

    fn bytes(&self, index: usize) -> Range<usize> {
        let node = self.stylesheet.node(index);
        let clamp = |offset: isize| {
            usize::try_from(offset).map_or(0, |offset| offset.min(self.input.len()))
        };
        let start = clamp(node.offset);
        start..clamp(node.end()).max(start)
    }

    fn highlight_kind(&self, index: usize) -> HighlightKind {
        let node = self.stylesheet.node(index);
        if node.kind == NodeType::Selector {
            return HighlightKind::Write;
        }
        let Some(parent) = node.parent.map(|parent| self.stylesheet.node(parent)) else {
            return HighlightKind::Read;
        };
        if node.kind == NodeType::Identifier
            && parent.kind == NodeType::Property
            && node.is_custom_property
        {
            return HighlightKind::Write;
        }
        match parent.kind {
            NodeType::FunctionDeclaration
            | NodeType::MixinDeclaration
            | NodeType::Keyframe
            | NodeType::VariableDeclaration
            | NodeType::FunctionParameter => HighlightKind::Write,
            _ => HighlightKind::Read,
        }
    }

    fn check_offset(&self, offset: usize) -> Result<(), EditorError> {
        if offset > self.input.len() || !self.input.is_char_boundary(offset) {
            return Err(EditorError::InvalidBoundary);
        }
        Ok(())
    }

    /// `findDocumentHighlights`: the occurrences of the symbol (or, without one, of the same node
    /// kind and text) at the byte offset, in document order.
    pub fn highlights(&self, offset: usize) -> Result<Vec<Highlight>, EditorError> {
        self.check_offset(offset)?;
        let Some(node) = self.highlight_node(offset) else {
            return Ok(Vec::new());
        };
        let symbol = self.find_symbol_from_node(node);
        let name = self.text(node);
        let kind = self.stylesheet.node(node).kind;
        let mut result = Vec::new();
        let mut pending = vec![self.stylesheet.root];
        while let Some(candidate) = pending.pop() {
            let matched = match symbol {
                Some(symbol) => self.matches_symbol(candidate, symbol),
                None => {
                    self.stylesheet.node(candidate).kind == kind && self.matches(candidate, name)
                }
            };
            if matched {
                if result.len() >= self.max_results {
                    return Err(EditorError::Capacity);
                }
                result.push(Highlight {
                    bytes: self.bytes(candidate),
                    kind: self.highlight_kind(candidate),
                });
                if symbol.is_some() {
                    continue;
                }
            }
            pending.extend(
                self.stylesheet
                    .node(candidate)
                    .children
                    .iter()
                    .rev()
                    .copied(),
            );
        }
        Ok(result)
    }

    /// `findDefinition`: the declaring node of the symbol at the byte offset.
    pub fn definition(&self, offset: usize) -> Result<Option<Range<usize>>, EditorError> {
        self.check_offset(offset)?;
        Ok(self
            .node_at_offset(offset)
            .and_then(|node| self.find_symbol_from_node(node))
            .map(|symbol| self.bytes(self.symbols[symbol].node)))
    }
}
