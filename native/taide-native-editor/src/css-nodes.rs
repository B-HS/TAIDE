use std::ops::Range;

const VENDOR_PREFIX: char = '-';
const PROPERTY_MERGE_SUFFIX: [char; 2] = ['_', '+'];
const UNKNOWN_PROPERTY: &str = "unknown";

/// The stylesheet node kinds of the CSS language service, in the original numbering.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum NodeType {
    Undefined,
    Identifier,
    Stylesheet,
    Ruleset,
    Selector,
    SimpleSelector,
    SelectorInterpolation,
    SelectorCombinator,
    SelectorCombinatorParent,
    SelectorCombinatorSibling,
    SelectorCombinatorAllSiblings,
    SelectorCombinatorShadowPiercingDescendant,
    Page,
    PageBoxMarginBox,
    ClassSelector,
    IdentifierSelector,
    ElementNameSelector,
    PseudoSelector,
    AttributeSelector,
    Declaration,
    Declarations,
    Property,
    Expression,
    BinaryExpression,
    Term,
    Operator,
    Value,
    StringLiteral,
    URILiteral,
    EscapedValue,
    Function,
    NumericValue,
    HexColorValue,
    RatioValue,
    MixinDeclaration,
    MixinReference,
    VariableName,
    VariableDeclaration,
    Prio,
    Interpolation,
    NestedProperties,
    ExtendsReference,
    SelectorPlaceholder,
    Debug,
    If,
    Else,
    For,
    Each,
    While,
    MixinContentReference,
    MixinContentDeclaration,
    Media,
    Keyframe,
    FontFace,
    Import,
    Namespace,
    Invocation,
    FunctionDeclaration,
    ReturnStatement,
    MediaQuery,
    MediaCondition,
    MediaFeature,
    FunctionParameter,
    FunctionArgument,
    KeyframeSelector,
    ViewPort,
    Document,
    AtApplyRule,
    CustomPropertyDeclaration,
    CustomPropertySet,
    ListEntry,
    Supports,
    SupportsCondition,
    NamespacePrefix,
    GridLine,
    Plugin,
    UnknownAtRule,
    Use,
    ModuleConfiguration,
    Forward,
    ForwardVisibility,
    Module,
    UnicodeRange,
    Layer,
    LayerNameList,
    LayerName,
    PropertyAtRule,
    Container,
}

/// Distinguishes the untyped node classes the language service tests with `instanceof`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Class {
    Plain,
    Nodelist,
    Medialist,
}

/// The named child slots the original node classes keep next to their children.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Field {
    Arguments,
    Content,
    Declarations,
    DefaultValue,
    ElseClause,
    Expression,
    Identifier,
    Key,
    Keyword,
    Left,
    Name,
    Names,
    NamespacePrefix,
    NestedProperties,
    Operator,
    Parameters,
    Property,
    PropertySet,
    Right,
    Selectors,
    Value,
    Variable,
    Variables,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ParseError {
    NumberExpected,
    ConditionExpected,
    RuleOrSelectorExpected,
    DotExpected,
    ColonExpected,
    SemiColonExpected,
    TermExpected,
    ExpressionExpected,
    OperatorExpected,
    IdentifierExpected,
    PercentageExpected,
    UriOrStringExpected,
    UriExpected,
    VariableNameExpected,
    VariableValueExpected,
    PropertyValueExpected,
    LeftCurlyExpected,
    RightCurlyExpected,
    LeftSquareBracketExpected,
    RightSquareBracketExpected,
    LeftParenthesisExpected,
    RightParenthesisExpected,
    CommaExpected,
    PageDirectiveOrDeclarationExpected,
    UnknownAtRule,
    UnknownKeyword,
    SelectorExpected,
    StringLiteralExpected,
    WhitespaceExpected,
    MediaQueryExpected,
    IdentifierOrWildcardExpected,
    WildcardExpected,
    IdentifierOrVariableExpected,
    FromExpected,
    ThroughOrToExpected,
    InExpected,
}

