use std::borrow::Cow;
use std::collections::HashSet;
use std::ops::Range;

use lsp_types::{Command, CompletionItemKind};

use crate::css_data::{self, Property, SassFunction, SassProposal};
use crate::css_navigation::{self, Navigation};
use crate::css_nodes::{Field, Node, NodeType, Stylesheet};
use crate::css_parser::{self, reference};
use crate::css_scanner::Dialect;
use crate::document::EditorError;

const WORD_STOPS: &[u8] = b" \t\n\r\":{[()]},*>+";
const SORT_ENUMS: &str = " ";
const SORT_NORMAL: &str = "d";
const SORT_VENDOR_PREFIXED: &str = "x";
const SORT_TERM: &str = "y";
const SORT_VARIABLE: &str = "z";
const SORT_TO_END: &str = "z";
const TRIGGER_SUGGEST: &str = "editor.action.triggerSuggest";
const TRIGGER_SUGGEST_TITLE: &str = "Suggest";
const MAX_RELEVANCE: i32 = 99;
const SORT_RELEVANCE_BASE: i32 = 255;
const VENDOR_PREFIX: char = '-';
const VARIABLE_PREFIX: char = '$';
const AT_PREFIX: char = '@';
const CLASS_PREFIX: char = '.';
const CUSTOM_PROPERTY_PREFIX: &str = "--";
const VAR_FUNCTION: &str = "var";
const PSEUDO_CLASS_VENDOR_PREFIX: &str = ":-";
const PSEUDO_ELEMENT_VENDOR_PREFIX: &str = "::-";
const PROPERTY_SEPARATOR: &str = ": ";
const SNIPPET_SEMICOLON: &str = "$0;";
const EMPTY_PARENTHESES: &str = "()";
const CURSOR_PARENTHESES: &str = "($1)";
const INTERPOLATION_OPEN_BYTES: isize = 2;
const LIMITED_STRING_UNITS: usize = 140;
const ELLIPSIS: char = '\u{2026}';
const DEFAULT_NUMBER: &str = "0";
const SASS_ARGUMENT_PREFIX: &str = "argument from '";
const COLOR_FUNCTION_NAMES: [&str; 5] = ["rgb", "rgba", "hsl", "hsla", "hwb"];
const COLOR_KEYWORD_NAMES: [&str; 2] = ["currentColor", "transparent"];
const HEX_COLOR_LENGTHS: [usize; 4] = [3, 4, 6, 8];
const MAX_ARRAY_INDEX: u64 = u32::MAX as u64 - 1;

#[derive(Debug, Clone, Copy)]
pub struct Limits {
    pub parser: css_parser::Limits,
    pub max_items: usize,
}

