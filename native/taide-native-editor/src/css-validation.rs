use std::collections::HashMap;
use std::ops::Range;
use std::sync::Arc;

use crate::css_data;
use crate::css_nodes::{Field, NodeType, Stylesheet};
use crate::css_parser;
use crate::css_scanner::Dialect;
use crate::diagnostics::{Marker, Message, Severity};
use crate::document::EditorError;

const STANDARD_KEYFRAMES: &str = "@keyframes";
const EXPORT_SELECTOR: &str = ":export";
const BACKGROUND: &str = "background";
const VENDOR_PREFIX: char = '-';
const IE_HACK_PREFIXES: [char; 2] = ['*', '_'];
const NONE: &str = "none";
const DISPLAY: &str = "display";
const FLOAT: &str = "float";
const VERTICAL_ALIGN: &str = "vertical-align";
const INLINE_BLOCK: &str = "inline-block";
const BLOCK: &str = "block";
const FONT_FACE_SOURCE: &str = "src";
const FONT_FACE_FAMILY: &str = "font-family";

const VENDOR_PREFIX_RULE: &str = "vendorPrefix";
const DUPLICATE_PROPERTIES_RULE: &str = "duplicateProperties";
const EMPTY_RULES_RULE: &str = "emptyRules";
const FONT_FACE_PROPERTIES_RULE: &str = "fontFaceProperties";
const UNKNOWN_PROPERTIES_RULE: &str = "unknownProperties";
const UNKNOWN_AT_RULES_RULE: &str = "unknownAtRules";
const PROPERTY_IGNORED_DUE_TO_DISPLAY_RULE: &str = "propertyIgnoredDueToDisplay";

const DUPLICATE_PROPERTIES_MESSAGE: &str = "Do not use duplicate style definitions";
const EMPTY_RULES_MESSAGE: &str = "Do not use empty rulesets";
const FONT_FACE_PROPERTIES_MESSAGE: &str =
    "@font-face rule must define 'src' and 'font-family' properties";
const STANDARD_KEYFRAMES_MESSAGE: &str =
    "Always define standard rule '@keyframes' when defining keyframes.";
const FLOAT_IGNORED_MESSAGE: &str = "inline-block is ignored due to the float. If 'float' has a value other than 'none', the box is floated and 'display' is treated as 'block'";
const VERTICAL_ALIGN_IGNORED_MESSAGE: &str = "Property is ignored due to the display. With 'display: block', vertical-align should not be used.";

#[derive(Debug, Clone, Copy)]
pub struct Limits {
    pub parser: css_parser::Limits,
    pub max_diagnostics: usize,
}

struct Element {
    name: String,
    node: usize,
}

#[derive(Default)]
struct Grouped {
    order: Vec<String>,
    entries: HashMap<String, (Vec<String>, Vec<usize>)>,
}

impl Grouped {
    fn add(&mut self, root: String, name: String, node: Option<usize>) {
        let entry = self.entries.entry(root.clone()).or_insert_with(|| {
            self.order.push(root);
            Default::default()
        });
        entry.0.push(name);
        entry.1.extend(node);
    }
}

fn property_standard(name: &str) -> Option<bool> {
    let name = name.to_lowercase();
    css_data::PROPERTIES
        .binary_search_by(|(candidate, _)| (*candidate).cmp(name.as_str()))
        .ok()
        .map(|index| css_data::PROPERTIES[index].1)
}

fn is_known_property(name: &str) -> bool {
    property_standard(name).is_some()
}

fn is_standard_property(name: &str) -> bool {
    property_standard(name) == Some(true)
}

struct Lint<'a> {
    input: &'a str,
    stylesheet: &'a Stylesheet,
    source: &'a str,
    markers: Vec<Marker>,
    keyframes: Grouped,
    max_diagnostics: usize,
}

