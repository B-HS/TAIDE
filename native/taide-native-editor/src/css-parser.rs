use crate::css_nodes::{Class, Field, Issue, Node, NodeType, ParseError, Stylesheet};
use crate::css_scanner::{Dialect, Kind, Scanner, Token};
use crate::document::EditorError;

const PAGE_BOX_DIRECTIVES: [&str; 16] = [
    "@bottom-center",
    "@bottom-left",
    "@bottom-left-corner",
    "@bottom-right",
    "@bottom-right-corner",
    "@left-bottom",
    "@left-middle",
    "@left-top",
    "@right-bottom",
    "@right-middle",
    "@right-top",
    "@top-center",
    "@top-left",
    "@top-left-corner",
    "@top-right",
    "@top-right-corner",
];
const KEYFRAME_KEYWORDS: [&str; 5] = [
    "@keyframes",
    "@-webkit-keyframes",
    "@-ms-keyframes",
    "@-moz-keyframes",
    "@-o-keyframes",
];
const HEX_COLOR_LENGTHS: [usize; 4] = [3, 4, 6, 8];
const CUSTOM_PROPERTY_PREFIX: &str = "--";
const DETACHED: isize = -1;

/// `ReferenceType` bits stored on identifiers.
pub mod reference {
    pub const MIXIN: u16 = 1 << 0;
    pub const RULE: u16 = 1 << 1;
    pub const VARIABLE: u16 = 1 << 2;
    pub const FUNCTION: u16 = 1 << 3;
    pub const KEYFRAME: u16 = 1 << 4;
    pub const UNKNOWN: u16 = 1 << 5;
    pub const MODULE: u16 = 1 << 6;
    pub const FORWARD: u16 = 1 << 7;
    pub const FORWARD_VISIBILITY: u16 = 1 << 8;
    pub const PROPERTY: u16 = 1 << 9;
}

#[derive(Debug, Clone, Copy)]
pub struct Limits {
    pub max_bytes: usize,
    pub max_scans: usize,
    pub max_nodes: usize,
    pub max_depth: usize,
}

#[derive(Clone)]
struct Tok {
    kind: Kind,
    offset: usize,
    len: usize,
    text: String,
    serial: usize,
}

impl Tok {
    fn end(&self) -> usize {
        self.offset + self.len
    }
}

struct Mark {
    prev: Option<Tok>,
    curr: Tok,
    pos: usize,
}

#[derive(Clone, Copy)]
enum Body {
    RuleSetDeclaration,
    Declaration,
    KeyframeSelector,
    PageDeclaration,
    Statement,
    Nested(bool),
    FunctionBodyDeclaration,
    MixinReferenceBodyStatement,
}

fn lower_eq(text: &str, keyword: &str) -> bool {
    if text.len() < keyword.len() {
        return false;
    }
    if text.is_ascii() {
        return text.eq_ignore_ascii_case(keyword);
    }
    text.encode_utf16().count() == keyword.len() && text.to_lowercase() == keyword
}

fn is_hex_color(text: &str) -> bool {
    text.strip_prefix('#').is_some_and(|digits| {
        HEX_COLOR_LENGTHS.contains(&digits.len())
            && digits.bytes().all(|byte| byte.is_ascii_hexdigit())
    })
}

struct Parser<'a> {
    scanner: Scanner<'a>,
    source: &'a str,
    dialect: Dialect,
    token: Tok,
    prev: Option<Tok>,
    last_error: Option<usize>,
    serial: usize,
    scans: usize,
    depth: usize,
    nodes: Vec<Node>,
    limits: Limits,
    failure: Option<EditorError>,
}

/// `parseStylesheet` of the CSS or SCSS parser: the original recursive-descent parser with its
/// error recovery, offsets in bytes, and explicit work, node and nesting budgets.
pub fn parse(source: &str, dialect: Dialect, limits: Limits) -> Result<Stylesheet, EditorError> {
    let mut parser = Parser::start(source, dialect, limits)?;
    let root = parser.parse_stylesheet();
    if let Some(failure) = parser.failure {
        return Err(failure);
    }
    Ok(Stylesheet {
        nodes: parser.nodes,
        root,
    })
}

/// `internalParse(input, _parseSelector)` of the CSS parser: the selector the whole input starts
/// with, rooted at the returned arena's `root`, or `None` when the input does not start with one.
pub fn parse_selector(source: &str, limits: Limits) -> Result<Option<Stylesheet>, EditorError> {
    let mut parser = Parser::start(source, Dialect::Css, limits)?;
    let root = parser.parse_selector(false);
    if let Some(failure) = parser.failure {
        return Err(failure);
    }
    Ok(root.map(|root| Stylesheet {
        nodes: parser.nodes,
        root,
    }))
}

impl<'a> Parser<'a> {
    fn start(source: &'a str, dialect: Dialect, limits: Limits) -> Result<Self, EditorError> {
        if source.len() > limits.max_bytes {
            return Err(EditorError::Capacity);
        }
        let mut parser = Self {
            scanner: Scanner::new(source, dialect),
            source,
            dialect,
            token: Tok {
                kind: Kind::Eof,
                offset: 0,
                len: 0,
                text: String::new(),
                serial: 0,
            },
            prev: None,
            last_error: None,
            serial: 0,
            scans: 0,
            depth: 0,
            nodes: Vec::new(),
            limits,
            failure: None,
        };
        parser.token = parser.next_token();
        Ok(parser)
    }
}