/// A completion documentation of the CSS language service: a plain string or markdown content.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Documentation {
    Plain(Cow<'static, str>),
    Markdown(Cow<'static, str>),
}

/// One completion item of `doComplete`.
#[derive(Debug, Clone, PartialEq)]
pub struct Item {
    pub label: String,
    pub kind: CompletionItemKind,
    pub detail: Option<String>,
    pub documentation: Option<Documentation>,
    pub sort_text: Option<String>,
    pub insert_text: String,
    /// The byte range the text edit replaces; `None` for an item without a text edit, which the
    /// editor inserts over the word before the cursor.
    pub range: Option<Range<usize>>,
    pub snippet: bool,
    pub command: Option<Command>,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Completion {
    pub items: Vec<Item>,
    pub is_incomplete: bool,
}

#[derive(Default)]
struct KeySet {
    keys: Vec<String>,
    seen: HashSet<String>,
}

impl KeySet {
    fn add(&mut self, key: &str) {
        if self.seen.insert(key.to_owned()) {
            self.keys.push(key.to_owned());
        }
    }

    fn remove(&mut self, key: &str) {
        if self.seen.remove(key) {
            self.keys.retain(|candidate| candidate != key);
        }
    }

    fn entries(self) -> Vec<String> {
        let index = |key: &str| {
            let canonical = key == "0" || (!key.starts_with('0') && !key.is_empty());
            (canonical && key.bytes().all(|byte| byte.is_ascii_digit()))
                .then(|| key.parse::<u64>().ok())
                .flatten()
                .filter(|value| *value <= MAX_ARRAY_INDEX)
        };
        let mut indices = self
            .keys
            .iter()
            .filter_map(|key| index(key).map(|value| (value, key.clone())))
            .collect::<Vec<_>>();
        indices.sort_unstable();
        indices
            .into_iter()
            .map(|(_, key)| key)
            .chain(self.keys.into_iter().filter(|key| index(key).is_none()))
            .collect()
    }
}

fn plain(text: &'static str) -> Option<Documentation> {
    Some(Documentation::Plain(Cow::Borrowed(text)))
}

fn markdown(text: Option<&'static str>) -> Option<Documentation> {
    text.map(|text| Documentation::Markdown(Cow::Borrowed(text)))
}

fn data_documentation(documentation: Option<css_data::Documentation>) -> Option<Documentation> {
    match documentation? {
        css_data::Documentation::Plain(text) => plain(text),
        css_data::Documentation::Markdown(text) => markdown(Some(text)),
    }
}

fn retrigger() -> Command {
    Command {
        title: TRIGGER_SUGGEST_TITLE.to_owned(),
        command: TRIGGER_SUGGEST.to_owned(),
        arguments: None,
    }
}

fn move_cursor_inside_parenthesis(text: &str) -> String {
    match text.strip_suffix(EMPTY_PARENTHESES) {
        Some(name) => format!("{name}{CURSOR_PARENTHESES}"),
        None => text.to_owned(),
    }
}

fn limited_string(text: &str) -> String {
    if text.encode_utf16().count() < LIMITED_STRING_UNITS {
        return text.to_owned();
    }
    let mut units = 0;
    let mut result = String::new();
    for character in text.chars() {
        units += character.len_utf16();
        if units > LIMITED_STRING_UNITS {
            break;
        }
        result.push(character);
    }
    result.push(ELLIPSIS);
    result
}

/// `isColorString`: a hex color of 3, 4, 6 or 8 digits, a named color or a color keyword.
pub(crate) fn is_color_string(text: &str) -> bool {
    let hex = text.strip_prefix('#').is_some_and(|digits| {
        HEX_COLOR_LENGTHS.contains(&digits.len())
            && digits.bytes().all(|byte| byte.is_ascii_hexdigit())
    });
    hex || css_data::COLORS
        .iter()
        .any(|(name, _)| name.eq_ignore_ascii_case(text))
        || COLOR_KEYWORD_NAMES
            .iter()
            .any(|name| name.eq_ignore_ascii_case(text))
}

fn sass_snippet(func: &str) -> String {
    let bytes = func.as_bytes();
    let mut result = String::new();
    let mut tab_stop = 1;
    let mut index = 0;
    while index < bytes.len() {
        let start = index;
        let mut cursor = index;
        if bytes[cursor] == b'[' {
            cursor += 1;
        }
        if bytes.get(cursor) == Some(&b'$') {
            let name_start = cursor;
            cursor += 1;
            while bytes
                .get(cursor)
                .is_some_and(|byte| byte.is_ascii_alphanumeric() || *byte == b'_')
            {
                cursor += 1;
            }
            if cursor > name_start + 1 {
                let name = &func[name_start..cursor];
                if bytes.get(cursor) == Some(&b']') {
                    cursor += 1;
                }
                let default = css_data::SASS_VARIABLE_DEFAULTS
                    .iter()
                    .find(|(key, _)| *key == name)
                    .map_or("", |(_, value)| value);
                result.push_str(&format!("\\{name}: ${{{tab_stop}:{default}}}"));
                tab_stop += 1;
                index = cursor;
                continue;
            }
        }
        let character = func[start..].chars().next().unwrap_or_default();
        result.push(character);
        index = start + character.len_utf8().max(1);
    }
    result
}

fn property(name: &str) -> Option<&'static Property> {
    css_data::PROPERTY_ENTRIES
        .iter()
        .find(|property| property.name == name)
}

struct Completer<'n, 'a> {
    navigation: &'n Navigation<'a>,
    sheet: &'n Stylesheet,
    input: &'a str,
    scss: bool,
    offset: usize,
    word_start: usize,
    path: Vec<usize>,
    items: Vec<Item>,
    is_incomplete: bool,
    failed: bool,
}

impl<'a> Completer<'_, 'a> {
    fn node(&self, index: usize) -> &Node {
        self.sheet.node(index)
    }

    fn kind(&self, index: usize) -> NodeType {
        self.node(index).kind
    }

    fn at(&self) -> isize {
        self.offset as isize
    }

    fn text(&self, index: usize) -> &'a str {
        self.sheet.text(self.input, index)
    }

    fn field(&self, index: usize, field: Field) -> Option<usize> {
        self.node(index).field(field)
    }

    fn children_of(&self, index: Option<usize>) -> &[usize] {
        index.map_or(&[], |index| self.node(index).children.as_slice())
    }

    fn matches(&self, index: usize, text: &str) -> bool {
        self.node(index).bytes().is_some() && self.text(index) == text
    }

    fn find_parent(&self, index: usize, kinds: &[NodeType]) -> Option<usize> {
        let mut current = Some(index);
        while let Some(node) = current {
            if kinds.contains(&self.kind(node)) {
                return Some(node);
            }
            current = self.node(node).parent;
        }
        None
    }

    fn first_child_before(&self, index: usize) -> Option<usize> {
        self.node(index)
            .children
            .iter()
            .rev()
            .copied()
            .find(|child| self.node(*child).offset <= self.at())
    }

    fn word(&self) -> &'a str {
        &self.input[self.word_start..self.offset]
    }

    fn has_character(&self, index: Option<usize>, character: u8) -> bool {
        index.is_some_and(|index| self.input.as_bytes().get(index) == Some(&character))
    }

    fn is_nested(&self, rule_set: usize) -> bool {
        self.node(rule_set)
            .parent
            .and_then(|parent| self.find_parent(parent, &[NodeType::Declarations]))
            .is_some()
    }

    fn is_declaration(&self, index: usize) -> bool {
        matches!(
            self.kind(index),
            NodeType::Declaration | NodeType::CustomPropertyDeclaration
        )
    }

    fn same_line(&self, range: &Range<usize>) -> bool {
        let bytes = self.input.as_bytes();
        !(range.start..range.end).any(|index| {
            bytes[index] == b'\n' || (bytes[index] == b'\r' && bytes.get(index + 1) != Some(&b'\n'))
        })
    }

    fn range(&self, existing: Option<usize>) -> Range<usize> {
        if let Some(existing) = existing {
            let node = self.node(existing);
            if node.offset <= self.at() && self.at() <= node.end() {
                let end = if node.end() != -1 {
                    usize::try_from(node.end()).ok()
                } else {
                    Some(self.offset)
                };
                if let (Ok(start), Some(end)) = (usize::try_from(node.offset), end)
                    && start <= end
                    && end <= self.input.len()
                    && self.same_line(&(start..end))
                {
                    return start..end;
                }
            }
        }
        self.word_start..self.offset
    }

    fn edit(
        &self,
        label: impl Into<String>,
        kind: CompletionItemKind,
        existing: Option<usize>,
        insert_text: impl Into<String>,
    ) -> Item {
        Item {
            label: label.into(),
            kind,
            detail: None,
            documentation: None,
            sort_text: None,
            insert_text: insert_text.into(),
            range: Some(self.range(existing)),
            snippet: false,
            command: None,
        }
    }

    fn push_keyword_table(
        &mut self,
        table: &'static [(&'static str, &'static str)],
        kind: CompletionItemKind,
        existing: Option<usize>,
    ) {
        for (name, description) in table {
            let mut item = self.edit(*name, kind, existing, *name);
            item.documentation = plain(description);
            self.items.push(item);
        }
    }

    fn push_function_table(
        &mut self,
        table: &'static [(&'static str, &'static str)],
        existing: Option<usize>,
    ) {
        for (name, description) in table {
            let insert_text = move_cursor_inside_parenthesis(name);
            let snippet = insert_text != *name;
            let mut item = self.edit(*name, CompletionItemKind::FUNCTION, existing, insert_text);
            item.documentation = plain(description);
            item.snippet = snippet;
            self.items.push(item);
        }
    }

    fn run(&mut self) {
        let path = self.path.clone();
        for &node in path.iter().rev() {
            if !self.complete_node(node) {
                continue;
            }
            if !self.items.is_empty() || self.at() > self.node(node).offset {
                return;
            }
        }
        self.stylesheet();
        if self.items.is_empty() && self.scss && self.word().starts_with(VARIABLE_PREFIX) {
            self.variables(None);
        }
    }

    fn complete_node(&mut self, node: usize) -> bool {
        let parent = self.node(node).parent;
        match self.kind(node) {
            NodeType::Property => self.declaration_property(self.sheet.get_parent(node)),
            NodeType::Expression => {
                if parent.is_some_and(|parent| self.kind(parent) == NodeType::Interpolation) {
                    self.variables(None);
                } else {
                    self.expression(node);
                }
            }
            NodeType::SimpleSelector => {
                if let Some(parent) =
                    self.find_parent(node, &[NodeType::ExtendsReference, NodeType::Ruleset])
                {
                    if self.kind(parent) == NodeType::ExtendsReference {
                        self.extends_reference(Some(node));
                    } else {
                        self.selector(Some(parent), self.is_nested(parent));
                    }
                }
            }
            NodeType::FunctionArgument => {
                self.function_argument(Some(node), self.sheet.get_parent(node))
            }
            NodeType::Declarations => self.declarations(Some(node)),
            NodeType::VariableDeclaration => self.variable_declaration(node),
            NodeType::Ruleset => self.rule_set(node),
            NodeType::Interpolation => {
                if self.at() >= self.node(node).offset + INTERPOLATION_OPEN_BYTES {
                    self.variables(None);
                }
            }
            NodeType::FunctionDeclaration => {
                if let Some(declarations) = self.field(node, Field::Declarations)
                    && self.node(declarations).offset < self.at()
                    && self.at() < self.node(declarations).end()
                {
                    self.terms(None, None);
                }
            }
            NodeType::MixinReference => {
                for symbol in self.navigation.symbols_at(self.offset, reference::MIXIN) {
                    let declaration = self.navigation.symbol(symbol).node;
                    if self.kind(declaration) == NodeType::MixinDeclaration {
                        let item = self.term(symbol, None);
                        self.items.push(item);
                    }
                }
            }
            NodeType::Function => self.function_argument(None, Some(node)),
            NodeType::Supports => self.supports(node),
            NodeType::SupportsCondition => self.supports_condition(node),
            NodeType::ExtendsReference => self.extends_reference(None),
            NodeType::URILiteral => {}
            _ if parent.is_none() => self.top_level(),
            NodeType::StringLiteral
                if parent.is_some_and(|parent| self.is_import_path_parent(self.kind(parent))) =>
            {
                self.import_path(node)
            }
            _ => return false,
        }
        true
    }

    fn is_import_path_parent(&self, kind: NodeType) -> bool {
        kind == NodeType::Import || (self.scss && matches!(kind, NodeType::Forward | NodeType::Use))
    }

    fn declaration_property(&mut self, declaration: Option<usize>) {
        if self.scss {
            self.push_sass_proposals(css_data::SASS_AT_DIRECTIVES);
            self.selector(None, true);
        }
        self.properties(declaration);
    }

    fn properties(&mut self, declaration: Option<usize>) {
        if declaration.is_some_and(|declaration| !self.is_declaration(declaration)) {
            self.failed = true;
            return;
        }
        let range = match declaration {
            Some(declaration) => self.range(self.field(declaration, Field::Property)),
            None => self.range(None),
        };
        for entry in css_data::PROPERTY_ENTRIES {
            let mut insert_text = entry.name.to_owned();
            let mut retrigger_value = false;
            match declaration {
                Some(declaration) => {
                    if self.node(declaration).colon.is_none() {
                        insert_text.push_str(PROPERTY_SEPARATOR);
                        retrigger_value = true;
                    }
                    if self.node(declaration).semicolon.is_none() && self.offset >= range.end {
                        insert_text.push_str(SNIPPET_SEMICOLON);
                    }
                }
                None => {
                    insert_text.push_str(PROPERTY_SEPARATOR);
                    insert_text.push_str(SNIPPET_SEMICOLON);
                    retrigger_value = true;
                }
            }
            let relevance = entry.relevance.clamp(0, MAX_RELEVANCE);
            let prefix = if entry.name.starts_with(VENDOR_PREFIX) {
                SORT_VENDOR_PREFIXED
            } else {
                SORT_NORMAL
            };
            self.items.push(Item {
                label: entry.name.to_owned(),
                kind: CompletionItemKind::PROPERTY,
                detail: None,
                documentation: markdown(entry.documentation),
                sort_text: Some(format!("{prefix}_{:x}", SORT_RELEVANCE_BASE - relevance)),
                insert_text,
                range: Some(range.clone()),
                snippet: true,
                command: (retrigger_value && entry.restrictions.is_some()).then(retrigger),
            });
        }
    }

    fn declaration_value(&mut self, declaration: usize) {
        let name = self.sheet.full_property_name(self.input, declaration);
        let entry = property(&name);
        let mut existing = self.field(declaration, Field::Value);
        while let Some(node) = existing
            && !self.node(node).children.is_empty()
        {
            existing = self.sheet.find_child_at_offset(node, self.at(), false);
        }
        match entry {
            Some(entry) => {
                for restriction in entry.restrictions.unwrap_or_default() {
                    match *restriction {
                        "color" => self.colors(existing),
                        "position" => self.push_keyword_table(
                            css_data::POSITION_KEYWORDS,
                            CompletionItemKind::VALUE,
                            existing,
                        ),
                        "repeat" => self.push_keyword_table(
                            css_data::REPEAT_STYLE_KEYWORDS,
                            CompletionItemKind::VALUE,
                            existing,
                        ),
                        "line-style" => self.push_keyword_table(
                            css_data::LINE_STYLE_KEYWORDS,
                            CompletionItemKind::VALUE,
                            existing,
                        ),
                        "line-width" => {
                            for keyword in css_data::LINE_WIDTH_KEYWORDS {
                                let item = self.edit(
                                    *keyword,
                                    CompletionItemKind::VALUE,
                                    existing,
                                    *keyword,
                                );
                                self.items.push(item);
                            }
                        }
                        "geometry-box" => self.push_keyword_table(
                            css_data::GEOMETRY_BOX_KEYWORDS,
                            CompletionItemKind::VALUE,
                            existing,
                        ),
                        "box" => self.push_keyword_table(
                            css_data::BOX_KEYWORDS,
                            CompletionItemKind::VALUE,
                            existing,
                        ),
                        "image" => self.push_function_table(css_data::IMAGE_FUNCTIONS, existing),
                        "timing-function" => self
                            .push_function_table(css_data::TRANSITION_TIMING_FUNCTIONS, existing),
                        "shape" => {
                            self.push_function_table(css_data::BASIC_SHAPE_FUNCTIONS, existing)
                        }
                        _ => {}
                    }
                }
                self.value_enums(entry, existing);
                self.css_wide_keywords(existing);
                self.units(entry, existing);
            }
            None => {
                for value in self.collect_values(declaration) {
                    let item = self.edit(value.clone(), CompletionItemKind::VALUE, existing, value);
                    self.items.push(item);
                }
            }
        }
        self.variables(existing);
        self.terms(entry, existing);
    }

    fn value_enums(&mut self, entry: &'static Property, existing: Option<usize>) {
        for value in entry.values {
            let mut insert_text = value.name.to_owned();
            let mut snippet = false;
            if insert_text.ends_with(')')
                && let Some(from) = insert_text.rfind('(')
            {
                insert_text.insert_str(from + 1, "$1");
                snippet = true;
            }
            let mut sort_text = SORT_ENUMS.to_owned();
            if value.name.starts_with(VENDOR_PREFIX) {
                sort_text.push_str(SORT_VENDOR_PREFIXED);
            }
            let mut item = self.edit(value.name, CompletionItemKind::VALUE, existing, insert_text);
            item.documentation = markdown(value.documentation);
            item.sort_text = Some(sort_text);
            item.snippet = snippet;
            self.items.push(item);
        }
    }

    fn css_wide_keywords(&mut self, existing: Option<usize>) {
        self.push_keyword_table(
            css_data::CSS_WIDE_KEYWORDS,
            CompletionItemKind::VALUE,
            existing,
        );
        for (name, description) in css_data::CSS_WIDE_FUNCTIONS {
            let insert_text = move_cursor_inside_parenthesis(name);
            let mut item = self.edit(*name, CompletionItemKind::FUNCTION, existing, insert_text);
            item.documentation = plain(description);
            item.snippet = true;
            item.command = name.starts_with(VAR_FUNCTION).then(retrigger);
            self.items.push(item);
        }
    }

    fn units(&mut self, entry: &'static Property, mut existing: Option<usize>) {
        let word = self.word();
        let mut number = DEFAULT_NUMBER;
        if word.is_empty() {
            self.is_incomplete = true;
        } else {
            let bytes = word.as_bytes();
            let mut end = usize::from(bytes[0] == b'-');
            if bytes.get(end).is_some_and(u8::is_ascii_digit) {
                end += 1;
                while bytes
                    .get(end)
                    .is_some_and(|byte| byte.is_ascii_digit() || matches!(byte, b'.' | b'+'))
                {
                    end += 1;
                }
                number = &word[..end];
                self.is_incomplete = end == word.len();
            }
        }
        if let Some(node) = existing
            && let Some(parent) = self.node(node).parent
            && self.kind(parent) == NodeType::Term
        {
            existing = self.sheet.get_parent(node);
        }
        for restriction in entry.restrictions.unwrap_or_default() {
            let Some((_, units)) = css_data::UNITS.iter().find(|(name, _)| name == restriction)
            else {
                continue;
            };
            for unit in *units {
                let insert_text = format!("{number}{unit}");
                let item = self.edit(
                    insert_text.clone(),
                    CompletionItemKind::UNIT,
                    existing,
                    insert_text,
                );
                self.items.push(item);
            }
        }
    }

    fn colors(&mut self, existing: Option<usize>) {
        if self.scss {
            self.sass_functions(css_data::SASS_COLOR_FUNCTIONS, existing, false);
        }
        self.push_keyword_table(css_data::COLORS, CompletionItemKind::COLOR, existing);
        self.push_keyword_table(
            css_data::COLOR_KEYWORDS,
            CompletionItemKind::VALUE,
            existing,
        );
        let mut values = KeySet::default();
        self.visit(self.sheet.root, |completer, node| {
            let target = completer.node(node);
            let is_color = match target.kind {
                NodeType::HexColorValue => true,
                NodeType::Function => completer
                    .field(node, Field::Identifier)
                    .map(|identifier| completer.text(identifier))
                    .is_some_and(|name| {
                        COLOR_FUNCTION_NAMES
                            .iter()
                            .any(|candidate| candidate.eq_ignore_ascii_case(name))
                    }),
                _ => false,
            };
            if is_color && (completer.at() < target.offset || target.end() < completer.at()) {
                values.add(completer.text(node));
            }
            true
        });
        for value in values.entries() {
            let item = self.edit(value.clone(), CompletionItemKind::COLOR, existing, value);
            self.items.push(item);
        }
        for (label, func, insert_text, description) in css_data::COLOR_FUNCTIONS {
            let mut item = self.edit(*label, CompletionItemKind::FUNCTION, existing, *insert_text);
            item.detail = Some((*func).to_owned());
            item.documentation = plain(description);
            item.snippet = true;
            self.items.push(item);
        }
    }

    fn visit(&self, root: usize, mut visitor: impl FnMut(&Self, usize) -> bool) {
        let mut pending = vec![root];
        while let Some(node) = pending.pop() {
            if visitor(self, node) {
                pending.extend(self.node(node).children.iter().rev().copied());
            }
        }
    }

    fn collect_values(&self, declaration: usize) -> Vec<String> {
        let name = self.sheet.full_property_name(self.input, declaration);
        let mut values = KeySet::default();
        self.visit(self.sheet.root, |completer, node| {
            if node != declaration
                && completer.is_declaration(node)
                && completer.sheet.full_property_name(completer.input, node) == name
                && let Some(value) = completer.field(node, Field::Value)
            {
                completer.visit(value, |completer, candidate| {
                    if matches!(
                        completer.kind(candidate),
                        NodeType::Identifier | NodeType::NumericValue | NodeType::HexColorValue
                    ) {
                        values.add(completer.text(candidate));
                    }
                    true
                });
            }
            true
        });
        values.entries()
    }

    fn variable_documentation(value: Option<&str>) -> Option<Documentation> {
        value.map(|value| match value {
            "" => Documentation::Plain(Cow::Borrowed("")),
            value => Documentation::Plain(Cow::Owned(limited_string(value))),
        })
    }

    fn variable_kind(documentation: &Option<Documentation>) -> CompletionItemKind {
        match documentation {
            Some(Documentation::Plain(text)) if is_color_string(text) => CompletionItemKind::COLOR,
            _ => CompletionItemKind::VARIABLE,
        }
    }

    fn variables(&mut self, existing: Option<usize>) {
        for symbol in self.navigation.symbols_at(self.offset, reference::VARIABLE) {
            let symbol = self.navigation.symbol(symbol);
            let insert_text = if symbol.name.starts_with(CUSTOM_PROPERTY_PREFIX) {
                format!("{VAR_FUNCTION}({})", symbol.name)
            } else {
                symbol.name.clone()
            };
            let documentation = Self::variable_documentation(symbol.value.as_deref());
            let mut item = self.edit(
                symbol.name.clone(),
                Self::variable_kind(&documentation),
                existing,
                insert_text,
            );
            item.documentation = documentation;
            item.sort_text = Some(SORT_VARIABLE.to_owned());
            if self.kind(symbol.node) == NodeType::FunctionParameter
                && let Some(mixin) = self.sheet.get_parent(symbol.node)
                && self.kind(mixin) == NodeType::MixinDeclaration
            {
                let name = self
                    .field(mixin, Field::Identifier)
                    .map_or("", |identifier| self.text(identifier));
                item.detail = Some(format!("{SASS_ARGUMENT_PREFIX}{name}'"));
            }
            self.items.push(item);
        }
    }

    fn css_variables(&mut self) {
        let mut referenced = KeySet::default();
        self.visit(self.sheet.root, |completer, node| {
            let target = completer.node(node);
            if target.kind == NodeType::Identifier
                && target.is_custom_property
                && (completer.at() < target.offset || target.end() < completer.at())
            {
                referenced.add(completer.text(node));
            }
            true
        });
        for symbol in self.navigation.symbols_at(self.offset, reference::VARIABLE) {
            let symbol = self.navigation.symbol(symbol);
            if symbol.name.starts_with(CUSTOM_PROPERTY_PREFIX) {
                let documentation = Self::variable_documentation(symbol.value.as_deref());
                let mut item = self.edit(
                    symbol.name.clone(),
                    Self::variable_kind(&documentation),
                    None,
                    symbol.name.clone(),
                );
                item.documentation = documentation;
                self.items.push(item);
            }
            referenced.remove(&symbol.name);
        }
        for name in referenced.entries() {
            if name.starts_with(CUSTOM_PROPERTY_PREFIX) {
                let item = self.edit(name.clone(), CompletionItemKind::VARIABLE, None, name);
                self.items.push(item);
            }
        }
    }

    fn stylesheet(&mut self) {
        match self.first_child_before(self.sheet.root) {
            None => self.top_level(),
            Some(node) if self.kind(node) == NodeType::Ruleset => self.rule_set(node),
            Some(node) if self.kind(node) == NodeType::Supports => self.supports(node),
            Some(_) => {}
        }
    }

    fn top_level(&mut self) {
        if self.scss {
            self.push_sass_proposals(css_data::SASS_AT_DIRECTIVES);
            self.push_sass_proposals(css_data::SASS_MODULE_LOADERS);
        }
        for entry in css_data::AT_DIRECTIVE_ENTRIES {
            let mut item = self.edit(entry.name, CompletionItemKind::KEYWORD, None, entry.name);
            item.documentation = markdown(entry.documentation);
            self.items.push(item);
        }
        self.selector(None, false);
    }

    fn push_sass_proposals(&mut self, proposals: &'static [SassProposal]) {
        for proposal in proposals {
            self.items.push(Item {
                label: proposal.label.to_owned(),
                kind: CompletionItemKind::KEYWORD,
                detail: None,
                documentation: data_documentation(proposal.documentation),
                sort_text: None,
                insert_text: proposal.insert_text.unwrap_or(proposal.label).to_owned(),
                range: None,
                snippet: proposal.insert_text.is_some(),
                command: None,
            });
        }
    }

    fn rule_set(&mut self, rule_set: usize) {
        let declarations = self.field(rule_set, Field::Declarations);
        let is_after = declarations.is_some_and(|declarations| {
            self.text(declarations).ends_with('}') && self.at() >= self.node(declarations).end()
        });
        if is_after {
            return self.top_level();
        }
        let in_selectors =
            declarations.is_none_or(|declarations| self.at() <= self.node(declarations).offset);
        if in_selectors {
            return self.selector(Some(rule_set), self.is_nested(rule_set));
        }
        self.declarations(declarations);
    }

    fn selector(&mut self, rule_set: Option<usize>, is_nested: bool) {
        if self.scss {
            self.sass_functions(css_data::SASS_SELECTOR_FUNCTIONS, None, true);
        }
        let existing = self.path.iter().rev().copied().find(|node| {
            matches!(
                self.kind(*node),
                NodeType::PseudoSelector
                    | NodeType::IdentifierSelector
                    | NodeType::ClassSelector
                    | NodeType::ElementNameSelector
            )
        });
        if existing.is_none() && self.has_character(self.word_start.checked_sub(1), b':') {
            self.word_start -= 1;
            if self.has_character(self.word_start.checked_sub(1), b':') {
                self.word_start -= 1;
            }
        }
        for (entries, vendor_prefix) in [
            (css_data::PSEUDO_CLASS_ENTRIES, PSEUDO_CLASS_VENDOR_PREFIX),
            (
                css_data::PSEUDO_ELEMENT_ENTRIES,
                PSEUDO_ELEMENT_VENDOR_PREFIX,
            ),
        ] {
            for entry in entries {
                let insert_text = move_cursor_inside_parenthesis(entry.name);
                let snippet = insert_text != entry.name;
                let mut item = self.edit(
                    entry.name,
                    CompletionItemKind::FUNCTION,
                    existing,
                    insert_text,
                );
                item.documentation = markdown(entry.documentation);
                item.snippet = snippet;
                if entry.name.starts_with(vendor_prefix) {
                    item.sort_text = Some(SORT_VENDOR_PREFIXED.to_owned());
                }
                self.items.push(item);
            }
        }
        if !is_nested {
            for name in css_data::HTML5_TAGS.iter().chain(css_data::SVG_ELEMENTS) {
                let item = self.edit(*name, CompletionItemKind::KEYWORD, existing, *name);
                self.items.push(item);
            }
        }
        let mut visited = HashSet::from([self.word()]);
        let mut selectors = Vec::new();
        self.visit(self.sheet.root, |completer, node| {
            let target = completer.node(node);
            if target.kind == NodeType::SimpleSelector && target.length > 0 {
                let selector = completer.text(node);
                if selector.starts_with(CLASS_PREFIX) && visited.insert(selector) {
                    selectors.push(selector);
                }
                return false;
            }
            true
        });
        for selector in selectors {
            let item = self.edit(selector, CompletionItemKind::KEYWORD, existing, selector);
            self.items.push(item);
        }
        if let Some(rule_set) = rule_set
            && self.is_nested(rule_set)
        {
            let selectors = self.field(rule_set, Field::Selectors);
            let first = self
                .children_of(selectors)
                .iter()
                .rev()
                .copied()
                .find(|child| self.node(*child).offset <= self.at());
            if first.is_some() && self.children_of(selectors).first().copied() == first {
                self.properties(None);
            }
        }
    }

    fn declarations(&mut self, declarations: Option<usize>) {
        let Some(declarations) = declarations else {
            return;
        };
        if self.at() == self.node(declarations).offset {
            return;
        }
        let Some(node) = self.first_child_before(declarations) else {
            return self.declaration_property(None);
        };
        let kind = self.kind(node);
        if matches!(
            kind,
            NodeType::Declaration
                | NodeType::CustomPropertyDeclaration
                | NodeType::VariableDeclaration
        ) {
            let colon = self.node(node).colon;
            if colon.is_none_or(|colon| self.offset <= colon) {
                return self.declaration_property(Some(node));
            }
            if let Some(semicolon) = self.node(node).semicolon
                && semicolon < self.offset
            {
                if self.offset == semicolon + 1 {
                    return;
                }
                return self.declaration_property(None);
            }
            if self.is_declaration(node) {
                self.declaration_value(node);
            }
        } else if kind == NodeType::ExtendsReference {
            self.extends_reference(None);
        } else if self.word().starts_with(AT_PREFIX) || kind == NodeType::Ruleset {
            self.declaration_property(None);
        }
    }

    fn variable_declaration(&mut self, declaration: usize) {
        if self.offset != 0
            && self
                .node(declaration)
                .colon
                .is_some_and(|colon| self.offset > colon)
        {
            self.variables(self.field(declaration, Field::Value));
        }
    }

    fn expression(&mut self, expression: usize) {
        if let Some(parent) = self.sheet.get_parent(expression)
            && self.kind(parent) == NodeType::FunctionArgument
        {
            return self.function_argument(Some(parent), self.sheet.get_parent(parent));
        }
        let Some(declaration) = self.find_parent(expression, &[NodeType::Declaration]) else {
            return self.terms(None, None);
        };
        match self.sheet.find_child_at_offset(expression, self.at(), true) {
            None => self.declaration_value(declaration),
            Some(node)
                if matches!(
                    self.kind(node),
                    NodeType::NumericValue | NodeType::Identifier
                ) =>
            {
                self.declaration_value(declaration)
            }
            Some(_) => {}
        }
    }

    fn function_argument(&mut self, argument: Option<usize>, function: Option<usize>) {
        let Some(function) = function.filter(|function| {
            matches!(
                self.kind(*function),
                NodeType::Property
                    | NodeType::Function
                    | NodeType::FunctionParameter
                    | NodeType::FunctionArgument
                    | NodeType::FunctionDeclaration
                    | NodeType::Keyframe
                    | NodeType::Use
                    | NodeType::ModuleConfiguration
                    | NodeType::Forward
                    | NodeType::ForwardVisibility
                    | NodeType::AttributeSelector
                    | NodeType::MixinReference
                    | NodeType::MixinDeclaration
                    | NodeType::Module
            )
        }) else {
            self.failed = true;
            return;
        };
        let is_var = self
            .field(function, Field::Identifier)
            .is_some_and(|identifier| self.matches(identifier, VAR_FUNCTION));
        if !is_var {
            return;
        }
        if !matches!(
            self.kind(function),
            NodeType::Function | NodeType::MixinReference
        ) {
            self.failed = true;
            return;
        }
        let arguments = self.children_of(self.field(function, Field::Arguments));
        if arguments.is_empty() || Some(arguments[0]) == argument {
            self.css_variables();
        }
    }

    fn terms(&mut self, entry: Option<&'static Property>, existing: Option<usize>) {
        if self.scss {
            let functions = css_data::SASS_BUILTIN_FUNCTIONS
                .iter()
                .filter(|function| {
                    match (
                        function.restriction,
                        entry.and_then(|entry| entry.restrictions),
                    ) {
                        (Some(restriction), Some(restrictions)) => {
                            restrictions.contains(&restriction)
                        }
                        _ => true,
                    }
                })
                .collect::<Vec<_>>();
            self.sass_function_items(functions, existing, true);
        }
        for symbol in self.navigation.symbols_at(self.offset, reference::FUNCTION) {
            let declaration = self.navigation.symbol(symbol).node;
            if self.kind(declaration) == NodeType::FunctionDeclaration {
                let item = self.term(symbol, existing);
                self.items.push(item);
            }
        }
    }

    fn term(&self, symbol: usize, existing: Option<usize>) -> Item {
        let symbol = self.navigation.symbol(symbol);
        let parameters = self
            .children_of(self.field(symbol.node, Field::Parameters))
            .iter()
            .map(|parameter| {
                if self.kind(*parameter) == NodeType::FunctionParameter {
                    self.field(*parameter, Field::Identifier)
                        .map_or("", |identifier| self.text(identifier))
                } else {
                    self.text(*parameter)
                }
            })
            .collect::<Vec<_>>();
        let placeholders = parameters
            .iter()
            .enumerate()
            .map(|(index, parameter)| format!("${{{}:{parameter}}}", index + 1))
            .collect::<Vec<_>>();
        let mut item = self.edit(
            symbol.name.clone(),
            CompletionItemKind::FUNCTION,
            existing,
            format!("{}({})", symbol.name, placeholders.join(", ")),
        );
        item.detail = Some(format!("{}({})", symbol.name, parameters.join(", ")));
        item.snippet = true;
        item.sort_text = Some(SORT_TERM.to_owned());
        item
    }

    fn sass_functions(
        &mut self,
        functions: &'static [SassFunction],
        existing: Option<usize>,
        sort_to_end: bool,
    ) {
        self.sass_function_items(functions.iter().collect(), existing, sort_to_end);
    }

    fn sass_function_items(
        &mut self,
        functions: Vec<&'static SassFunction>,
        existing: Option<usize>,
        sort_to_end: bool,
    ) {
        for function in functions {
            let label = function
                .func
                .find('(')
                .map_or("", |open| &function.func[..open]);
            let mut item = self.edit(
                label,
                CompletionItemKind::FUNCTION,
                existing,
                sass_snippet(function.func),
            );
            item.detail = Some(function.func.to_owned());
            item.documentation = plain(function.description);
            item.snippet = true;
            item.sort_text = sort_to_end.then(|| SORT_TO_END.to_owned());
            self.items.push(item);
        }
    }

    fn supports_condition(&mut self, condition: usize) {
        if let Some(child) = self.first_child_before(condition) {
            if self.is_declaration(child) {
                let colon = self.node(child).colon;
                if colon.is_none_or(|colon| self.offset <= colon) {
                    return self.declaration_property(Some(child));
                }
                return self.declaration_value(child);
            }
            if self.kind(child) == NodeType::SupportsCondition {
                return self.supports_condition(child);
            }
        }
        let node = self.node(condition);
        if let Some(open) = node.l_paren
            && self.offset > open
            && node.r_paren.is_none_or(|close| self.offset <= close)
        {
            self.declaration_property(None);
        }
    }

    fn supports(&mut self, supports: usize) {
        let in_condition = self
            .field(supports, Field::Declarations)
            .is_none_or(|declarations| self.at() <= self.node(declarations).offset);
        if !in_condition {
            return self.top_level();
        }
        if let Some(child) = self.first_child_before(supports)
            && self.kind(child) == NodeType::SupportsCondition
        {
            self.supports_condition(child);
        }
    }

    fn extends_reference(&mut self, existing: Option<usize>) {
        if !self.scss {
            return;
        }
        for symbol in self.navigation.symbols_at(self.offset, reference::RULE) {
            let name = self.navigation.symbol(symbol).name.clone();
            let item = self.edit(name.clone(), CompletionItemKind::FUNCTION, existing, name);
            self.items.push(item);
        }
    }

    fn import_path(&mut self, node: usize) {
        if !self.scss
            || !self.sheet.get_parent(node).is_some_and(|parent| {
                matches!(self.kind(parent), NodeType::Forward | NodeType::Use)
            })
        {
            return;
        }
        for module in css_data::SASS_MODULE_BUILTINS {
            let mut item = self.edit(
                module.label,
                CompletionItemKind::MODULE,
                Some(node),
                format!("'{}'", module.label),
            );
            item.documentation = data_documentation(module.documentation);
            self.items.push(item);
        }
    }
}

