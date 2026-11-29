use std::ops::Range;

use crate::css_data::{self, Entry};
use crate::css_navigation::{self, Navigation};
use crate::css_nodes::{Field, NodeType, Stylesheet};
use crate::css_parser;
use crate::css_scanner::{Dialect, Scanner};
use crate::document::EditorError;

const MEDIA_PREFIX: &str = "@media";
const AT_ROOT: &str = "@at-root";
const AT_PREFIX: char = '@';
const PSEUDO_ELEMENT_PREFIX: &str = "::";
const ELEMENT: &str = "element";
const NAME: &str = "name";
const CLASS: &str = "class";
const ID: &str = "id";
const UNIVERSAL: &str = "*";
const PARENT_REFERENCE: char = '&';
const ELLIPSIS: &str = "\u{2026}";
const VERTICAL_ELLIPSIS: &str = "\u{22ee}";
const INDENT: &str = "  ";
const QUOTE: char = '"';
const UNDEFINED: &str = "undefined";
const NULL: &str = "null";
const MEDIA_SEPARATOR: &str = "\n \u{2026} ";
const SPECIFICITY_LINK: &str =
    "[Selector Specificity](https://developer.mozilla.org/docs/Web/CSS/Specificity)";
const SLOTTED_PREFIX: &str = "::slotted";
const WHERE_PREFIX: &str = ":where";
const MOST_SPECIFIC_PREFIXES: [&str; 3] = [":not", ":has", ":is"];
const HOST_PREFIX: &str = ":host";
const NTH_PREFIXES: [&str; 2] = [":nth-child", ":nth-last-child"];
const NTH_ARGUMENTS_WITH_SELECTOR: usize = 3;
const NTH_VARIABLE: &str = "n";
const NTH_NEGATIVE_VARIABLE: &str = "-n";
const NTH_OF: &str = "of";
const NTH_OF_UNITS: usize = 2;
const SELECTOR_SEPARATOR: char = ',';

#[derive(Debug, Clone, Copy)]
pub struct Limits {
    pub parser: css_parser::Limits,
}