impl Parser<'_> {
    fn scss(&self) -> bool {
        self.dialect == Dialect::Scss
    }

    fn fail(&mut self, error: EditorError) {
        self.failure.get_or_insert(error);
    }

    fn wrap(&mut self, token: Token) -> Tok {
        self.serial += 1;
        Tok {
            kind: token.kind,
            offset: token.bytes.start,
            len: token.bytes.end - token.bytes.start,
            text: token.text,
            serial: self.serial,
        }
    }

    fn eof(&mut self) -> Tok {
        self.serial += 1;
        Tok {
            kind: Kind::Eof,
            offset: self.source.len(),
            len: 0,
            text: String::new(),
            serial: self.serial,
        }
    }

    fn next_token(&mut self) -> Tok {
        self.scans += 1;
        if self.scans > self.limits.max_scans {
            self.fail(EditorError::Capacity);
        }
        if self.failure.is_some() {
            return self.eof();
        }
        let token = self.scanner.scan();
        self.wrap(token)
    }

    fn enter(&mut self) -> bool {
        if self.depth >= self.limits.max_depth {
            self.fail(EditorError::Capacity);
            return false;
        }
        self.depth += 1;
        true
    }

    fn guarded(&mut self, parse: impl FnOnce(&mut Self) -> Option<usize>) -> Option<usize> {
        if !self.enter() {
            return None;
        }
        let result = parse(self);
        self.depth -= 1;
        result
    }

    fn peek(&self, kind: Kind) -> bool {
        self.token.kind == kind
    }

    fn peek_ident(&self, text: &str) -> bool {
        self.token.kind == Kind::Ident && lower_eq(&self.token.text, text)
    }

    fn peek_keyword(&self, text: &str) -> bool {
        self.token.kind == Kind::AtKeyword && lower_eq(&self.token.text, text)
    }

    fn peek_delim(&self, text: &str) -> bool {
        self.token.kind == Kind::Delim && self.token.text == text
    }

    fn peek_custom_property(&self) -> bool {
        self.token.kind == Kind::Ident && self.token.text.starts_with(CUSTOM_PROPERTY_PREFIX)
    }

    fn has_whitespace(&self) -> bool {
        self.prev
            .as_ref()
            .is_some_and(|prev| prev.end() != self.token.offset)
    }

    fn consume_token(&mut self) {
        let next = self.next_token();
        self.prev = Some(std::mem::replace(&mut self.token, next));
    }

    fn accept_unicode_range(&mut self) -> bool {
        if self.failure.is_some() {
            return false;
        }
        let Some(token) = self.scanner.try_scan_unicode() else {
            return false;
        };
        self.prev = Some(self.wrap(token));
        self.token = self.next_token();
        true
    }

    fn mark(&self) -> Mark {
        Mark {
            prev: self.prev.clone(),
            curr: self.token.clone(),
            pos: self.scanner.pos(),
        }
    }

    fn restore(&mut self, mark: Mark) {
        self.prev = mark.prev;
        self.token = mark.curr;
        self.scanner.go_back_to(mark.pos);
    }

    fn accept_one_keyword(&mut self, keywords: &[&str]) -> bool {
        if self.token.kind == Kind::AtKeyword
            && keywords
                .iter()
                .any(|keyword| lower_eq(&self.token.text, keyword))
        {
            self.consume_token();
            return true;
        }
        false
    }

    fn accept(&mut self, kind: Kind) -> bool {
        if self.peek(kind) {
            self.consume_token();
            return true;
        }
        false
    }

    fn accept_ident(&mut self, text: &str) -> bool {
        if self.peek_ident(text) {
            self.consume_token();
            return true;
        }
        false
    }

    fn accept_keyword(&mut self, text: &str) -> bool {
        if self.peek_keyword(text) {
            self.consume_token();
            return true;
        }
        false
    }

    fn accept_delim(&mut self, text: &str) -> bool {
        if self.peek_delim(text) {
            self.consume_token();
            return true;
        }
        false
    }

    fn accept_word_start(&mut self) -> bool {
        if self
            .token
            .text
            .bytes()
            .next()
            .is_some_and(|byte| byte.is_ascii_alphanumeric() || byte == b'_' || byte == b'-')
        {
            self.consume_token();
            return true;
        }
        false
    }

    fn accept_unquoted_string(&mut self) -> bool {
        if self.failure.is_some() {
            return false;
        }
        let pos = self.scanner.pos();
        self.scanner.go_back_to(self.token.offset);
        if let Some(token) = self.scanner.scan_unquoted_string() {
            self.token = self.wrap(token);
            self.consume_token();
            return true;
        }
        self.scanner.go_back_to(pos);
        false
    }

    fn resync(&mut self, tokens: Option<&[Kind]>, stops: Option<&[Kind]>) -> bool {
        loop {
            if tokens.is_some_and(|tokens| tokens.contains(&self.token.kind)) {
                self.consume_token();
                return true;
            }
            if stops.is_some_and(|stops| stops.contains(&self.token.kind)) {
                return true;
            }
            if self.token.kind == Kind::Eof {
                return false;
            }
            self.token = self.next_token();
        }
    }

    fn create_with(&mut self, kind: NodeType, class: Class) -> usize {
        if self.nodes.len() >= self.limits.max_nodes {
            self.fail(EditorError::Capacity);
        }
        self.nodes.push(Node {
            kind,
            class,
            offset: self.token.offset as isize,
            length: self.token.len as isize,
            parent: None,
            children: Vec::new(),
            fields: Vec::new(),
            issues: Vec::new(),
            is_custom_property: false,
            references: 0,
            colon: None,
            semicolon: None,
            l_paren: None,
            r_paren: None,
        });
        self.nodes.len() - 1
    }

    fn create(&mut self, kind: NodeType) -> usize {
        self.create_with(kind, Class::Plain)
    }

    fn adopt(&mut self, parent: usize, child: usize, index: Option<usize>) {
        if let Some(old) = self.nodes[child].parent
            && let Some(position) = self.nodes[old]
                .children
                .iter()
                .position(|node| *node == child)
        {
            self.nodes[old].children.remove(position);
        }
        self.nodes[child].parent = Some(parent);
        let children = &mut self.nodes[parent].children;
        match index {
            Some(index) => children.insert(index.min(children.len()), child),
            None => children.push(child),
        }
    }

    fn set_field(
        &mut self,
        node: usize,
        field: Field,
        child: Option<usize>,
        index: Option<usize>,
    ) -> bool {
        let Some(child) = child else {
            return false;
        };
        self.adopt(node, child, index);
        let fields = &mut self.nodes[node].fields;
        match fields.iter_mut().find(|(name, _)| *name == field) {
            Some(slot) => slot.1 = child,
            None => fields.push((field, child)),
        }
        true
    }

    fn add_child(&mut self, node: usize, child: Option<usize>) -> bool {
        let Some(child) = child else {
            return false;
        };
        self.adopt(node, child, None);
        let (offset, end) = (self.nodes[child].offset, self.nodes[child].end());
        let parent = &mut self.nodes[node];
        if offset < parent.offset || parent.offset == DETACHED {
            parent.offset = offset;
        }
        if end > parent.end() || parent.length == DETACHED {
            parent.length = end - parent.offset;
        }
        true
    }

    fn nodelist(&mut self, owner: usize, field: Field) -> usize {
        if let Some(list) = self.nodes[owner].field(field) {
            return list;
        }
        let list = self.create_with(NodeType::Undefined, Class::Nodelist);
        self.adopt(owner, list, None);
        self.nodes[list].offset = DETACHED;
        self.nodes[list].length = DETACHED;
        self.nodes[owner].fields.push((field, list));
        list
    }

    fn finish_with(
        &mut self,
        node: usize,
        error: Option<ParseError>,
        tokens: Option<&[Kind]>,
        stops: Option<&[Kind]>,
    ) -> Option<usize> {
        if self.nodes[node].class != Class::Nodelist {
            if let Some(error) = error {
                self.mark_error(node, error, tokens, stops);
            }
            if let Some(prev) = &self.prev {
                let end = prev.end() as isize;
                let current = &mut self.nodes[node];
                current.length = if end > current.offset {
                    end - current.offset
                } else {
                    0
                };
            }
        }
        Some(node)
    }

    fn finish(&mut self, node: usize) -> Option<usize> {
        self.finish_with(node, None, None, None)
    }

    fn fail_with(&mut self, node: usize, error: ParseError) -> Option<usize> {
        self.finish_with(node, Some(error), None, None)
    }

    fn mark_error(
        &mut self,
        node: usize,
        error: ParseError,
        tokens: Option<&[Kind]>,
        stops: Option<&[Kind]>,
    ) {
        if self.last_error != Some(self.token.serial) {
            self.nodes[node].issues.push(Issue {
                error,
                bytes: self.token.offset..self.token.end(),
            });
            self.last_error = Some(self.token.serial);
        }
        if tokens.is_some() || stops.is_some() {
            self.resync(tokens, stops);
        }
    }

    fn try_parse(&mut self, parse: impl FnOnce(&mut Self) -> Option<usize>) -> Option<usize> {
        let mark = self.mark();
        let node = parse(self);
        if node.is_none() {
            self.restore(mark);
        }
        node
    }

    fn parse_body_item(&mut self, body: Body) -> Option<usize> {
        match body {
            Body::RuleSetDeclaration => self.parse_rule_set_declaration(),
            Body::Declaration => self.parse_declaration(None),
            Body::KeyframeSelector => self.parse_keyframe_selector(),
            Body::PageDeclaration => self
                .parse_page_margin_box()
                .or_else(|| self.parse_rule_set_declaration()),
            Body::Statement => self.parse_stylesheet_statement(false),
            Body::Nested(true) => self
                .try_parse_ruleset(true)
                .or_else(|| self.try_to_parse_declaration(None))
                .or_else(|| self.parse_stylesheet_statement(true)),
            Body::Nested(false) => self.parse_stylesheet_statement(false),
            Body::FunctionBodyDeclaration => self
                .parse_variable_declaration(&[])
                .or_else(|| self.parse_return_statement())
                .or_else(|| self.parse_warn_and_debug())
                .or_else(|| self.parse_control_statement(Body::FunctionBodyDeclaration)),
            Body::MixinReferenceBodyStatement => self
                .try_parse_keyframe_selector()
                .or_else(|| self.parse_rule_set_declaration()),
        }
    }

    fn parse_stylesheet(&mut self) -> usize {
        let node = self.create(NodeType::Stylesheet);
        loop {
            let start = self.parse_charset();
            if !self.add_child(node, start) {
                break;
            }
        }
        let mut in_recovery = false;
        loop {
            loop {
                let mut has_match = false;
                if let Some(statement) = self.parse_stylesheet_statement(false) {
                    self.add_child(node, Some(statement));
                    has_match = true;
                    in_recovery = false;
                    if !self.peek(Kind::Eof)
                        && self.needs_semicolon_after(statement)
                        && !self.accept(Kind::SemiColon)
                    {
                        self.mark_error(node, ParseError::SemiColonExpected, None, None);
                    }
                }
                while self.accept(Kind::SemiColon)
                    || self.accept(Kind::Cdo)
                    || self.accept(Kind::Cdc)
                {
                    has_match = true;
                    in_recovery = false;
                }
                if !has_match {
                    break;
                }
            }
            if self.peek(Kind::Eof) {
                break;
            }
            if !in_recovery {
                let error = if self.peek(Kind::AtKeyword) {
                    ParseError::UnknownAtRule
                } else {
                    ParseError::RuleOrSelectorExpected
                };
                self.mark_error(node, error, None, None);
                in_recovery = true;
            }
            self.consume_token();
            if self.peek(Kind::Eof) {
                break;
            }
        }
        self.finish(node);
        node
    }

    fn parse_stylesheet_statement(&mut self, is_nested: bool) -> Option<usize> {
        if self.scss() {
            if self.peek(Kind::AtKeyword) {
                return self
                    .parse_warn_and_debug()
                    .or_else(|| self.parse_control_statement(Body::RuleSetDeclaration))
                    .or_else(|| self.parse_mixin_declaration())
                    .or_else(|| self.parse_mixin_content())
                    .or_else(|| self.parse_mixin_reference())
                    .or_else(|| self.parse_function_declaration())
                    .or_else(|| self.parse_forward())
                    .or_else(|| self.parse_use())
                    .or_else(|| self.parse_ruleset(is_nested))
                    .or_else(|| self.parse_stylesheet_at_statement(is_nested));
            }
            return self
                .parse_ruleset(true)
                .or_else(|| self.parse_variable_declaration(&[]));
        }
        if self.peek(Kind::AtKeyword) {
            return self.parse_stylesheet_at_statement(is_nested);
        }
        self.parse_ruleset(is_nested)
    }

    fn parse_stylesheet_at_statement(&mut self, is_nested: bool) -> Option<usize> {
        self.parse_import()
            .or_else(|| self.parse_media(is_nested))
            .or_else(|| self.parse_page())
            .or_else(|| self.parse_font_face())
            .or_else(|| self.parse_keyframe())
            .or_else(|| self.parse_supports(is_nested))
            .or_else(|| self.parse_layer(is_nested))
            .or_else(|| self.parse_property_at_rule())
            .or_else(|| self.parse_view_port())
            .or_else(|| self.parse_namespace())
            .or_else(|| self.parse_document())
            .or_else(|| self.parse_container(is_nested))
            .or_else(|| self.parse_unknown_at_rule())
    }

    fn try_parse_ruleset(&mut self, is_nested: bool) -> Option<usize> {
        let mark = self.mark();
        if self.parse_selector(is_nested).is_some() {
            while self.accept(Kind::Comma) && self.parse_selector(is_nested).is_some() {}
            if self.accept(Kind::CurlyL) {
                self.restore(mark);
                return self.parse_ruleset(is_nested);
            }
        }
        self.restore(mark);
        None
    }

    fn parse_ruleset(&mut self, is_nested: bool) -> Option<usize> {
        let node = self.create(NodeType::Ruleset);
        let selectors = self.nodelist(node, Field::Selectors);
        let selector = self.parse_selector(is_nested);
        if !self.add_child(selectors, selector) {
            return None;
        }
        while self.accept(Kind::Comma) {
            let selector = self.parse_selector(is_nested);
            if !self.add_child(selectors, selector) {
                return self.fail_with(node, ParseError::SelectorExpected);
            }
        }
        self.parse_body(node, Body::RuleSetDeclaration)
    }

    fn parse_rule_set_declaration_at_statement(&mut self) -> Option<usize> {
        self.parse_media(true)
            .or_else(|| self.parse_supports(true))
            .or_else(|| self.parse_layer(true))
            .or_else(|| self.parse_container(true))
            .or_else(|| self.parse_unknown_at_rule())
    }

    fn parse_rule_set_declaration(&mut self) -> Option<usize> {
        if self.scss() {
            if self.peek(Kind::AtKeyword) {
                return self
                    .parse_keyframe()
                    .or_else(|| self.parse_import())
                    .or_else(|| self.parse_media(true))
                    .or_else(|| self.parse_font_face())
                    .or_else(|| self.parse_warn_and_debug())
                    .or_else(|| self.parse_control_statement(Body::RuleSetDeclaration))
                    .or_else(|| self.parse_function_declaration())
                    .or_else(|| self.parse_extends())
                    .or_else(|| self.parse_mixin_reference())
                    .or_else(|| self.parse_mixin_content())
                    .or_else(|| self.parse_mixin_declaration())
                    .or_else(|| self.parse_ruleset(true))
                    .or_else(|| self.parse_supports(true))
                    .or_else(|| self.parse_layer(false))
                    .or_else(|| self.parse_property_at_rule())
                    .or_else(|| self.parse_container(true))
                    .or_else(|| self.parse_rule_set_declaration_at_statement());
            }
            return self
                .parse_variable_declaration(&[])
                .or_else(|| self.try_parse_ruleset(true))
                .or_else(|| self.parse_declaration(None));
        }
        if self.peek(Kind::AtKeyword) {
            return self.parse_rule_set_declaration_at_statement();
        }
        if !self.peek(Kind::Ident) {
            return self.parse_ruleset(true);
        }
        self.try_parse_ruleset(true)
            .or_else(|| self.parse_declaration(None))
    }

    fn needs_semicolon_after(&self, node: usize) -> bool {
        let node = &self.nodes[node];
        match node.kind {
            NodeType::ExtendsReference
            | NodeType::MixinContentReference
            | NodeType::ReturnStatement
            | NodeType::MediaQuery
            | NodeType::Debug
            | NodeType::Import
            | NodeType::AtApplyRule
            | NodeType::CustomPropertyDeclaration
            | NodeType::VariableDeclaration => true,
            NodeType::MixinReference => node.field(Field::Content).is_none(),
            NodeType::Declaration => node.field(Field::NestedProperties).is_none(),
            _ => false,
        }
    }

    fn parse_declarations(&mut self, body: Body) -> Option<usize> {
        self.guarded(|parser| parser.parse_declarations_inner(body))
    }

    fn parse_declarations_inner(&mut self, body: Body) -> Option<usize> {
        let node = self.create(NodeType::Declarations);
        if !self.accept(Kind::CurlyL) {
            return None;
        }
        let mut declaration = self.parse_body_item(body);
        while let Some(current) = declaration
            && self.add_child(node, Some(current))
        {
            if self.peek(Kind::CurlyR) {
                break;
            }
            if self.needs_semicolon_after(current) && !self.accept(Kind::SemiColon) {
                return self.finish_with(
                    node,
                    Some(ParseError::SemiColonExpected),
                    Some(&[Kind::SemiColon, Kind::CurlyR]),
                    None,
                );
            }
            if let Some(prev) = &self.prev
                && prev.kind == Kind::SemiColon
            {
                self.nodes[current].semicolon = Some(prev.offset);
            }
            while self.accept(Kind::SemiColon) {}
            declaration = self.parse_body_item(body);
        }
        if !self.accept(Kind::CurlyR) {
            return self.finish_with(
                node,
                Some(ParseError::RightCurlyExpected),
                Some(&[Kind::CurlyR, Kind::SemiColon]),
                None,
            );
        }
        self.finish(node)
    }

    fn parse_body(&mut self, node: usize, body: Body) -> Option<usize> {
        let declarations = self.parse_declarations(body);
        if !self.set_field(node, Field::Declarations, declarations, None) {
            return self.finish_with(
                node,
                Some(ParseError::LeftCurlyExpected),
                Some(&[Kind::CurlyR, Kind::SemiColon]),
                None,
            );
        }
        self.finish(node)
    }

    fn parse_selector(&mut self, is_nested: bool) -> Option<usize> {
        self.guarded(|parser| parser.parse_selector_inner(is_nested))
    }

    fn parse_selector_inner(&mut self, is_nested: bool) -> Option<usize> {
        let node = self.create(NodeType::Selector);
        let mut has_content = false;
        if is_nested {
            let combinator = self.parse_combinator();
            has_content = self.add_child(node, combinator);
        }
        loop {
            let simple = self.parse_simple_selector();
            if !self.add_child(node, simple) {
                break;
            }
            has_content = true;
            let combinator = self.parse_combinator();
            self.add_child(node, combinator);
        }
        if has_content {
            return self.finish(node);
        }
        None
    }

    fn parse_declaration(&mut self, stops: Option<&'static [Kind]>) -> Option<usize> {
        if let Some(custom) = self.try_parse_custom_property_declaration(stops) {
            return Some(custom);
        }
        let node = self.create(NodeType::Declaration);
        let property = self.parse_property();
        if !self.set_field(node, Field::Property, property, None) {
            return None;
        }
        if !self.accept(Kind::Colon) {
            return self.finish_with(
                node,
                Some(ParseError::ColonExpected),
                Some(&[Kind::Colon]),
                Some(stops.unwrap_or(&[Kind::SemiColon])),
            );
        }
        self.nodes[node].colon = self.prev.as_ref().map(|prev| prev.offset);
        if self.scss() {
            let mut has_content = false;
            let value = self.parse_expr(false);
            if self.set_field(node, Field::Value, value, None) {
                has_content = true;
                let prio = self.parse_prio();
                self.add_child(node, prio);
            }
            if self.peek(Kind::CurlyL) {
                let nested = self.parse_nested_properties();
                self.set_field(node, Field::NestedProperties, nested, None);
            } else if !has_content {
                return self.fail_with(node, ParseError::PropertyValueExpected);
            }
        } else {
            let value = self.parse_expr(false);
            if !self.set_field(node, Field::Value, value, None) {
                return self.fail_with(node, ParseError::PropertyValueExpected);
            }
            let prio = self.parse_prio();
            self.add_child(node, prio);
        }
        if self.peek(Kind::SemiColon) {
            self.nodes[node].semicolon = Some(self.token.offset);
        }
        self.finish(node)
    }

    fn try_parse_custom_property_declaration(
        &mut self,
        stops: Option<&'static [Kind]>,
    ) -> Option<usize> {
        if !self.peek_custom_property() {
            return None;
        }
        let node = self.create(NodeType::CustomPropertyDeclaration);
        let property = self.parse_property();
        if !self.set_field(node, Field::Property, property, None) {
            return None;
        }
        if !self.accept(Kind::Colon) {
            return self.finish_with(
                node,
                Some(ParseError::ColonExpected),
                Some(&[Kind::Colon]),
                None,
            );
        }
        self.nodes[node].colon = self.prev.as_ref().map(|prev| prev.offset);
        let mark = self.mark();
        if self.peek(Kind::CurlyL) {
            let property_set = self.create(NodeType::CustomPropertySet);
            let declarations = self.parse_declarations(Body::RuleSetDeclaration);
            if self.set_field(property_set, Field::Declarations, declarations, None)
                && let Some(declarations) = declarations
                && !self.is_erroneous(declarations)
            {
                let prio = self.parse_prio();
                self.add_child(property_set, prio);
                if self.peek(Kind::SemiColon) {
                    self.finish(property_set);
                    self.set_field(node, Field::PropertySet, Some(property_set), None);
                    self.nodes[node].semicolon = Some(self.token.offset);
                    return self.finish(node);
                }
            }
            self.restore(mark);
            return self.custom_property_expression(node, stops, self.mark());
        }
        self.custom_property_expression(node, stops, mark)
    }

    fn custom_property_expression(
        &mut self,
        node: usize,
        stops: Option<&'static [Kind]>,
        mark: Mark,
    ) -> Option<usize> {
        let expression = self.parse_expr(false);
        if let Some(expression) = expression
            && !self.is_erroneous(expression)
        {
            self.parse_prio();
            let stopped = stops.unwrap_or(&[]).contains(&self.token.kind)
                || self.peek(Kind::SemiColon)
                || self.peek(Kind::Eof);
            if stopped {
                self.set_field(node, Field::Value, Some(expression), None);
                if self.peek(Kind::SemiColon) {
                    self.nodes[node].semicolon = Some(self.token.offset);
                }
                return self.finish(node);
            }
        }
        self.restore(mark);
        let value = self.parse_custom_property_value(stops);
        self.add_child(node, value);
        let prio = self.parse_prio();
        self.add_child(node, prio);
        if self.nodes[node]
            .colon
            .is_some_and(|colon| self.token.offset == colon + 1)
        {
            return self.fail_with(node, ParseError::PropertyValueExpected);
        }
        self.finish(node)
    }

    fn is_erroneous(&self, node: usize) -> bool {
        let mut pending = vec![node];
        while let Some(current) = pending.pop() {
            if !self.nodes[current].issues.is_empty() {
                return true;
            }
            pending.extend(self.nodes[current].children.iter().copied());
        }
        false
    }

    fn parse_custom_property_value(&mut self, stops: Option<&'static [Kind]>) -> Option<usize> {
        let stops = stops.unwrap_or(&[Kind::CurlyR]);
        let node = self.create(NodeType::Undefined);
        let (mut curly, mut parens, mut brackets) = (0isize, 0isize, 0isize);
        loop {
            let top_level = curly == 0 && parens == 0 && brackets == 0;
            match self.token.kind {
                Kind::SemiColon | Kind::Exclamation if top_level => break,
                Kind::CurlyL => curly += 1,
                Kind::CurlyR => {
                    curly -= 1;
                    if curly < 0 {
                        if stops.contains(&self.token.kind) && parens == 0 && brackets == 0 {
                            break;
                        }
                        return self.fail_with(node, ParseError::LeftCurlyExpected);
                    }
                }
                Kind::ParenthesisL => parens += 1,
                Kind::ParenthesisR => {
                    parens -= 1;
                    if parens < 0 {
                        if stops.contains(&self.token.kind) && brackets == 0 && curly == 0 {
                            break;
                        }
                        return self.fail_with(node, ParseError::LeftParenthesisExpected);
                    }
                }
                Kind::BracketL => brackets += 1,
                Kind::BracketR => {
                    brackets -= 1;
                    if brackets < 0 {
                        return self.fail_with(node, ParseError::LeftSquareBracketExpected);
                    }
                }
                Kind::BadString => break,
                Kind::Eof => {
                    let error = if brackets > 0 {
                        ParseError::RightSquareBracketExpected
                    } else if parens > 0 {
                        ParseError::RightParenthesisExpected
                    } else {
                        ParseError::RightCurlyExpected
                    };
                    return self.fail_with(node, error);
                }
                _ => {}
            }
            self.consume_token();
        }
        self.finish(node)
    }

    fn try_to_parse_declaration(&mut self, stops: Option<&'static [Kind]>) -> Option<usize> {
        let mark = self.mark();
        if self.parse_property().is_some() && self.accept(Kind::Colon) {
            self.restore(mark);
            return self.parse_declaration(stops);
        }
        self.restore(mark);
        None
    }

    fn parse_property(&mut self) -> Option<usize> {
        let node = self.create(NodeType::Property);
        let mark = self.mark();
        if (self.accept_delim("*") || self.accept_delim("_")) && self.has_whitespace() {
            self.restore(mark);
            return None;
        }
        let identifier = self.parse_ident(0);
        if self.set_field(node, Field::Identifier, identifier, None) {
            return self.finish(node);
        }
        None
    }

    fn parse_charset(&mut self) -> Option<usize> {
        if !self.peek(Kind::Charset) {
            return None;
        }
        let node = self.create(NodeType::Undefined);
        self.consume_token();
        if !self.accept(Kind::String) {
            return self.fail_with(node, ParseError::IdentifierExpected);
        }
        if !self.accept(Kind::SemiColon) {
            return self.fail_with(node, ParseError::SemiColonExpected);
        }
        self.finish(node)
    }

    fn parse_import_source(&mut self, node: usize) -> bool {
        let uri = self.parse_uri_literal();
        if self.add_child(node, uri) {
            return true;
        }
        let string = self.parse_string_literal();
        self.add_child(node, string)
    }

    fn parse_import(&mut self) -> Option<usize> {
        if !self.peek_keyword("@import") {
            return None;
        }
        let node = self.create(NodeType::Import);
        self.consume_token();
        if !self.parse_import_source(node) {
            return self.fail_with(node, ParseError::UriOrStringExpected);
        }
        if self.scss() {
            while self.accept(Kind::Comma) {
                if !self.parse_import_source(node) {
                    return self.fail_with(node, ParseError::UriOrStringExpected);
                }
            }
        }
        self.complete_parse_import(node)
    }

    fn complete_parse_import(&mut self, node: usize) -> Option<usize> {
        if self.accept_ident("layer") && self.accept(Kind::ParenthesisL) {
            let name = self.parse_layer_name();
            if !self.add_child(node, name) {
                return self.finish_with(
                    node,
                    Some(ParseError::IdentifierExpected),
                    Some(&[Kind::SemiColon]),
                    None,
                );
            }
            if !self.accept(Kind::ParenthesisR) {
                return self.finish_with(
                    node,
                    Some(ParseError::RightParenthesisExpected),
                    Some(&[Kind::ParenthesisR]),
                    Some(&[]),
                );
            }
        }
        if self.accept_ident("supports") && self.accept(Kind::ParenthesisL) {
            let condition = match self.try_to_parse_declaration(None) {
                Some(declaration) => Some(declaration),
                None => self.parse_supports_condition(),
            };
            self.add_child(node, condition);
            if !self.accept(Kind::ParenthesisR) {
                return self.finish_with(
                    node,
                    Some(ParseError::RightParenthesisExpected),
                    Some(&[Kind::ParenthesisR]),
                    Some(&[]),
                );
            }
        }
        if !self.peek(Kind::SemiColon)
            && !self.peek(Kind::Eof)
            && let Some(list) = self.parse_media_query_list()
        {
            self.adopt(node, list, None);
        }
        self.finish(node)
    }

    fn parse_namespace(&mut self) -> Option<usize> {
        if !self.peek_keyword("@namespace") {
            return None;
        }
        let node = self.create(NodeType::Namespace);
        self.consume_token();
        let uri = self.parse_uri_literal();
        if !self.add_child(node, uri) {
            let prefix = self.parse_ident(0);
            self.add_child(node, prefix);
            if !self.parse_import_source(node) {
                return self.finish_with(
                    node,
                    Some(ParseError::UriExpected),
                    Some(&[Kind::SemiColon]),
                    None,
                );
            }
        }
        if !self.accept(Kind::SemiColon) {
            return self.fail_with(node, ParseError::SemiColonExpected);
        }
        self.finish(node)
    }

    fn parse_font_face(&mut self) -> Option<usize> {
        if !self.peek_keyword("@font-face") {
            return None;
        }
        let node = self.create(NodeType::FontFace);
        self.consume_token();
        self.parse_body(node, Body::RuleSetDeclaration)
    }

    fn parse_view_port(&mut self) -> Option<usize> {
        if !self.peek_keyword("@-ms-viewport")
            && !self.peek_keyword("@-o-viewport")
            && !self.peek_keyword("@viewport")
        {
            return None;
        }
        let node = self.create(NodeType::ViewPort);
        self.consume_token();
        self.parse_body(node, Body::RuleSetDeclaration)
    }

    fn parse_keyframe(&mut self) -> Option<usize> {
        if self.token.kind != Kind::AtKeyword
            || !KEYFRAME_KEYWORDS
                .iter()
                .any(|keyword| self.token.text.eq_ignore_ascii_case(keyword))
        {
            return None;
        }
        let node = self.create(NodeType::Keyframe);
        let keyword = self.create(NodeType::Undefined);
        self.consume_token();
        self.finish(keyword);
        self.set_field(node, Field::Keyword, Some(keyword), Some(0));
        let identifier = self.parse_ident(reference::KEYFRAME);
        if !self.set_field(node, Field::Identifier, identifier, Some(0)) {
            return self.finish_with(
                node,
                Some(ParseError::IdentifierExpected),
                Some(&[Kind::CurlyR]),
                None,
            );
        }
        self.parse_body(node, Body::KeyframeSelector)
    }

    fn parse_keyframe_selector_item(&mut self, node: usize) -> bool {
        let mut has_content = false;
        let identifier = self.parse_ident(0);
        if self.add_child(node, identifier) {
            has_content = true;
        }
        if self.accept(Kind::Percentage) {
            has_content = true;
        }
        has_content
    }

    fn parse_keyframe_selector(&mut self) -> Option<usize> {
        if self.scss() {
            return self
                .try_parse_keyframe_selector()
                .or_else(|| self.parse_control_statement(Body::KeyframeSelector))
                .or_else(|| self.parse_warn_and_debug())
                .or_else(|| self.parse_mixin_reference())
                .or_else(|| self.parse_function_declaration())
                .or_else(|| self.parse_variable_declaration(&[]))
                .or_else(|| self.parse_mixin_content());
        }
        let node = self.create(NodeType::KeyframeSelector);
        if !self.parse_keyframe_selector_item(node) {
            return None;
        }
        while self.accept(Kind::Comma) {
            if !self.parse_keyframe_selector_item(node) {
                return self.fail_with(node, ParseError::PercentageExpected);
            }
        }
        self.parse_body(node, Body::RuleSetDeclaration)
    }

    fn try_parse_keyframe_selector(&mut self) -> Option<usize> {
        let node = self.create(NodeType::KeyframeSelector);
        let mark = self.mark();
        if !self.parse_keyframe_selector_item(node) {
            return None;
        }
        while self.accept(Kind::Comma) {
            if !self.parse_keyframe_selector_item(node) {
                self.restore(mark);
                return None;
            }
        }
        if !self.peek(Kind::CurlyL) {
            self.restore(mark);
            return None;
        }
        self.parse_body(node, Body::RuleSetDeclaration)
    }

    fn parse_property_at_rule(&mut self) -> Option<usize> {
        if !self.peek_keyword("@property") {
            return None;
        }
        let node = self.create(NodeType::PropertyAtRule);
        self.consume_token();
        if !self.peek_custom_property() {
            return self.fail_with(node, ParseError::IdentifierExpected);
        }
        let name = self.parse_ident(reference::PROPERTY);
        if !self.set_field(node, Field::Name, name, None) {
            return self.fail_with(node, ParseError::IdentifierExpected);
        }
        self.parse_body(node, Body::Declaration)
    }

    fn parse_layer(&mut self, is_nested: bool) -> Option<usize> {
        if !self.peek_keyword("@layer") {
            return None;
        }
        let node = self.create(NodeType::Layer);
        self.consume_token();
        let names = self.parse_layer_name_list();
        if names.is_some() {
            self.set_field(node, Field::Names, names, None);
        }
        if names.is_none_or(|names| self.nodes[names].children.len() == 1)
            && self.peek(Kind::CurlyL)
        {
            return self.parse_body(node, Body::Nested(is_nested));
        }
        if !self.accept(Kind::SemiColon) {
            return self.fail_with(node, ParseError::SemiColonExpected);
        }
        self.finish(node)
    }

    fn parse_layer_name_list(&mut self) -> Option<usize> {
        let node = self.create(NodeType::LayerNameList);
        let name = self.parse_layer_name();
        if !self.add_child(node, name) {
            return None;
        }
        while self.accept(Kind::Comma) {
            let name = self.parse_layer_name();
            if !self.add_child(node, name) {
                return self.fail_with(node, ParseError::IdentifierExpected);
            }
        }
        self.finish(node)
    }

    fn parse_layer_name(&mut self) -> Option<usize> {
        let node = self.create(NodeType::LayerName);
        let identifier = self.parse_ident(0);
        if !self.add_child(node, identifier) {
            return None;
        }
        while !self.has_whitespace() && self.accept_delim(".") {
            if self.has_whitespace() {
                return self.fail_with(node, ParseError::IdentifierExpected);
            }
            let identifier = self.parse_ident(0);
            if !self.add_child(node, identifier) {
                return self.fail_with(node, ParseError::IdentifierExpected);
            }
        }
        self.finish(node)
    }

    fn parse_supports(&mut self, is_nested: bool) -> Option<usize> {
        if !self.peek_keyword("@supports") {
            return None;
        }
        let node = self.create(NodeType::Supports);
        self.consume_token();
        let condition = self.parse_supports_condition();
        self.add_child(node, condition);
        self.parse_body(node, Body::Nested(is_nested))
    }

    fn parse_supports_condition(&mut self) -> Option<usize> {
        self.guarded(|parser| {
            if parser.scss()
                && let Some(interpolation) = parser.parse_interpolation()
            {
                return Some(interpolation);
            }
            parser.parse_css_supports_condition()
        })
    }

    fn parse_css_supports_condition(&mut self) -> Option<usize> {
        let node = self.create(NodeType::SupportsCondition);
        if self.accept_ident("not") {
            let condition = self.parse_supports_condition_in_parens();
            self.add_child(node, condition);
        } else {
            let condition = self.parse_supports_condition_in_parens();
            self.add_child(node, condition);
            if self.token.kind == Kind::Ident
                && (self.token.text.eq_ignore_ascii_case("and")
                    || self.token.text.eq_ignore_ascii_case("or"))
            {
                let text = self.token.text.to_ascii_lowercase();
                while self.accept_ident(&text) {
                    let condition = self.parse_supports_condition_in_parens();
                    self.add_child(node, condition);
                }
            }
        }
        self.finish(node)
    }

    fn parse_supports_condition_in_parens(&mut self) -> Option<usize> {
        let node = self.create(NodeType::SupportsCondition);
        if self.accept(Kind::ParenthesisL) {
            self.nodes[node].l_paren = self.prev.as_ref().map(|prev| prev.offset);
            let declaration = self.try_to_parse_declaration(Some(&[Kind::ParenthesisR]));
            if !self.add_child(node, declaration) && self.parse_supports_condition().is_none() {
                return self.fail_with(node, ParseError::ConditionExpected);
            }
            if !self.accept(Kind::ParenthesisR) {
                return self.finish_with(
                    node,
                    Some(ParseError::RightParenthesisExpected),
                    Some(&[Kind::ParenthesisR]),
                    Some(&[]),
                );
            }
            self.nodes[node].r_paren = self.prev.as_ref().map(|prev| prev.offset);
            return self.finish(node);
        } else if self.peek(Kind::Ident) {
            let mark = self.mark();
            self.consume_token();
            if !self.has_whitespace() && self.accept(Kind::ParenthesisL) {
                let mut open = 1usize;
                while self.token.kind != Kind::Eof && open != 0 {
                    if self.token.kind == Kind::ParenthesisL {
                        open += 1;
                    } else if self.token.kind == Kind::ParenthesisR {
                        open -= 1;
                    }
                    self.consume_token();
                }
                return self.finish(node);
            }
            self.restore(mark);
        }
        self.finish_with(
            node,
            Some(ParseError::LeftParenthesisExpected),
            Some(&[]),
            Some(&[Kind::ParenthesisL]),
        )
    }

    fn parse_media(&mut self, is_nested: bool) -> Option<usize> {
        if !self.peek_keyword("@media") {
            return None;
        }
        let node = self.create(NodeType::Media);
        self.consume_token();
        let list = self.parse_media_query_list();
        if !self.add_child(node, list) {
            return self.fail_with(node, ParseError::MediaQueryExpected);
        }
        self.parse_body(node, Body::Nested(is_nested))
    }

    fn parse_media_query_list(&mut self) -> Option<usize> {
        let node = self.create_with(NodeType::Undefined, Class::Medialist);
        let query = self.parse_media_query();
        if !self.add_child(node, query) {
            return self.fail_with(node, ParseError::MediaQueryExpected);
        }
        while self.accept(Kind::Comma) {
            let query = self.parse_media_query();
            if !self.add_child(node, query) {
                return self.fail_with(node, ParseError::MediaQueryExpected);
            }
        }
        self.finish(node)
    }

    fn parse_media_query(&mut self) -> Option<usize> {
        let node = self.create(NodeType::MediaQuery);
        let mark = self.mark();
        self.accept_ident("not");
        if !self.peek(Kind::ParenthesisL) {
            self.accept_ident("only");
            let identifier = self.parse_ident(0);
            if !self.add_child(node, identifier) {
                return None;
            }
            if self.accept_ident("and") {
                let condition = self.parse_media_condition();
                self.add_child(node, condition);
            }
        } else {
            self.restore(mark);
            let condition = self.parse_media_condition();
            self.add_child(node, condition);
        }
        self.finish(node)
    }

    fn parse_ratio(&mut self) -> Option<usize> {
        let mark = self.mark();
        let node = self.create(NodeType::RatioValue);
        self.parse_numeric()?;
        if !self.accept_delim("/") {
            self.restore(mark);
            return None;
        }
        if self.parse_numeric().is_none() {
            return self.fail_with(node, ParseError::NumberExpected);
        }
        self.finish(node)
    }

    fn parse_media_condition(&mut self) -> Option<usize> {
        self.guarded(|parser| {
            if parser.scss()
                && let Some(interpolation) = parser.parse_interpolation()
            {
                return Some(interpolation);
            }
            parser.parse_css_media_condition()
        })
    }

    fn parse_css_media_condition(&mut self) -> Option<usize> {
        let node = self.create(NodeType::MediaCondition);
        self.accept_ident("not");
        let mut parse_expression = true;
        while parse_expression {
            if !self.accept(Kind::ParenthesisL) {
                return self.finish_with(
                    node,
                    Some(ParseError::LeftParenthesisExpected),
                    Some(&[]),
                    Some(&[Kind::CurlyL]),
                );
            }
            let child = if self.peek(Kind::ParenthesisL) || self.peek_ident("not") {
                self.parse_media_condition()
            } else {
                self.parse_media_feature()
            };
            self.add_child(node, child);
            if !self.accept(Kind::ParenthesisR) {
                return self.finish_with(
                    node,
                    Some(ParseError::RightParenthesisExpected),
                    Some(&[]),
                    Some(&[Kind::CurlyL]),
                );
            }
            parse_expression = self.accept_ident("and") || self.accept_ident("or");
        }
        self.finish(node)
    }

    fn feature_value_or_fail(&mut self, node: usize, error: ParseError) -> Option<Option<usize>> {
        let value = self.parse_media_feature_value();
        if !self.add_child(node, value) {
            return Some(self.finish_with(
                node,
                Some(error),
                Some(&[]),
                Some(&[Kind::ParenthesisR]),
            ));
        }
        None
    }

    fn parse_media_feature(&mut self) -> Option<usize> {
        let node = self.create(NodeType::MediaFeature);
        let name = self.parse_media_feature_name();
        if self.add_child(node, name) {
            if self.accept(Kind::Colon) {
                if let Some(result) = self.feature_value_or_fail(node, ParseError::TermExpected) {
                    return result;
                }
            } else if self.parse_media_feature_range_operator() {
                if let Some(result) = self.feature_value_or_fail(node, ParseError::TermExpected) {
                    return result;
                }
                if self.parse_media_feature_range_operator()
                    && let Some(result) = self.feature_value_or_fail(node, ParseError::TermExpected)
                {
                    return result;
                }
            }
        } else {
            let value = self.parse_media_feature_value();
            if !self.add_child(node, value) {
                return self.finish_with(
                    node,
                    Some(ParseError::IdentifierExpected),
                    Some(&[]),
                    Some(&[Kind::ParenthesisR]),
                );
            }
            if !self.parse_media_feature_range_operator() {
                return self.finish_with(
                    node,
                    Some(ParseError::OperatorExpected),
                    Some(&[]),
                    Some(&[Kind::ParenthesisR]),
                );
            }
            let name = self.parse_media_feature_name();
            if !self.add_child(node, name) {
                return self.finish_with(
                    node,
                    Some(ParseError::IdentifierExpected),
                    Some(&[]),
                    Some(&[Kind::ParenthesisR]),
                );
            }
            if self.parse_media_feature_range_operator()
                && let Some(result) = self.feature_value_or_fail(node, ParseError::TermExpected)
            {
                return result;
            }
        }
        self.finish(node)
    }

    fn parse_media_feature_range_operator(&mut self) -> bool {
        if self.scss()
            && (self.accept(Kind::SmallerEqualsOperator)
                || self.accept(Kind::GreaterEqualsOperator))
        {
            return true;
        }
        if self.accept_delim("<") || self.accept_delim(">") {
            if !self.has_whitespace() {
                self.accept_delim("=");
            }
            return true;
        }
        self.accept_delim("=")
    }

    fn parse_media_feature_name(&mut self) -> Option<usize> {
        if self.scss() {
            return self
                .parse_module_member()
                .or_else(|| self.parse_function())
                .or_else(|| self.parse_ident(0))
                .or_else(|| self.parse_variable());
        }
        self.parse_ident(0)
    }

    fn parse_media_feature_value(&mut self) -> Option<usize> {
        self.parse_ratio().or_else(|| self.parse_term_expression())
    }

    fn parse_page(&mut self) -> Option<usize> {
        if !self.peek_keyword("@page") {
            return None;
        }
        let node = self.create(NodeType::Page);
        self.consume_token();
        let selector = self.parse_page_selector();
        if self.add_child(node, selector) {
            while self.accept(Kind::Comma) {
                let selector = self.parse_page_selector();
                if !self.add_child(node, selector) {
                    return self.fail_with(node, ParseError::IdentifierExpected);
                }
            }
        }
        self.parse_body(node, Body::PageDeclaration)
    }

    fn parse_page_margin_box(&mut self) -> Option<usize> {
        if !self.peek(Kind::AtKeyword) {
            return None;
        }
        let node = self.create(NodeType::PageBoxMarginBox);
        if !self.accept_one_keyword(&PAGE_BOX_DIRECTIVES) {
            self.mark_error(
                node,
                ParseError::UnknownAtRule,
                Some(&[]),
                Some(&[Kind::CurlyL]),
            );
        }
        self.parse_body(node, Body::RuleSetDeclaration)
    }

    fn parse_page_selector(&mut self) -> Option<usize> {
        if !self.peek(Kind::Ident) && !self.peek(Kind::Colon) {
            return None;
        }
        let node = self.create(NodeType::Undefined);
        let identifier = self.parse_ident(0);
        self.add_child(node, identifier);
        if self.accept(Kind::Colon) {
            let identifier = self.parse_ident(0);
            if !self.add_child(node, identifier) {
                return self.fail_with(node, ParseError::IdentifierExpected);
            }
        }
        self.finish(node)
    }

    fn parse_document(&mut self) -> Option<usize> {
        if !self.peek_keyword("@-moz-document") {
            return None;
        }
        let node = self.create(NodeType::Document);
        self.consume_token();
        self.resync(Some(&[]), Some(&[Kind::CurlyL]));
        self.parse_body(node, Body::Statement)
    }

    fn parse_container(&mut self, is_nested: bool) -> Option<usize> {
        if !self.peek_keyword("@container") {
            return None;
        }
        let node = self.create(NodeType::Container);
        self.consume_token();
        let name = self.parse_ident(0);
        self.add_child(node, name);
        let query = self.parse_container_query();
        self.add_child(node, query);
        self.parse_body(node, Body::Nested(is_nested))
    }

    fn parse_joined(&mut self, node: usize, parse: fn(&mut Self) -> Option<usize>) {
        let first = parse(self);
        self.add_child(node, first);
        for joiner in ["and", "or"] {
            if self.peek_ident(joiner) {
                while self.accept_ident(joiner) {
                    let next = parse(self);
                    self.add_child(node, next);
                }
                return;
            }
        }
    }

    fn parse_container_query(&mut self) -> Option<usize> {
        self.guarded(|parser| {
            let node = parser.create(NodeType::Undefined);
            if parser.accept_ident("not") {
                let query = parser.parse_container_query_in_parens();
                parser.add_child(node, query);
            } else {
                parser.parse_joined(node, Self::parse_container_query_in_parens);
            }
            parser.finish(node)
        })
    }

    fn fail_before_curly(&mut self, node: usize, error: ParseError) -> Option<usize> {
        self.finish_with(node, Some(error), Some(&[]), Some(&[Kind::CurlyL]))
    }

    fn parse_container_query_in_parens(&mut self) -> Option<usize> {
        let node = self.create(NodeType::Undefined);
        if self.accept(Kind::ParenthesisL) {
            let child = if self.peek_ident("not") || self.peek(Kind::ParenthesisL) {
                self.parse_container_query()
            } else {
                self.parse_media_feature()
            };
            self.add_child(node, child);
            if !self.accept(Kind::ParenthesisR) {
                return self.fail_before_curly(node, ParseError::RightParenthesisExpected);
            }
        } else if self.accept_ident("style") {
            if self.has_whitespace() || !self.accept(Kind::ParenthesisL) {
                return self.fail_before_curly(node, ParseError::LeftParenthesisExpected);
            }
            let query = self.parse_style_query();
            self.add_child(node, query);
            if !self.accept(Kind::ParenthesisR) {
                return self.fail_before_curly(node, ParseError::RightParenthesisExpected);
            }
        } else {
            return self.fail_before_curly(node, ParseError::LeftParenthesisExpected);
        }
        self.finish(node)
    }

    fn parse_style_query(&mut self) -> Option<usize> {
        self.guarded(|parser| {
            let node = parser.create(NodeType::Undefined);
            if parser.accept_ident("not") {
                let query = parser.parse_style_in_parens();
                parser.add_child(node, query);
            } else if parser.peek(Kind::ParenthesisL) {
                parser.parse_joined(node, Self::parse_style_in_parens);
            } else {
                let declaration = parser.parse_declaration(Some(&[Kind::ParenthesisR]));
                parser.add_child(node, declaration);
            }
            parser.finish(node)
        })
    }

    fn parse_style_in_parens(&mut self) -> Option<usize> {
        let node = self.create(NodeType::Undefined);
        if !self.accept(Kind::ParenthesisL) {
            return self.fail_before_curly(node, ParseError::LeftParenthesisExpected);
        }
        let query = self.parse_style_query();
        self.add_child(node, query);
        if !self.accept(Kind::ParenthesisR) {
            return self.fail_before_curly(node, ParseError::RightParenthesisExpected);
        }
        self.finish(node)
    }

    fn parse_unknown_at_rule(&mut self) -> Option<usize> {
        if !self.peek(Kind::AtKeyword) {
            return None;
        }
        let node = self.create(NodeType::UnknownAtRule);
        let name = self.parse_unknown_at_rule_name();
        self.add_child(node, Some(name));
        let (mut opened, mut curly, mut parens, mut brackets) = (0usize, 0isize, 0isize, 0isize);
        loop {
            match self.token.kind {
                Kind::SemiColon if curly == 0 && parens == 0 && brackets == 0 => break,
                Kind::Eof => {
                    let error = if curly > 0 {
                        Some(ParseError::RightCurlyExpected)
                    } else if brackets > 0 {
                        Some(ParseError::RightSquareBracketExpected)
                    } else if parens > 0 {
                        Some(ParseError::RightParenthesisExpected)
                    } else {
                        None
                    };
                    return self.finish_with(node, error, None, None);
                }
                Kind::CurlyL => {
                    opened += 1;
                    curly += 1;
                }
                Kind::CurlyR => {
                    curly -= 1;
                    if opened > 0 && curly == 0 {
                        self.consume_token();
                        if brackets > 0 {
                            return self.fail_with(node, ParseError::RightSquareBracketExpected);
                        }
                        if parens > 0 {
                            return self.fail_with(node, ParseError::RightParenthesisExpected);
                        }
                        break;
                    }
                    if curly < 0 {
                        if parens == 0 && brackets == 0 {
                            break;
                        }
                        return self.fail_with(node, ParseError::LeftCurlyExpected);
                    }
                }
                Kind::ParenthesisL => parens += 1,
                Kind::ParenthesisR => {
                    parens -= 1;
                    if parens < 0 {
                        return self.fail_with(node, ParseError::LeftParenthesisExpected);
                    }
                }
                Kind::BracketL => brackets += 1,
                Kind::BracketR => {
                    brackets -= 1;
                    if brackets < 0 {
                        return self.fail_with(node, ParseError::LeftSquareBracketExpected);
                    }
                }
                _ => {}
            }
            self.consume_token();
        }
        Some(node)
    }

    fn parse_unknown_at_rule_name(&mut self) -> usize {
        let node = self.create(NodeType::Undefined);
        if self.accept(Kind::AtKeyword) {
            self.finish(node);
        }
        node
    }

    fn operator_node(&mut self) -> Option<usize> {
        let node = self.create(NodeType::Operator);
        self.consume_token();
        self.finish(node)
    }

    fn parse_operator(&mut self) -> Option<usize> {
        if self.scss()
            && (self.peek(Kind::EqualsOperator)
                || self.peek(Kind::NotEqualsOperator)
                || self.peek(Kind::GreaterEqualsOperator)
                || self.peek(Kind::SmallerEqualsOperator)
                || self.peek_delim(">")
                || self.peek_delim("<")
                || self.peek_ident("and")
                || self.peek_ident("or")
                || self.peek_delim("%"))
        {
            return self.operator_node();
        }
        if self.peek_delim("/")
            || self.peek_delim("*")
            || self.peek_delim("+")
            || self.peek_delim("-")
            || self.peek(Kind::Dashmatch)
            || self.peek(Kind::Includes)
            || self.peek(Kind::SubstringOperator)
            || self.peek(Kind::PrefixOperator)
            || self.peek(Kind::SuffixOperator)
            || self.peek_delim("=")
        {
            return self.operator_node();
        }
        None
    }

    fn parse_unary_operator(&mut self) -> Option<usize> {
        if (self.scss() && self.peek_ident("not")) || self.peek_delim("+") || self.peek_delim("-") {
            let node = self.create(NodeType::Undefined);
            self.consume_token();
            return self.finish(node);
        }
        None
    }

    fn combinator(&mut self, kind: NodeType) -> Option<usize> {
        let node = self.create(kind);
        self.consume_token();
        self.finish(node)
    }

    fn parse_combinator(&mut self) -> Option<usize> {
        if self.peek_delim(">") {
            let node = self.create(NodeType::Undefined);
            self.consume_token();
            let mark = self.mark();
            if !self.has_whitespace() && self.accept_delim(">") {
                if !self.has_whitespace() && self.accept_delim(">") {
                    self.nodes[node].kind = NodeType::SelectorCombinatorShadowPiercingDescendant;
                    return self.finish(node);
                }
                self.restore(mark);
            }
            self.nodes[node].kind = NodeType::SelectorCombinatorParent;
            return self.finish(node);
        }
        if self.peek_delim("+") {
            return self.combinator(NodeType::SelectorCombinatorSibling);
        }
        if self.peek_delim("~") {
            return self.combinator(NodeType::SelectorCombinatorAllSiblings);
        }
        if self.peek_delim("/") {
            let node = self.create(NodeType::Undefined);
            self.consume_token();
            let mark = self.mark();
            if !self.has_whitespace()
                && self.accept_ident("deep")
                && !self.has_whitespace()
                && self.accept_delim("/")
            {
                self.nodes[node].kind = NodeType::SelectorCombinatorShadowPiercingDescendant;
                return self.finish(node);
            }
            self.restore(mark);
        }
        None
    }

    fn parse_simple_selector(&mut self) -> Option<usize> {
        self.guarded(|parser| {
            let node = parser.create(NodeType::SimpleSelector);
            let mut count = 0usize;
            let first = match parser.parse_element_name() {
                Some(name) => Some(name),
                None => parser.parse_nesting_selector(),
            };
            if parser.add_child(node, first) {
                count += 1;
            }
            while count == 0 || !parser.has_whitespace() {
                let body = parser.parse_simple_selector_body();
                if !parser.add_child(node, body) {
                    break;
                }
                count += 1;
            }
            if count > 0 {
                return parser.finish(node);
            }
            None
        })
    }

    fn parse_nesting_selector(&mut self) -> Option<usize> {
        if !self.peek_delim("&") {
            return None;
        }
        let node = self.create(NodeType::SelectorCombinator);
        self.consume_token();
        if self.scss() {
            while !self.has_whitespace() {
                if self.accept_delim("-") || self.accept(Kind::Num) || self.accept(Kind::Dimension)
                {
                    continue;
                }
                let identifier = self.parse_ident(0);
                if self.add_child(node, identifier) || self.accept_delim("&") {
                    continue;
                }
                break;
            }
        }
        self.finish(node)
    }

    fn parse_simple_selector_body(&mut self) -> Option<usize> {
        if self.scss()
            && let Some(placeholder) = self.parse_selector_placeholder()
        {
            return Some(placeholder);
        }
        self.parse_pseudo()
            .or_else(|| self.parse_hash())
            .or_else(|| self.parse_class())
            .or_else(|| self.parse_attrib())
    }

    fn parse_hash(&mut self) -> Option<usize> {
        if !self.peek(Kind::Hash) && !self.peek_delim("#") {
            return None;
        }
        let node = self.create(NodeType::IdentifierSelector);
        if self.accept_delim("#") {
            if self.has_whitespace() {
                return self.fail_with(node, ParseError::IdentifierExpected);
            }
            let identifier = self.parse_ident(0);
            if !self.add_child(node, identifier) {
                return self.fail_with(node, ParseError::IdentifierExpected);
            }
        } else {
            self.consume_token();
        }
        self.finish(node)
    }

    fn parse_class(&mut self) -> Option<usize> {
        if !self.peek_delim(".") {
            return None;
        }
        let node = self.create(NodeType::ClassSelector);
        self.consume_token();
        if self.has_whitespace() {
            return self.fail_with(node, ParseError::IdentifierExpected);
        }
        let identifier = self.parse_ident(0);
        if !self.add_child(node, identifier) {
            return self.fail_with(node, ParseError::IdentifierExpected);
        }
        self.finish(node)
    }

    fn parse_element_name(&mut self) -> Option<usize> {
        let mark = self.mark();
        let node = self.create(NodeType::ElementNameSelector);
        let prefix = self.parse_namespace_prefix();
        self.add_child(node, prefix);
        let identifier = self.parse_ident(0);
        if !self.add_child(node, identifier) && !self.accept_delim("*") {
            self.restore(mark);
            return None;
        }
        self.finish(node);
        if self.scss() && !self.has_whitespace() && self.peek(Kind::ParenthesisL) {
            self.restore(mark);
            return None;
        }
        Some(node)
    }

    fn parse_namespace_prefix(&mut self) -> Option<usize> {
        let mark = self.mark();
        let node = self.create(NodeType::NamespacePrefix);
        let identifier = self.parse_ident(0);
        if !self.add_child(node, identifier) {
            self.accept_delim("*");
        }
        if !self.accept_delim("|") {
            self.restore(mark);
            return None;
        }
        self.finish(node)
    }

    fn parse_attrib(&mut self) -> Option<usize> {
        if !self.peek(Kind::BracketL) {
            return None;
        }
        let node = self.create(NodeType::AttributeSelector);
        self.consume_token();
        let prefix = self.parse_namespace_prefix();
        self.set_field(node, Field::NamespacePrefix, prefix, None);
        let identifier = self.parse_ident(0);
        if !self.set_field(node, Field::Identifier, identifier, None) {
            return self.fail_with(node, ParseError::IdentifierExpected);
        }
        let operator = self.parse_operator();
        if self.set_field(node, Field::Operator, operator, None) {
            let value = self.parse_binary_expr(None, None);
            self.set_field(node, Field::Value, value, None);
            self.accept_ident("i");
            self.accept_ident("s");
        }
        if !self.accept(Kind::BracketR) {
            return self.fail_with(node, ParseError::RightSquareBracketExpected);
        }
        self.finish(node)
    }

    fn try_as_selector(&mut self) -> Option<usize> {
        let selectors = self.create(NodeType::Undefined);
        let selector = self.parse_selector(true);
        if !self.add_child(selectors, selector) {
            return None;
        }
        while self.accept(Kind::Comma) {
            let selector = self.parse_selector(true);
            if !self.add_child(selectors, selector) {
                break;
            }
        }
        if self.peek(Kind::ParenthesisR) {
            return self.finish(selectors);
        }
        None
    }

    fn parse_pseudo(&mut self) -> Option<usize> {
        let node = self.try_parse_pseudo_identifier()?;
        if !self.has_whitespace() && self.accept(Kind::ParenthesisL) {
            let selector = self.try_parse(Self::try_as_selector);
            if !self.add_child(node, selector) {
                let expression = self.parse_binary_expr(None, None);
                if self.add_child(node, expression) && self.accept_ident("of") {
                    let selector = self.try_parse(Self::try_as_selector);
                    if !self.add_child(node, selector) {
                        return self.fail_with(node, ParseError::SelectorExpected);
                    }
                }
            }
            if !self.accept(Kind::ParenthesisR) {
                return self.fail_with(node, ParseError::RightParenthesisExpected);
            }
        }
        self.finish(node)
    }

    fn try_parse_pseudo_identifier(&mut self) -> Option<usize> {
        if self.scss()
            && let Some(interpolation) = self.parse_interpolation()
        {
            return Some(interpolation);
        }
        if !self.peek(Kind::Colon) {
            return None;
        }
        let mark = self.mark();
        let node = self.create(NodeType::PseudoSelector);
        self.consume_token();
        if self.has_whitespace() {
            self.restore(mark);
            return None;
        }
        self.accept(Kind::Colon);
        if self.has_whitespace() {
            return self.fail_with(node, ParseError::IdentifierExpected);
        }
        let identifier = self.parse_ident(0);
        if !self.add_child(node, identifier) {
            return self.fail_with(node, ParseError::IdentifierExpected);
        }
        self.finish(node)
    }

    fn try_parse_prio(&mut self) -> Option<usize> {
        let mark = self.mark();
        let prio = self.parse_prio();
        if prio.is_none() {
            self.restore(mark);
        }
        prio
    }

    fn parse_prio(&mut self) -> Option<usize> {
        if !self.peek(Kind::Exclamation) {
            return None;
        }
        let node = self.create(NodeType::Prio);
        if self.accept(Kind::Exclamation) && self.accept_ident("important") {
            return self.finish(node);
        }
        None
    }

    fn parse_expr(&mut self, stop_on_comma: bool) -> Option<usize> {
        self.guarded(|parser| {
            let node = parser.create(NodeType::Expression);
            let first = parser.parse_binary_expr(None, None);
            if !parser.add_child(node, first) {
                return None;
            }
            loop {
                if parser.peek(Kind::Comma) {
                    if stop_on_comma {
                        return parser.finish(node);
                    }
                    parser.consume_token();
                }
                let next = parser.parse_binary_expr(None, None);
                if !parser.add_child(node, next) {
                    break;
                }
            }
            parser.finish(node)
        })
    }

    fn parse_unicode_range(&mut self) -> Option<usize> {
        if !self.peek_ident("u") {
            return None;
        }
        let node = self.create(NodeType::UnicodeRange);
        if !self.accept_unicode_range() {
            return None;
        }
        self.finish(node)
    }

    fn parse_named_line(&mut self) -> Option<usize> {
        if !self.peek(Kind::BracketL) {
            return None;
        }
        let node = self.create(NodeType::GridLine);
        self.consume_token();
        loop {
            let identifier = self.parse_ident(0);
            if !self.add_child(node, identifier) {
                break;
            }
        }
        if !self.accept(Kind::BracketR) {
            return self.fail_with(node, ParseError::RightSquareBracketExpected);
        }
        self.finish(node)
    }

    fn parse_binary_expr(&mut self, left: Option<usize>, operator: Option<usize>) -> Option<usize> {
        self.guarded(|parser| {
            let node = parser.create(NodeType::BinaryExpression);
            let left = match left {
                Some(left) => Some(left),
                None => parser.parse_term(),
            };
            if !parser.set_field(node, Field::Left, left, None) {
                return None;
            }
            let operator = match operator {
                Some(operator) => Some(operator),
                None => parser.parse_operator(),
            };
            if !parser.set_field(node, Field::Operator, operator, None) {
                return parser.finish(node);
            }
            let right = parser.parse_term();
            if !parser.set_field(node, Field::Right, right, None) {
                return parser.fail_with(node, ParseError::TermExpected);
            }
            parser.finish(node);
            let mut result = node;
            if let Some(operator) = parser.parse_operator() {
                result = parser.parse_binary_expr(Some(node), Some(operator))?;
            }
            parser.finish(result)
        })
    }

    fn parse_term(&mut self) -> Option<usize> {
        self.guarded(|parser| {
            let node = parser.create(NodeType::Term);
            let operator = parser.parse_unary_operator();
            parser.set_field(node, Field::Operator, operator, None);
            let expression = parser.parse_term_expression();
            if parser.set_field(node, Field::Expression, expression, None) {
                return parser.finish(node);
            }
            None
        })
    }

    fn parse_term_expression(&mut self) -> Option<usize> {
        if self.scss() {
            let scss = self
                .parse_module_member()
                .or_else(|| self.parse_variable())
                .or_else(|| self.parse_nesting_selector());
            if scss.is_some() {
                return scss;
            }
        }
        self.parse_uri_literal()
            .or_else(|| self.parse_unicode_range())
            .or_else(|| self.parse_function())
            .or_else(|| self.parse_ident(0))
            .or_else(|| self.parse_string_literal())
            .or_else(|| self.parse_numeric())
            .or_else(|| self.parse_hex_color())
            .or_else(|| self.parse_operation())
            .or_else(|| self.parse_named_line())
    }

    fn parse_operation(&mut self) -> Option<usize> {
        if !self.peek(Kind::ParenthesisL) {
            return None;
        }
        let node = self.create(NodeType::Undefined);
        self.consume_token();
        if self.scss() {
            loop {
                let element = self.parse_list_element();
                if !self.add_child(node, element) {
                    break;
                }
                self.accept(Kind::Comma);
            }
        } else {
            let expression = self.parse_expr(false);
            self.add_child(node, expression);
        }
        if !self.accept(Kind::ParenthesisR) {
            return self.fail_with(node, ParseError::RightParenthesisExpected);
        }
        self.finish(node)
    }

    fn parse_numeric(&mut self) -> Option<usize> {
        if !matches!(
            self.token.kind,
            Kind::Num
                | Kind::Percentage
                | Kind::Resolution
                | Kind::Length
                | Kind::Ems
                | Kind::Exs
                | Kind::Angle
                | Kind::Time
                | Kind::Dimension
                | Kind::ContainerQueryLength
                | Kind::Freq
        ) {
            return None;
        }
        let node = self.create(NodeType::NumericValue);
        self.consume_token();
        self.finish(node)
    }

    fn parse_string_literal(&mut self) -> Option<usize> {
        if !self.peek(Kind::String) && !self.peek(Kind::BadString) {
            return None;
        }
        let node = self.create(NodeType::StringLiteral);
        self.consume_token();
        self.finish(node)
    }

    fn parse_uri_literal(&mut self) -> Option<usize> {
        if self.token.kind != Kind::Ident
            || !(self.token.text.eq_ignore_ascii_case("url")
                || self.token.text.eq_ignore_ascii_case("url-prefix"))
        {
            return None;
        }
        let mark = self.mark();
        let node = self.create(NodeType::URILiteral);
        self.accept(Kind::Ident);
        if self.has_whitespace() || !self.peek(Kind::ParenthesisL) {
            self.restore(mark);
            return None;
        }
        self.scanner.in_url = true;
        self.consume_token();
        let argument = self.parse_url_argument();
        self.add_child(node, argument);
        self.scanner.in_url = false;
        if !self.accept(Kind::ParenthesisR) {
            return self.fail_with(node, ParseError::RightParenthesisExpected);
        }
        self.finish(node)
    }

    fn parse_css_url_argument(&mut self) -> Option<usize> {
        let node = self.create(NodeType::Undefined);
        if !self.accept(Kind::String)
            && !self.accept(Kind::BadString)
            && !self.accept_unquoted_string()
        {
            return None;
        }
        self.finish(node)
    }

    fn parse_url_argument(&mut self) -> Option<usize> {
        if !self.scss() {
            return self.parse_css_url_argument();
        }
        let mark = self.mark();
        let node = self.parse_css_url_argument();
        if node.is_none() || !self.peek(Kind::ParenthesisR) {
            self.restore(mark);
            let node = self.create(NodeType::Undefined);
            let expression = self.parse_binary_expr(None, None);
            self.add_child(node, expression);
            return self.finish(node);
        }
        node
    }

    fn parse_ident(&mut self, references: u16) -> Option<usize> {
        if self.scss() {
            return self.parse_scss_ident(references);
        }
        if !self.peek(Kind::Ident) {
            return None;
        }
        let node = self.create(NodeType::Identifier);
        self.nodes[node].references = references;
        self.nodes[node].is_custom_property = self.peek_custom_property();
        self.consume_token();
        self.finish(node)
    }

    fn parse_scss_ident(&mut self, references: u16) -> Option<usize> {
        if !self.peek(Kind::Ident)
            && !self.peek(Kind::InterpolationFunction)
            && !self.peek_delim("-")
        {
            return None;
        }
        let node = self.create(NodeType::Identifier);
        self.nodes[node].references = references;
        self.nodes[node].is_custom_property = self.peek_custom_property();
        let mut has_content = false;
        loop {
            let matched = self.accept(Kind::Ident) || {
                let interpolation = self.ident_interpolation();
                self.add_child(node, interpolation) || (has_content && self.accept_word_start())
            };
            if !matched {
                break;
            }
            has_content = true;
            if self.has_whitespace() {
                break;
            }
        }
        if has_content {
            return self.finish(node);
        }
        None
    }

    fn ident_interpolation(&mut self) -> Option<usize> {
        let mark = self.mark();
        if self.accept_delim("-") {
            if !self.has_whitespace() {
                self.accept_delim("-");
            }
            if self.has_whitespace() {
                self.restore(mark);
                return None;
            }
        }
        self.parse_interpolation()
    }

    fn parse_function(&mut self) -> Option<usize> {
        let mark = self.mark();
        let node = self.create(NodeType::Function);
        let identifier = self.parse_function_identifier();
        if !self.set_field(node, Field::Identifier, identifier, Some(0)) {
            return None;
        }
        if self.has_whitespace() || !self.accept(Kind::ParenthesisL) {
            self.restore(mark);
            return None;
        }
        let arguments = self.nodelist(node, Field::Arguments);
        let argument = self.parse_function_argument();
        if self.add_child(arguments, argument) {
            while self.accept(Kind::Comma) {
                if self.peek(Kind::ParenthesisR) {
                    break;
                }
                let argument = self.parse_function_argument();
                if !self.add_child(arguments, argument) {
                    self.mark_error(node, ParseError::ExpressionExpected, None, None);
                }
            }
        }
        if !self.accept(Kind::ParenthesisR) {
            return self.fail_with(node, ParseError::RightParenthesisExpected);
        }
        self.finish(node)
    }

    fn parse_function_identifier(&mut self) -> Option<usize> {
        if !self.peek(Kind::Ident) {
            return None;
        }
        let node = self.create(NodeType::Identifier);
        self.nodes[node].references = reference::FUNCTION;
        if self.accept_ident("progid") {
            if self.accept(Kind::Colon) {
                while self.accept(Kind::Ident) && self.accept_delim(".") {}
            }
            return self.finish(node);
        }
        self.consume_token();
        self.finish(node)
    }

    fn parse_function_argument(&mut self) -> Option<usize> {
        let node = self.create(NodeType::FunctionArgument);
        if !self.scss() {
            let value = self.parse_expr(true);
            if self.set_field(node, Field::Value, value, Some(0)) {
                return self.finish(node);
            }
            return None;
        }
        let mark = self.mark();
        if let Some(argument) = self.parse_variable() {
            if !self.accept(Kind::Colon) {
                if self.accept(Kind::Ellipsis) {
                    self.set_field(node, Field::Value, Some(argument), Some(0));
                    return self.finish(node);
                }
                self.restore(mark);
            } else {
                self.set_field(node, Field::Identifier, Some(argument), Some(0));
            }
        }
        let value = self.parse_expr(true);
        if self.set_field(node, Field::Value, value, Some(0)) {
            self.accept(Kind::Ellipsis);
            let prio = self.parse_prio();
            self.add_child(node, prio);
            return self.finish(node);
        }
        let prio = self.try_parse_prio();
        if self.set_field(node, Field::Value, prio, Some(0)) {
            return self.finish(node);
        }
        None
    }

    fn parse_hex_color(&mut self) -> Option<usize> {
        if self.token.kind != Kind::Hash || !is_hex_color(&self.token.text) {
            return None;
        }
        let node = self.create(NodeType::HexColorValue);
        self.consume_token();
        self.finish(node)
    }

    fn parse_variable_declaration(&mut self, panic: &'static [Kind]) -> Option<usize> {
        if !self.peek(Kind::VariableName) {
            return None;
        }
        let node = self.create(NodeType::VariableDeclaration);
        let variable = self.parse_variable();
        if !self.set_field(node, Field::Variable, variable, None) {
            return None;
        }
        if !self.accept(Kind::Colon) {
            return self.fail_with(node, ParseError::ColonExpected);
        }
        self.nodes[node].colon = self.prev.as_ref().map(|prev| prev.offset);
        let value = self.parse_expr(false);
        if !self.set_field(node, Field::Value, value, None) {
            return self.finish_with(
                node,
                Some(ParseError::VariableValueExpected),
                Some(&[]),
                Some(panic),
            );
        }
        while self.peek(Kind::Exclamation) {
            let prio = self.try_parse_prio();
            if self.add_child(node, prio) {
                continue;
            }
            self.consume_token();
            if !(self.token.kind == Kind::Ident
                && (self.token.text == "default" || self.token.text == "global"))
            {
                return self.fail_with(node, ParseError::UnknownKeyword);
            }
            self.consume_token();
        }
        if self.peek(Kind::SemiColon) {
            self.nodes[node].semicolon = Some(self.token.offset);
        }
        self.finish(node)
    }

    fn parse_variable(&mut self) -> Option<usize> {
        if !self.peek(Kind::VariableName) {
            return None;
        }
        let node = self.create(NodeType::VariableName);
        self.consume_token();
        Some(node)
    }

    fn parse_module_member(&mut self) -> Option<usize> {
        let mark = self.mark();
        let node = self.create(NodeType::Module);
        let identifier = self.parse_ident(reference::MODULE);
        if !self.set_field(node, Field::Identifier, identifier, Some(0)) {
            return None;
        }
        if self.has_whitespace() || !self.accept_delim(".") || self.has_whitespace() {
            self.restore(mark);
            return None;
        }
        let member = match self.parse_variable() {
            Some(variable) => Some(variable),
            None => self.parse_function(),
        };
        if !self.add_child(node, member) {
            return self.fail_with(node, ParseError::IdentifierOrVariableExpected);
        }
        Some(node)
    }

    fn parse_interpolation(&mut self) -> Option<usize> {
        if !self.peek(Kind::InterpolationFunction) {
            return None;
        }
        self.guarded(|parser| {
            let node = parser.create(NodeType::Interpolation);
            parser.consume_token();
            let expression = parser.parse_expr(false);
            if !parser.add_child(node, expression) && parser.parse_nesting_selector().is_none() {
                if parser.accept(Kind::CurlyR) {
                    return parser.finish(node);
                }
                return parser.fail_with(node, ParseError::ExpressionExpected);
            }
            if !parser.accept(Kind::CurlyR) {
                return parser.fail_with(node, ParseError::RightCurlyExpected);
            }
            parser.finish(node)
        })
    }

    fn parse_nested_properties(&mut self) -> Option<usize> {
        let node = self.create(NodeType::NestedProperties);
        self.parse_body(node, Body::Declaration)
    }

    fn parse_extends(&mut self) -> Option<usize> {
        if !self.peek_keyword("@extend") {
            return None;
        }
        let node = self.create(NodeType::ExtendsReference);
        self.consume_token();
        let selectors = self.nodelist(node, Field::Selectors);
        let selector = self.parse_simple_selector();
        if !self.add_child(selectors, selector) {
            return self.fail_with(node, ParseError::SelectorExpected);
        }
        while self.accept(Kind::Comma) {
            let selector = self.parse_simple_selector();
            self.add_child(selectors, selector);
        }
        if self.accept(Kind::Exclamation) && !self.accept_ident("optional") {
            return self.fail_with(node, ParseError::UnknownKeyword);
        }
        self.finish(node)
    }

    fn parse_selector_placeholder(&mut self) -> Option<usize> {
        if self.peek_delim("%") {
            let node = self.create(NodeType::SelectorPlaceholder);
            self.consume_token();
            self.parse_ident(0);
            return self.finish(node);
        }
        if !self.peek_keyword("@at-root") {
            return None;
        }
        let node = self.create(NodeType::SelectorPlaceholder);
        self.consume_token();
        if self.accept(Kind::ParenthesisL) {
            if !self.accept_ident("with") && !self.accept_ident("without") {
                return self.fail_with(node, ParseError::IdentifierExpected);
            }
            if !self.accept(Kind::Colon) {
                return self.fail_with(node, ParseError::ColonExpected);
            }
            let identifier = self.parse_ident(0);
            if !self.add_child(node, identifier) {
                return self.fail_with(node, ParseError::IdentifierExpected);
            }
            if !self.accept(Kind::ParenthesisR) {
                return self.finish_with(
                    node,
                    Some(ParseError::RightParenthesisExpected),
                    Some(&[Kind::CurlyR]),
                    None,
                );
            }
        }
        self.finish(node)
    }

    fn parse_warn_and_debug(&mut self) -> Option<usize> {
        if !self.peek_keyword("@debug")
            && !self.peek_keyword("@warn")
            && !self.peek_keyword("@error")
        {
            return None;
        }
        let node = self.create(NodeType::Debug);
        self.consume_token();
        let expression = self.parse_expr(false);
        self.add_child(node, expression);
        self.finish(node)
    }

    fn parse_control_statement(&mut self, body: Body) -> Option<usize> {
        if !self.peek(Kind::AtKeyword) {
            return None;
        }
        self.parse_if_statement(body)
            .or_else(|| self.parse_for_statement(body))
            .or_else(|| self.parse_each_statement(body))
            .or_else(|| self.parse_while_statement(body))
    }

    fn parse_if_statement(&mut self, body: Body) -> Option<usize> {
        if !self.peek_keyword("@if") {
            return None;
        }
        self.internal_parse_if_statement(body)
    }

    fn internal_parse_if_statement(&mut self, body: Body) -> Option<usize> {
        self.guarded(|parser| {
            let node = parser.create(NodeType::If);
            parser.consume_token();
            let expression = parser.parse_expr(true);
            if !parser.set_field(node, Field::Expression, expression, Some(0)) {
                return parser.fail_with(node, ParseError::ExpressionExpected);
            }
            parser.parse_body(node, body);
            if parser.accept_keyword("@else") {
                if parser.peek_ident("if") {
                    let clause = parser.internal_parse_if_statement(body);
                    parser.set_field(node, Field::ElseClause, clause, None);
                } else if parser.peek(Kind::CurlyL) {
                    let clause = parser.create(NodeType::Else);
                    parser.parse_body(clause, body);
                    parser.set_field(node, Field::ElseClause, Some(clause), None);
                }
            }
            parser.finish(node)
        })
    }

    fn fail_to_curly(&mut self, node: usize, error: ParseError) -> Option<usize> {
        self.finish_with(node, Some(error), Some(&[Kind::CurlyR]), None)
    }

    fn parse_for_statement(&mut self, body: Body) -> Option<usize> {
        if !self.peek_keyword("@for") {
            return None;
        }
        let node = self.create(NodeType::For);
        self.consume_token();
        let variable = self.parse_variable();
        if !self.set_field(node, Field::Variable, variable, Some(0)) {
            return self.fail_to_curly(node, ParseError::VariableNameExpected);
        }
        if !self.accept_ident("from") {
            return self.fail_to_curly(node, ParseError::FromExpected);
        }
        let from = self.parse_binary_expr(None, None);
        if !self.add_child(node, from) {
            return self.fail_to_curly(node, ParseError::ExpressionExpected);
        }
        if !self.accept_ident("to") && !self.accept_ident("through") {
            return self.fail_to_curly(node, ParseError::ThroughOrToExpected);
        }
        let to = self.parse_binary_expr(None, None);
        if !self.add_child(node, to) {
            return self.fail_to_curly(node, ParseError::ExpressionExpected);
        }
        self.parse_body(node, body)
    }

    fn parse_each_statement(&mut self, body: Body) -> Option<usize> {
        if !self.peek_keyword("@each") {
            return None;
        }
        let node = self.create(NodeType::Each);
        self.consume_token();
        let variables = self.nodelist(node, Field::Variables);
        let variable = self.parse_variable();
        if !self.add_child(variables, variable) {
            return self.fail_to_curly(node, ParseError::VariableNameExpected);
        }
        while self.accept(Kind::Comma) {
            let variable = self.parse_variable();
            if !self.add_child(variables, variable) {
                return self.fail_to_curly(node, ParseError::VariableNameExpected);
            }
        }
        if !self.accept_ident("in") {
            return self.fail_to_curly(node, ParseError::InExpected);
        }
        let expression = self.parse_expr(false);
        if !self.add_child(node, expression) {
            return self.fail_to_curly(node, ParseError::ExpressionExpected);
        }
        self.parse_body(node, body)
    }

    fn parse_while_statement(&mut self, body: Body) -> Option<usize> {
        if !self.peek_keyword("@while") {
            return None;
        }
        let node = self.create(NodeType::While);
        self.consume_token();
        let condition = self.parse_binary_expr(None, None);
        if !self.add_child(node, condition) {
            return self.fail_to_curly(node, ParseError::ExpressionExpected);
        }
        self.parse_body(node, body)
    }

    fn parse_parameter_list(&mut self, node: usize, field: Field) -> Result<(), Option<usize>> {
        let parameters = self.nodelist(node, field);
        let parameter = self.parse_parameter_declaration();
        if self.add_child(parameters, parameter) {
            while self.accept(Kind::Comma) {
                if self.peek(Kind::ParenthesisR) {
                    break;
                }
                let parameter = self.parse_parameter_declaration();
                if !self.add_child(parameters, parameter) {
                    return Err(self.fail_with(node, ParseError::VariableNameExpected));
                }
            }
        }
        Ok(())
    }

    fn parse_argument_list(&mut self, node: usize) -> Result<(), Option<usize>> {
        let arguments = self.nodelist(node, Field::Arguments);
        let argument = self.parse_function_argument();
        if self.add_child(arguments, argument) {
            while self.accept(Kind::Comma) {
                if self.peek(Kind::ParenthesisR) {
                    break;
                }
                let argument = self.parse_function_argument();
                if !self.add_child(arguments, argument) {
                    return Err(self.fail_with(node, ParseError::ExpressionExpected));
                }
            }
        }
        Ok(())
    }

    fn parse_function_declaration(&mut self) -> Option<usize> {
        if !self.peek_keyword("@function") {
            return None;
        }
        let node = self.create(NodeType::FunctionDeclaration);
        self.consume_token();
        let identifier = self.parse_ident(reference::FUNCTION);
        if !self.set_field(node, Field::Identifier, identifier, Some(0)) {
            return self.fail_to_curly(node, ParseError::IdentifierExpected);
        }
        if !self.accept(Kind::ParenthesisL) {
            return self.fail_to_curly(node, ParseError::LeftParenthesisExpected);
        }
        if let Err(result) = self.parse_parameter_list(node, Field::Parameters) {
            return result;
        }
        if !self.accept(Kind::ParenthesisR) {
            return self.fail_to_curly(node, ParseError::RightParenthesisExpected);
        }
        self.parse_body(node, Body::FunctionBodyDeclaration)
    }

    fn parse_return_statement(&mut self) -> Option<usize> {
        if !self.peek_keyword("@return") {
            return None;
        }
        let node = self.create(NodeType::ReturnStatement);
        self.consume_token();
        let expression = self.parse_expr(false);
        if !self.add_child(node, expression) {
            return self.fail_with(node, ParseError::ExpressionExpected);
        }
        self.finish(node)
    }

    fn parse_mixin_declaration(&mut self) -> Option<usize> {
        if !self.peek_keyword("@mixin") {
            return None;
        }
        let node = self.create(NodeType::MixinDeclaration);
        self.consume_token();
        let identifier = self.parse_ident(reference::MIXIN);
        if !self.set_field(node, Field::Identifier, identifier, Some(0)) {
            return self.fail_to_curly(node, ParseError::IdentifierExpected);
        }
        if self.accept(Kind::ParenthesisL) {
            if let Err(result) = self.parse_parameter_list(node, Field::Parameters) {
                return result;
            }
            if !self.accept(Kind::ParenthesisR) {
                return self.fail_to_curly(node, ParseError::RightParenthesisExpected);
            }
        }
        self.parse_body(node, Body::RuleSetDeclaration)
    }

    fn parse_parameter_declaration(&mut self) -> Option<usize> {
        let node = self.create(NodeType::FunctionParameter);
        let variable = self.parse_variable();
        if !self.set_field(node, Field::Identifier, variable, Some(0)) {
            return None;
        }
        self.accept(Kind::Ellipsis);
        if self.accept(Kind::Colon) {
            let value = self.parse_expr(true);
            if !self.set_field(node, Field::DefaultValue, value, Some(0)) {
                return self.finish_with(
                    node,
                    Some(ParseError::VariableValueExpected),
                    Some(&[]),
                    Some(&[Kind::Comma, Kind::ParenthesisR]),
                );
            }
        }
        self.finish(node)
    }

    fn parse_mixin_content(&mut self) -> Option<usize> {
        if !self.peek_keyword("@content") {
            return None;
        }
        let node = self.create(NodeType::MixinContentReference);
        self.consume_token();
        if self.accept(Kind::ParenthesisL) {
            if let Err(result) = self.parse_argument_list(node) {
                return result;
            }
            if !self.accept(Kind::ParenthesisR) {
                return self.fail_with(node, ParseError::RightParenthesisExpected);
            }
        }
        self.finish(node)
    }

    fn parse_mixin_reference(&mut self) -> Option<usize> {
        if !self.peek_keyword("@include") {
            return None;
        }
        let node = self.create(NodeType::MixinReference);
        self.consume_token();
        let first = self.parse_ident(reference::MIXIN);
        if !self.set_field(node, Field::Identifier, first, Some(0)) {
            return self.fail_to_curly(node, ParseError::IdentifierExpected);
        }
        if !self.has_whitespace() && self.accept_delim(".") && !self.has_whitespace() {
            let Some(second) = self.parse_ident(reference::MIXIN) else {
                return self.fail_to_curly(node, ParseError::IdentifierExpected);
            };
            let module = self.create(NodeType::Module);
            if let Some(first) = first {
                self.nodes[first].references = reference::MODULE;
            }
            self.set_field(module, Field::Identifier, first, Some(0));
            self.set_field(node, Field::Identifier, Some(second), Some(0));
            self.add_child(node, Some(module));
        }
        if self.accept(Kind::ParenthesisL) {
            if let Err(result) = self.parse_argument_list(node) {
                return result;
            }
            if !self.accept(Kind::ParenthesisR) {
                return self.fail_with(node, ParseError::RightParenthesisExpected);
            }
        }
        if self.peek_ident("using") || self.peek(Kind::CurlyL) {
            let content = self.parse_mixin_content_declaration();
            self.set_field(node, Field::Content, content, None);
        }
        self.finish(node)
    }

    fn parse_mixin_content_declaration(&mut self) -> Option<usize> {
        let node = self.create(NodeType::MixinContentDeclaration);
        if self.accept_ident("using") {
            if !self.accept(Kind::ParenthesisL) {
                return self.finish_with(
                    node,
                    Some(ParseError::LeftParenthesisExpected),
                    Some(&[Kind::CurlyL]),
                    None,
                );
            }
            if let Err(result) = self.parse_parameter_list(node, Field::Parameters) {
                return result;
            }
            if !self.accept(Kind::ParenthesisR) {
                return self.finish_with(
                    node,
                    Some(ParseError::RightParenthesisExpected),
                    Some(&[Kind::CurlyL]),
                    None,
                );
            }
        }
        if self.peek(Kind::CurlyL) {
            self.parse_body(node, Body::MixinReferenceBodyStatement);
        }
        self.finish(node)
    }

    fn parse_list_element(&mut self) -> Option<usize> {
        let node = self.create(NodeType::ListEntry);
        let child = self.parse_binary_expr(None, None)?;
        if self.accept(Kind::Colon) {
            self.set_field(node, Field::Key, Some(child), Some(0));
            let value = self.parse_binary_expr(None, None);
            if !self.set_field(node, Field::Value, value, Some(1)) {
                return self.fail_with(node, ParseError::ExpressionExpected);
            }
        } else {
            self.set_field(node, Field::Value, Some(child), Some(1));
        }
        self.finish(node)
    }

    fn parse_module_configurations(&mut self, node: usize) -> Option<Option<usize>> {
        if !self.accept(Kind::ParenthesisL) {
            return Some(self.finish_with(
                node,
                Some(ParseError::LeftParenthesisExpected),
                Some(&[Kind::ParenthesisR]),
                None,
            ));
        }
        let parameters = self.nodelist(node, Field::Parameters);
        let configuration = self.parse_module_config_declaration();
        if !self.add_child(parameters, configuration) {
            return Some(self.fail_with(node, ParseError::VariableNameExpected));
        }
        while self.accept(Kind::Comma) {
            if self.peek(Kind::ParenthesisR) {
                break;
            }
            let configuration = self.parse_module_config_declaration();
            if !self.add_child(parameters, configuration) {
                return Some(self.fail_with(node, ParseError::VariableNameExpected));
            }
        }
        if !self.accept(Kind::ParenthesisR) {
            return Some(self.fail_with(node, ParseError::RightParenthesisExpected));
        }
        None
    }

    fn parse_use(&mut self) -> Option<usize> {
        if !self.peek_keyword("@use") {
            return None;
        }
        let node = self.create(NodeType::Use);
        self.consume_token();
        let source = self.parse_string_literal();
        if !self.add_child(node, source) {
            return self.fail_with(node, ParseError::StringLiteralExpected);
        }
        if !self.peek(Kind::SemiColon) && !self.peek(Kind::Eof) {
            if !(self.token.kind == Kind::Ident
                && (self.token.text.contains("as") || self.token.text.contains("with")))
            {
                return self.fail_with(node, ParseError::UnknownKeyword);
            }
            if self.accept_ident("as") {
                let identifier = self.parse_ident(reference::MODULE);
                if !self.set_field(node, Field::Identifier, identifier, Some(0))
                    && !self.accept_delim("*")
                {
                    return self.fail_with(node, ParseError::IdentifierOrWildcardExpected);
                }
            }
            if self.accept_ident("with")
                && let Some(result) = self.parse_module_configurations(node)
            {
                return result;
            }
        }
        if !self.accept(Kind::SemiColon) && !self.accept(Kind::Eof) {
            return self.fail_with(node, ParseError::SemiColonExpected);
        }
        self.finish(node)
    }

    fn parse_module_config_declaration(&mut self) -> Option<usize> {
        let node = self.create(NodeType::ModuleConfiguration);
        let variable = self.parse_variable();
        if !self.set_field(node, Field::Identifier, variable, Some(0)) {
            return None;
        }
        let valued = self.accept(Kind::Colon) && {
            let value = self.parse_expr(true);
            self.set_field(node, Field::Value, value, Some(0))
        };
        if !valued {
            return self.finish_with(
                node,
                Some(ParseError::VariableValueExpected),
                Some(&[]),
                Some(&[Kind::Comma, Kind::ParenthesisR]),
            );
        }
        if self.accept(Kind::Exclamation)
            && (self.has_whitespace() || !self.accept_ident("default"))
        {
            return self.fail_with(node, ParseError::UnknownKeyword);
        }
        self.finish(node)
    }

    fn parse_forward(&mut self) -> Option<usize> {
        if !self.peek_keyword("@forward") {
            return None;
        }
        let node = self.create(NodeType::Forward);
        self.consume_token();
        let source = self.parse_string_literal();
        if !self.add_child(node, source) {
            return self.fail_with(node, ParseError::StringLiteralExpected);
        }
        if self.accept_ident("as") {
            let identifier = self.parse_ident(reference::FORWARD);
            if !self.set_field(node, Field::Identifier, identifier, Some(0)) {
                return self.fail_with(node, ParseError::IdentifierExpected);
            }
            if self.has_whitespace() || !self.accept_delim("*") {
                return self.fail_with(node, ParseError::WildcardExpected);
            }
        }
        if self.accept_ident("with") {
            if let Some(result) = self.parse_module_configurations(node) {
                return result;
            }
        } else if self.peek_ident("hide") || self.peek_ident("show") {
            let visibility = self.parse_forward_visibility();
            if !self.add_child(node, visibility) {
                return self.fail_with(node, ParseError::IdentifierOrVariableExpected);
            }
        }
        if !self.accept(Kind::SemiColon) && !self.accept(Kind::Eof) {
            return self.fail_with(node, ParseError::SemiColonExpected);
        }
        self.finish(node)
    }

    fn parse_forward_visibility(&mut self) -> Option<usize> {
        let node = self.create(NodeType::ForwardVisibility);
        let identifier = self.parse_ident(0);
        self.set_field(node, Field::Identifier, identifier, Some(0));
        loop {
            let member = match self.parse_variable() {
                Some(variable) => Some(variable),
                None => self.parse_ident(0),
            };
            if !self.add_child(node, member) {
                break;
            }
            self.accept(Kind::Comma);
        }
        (self.nodes[node].children.len() > 1).then_some(node)
    }
}