impl ParseError {
    /// The issue id and the untranslated message of the original `CSSIssueType`/`SCSSIssueType`.
    pub fn describe(self) -> (&'static str, &'static str) {
        match self {
            Self::NumberExpected => ("css-numberexpected", "number expected"),
            Self::ConditionExpected => ("css-conditionexpected", "condition expected"),
            Self::RuleOrSelectorExpected => {
                ("css-ruleorselectorexpected", "at-rule or selector expected")
            }
            Self::DotExpected => ("css-dotexpected", "dot expected"),
            Self::ColonExpected => ("css-colonexpected", "colon expected"),
            Self::SemiColonExpected => ("css-semicolonexpected", "semi-colon expected"),
            Self::TermExpected => ("css-termexpected", "term expected"),
            Self::ExpressionExpected => ("css-expressionexpected", "expression expected"),
            Self::OperatorExpected => ("css-operatorexpected", "operator expected"),
            Self::IdentifierExpected => ("css-identifierexpected", "identifier expected"),
            Self::PercentageExpected => ("css-percentageexpected", "percentage expected"),
            Self::UriOrStringExpected => ("css-uriorstringexpected", "uri or string expected"),
            Self::UriExpected => ("css-uriexpected", "URI expected"),
            Self::VariableNameExpected => ("css-varnameexpected", "variable name expected"),
            Self::VariableValueExpected => ("css-varvalueexpected", "variable value expected"),
            Self::PropertyValueExpected => ("css-propertyvalueexpected", "property value expected"),
            Self::LeftCurlyExpected => ("css-lcurlyexpected", "{ expected"),
            Self::RightCurlyExpected => ("css-rcurlyexpected", "} expected"),
            Self::LeftSquareBracketExpected => ("css-rbracketexpected", "[ expected"),
            Self::RightSquareBracketExpected => ("css-lbracketexpected", "] expected"),
            Self::LeftParenthesisExpected => ("css-lparentexpected", "( expected"),
            Self::RightParenthesisExpected => ("css-rparentexpected", ") expected"),
            Self::CommaExpected => ("css-commaexpected", "comma expected"),
            Self::PageDirectiveOrDeclarationExpected => (
                "css-pagedirordeclexpected",
                "page directive or declaraton expected",
            ),
            Self::UnknownAtRule => ("css-unknownatrule", "at-rule unknown"),
            Self::UnknownKeyword => ("css-unknownkeyword", "unknown keyword"),
            Self::SelectorExpected => ("css-selectorexpected", "selector expected"),
            Self::StringLiteralExpected => ("css-stringliteralexpected", "string literal expected"),
            Self::WhitespaceExpected => ("css-whitespaceexpected", "whitespace expected"),
            Self::MediaQueryExpected => ("css-mediaqueryexpected", "media query expected"),
            Self::IdentifierOrWildcardExpected => (
                "css-idorwildcardexpected",
                "identifier or wildcard expected",
            ),
            Self::WildcardExpected => ("css-wildcardexpected", "wildcard expected"),
            Self::IdentifierOrVariableExpected => {
                ("css-idorvarexpected", "identifier or variable expected")
            }
            Self::FromExpected => ("scss-fromexpected", "'from' expected"),
            Self::ThroughOrToExpected => ("scss-throughexpected", "'through' or 'to' expected"),
            Self::InExpected => ("scss-fromexpected", "'in' expected"),
        }
    }
}

/// One parse error marker: the error and the byte range of the token it was reported at.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Issue {
    pub error: ParseError,
    pub bytes: Range<usize>,
}

/// One stylesheet node. `offset` and `length` keep the original `-1` for detached node lists.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Node {
    pub kind: NodeType,
    pub class: Class,
    pub offset: isize,
    pub length: isize,
    pub parent: Option<usize>,
    pub children: Vec<usize>,
    pub fields: Vec<(Field, usize)>,
    pub issues: Vec<Issue>,
    pub is_custom_property: bool,
    pub references: u16,
    pub colon: Option<usize>,
    pub semicolon: Option<usize>,
    /// `SupportsCondition.lParent` and `rParent`: the offsets of the parentheses a condition in
    /// parentheses accepted.
    pub l_paren: Option<usize>,
    pub r_paren: Option<usize>,
}

impl Node {
    pub fn end(&self) -> isize {
        self.offset + self.length
    }

    pub fn field(&self, field: Field) -> Option<usize> {
        self.fields
            .iter()
            .find(|(name, _)| *name == field)
            .map(|(_, node)| *node)
    }