/// One hover content: an `html` code block of the selector printing or markdown.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Content {
    Html(String),
    Markdown(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Hover {
    pub contents: Vec<Content>,
    pub bytes: Range<usize>,
}

#[derive(Default)]
struct Attribute {
    name: String,
    value: Option<String>,
}

#[derive(Default)]
struct Element {
    parent: Option<usize>,
    children: Option<Vec<usize>>,
    attributes: Option<Vec<Attribute>>,
    label: bool,
    root: bool,
}

#[derive(Default)]
struct Tree {
    elements: Vec<Element>,
}

fn js(value: &Option<String>) -> &str {
    value.as_deref().unwrap_or(UNDEFINED)
}

impl Tree {
    fn create(&mut self, element: Element) -> usize {
        self.elements.push(element);
        self.elements.len() - 1
    }

    fn label(&mut self, text: &str) -> usize {
        let label = self.create(Element {
            label: true,
            ..Element::default()
        });
        self.add_attr(label, NAME, Some(text.to_owned()));
        label
    }

    fn is_root(&self, element: usize) -> bool {
        self.elements[element].root
    }

    fn find_attribute(&self, element: usize, name: &str) -> Option<&Option<String>> {
        self.elements[element]
            .attributes
            .as_ref()?
            .iter()
            .find(|attribute| attribute.name == name)
            .map(|attribute| &attribute.value)
    }

    fn add_child(&mut self, parent: usize, child: usize) {
        self.elements[child].parent = Some(parent);
        self.elements[parent]
            .children
            .get_or_insert_with(Vec::new)
            .push(child);
    }

    fn append(&mut self, element: usize, text: &str) {
        if let Some(last) = self.elements[element]
            .attributes
            .as_mut()
            .and_then(|attributes| attributes.last_mut())
        {
            last.value = Some(format!("{}{text}", js(&last.value)));
        }
    }

    fn prepend(&mut self, element: usize, text: &str) {
        if let Some(first) = self.elements[element]
            .attributes
            .as_mut()
            .and_then(|attributes| attributes.first_mut())
        {
            first.value = Some(format!("{text}{}", js(&first.value)));
        }
    }

    fn find_root(&self, element: usize) -> usize {
        let mut current = element;
        while let Some(parent) = self.elements[current].parent
            && !self.is_root(parent)
        {
            current = parent;
        }
        current
    }

    fn remove_child(&mut self, parent: usize, child: usize) {
        if let Some(children) = self.elements[parent].children.as_mut()
            && let Some(index) = children.iter().position(|candidate| *candidate == child)
        {
            children.remove(index);
        }
    }

    fn add_attr(&mut self, element: usize, name: &str, value: Option<String>) {
        let attributes = self.elements[element]
            .attributes
            .get_or_insert_with(Vec::new);
        match attributes
            .iter_mut()
            .find(|attribute| attribute.name == name)
        {
            Some(attribute) => {
                attribute.value = Some(format!("{} {}", js(&attribute.value), js(&value)));
            }
            None => attributes.push(Attribute {
                name: name.to_owned(),
                value,
            }),
        }
    }

    fn clone_one(&mut self, element: usize) -> usize {
        let attributes = self.elements[element]
            .attributes
            .as_ref()
            .map(|attributes| {
                attributes
                    .iter()
                    .map(|attribute| Attribute {
                        name: attribute.name.clone(),
                        value: attribute.value.clone(),
                    })
                    .collect()
            });
        self.create(Element {
            attributes,
            ..Element::default()
        })
    }

    fn clone_with_parent(&mut self, element: usize) -> usize {
        let clone = self.clone_one(element);
        let mut below = clone;
        let mut source = element;
        while let Some(parent) = self.elements[source].parent
            && !self.is_root(parent)
        {
            let copy = self.clone_one(parent);
            self.add_child(copy, below);
            below = copy;
            source = parent;
        }
        clone
    }

    fn print_element(&self, element: usize, indent: usize, lines: &mut Vec<String>) {
        let name = self.find_attribute(element, NAME);
        let indent = INDENT.repeat(indent);
        if self.elements[element].label
            || name.is_some_and(|name| name.as_deref() == Some(ELLIPSIS))
        {
            let name = name.map_or(NULL, js);
            lines.push(format!("{indent}{name}"));
            return;
        }
        let mut content = String::from("<");
        content.push_str(
            name.and_then(|name| name.as_deref())
                .filter(|name| !name.is_empty())
                .unwrap_or(ELEMENT),
        );
        for attribute in self.elements[element].attributes.iter().flatten() {
            if attribute.name != NAME {
                content.push(' ');
                content.push_str(&attribute.name);
                if let Some(value) = attribute.value.as_deref().filter(|value| !value.is_empty()) {
                    content.push('=');
                    content.push(QUOTE);
                    content.push_str(remove_quotes(value));
                    content.push(QUOTE);
                }
            }
        }
        content.push('>');
        lines.push(format!("{indent}{content}"));
    }

    fn print(&self, element: usize) -> String {
        let mut lines = Vec::new();
        let mut pending = if self.is_root(element) {
            self.elements[element]
                .children
                .iter()
                .flatten()
                .rev()
                .map(|child| (*child, 0))
                .collect()
        } else {
            vec![(element, 0)]
        };
        while let Some((current, indent)) = pending.pop() {
            self.print_element(current, indent, &mut lines);
            pending.extend(
                self.elements[current]
                    .children
                    .iter()
                    .flatten()
                    .rev()
                    .map(|child| (*child, indent + 1)),
            );
        }
        lines.join("\n")
    }
}

fn remove_quotes(value: &str) -> &str {
    let mut characters = value.chars();
    match (characters.next(), characters.next_back()) {
        (Some('\'' | '"'), Some('\'' | '"')) => {
            let inner = &value[1..value.len() - 1];
            if inner.contains(['\n', '\r', '\u{2028}', '\u{2029}']) {
                value
            } else {
                inner
            }
        }
        _ => value,
    }
}

fn unescape(content: &str) -> String {
    Scanner::new(content, Dialect::Css)
        .scan_unquoted_string()
        .map_or_else(|| content.to_owned(), |token| token.text)
}

fn skip_first(text: &str) -> &str {
    text.char_indices()
        .nth(1)
        .map_or("", |(index, _)| &text[index..])
}

fn starts_with_ignore_case(text: &str, prefix: &str) -> bool {
    text.len() >= prefix.len()
        && text.is_char_boundary(prefix.len())
        && text[..prefix.len()].eq_ignore_ascii_case(prefix)
}

fn find_entry(entries: &'static [Entry], name: &str) -> Option<&'static Entry> {
    entries.iter().find(|entry| entry.name == name)
}

#[derive(Debug, Clone, Copy, Default)]
struct Specificity {
    id: usize,
    attr: usize,
    tag: usize,
}

impl Specificity {
    fn add(&mut self, other: Specificity) {
        self.id += other.id;
        self.attr += other.attr;
        self.tag += other.tag;
    }

    fn keep_most_specific(&mut self, item: Specificity) {
        if item.id != self.id {
            if item.id > self.id {
                *self = item;
            }
            return;
        }
        if item.attr != self.attr {
            if item.attr > self.attr {
                *self = item;
            }
            return;
        }
        if item.tag > self.tag {
            *self = item;
        }
    }
}

#[derive(Clone, Copy)]
struct Source<'s> {
    sheet: &'s Stylesheet,
    text: &'s str,
}

impl<'s> Source<'s> {
    fn kind(&self, node: usize) -> NodeType {
        self.sheet.node(node).kind
    }

    fn text(&self, node: usize) -> &'s str {
        self.sheet.text(self.text, node)
    }

    fn children(&self, node: usize) -> &'s [usize] {
        &self.sheet.node(node).children
    }

    fn matches(&self, node: usize, text: &str) -> bool {
        self.sheet.node(node).bytes().is_some() && self.text(node) == text
    }

    fn field(&self, node: usize, field: Field) -> Option<usize> {
        self.sheet.node(node).field(field)
    }
}