impl<'a> Lint<'a> {
    fn text(&self, node: usize) -> &'a str {
        self.stylesheet.text(self.input, node)
    }

    fn field(&self, node: usize, field: Field) -> Option<usize> {
        self.stylesheet.node(node).field(field)
    }

    fn kind(&self, node: usize) -> NodeType {
        self.stylesheet.node(node).kind
    }

    fn bytes(&self, node: usize) -> Range<usize> {
        let node = self.stylesheet.node(node);
        let clamp = |offset: isize| {
            usize::try_from(offset).map_or(0, |offset| offset.min(self.input.len()))
        };
        let start = clamp(node.offset);
        start..clamp(node.end()).max(start)
    }

    fn matches(&self, node: usize, text: &str) -> bool {
        self.stylesheet.node(node).bytes().is_some() && self.text(node) == text
    }

    fn push(
        &mut self,
        bytes: Range<usize>,
        severity: Severity,
        code: &str,
        message: String,
    ) -> Result<(), EditorError> {
        if self.markers.len() >= self.max_diagnostics {
            return Err(EditorError::Capacity);
        }
        self.markers.push(Marker {
            bytes,
            message: Arc::new(Message {
                severity,
                text: message,
                source: Some(self.source.to_owned()),
                code: Some(code.to_owned()),
            }),
        });
        Ok(())
    }

    fn warn(&mut self, node: usize, rule: &str, message: String) -> Result<(), EditorError> {
        self.push(self.bytes(node), Severity::Warning, rule, message)
    }

    fn collect_parse_errors(&mut self) -> Result<(), EditorError> {
        let mut pending = vec![self.stylesheet.root];
        while let Some(index) = pending.pop() {
            let node = self.stylesheet.node(index);
            for issue in &node.issues {
                let (code, message) = issue.error.describe();
                self.push(
                    issue.bytes.clone(),
                    Severity::Error,
                    code,
                    message.to_owned(),
                )?;
            }
            pending.extend(node.children.iter().rev().copied());
        }
        Ok(())
    }

    fn lint(&mut self) -> Result<(), EditorError> {
        let mut pending = vec![self.stylesheet.root];
        while let Some(index) = pending.pop() {
            if self.visit(index)? {
                pending.extend(self.stylesheet.node(index).children.iter().rev().copied());
            }
        }
        self.validate_keyframes()
    }

    fn visit(&mut self, node: usize) -> Result<bool, EditorError> {
        match self.kind(node) {
            NodeType::UnknownAtRule => self.visit_unknown_at_rule(node),
            NodeType::Keyframe => Ok(self.visit_keyframe(node)),
            NodeType::FontFace => self.visit_font_face(node),
            NodeType::Ruleset => self.visit_rule_set(node),
            _ => Ok(true),
        }
    }

    fn visit_unknown_at_rule(&mut self, node: usize) -> Result<bool, EditorError> {
        let Some(&name) = self.stylesheet.node(node).children.first() else {
            return Ok(false);
        };
        let text = self.text(name);
        if css_data::AT_DIRECTIVES.binary_search(&text).is_ok() {
            return Ok(false);
        }
        self.warn(
            name,
            UNKNOWN_AT_RULES_RULE,
            format!("Unknown at rule {text}"),
        )?;
        Ok(true)
    }

    fn visit_keyframe(&mut self, node: usize) -> bool {
        let Some(keyword) = self.field(node, Field::Keyword) else {
            return false;
        };
        let text = self.text(keyword);
        let name = self
            .field(node, Field::Identifier)
            .map_or("", |identifier| self.text(identifier));
        self.keyframes.add(
            name.to_owned(),
            text.to_owned(),
            (text != STANDARD_KEYFRAMES).then_some(keyword),
        );
        true
    }

    fn validate_keyframes(&mut self) -> Result<(), EditorError> {
        let keyframes = std::mem::take(&mut self.keyframes);
        for name in &keyframes.order {
            let (names, nodes) = &keyframes.entries[name];
            if names.iter().any(|keyword| keyword == STANDARD_KEYFRAMES) {
                continue;
            }
            for &node in nodes {
                self.warn(
                    node,
                    VENDOR_PREFIX_RULE,
                    STANDARD_KEYFRAMES_MESSAGE.to_owned(),
                )?;
            }
        }
        Ok(())
    }

    fn is_css_declaration(&self, node: usize) -> bool {
        matches!(
            self.kind(node),
            NodeType::Declaration | NodeType::CustomPropertyDeclaration
        ) && self.field(node, Field::Value).is_some()
            && self
                .field(node, Field::Property)
                .and_then(|property| self.field(property, Field::Identifier))
                .is_some_and(|identifier| self.stylesheet.node(identifier).children.is_empty())
    }

    fn visit_font_face(&mut self, node: usize) -> Result<bool, EditorError> {
        let Some(declarations) = self.field(node, Field::Declarations) else {
            return Ok(false);
        };
        let (mut source, mut family, mut unknowns) = (false, false, false);
        for &child in &self.stylesheet.node(declarations).children {
            if !self.is_css_declaration(child) {
                unknowns = true;
                continue;
            }
            let property = self.field(child, Field::Property).unwrap_or(child);
            let name = self
                .stylesheet
                .property_name(self.input, property)
                .to_lowercase();
            source |= name == FONT_FACE_SOURCE;
            family |= name == FONT_FACE_FAMILY;
        }
        if !unknowns && (!source || !family) {
            self.warn(
                node,
                FONT_FACE_PROPERTIES_RULE,
                FONT_FACE_PROPERTIES_MESSAGE.to_owned(),
            )?;
        }
        Ok(true)
    }

    fn value_contains(&self, declaration: usize, identifier: &str) -> bool {
        let Some(value) = self.field(declaration, Field::Value) else {
            return false;
        };
        let mut pending = vec![value];
        while let Some(index) = pending.pop() {
            if self.kind(index) == NodeType::Identifier && self.matches(index, identifier) {
                return true;
            }
            pending.extend(self.stylesheet.node(index).children.iter().rev().copied());
        }
        false
    }

    fn has_display(&self, table: &[Element], value: &str) -> bool {
        table
            .iter()
            .any(|element| element.name == DISPLAY && self.value_contains(element.node, value))
    }

    fn vendor_pseudo_elements(&self, rule_set: usize) -> Vec<&'a str> {
        let mut result = Vec::new();
        let mut current = Some(rule_set);
        while let Some(index) = current {
            if self.kind(index) == NodeType::Ruleset {
                let selectors = self
                    .field(index, Field::Selectors)
                    .map(|list| self.stylesheet.node(list).children.clone())
                    .unwrap_or_default();
                for selector in selectors {
                    let mut pending = self.stylesheet.node(selector).children.clone();
                    pending.reverse();
                    while let Some(child) = pending.pop() {
                        let node = self.stylesheet.node(child);
                        if node.kind == NodeType::PseudoSelector
                            && let Some(&first) = node.children.first()
                            && !self.text(first).is_empty()
                        {
                            result.push(self.text(first));
                        }
                        pending.extend(node.children.iter().rev().copied());
                    }
                }
            }
            current = self.stylesheet.node(index).parent;
        }
        result
    }

    fn report_duplicates(&mut self, table: &[Element]) -> Result<(), EditorError> {
        let starts_with_vendor = |lint: &Self, element: &Element| {
            lint.field(element.node, Field::Value).is_none_or(|value| {
                usize::try_from(lint.stylesheet.node(value).offset)
                    .ok()
                    .and_then(|offset| lint.input.as_bytes().get(offset))
                    == Some(&(VENDOR_PREFIX as u8))
            })
        };
        let mut groups = HashMap::<&str, Vec<usize>>::new();
        for (index, element) in table.iter().enumerate() {
            groups.entry(element.name.as_str()).or_default().push(index);
        }
        for (index, element) in table.iter().enumerate() {
            if element.name == BACKGROUND || starts_with_vendor(self, element) {
                continue;
            }
            let group = &groups[element.name.as_str()];
            if group.len() < 2 {
                continue;
            }
            for &other in group {
                if other != index && !starts_with_vendor(self, &table[other]) {
                    self.warn(
                        element.node,
                        DUPLICATE_PROPERTIES_RULE,
                        DUPLICATE_PROPERTIES_MESSAGE.to_owned(),
                    )?;
                }
            }
        }
        Ok(())
    }

    fn report_properties(&mut self, node: usize, table: &[Element]) -> Result<(), EditorError> {
        let mut by_suffix = Grouped::default();
        let mut unknowns = false;
        for element in table {
            let declaration = element.node;
            if !self.is_css_declaration(declaration) {
                unknowns = true;
                continue;
            }
            let property = self
                .field(declaration, Field::Property)
                .unwrap_or(declaration);
            let name = element.name.as_str();
            if name.starts_with(VENDOR_PREFIX) {
                if !name[1..].starts_with(VENDOR_PREFIX) {
                    let suffix = self
                        .stylesheet
                        .non_prefixed_property_name(self.input, declaration);
                    by_suffix.add(suffix, name.to_owned(), Some(property));
                }
                continue;
            }
            let short = name
                .strip_prefix(|character| IE_HACK_PREFIXES.contains(&character))
                .unwrap_or(name);
            if !is_known_property(name) && !is_known_property(short) {
                let full = self.stylesheet.full_property_name(self.input, declaration);
                self.warn(
                    property,
                    UNKNOWN_PROPERTIES_RULE,
                    format!("Unknown property: '{full}'"),
                )?;
            }
            by_suffix.add(short.to_owned(), short.to_owned(), None);
        }
        if unknowns {
            return Ok(());
        }
        let mut pseudo_elements = None;
        for suffix in &by_suffix.order {
            let (names, nodes) = &by_suffix.entries[suffix];
            if !is_standard_property(suffix) || names.contains(suffix) {
                continue;
            }
            let pseudo_elements =
                pseudo_elements.get_or_insert_with(|| self.vendor_pseudo_elements(node));
            let suffix_units = suffix.encode_utf16().count();
            let mut flagged = Vec::new();
            for &property in nodes {
                let units = self
                    .stylesheet
                    .property_name(self.input, property)
                    .encode_utf16()
                    .collect::<Vec<_>>();
                let prefix =
                    String::from_utf16_lossy(&units[..units.len().saturating_sub(suffix_units)]);
                if !pseudo_elements
                    .iter()
                    .any(|element| element.starts_with(&prefix))
                {
                    flagged.push(property);
                }
            }
            for property in flagged {
                self.warn(
                    property,
                    VENDOR_PREFIX_RULE,
                    format!("Also define the standard property '{suffix}' for compatibility"),
                )?;
            }
        }
        Ok(())
    }

    fn visit_rule_set(&mut self, node: usize) -> Result<bool, EditorError> {
        let Some(declarations) = self.field(node, Field::Declarations) else {
            return Ok(false);
        };
        let selectors = self.field(node, Field::Selectors);
        let children = self.stylesheet.node(declarations).children.clone();
        if children.is_empty() {
            let bytes = selectors.map_or(0..0, |selectors| self.bytes(selectors));
            self.push(
                bytes,
                Severity::Warning,
                EMPTY_RULES_RULE,
                EMPTY_RULES_MESSAGE.to_owned(),
            )?;
        }
        let table = children
            .into_iter()
            .filter(|child| {
                matches!(
                    self.kind(*child),
                    NodeType::Declaration | NodeType::CustomPropertyDeclaration
                )
            })
            .map(|child| Element {
                name: self
                    .stylesheet
                    .full_property_name(self.input, child)
                    .to_lowercase(),
                node: child,
            })
            .collect::<Vec<_>>();
        if self.has_display(&table, INLINE_BLOCK) {
            for element in table.iter().filter(|element| element.name == FLOAT) {
                if let Some(value) = self.field(element.node, Field::Value)
                    && !self.matches(value, NONE)
                {
                    self.warn(
                        element.node,
                        PROPERTY_IGNORED_DUE_TO_DISPLAY_RULE,
                        FLOAT_IGNORED_MESSAGE.to_owned(),
                    )?;
                }
            }
        }
        if self.has_display(&table, BLOCK) {
            for element in table
                .iter()
                .filter(|element| element.name == VERTICAL_ALIGN)
            {
                self.warn(
                    element.node,
                    PROPERTY_IGNORED_DUE_TO_DISPLAY_RULE,
                    VERTICAL_ALIGN_IGNORED_MESSAGE.to_owned(),
                )?;
            }
        }
        self.report_duplicates(&table)?;
        if !selectors.is_some_and(|selectors| self.matches(selectors, EXPORT_SELECTOR)) {
            self.report_properties(node, &table)?;
        }
        Ok(true)
    }
}

/// `doValidation` with Monaco's default lint settings: the parse errors, then the lint entries
/// of the rules that are not set to `ignore`, as markers whose source is `source`.
pub fn diagnostics(
    input: &str,
    dialect: Dialect,
    source: &str,
    limits: Limits,
) -> Result<Vec<Marker>, EditorError> {
    let stylesheet = css_parser::parse(input, dialect, limits.parser)?;
    let mut lint = Lint {
        input,
        stylesheet: &stylesheet,
        source,
        markers: Vec::new(),
        keyframes: Grouped::default(),
        max_diagnostics: limits.max_diagnostics,
    };
    lint.collect_parse_errors()?;
    lint.lint()?;
    Ok(lint.markers)
}