    /// The byte range of a node that has a position.
    pub fn bytes(&self) -> Option<Range<usize>> {
        let start = usize::try_from(self.offset).ok()?;
        let end = usize::try_from(self.end()).ok()?;
        (start <= end).then_some(start..end)
    }
}

/// A parsed stylesheet: the node arena and its root `Stylesheet` node.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Stylesheet {
    pub nodes: Vec<Node>,
    pub root: usize,
}

impl Stylesheet {
    pub fn node(&self, index: usize) -> &Node {
        &self.nodes[index]
    }

    /// `getText`: the source text of a positioned node.
    pub fn text<'a>(&self, source: &'a str, index: usize) -> &'a str {
        self.nodes[index]
            .bytes()
            .and_then(|bytes| source.get(bytes))
            .unwrap_or_default()
    }

    /// `findChildAtOffset`: the last child starting at or before `offset` if it also ends at or
    /// after it, searched recursively when `deep` is set.
    pub fn find_child_at_offset(&self, node: usize, offset: isize, deep: bool) -> Option<usize> {
        let mut current = node;
        let mut found = None;
        loop {
            let candidate = self.nodes[current]
                .children
                .iter()
                .rev()
                .copied()
                .find(|child| self.nodes[*child].offset <= offset)
                .filter(|child| self.nodes[*child].end() >= offset);
            let Some(candidate) = candidate else {
                return found;
            };
            found = Some(candidate);
            if !deep {
                return found;
            }
            current = candidate;
        }
    }

    /// `getParent`: the nearest ancestor that is not a node list.
    pub fn get_parent(&self, node: usize) -> Option<usize> {
        let mut current = self.nodes[node].parent;
        while let Some(parent) = current
            && self.nodes[parent].class == Class::Nodelist
        {
            current = self.nodes[parent].parent;
        }
        current
    }

    /// `Property.getName`: the property text without the trailing `_`/`+` merge markers.
    pub fn property_name<'a>(&self, source: &'a str, property: usize) -> &'a str {
        self.text(source, property)
            .trim_end_matches(|character| PROPERTY_MERGE_SUFFIX.contains(&character))
    }

    /// `Declaration.getFullPropertyName`: the property name prefixed by the names of the
    /// declarations whose nested properties block holds the declaration.
    pub fn full_property_name(&self, source: &str, declaration: usize) -> String {
        let mut names = Vec::new();
        let mut current = declaration;
        loop {
            names.push(
                self.nodes[current]
                    .field(Field::Property)
                    .map_or(UNKNOWN_PROPERTY, |property| {
                        self.property_name(source, property)
                    }),
            );
            let Some(parent) = self.nodes[current].parent else {
                break;
            };
            if self.nodes[parent].kind != NodeType::Declarations {
                break;
            }
            let Some(nested) = self
                .get_parent(parent)
                .filter(|nested| self.nodes[*nested].kind == NodeType::NestedProperties)
            else {
                break;
            };
            let Some(outer) = self.get_parent(nested).filter(|outer| {
                matches!(
                    self.nodes[*outer].kind,
                    NodeType::Declaration | NodeType::CustomPropertyDeclaration
                )
            }) else {
                break;
            };
            current = outer;
        }
        names.iter().rev().copied().collect()
    }

    /// `Declaration.getNonPrefixedPropertyName`: the full property name without its vendor
    /// prefix.
    pub fn non_prefixed_property_name(&self, source: &str, declaration: usize) -> String {
        let name = self.full_property_name(source, declaration);
        if name.starts_with(VENDOR_PREFIX)
            && let Some(end) = name[1..].find(VENDOR_PREFIX)
        {
            return name[end + 2..].to_owned();
        }
        name
    }

    /// `isErroneous(recursive)`: whether the node, or with `recursive` any descendant, has an issue.
    pub fn is_erroneous(&self, node: usize, recursive: bool) -> bool {
        if !recursive {
            return !self.nodes[node].issues.is_empty();
        }
        let mut pending = vec![node];
        while let Some(current) = pending.pop() {
            if !self.nodes[current].issues.is_empty() {
                return true;
            }
            pending.extend(self.nodes[current].children.iter().copied());
        }
        false
    }
}