struct Printer<'s> {
    source: Source<'s>,
    limits: Limits,
}

impl Printer<'_> {
    fn is_pseudo_element_identifier(text: &str) -> bool {
        let rest = text.strip_prefix("::").or_else(|| text.strip_prefix(':'));
        let Some(rest) = rest else {
            return false;
        };
        let end = rest
            .bytes()
            .position(|byte| !(byte.is_ascii_alphanumeric() || matches!(byte, b'_' | b'-')))
            .unwrap_or(rest.len());
        end > 0
            && find_entry(
                css_data::PSEUDO_ELEMENT_ENTRIES,
                &format!("{PSEUDO_ELEMENT_PREFIX}{}", &rest[..end]),
            )
            .is_some()
    }

    fn most_specific<'t>(
        &self,
        containers: impl IntoIterator<Item = (Source<'t>, usize)>,
    ) -> Result<Specificity, EditorError> {
        let mut most = Specificity::default();
        for (source, container) in containers {
            for child in source.children(container) {
                most.keep_most_specific(self.score(source, *child)?);
            }
        }
        Ok(most)
    }

    fn nth_selectors(&self, argument: &str) -> Result<Specificity, EditorError> {
        let mut scanner = Scanner::new(argument, Dialect::Css);
        let first = scanner.scan();
        let second = scanner.scan();
        if first.text != NTH_VARIABLE
            && !(first.text == NTH_NEGATIVE_VARIABLE && second.text == NTH_OF)
        {
            return Ok(Specificity::default());
        }
        let mut start = second.bytes.start.min(argument.len());
        let mut units = 0;
        for character in argument[start..].chars() {
            if units >= NTH_OF_UNITS {
                break;
            }
            units += character.len_utf16();
            start += character.len_utf8();
        }
        let sheets = argument[start..]
            .split(SELECTOR_SEPARATOR)
            .map(|piece| {
                css_parser::parse_selector(piece, self.limits.parser)
                    .map(|sheet| sheet.map(|sheet| (sheet, piece)))
            })
            .collect::<Result<Vec<_>, _>>()?;
        self.most_specific(
            sheets
                .iter()
                .flatten()
                .map(|(sheet, piece)| (Source { sheet, text: piece }, sheet.root)),
        )
    }

    fn pseudo(&self, source: Source, element: usize) -> Result<Specificity, EditorError> {
        let text = source.text(element);
        let children = source.children(element);
        let mut specificity = Specificity::default();
        if Self::is_pseudo_element_identifier(text) {
            specificity.tag += 1;
            if starts_with_ignore_case(text, SLOTTED_PREFIX) && !children.is_empty() {
                specificity.add(self.most_specific(children.iter().map(|child| (source, *child)))?);
            }
            return Ok(specificity);
        }
        if starts_with_ignore_case(text, WHERE_PREFIX) {
            return Ok(specificity);
        }
        let is_list = MOST_SPECIFIC_PREFIXES
            .iter()
            .any(|prefix| starts_with_ignore_case(text, prefix));
        if is_list && !children.is_empty() {
            return self.most_specific(children.iter().map(|child| (source, *child)));
        }
        if starts_with_ignore_case(text, HOST_PREFIX) && !children.is_empty() {
            specificity.attr += 1;
            specificity.add(self.most_specific(children.iter().map(|child| (source, *child)))?);
            return Ok(specificity);
        }
        let is_nth = NTH_PREFIXES
            .iter()
            .any(|prefix| starts_with_ignore_case(text, prefix));
        if is_nth && !children.is_empty() {
            specificity.attr += 1;
            if children.len() == NTH_ARGUMENTS_WITH_SELECTOR
                && source.kind(children[1]) == NodeType::BinaryExpression
            {
                let selectors = source.children(children[2]);
                specificity
                    .add(self.most_specific(selectors.iter().map(|child| (source, *child)))?);
                return Ok(specificity);
            }
            let Some(argument) = children.get(1) else {
                return Err(EditorError::Refused);
            };
            specificity.add(self.nth_selectors(source.text(*argument))?);
            return Ok(specificity);
        }
        specificity.attr += 1;
        Ok(specificity)
    }

    fn score(&self, source: Source, node: usize) -> Result<Specificity, EditorError> {
        let mut specificity = Specificity::default();
        for element in source.children(node) {
            match source.kind(*element) {
                NodeType::IdentifierSelector => specificity.id += 1,
                NodeType::ClassSelector | NodeType::AttributeSelector => specificity.attr += 1,
                NodeType::ElementNameSelector => {
                    if !source.matches(*element, UNIVERSAL) {
                        specificity.tag += 1;
                    }
                }
                NodeType::PseudoSelector => {
                    specificity.add(self.pseudo(source, *element)?);
                    continue;
                }
                _ => {}
            }
            if !source.children(*element).is_empty() {
                specificity.add(self.score(source, *element)?);
            }
        }
        Ok(specificity)
    }

    fn specificity(&self, node: usize) -> Result<String, EditorError> {
        let specificity = self.score(self.source, node)?;
        Ok(format!(
            "{SPECIFICITY_LINK}: ({}, {}, {})",
            specificity.id, specificity.attr, specificity.tag
        ))
    }

    fn to_element(&self, tree: &mut Tree, node: usize, parent: Option<usize>) -> usize {
        let source = self.source;
        let mut result = tree.create(Element::default());
        for child in source.children(node) {
            let child = *child;
            let text = source.text(child);
            match source.kind(child) {
                NodeType::SelectorCombinator => {
                    let Some(parent) = parent else {
                        continue;
                    };
                    let segments = text.split(PARENT_REFERENCE).collect::<Vec<_>>();
                    if segments.len() == 1 {
                        tree.add_attr(result, NAME, Some(segments[0].to_owned()));
                        continue;
                    }
                    result = tree.clone_with_parent(parent);
                    if !segments[0].is_empty() {
                        let root = tree.find_root(result);
                        tree.prepend(root, segments[0]);
                    }
                    for (index, segment) in segments.iter().enumerate().skip(1) {
                        if index > 1 {
                            let clone = tree.clone_with_parent(parent);
                            let root = tree.find_root(clone);
                            tree.add_child(result, root);
                            result = clone;
                        }
                        tree.append(result, segment);
                    }
                }
                NodeType::SelectorPlaceholder | NodeType::ElementNameSelector => {
                    if source.kind(child) == NodeType::SelectorPlaceholder
                        && source.matches(child, AT_ROOT)
                    {
                        return result;
                    }
                    let name = if text == UNIVERSAL {
                        ELEMENT.to_owned()
                    } else {
                        unescape(text)
                    };
                    tree.add_attr(result, NAME, Some(name));
                }
                NodeType::ClassSelector => {
                    tree.add_attr(result, CLASS, Some(unescape(skip_first(text))));
                }
                NodeType::IdentifierSelector => {
                    tree.add_attr(result, ID, Some(unescape(skip_first(text))));
                }
                NodeType::MixinDeclaration => {
                    let name = source
                        .field(child, Field::Identifier)
                        .map_or("", |identifier| source.text(identifier));
                    tree.add_attr(result, CLASS, Some(name.to_owned()));
                }
                NodeType::PseudoSelector => {
                    tree.add_attr(result, &unescape(text), Some(String::new()));
                }
                NodeType::AttributeSelector => {
                    let Some(identifier) = source.field(child, Field::Identifier) else {
                        continue;
                    };
                    let value = source
                        .field(child, Field::Value)
                        .zip(source.field(child, Field::Operator))
                        .map(|(expression, operator)| {
                            let expression = unescape(source.text(expression));
                            let value = remove_quotes(&expression);
                            match unescape(source.text(operator)).as_str() {
                                "|=" => format!("{value}-{ELLIPSIS}"),
                                "^=" => format!("{value}{ELLIPSIS}"),
                                "$=" => format!("{ELLIPSIS}{value}"),
                                "~=" => format!(" {ELLIPSIS} {value} {ELLIPSIS} "),
                                "*=" => format!("{ELLIPSIS}{value}{ELLIPSIS}"),
                                _ => value.to_owned(),
                            }
                        });
                    tree.add_attr(result, &unescape(source.text(identifier)), value);
                }
                _ => {}
            }
        }
        result
    }

    fn process_selector(
        &self,
        tree: &mut Tree,
        builder: &mut (Option<usize>, usize),
        selector: usize,
    ) {
        let source = self.source;
        let mut parent = None;
        if !tree.is_root(builder.1) {
            let has_parent_reference = source.children(selector).iter().any(|child| {
                source
                    .children(*child)
                    .first()
                    .is_some_and(|first| source.kind(*first) == NodeType::SelectorCombinator)
            });
            if has_parent_reference {
                let current = tree.find_root(builder.1);
                if let Some(root) = tree.elements[current].parent
                    && tree.is_root(root)
                {
                    parent = Some(builder.1);
                    builder.1 = root;
                    tree.remove_child(root, current);
                    builder.0 = None;
                }
            }
        }
        for child in source.children(selector) {
            let child = *child;
            let kind = source.kind(child);
            if kind == NodeType::SimpleSelector {
                let previous = builder.0;
                if previous
                    .is_some_and(|previous| source.kind(previous) == NodeType::SimpleSelector)
                {
                    let label = tree.label(ELLIPSIS);
                    tree.add_child(builder.1, label);
                    builder.1 = label;
                } else if let Some(previous) = previous
                    && (source.matches(previous, "+") || source.matches(previous, "~"))
                    && let Some(up) = tree.elements[builder.1].parent
                {
                    builder.1 = up;
                }
                if previous.is_some_and(|previous| source.matches(previous, "~")) {
                    let label = tree.label(VERTICAL_ELLIPSIS);
                    tree.add_child(builder.1, label);
                }
                let element = self.to_element(tree, child, parent);
                let root = tree.find_root(element);
                tree.add_child(builder.1, root);
                builder.1 = element;
            }
            if matches!(
                kind,
                NodeType::SimpleSelector
                    | NodeType::SelectorCombinatorParent
                    | NodeType::SelectorCombinatorShadowPiercingDescendant
                    | NodeType::SelectorCombinatorSibling
                    | NodeType::SelectorCombinatorAllSiblings
            ) {
                builder.0 = Some(child);
            }
        }
    }

    fn selector_to_element(&self, node: usize) -> Option<Tree> {
        let source = self.source;
        if source.matches(node, AT_ROOT) {
            return None;
        }
        let mut tree = Tree::default();
        let root = tree.create(Element {
            root: true,
            ..Element::default()
        });
        let mut rule_sets = Vec::new();
        if let Some(rule_set) = source.sheet.get_parent(node)
            && source.kind(rule_set) == NodeType::Ruleset
        {
            let mut parent = source.sheet.get_parent(rule_set);
            while let Some(current) = parent
                && !matches!(
                    source.kind(current),
                    NodeType::MixinDeclaration | NodeType::Stylesheet
                )
            {
                if source.kind(current) == NodeType::Ruleset {
                    if source
                        .field(current, Field::Selectors)
                        .is_some_and(|selectors| source.matches(selectors, AT_ROOT))
                    {
                        break;
                    }
                    rule_sets.push(current);
                }
                parent = source.sheet.get_parent(current);
            }
        }
        let mut builder = (None, root);
        for rule_set in rule_sets.iter().rev() {
            if let Some(selector) = source
                .field(*rule_set, Field::Selectors)
                .and_then(|selectors| source.children(selectors).first().copied())
            {
                self.process_selector(&mut tree, &mut builder, selector);
            }
        }
        self.process_selector(&mut tree, &mut builder, node);
        Some(tree)
    }

    fn selector(
        &self,
        node: usize,
        media: Option<&Option<String>>,
    ) -> Result<Vec<Content>, EditorError> {
        let Some(tree) = self.selector_to_element(node) else {
            return Ok(Vec::new());
        };
        let printed = tree.print(0);
        let value = match media {
            Some(text) => format!("{}{MEDIA_SEPARATOR}{printed}", js(text)),
            None => printed,
        };
        Ok(vec![
            Content::Html(value),
            Content::Markdown(self.specificity(node)?),
        ])
    }

    fn simple_selector(&self, node: usize) -> Result<Vec<Content>, EditorError> {
        let mut tree = Tree::default();
        let element = self.to_element(&mut tree, node, None);
        let printed = tree.print(element);
        Ok(vec![
            Content::Html(printed),
            Content::Markdown(self.specificity(node)?),
        ])
    }
}