/// `doComplete` of the CSS or SCSS language service at a byte offset, with Monaco's settings
/// (property value retrigger and semicolon completion on, no path completion participant).
pub fn complete(
    input: &str,
    dialect: Dialect,
    offset: usize,
    limits: Limits,
) -> Result<Completion, EditorError> {
    if offset > input.len() || !input.is_char_boundary(offset) {
        return Err(EditorError::InvalidBoundary);
    }
    let navigation = Navigation::new(
        input,
        dialect,
        css_navigation::Limits {
            parser: limits.parser,
            max_results: limits.max_items,
        },
    )?;
    let word_start = input.as_bytes()[..offset]
        .iter()
        .rposition(|byte| WORD_STOPS.contains(byte))
        .map_or(0, |index| index + 1);
    let mut completer = Completer {
        navigation: &navigation,
        sheet: navigation.stylesheet(),
        input,
        scss: dialect == Dialect::Scss,
        offset,
        word_start,
        path: navigation.node_path(offset),
        items: Vec::new(),
        is_incomplete: false,
        failed: false,
    };
    completer.run();
    if completer.failed {
        return Err(EditorError::Refused);
    }
    if completer.items.len() > limits.max_items {
        return Err(EditorError::Capacity);
    }
    Ok(Completion {
        items: completer.items,
        is_incomplete: completer.is_incomplete,
    })
}