fn media_text(text: &str) -> Option<String> {
    text.match_indices(MEDIA_PREFIX).find_map(|(start, _)| {
        let rest = &text[start + MEDIA_PREFIX.len()..];
        let end = rest.find('{').unwrap_or(rest.len());
        (end > 0).then(|| text[start..start + MEDIA_PREFIX.len() + end].to_owned())
    })
}

/// `doHover` of the CSS or SCSS language service at a byte offset with markdown contents.
pub fn hover(
    input: &str,
    dialect: Dialect,
    offset: usize,
    limits: Limits,
) -> Result<Option<Hover>, EditorError> {
    if offset > input.len() || !input.is_char_boundary(offset) {
        return Err(EditorError::InvalidBoundary);
    }
    let navigation = Navigation::new(
        input,
        dialect,
        css_navigation::Limits {
            parser: limits.parser,
            max_results: 0,
        },
    )?;
    let source = Source {
        sheet: navigation.stylesheet(),
        text: input,
    };
    let printer = Printer { source, limits };
    let bytes = |node: usize| {
        let node = source.sheet.node(node);
        let clamp =
            |offset: isize| usize::try_from(offset).map_or(0, |offset| offset.min(input.len()));
        clamp(node.offset)..clamp(node.end()).max(clamp(node.offset))
    };
    let documented = |entry: Option<&'static Entry>, node: usize, hover: &mut Option<Hover>| {
        if let Some(entry) = entry {
            *hover = entry.documentation.map(|documentation| Hover {
                contents: vec![Content::Markdown(documentation.to_owned())],
                bytes: bytes(node),
            });
        }
    };
    let mut hover = None;
    let mut media = None;
    for node in navigation.node_path(offset) {
        let kind = source.kind(node);
        let text = source.text(node);
        match kind {
            NodeType::Media => media = Some(media_text(text)),
            NodeType::Selector => {
                hover = Some(Hover {
                    contents: printer.selector(node, media.as_ref())?,
                    bytes: bytes(node),
                });
                break;
            }
            NodeType::SimpleSelector => {
                if !text.starts_with(AT_PREFIX) {
                    hover = Some(Hover {
                        contents: printer.simple_selector(node)?,
                        bytes: bytes(node),
                    });
                }
                break;
            }
            NodeType::Declaration | NodeType::CustomPropertyDeclaration => {
                let name = source.sheet.full_property_name(input, node);
                if let Some(property) = css_data::PROPERTY_ENTRIES
                    .iter()
                    .find(|property| property.name == name)
                {
                    hover = property.documentation.map(|documentation| Hover {
                        contents: vec![Content::Markdown(documentation.to_owned())],
                        bytes: bytes(node),
                    });
                }
            }
            NodeType::UnknownAtRule => {
                documented(
                    find_entry(css_data::AT_DIRECTIVE_ENTRIES, text),
                    node,
                    &mut hover,
                );
            }
            NodeType::PseudoSelector => {
                let entries = if text.starts_with(PSEUDO_ELEMENT_PREFIX) {
                    css_data::PSEUDO_ELEMENT_ENTRIES
                } else {
                    css_data::PSEUDO_CLASS_ENTRIES
                };
                documented(find_entry(entries, text), node, &mut hover);
            }
            _ => {}
        }
    }
    Ok(hover)
}
