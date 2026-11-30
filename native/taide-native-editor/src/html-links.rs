use std::collections::HashMap;
use std::ops::Range;

use crate::document::EditorError;
use crate::html_scanner::{Scanner, ScannerState, TokenType};
use crate::json_parser::is_ecma_whitespace;
use crate::json_schema_uri;

const JAVASCRIPT_SCHEME: &str = "javascript:";
const ABSOLUTE_SCHEMES: [&str; 3] = ["http", "https", "file"];
const PROTOCOL_RELATIVE: &str = "//";
const HTTPS_PREFIX: &str = "https://";
const HTTPS: &str = "https";
const HTTP: &str = "http";
const FRAGMENT: char = '#';
const BASE_TAG: &str = "base";
const ID_ATTRIBUTE: &str = "id";
const PATH_ATTRIBUTES: [&str; 2] = ["src", "href"];
const PATH_TAG_ATTRIBUTES: &[(&str, &[&str])] = &[
    ("a", &["href"]),
    ("area", &["href"]),
    ("body", &["background"]),
    ("blockquote", &["cite"]),
    ("del", &["cite"]),
    ("form", &["action"]),
    ("frame", &["src", "longdesc"]),
    ("img", &["src", "longdesc"]),
    ("ins", &["cite"]),
    ("link", &["href"]),
    ("object", &["data"]),
    ("q", &["cite"]),
    ("script", &["src"]),
    ("audio", &["src"]),
    ("button", &["formaction"]),
    ("command", &["icon"]),
    ("embed", &["src"]),
    ("html", &["manifest"]),
    ("input", &["src", "formaction"]),
    ("source", &["src"]),
    ("track", &["src"]),
    ("video", &["src", "poster"]),
];

#[derive(Debug, Clone, Copy)]
pub struct Limits {
    pub max_bytes: usize,
    pub max_tokens: usize,
    pub uri: json_schema_uri::Limits,
}

/// A link of `findDocumentLinks`; `target` is `None` where the original link has no target.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Link {
    pub bytes: Range<usize>,
    pub target: Option<String>,
}

fn normalize_reference(url: &str) -> &str {
    let bytes = url.as_bytes();
    match (bytes.first(), bytes.last()) {
        (Some(first), Some(last))
            if bytes.len() > 1 && first == last && matches!(first, b'\'' | b'"') =>
        {
            &url[1..url.len() - 1]
        }
        _ => url,
    }
}

fn is_valid_reference(url: &str) -> bool {
    url.bytes()
        .any(|byte| byte.is_ascii_alphanumeric() || byte == b'_')
}

fn is_path_attribute(tag: &str, attribute: &str) -> bool {
    PATH_ATTRIBUTES.contains(&attribute)
        || PATH_TAG_ATTRIBUTES
            .iter()
            .any(|(name, attributes)| *name == tag && attributes.contains(&attribute))
}

fn scheme_end(text: &str) -> Option<usize> {
    let bytes = text.as_bytes();
    let first = bytes.first()?;
    if !(first.is_ascii_alphanumeric() || *first == b'_') {
        return None;
    }
    let end = bytes[1..]
        .iter()
        .position(|byte| {
            !(byte.is_ascii_alphanumeric() || matches!(byte, b'_' | b'+' | b'.' | b'-'))
        })
        .map_or(bytes.len(), |end| end + 1);
    (bytes.get(end) == Some(&b':')).then_some(end)
}

fn workspace_url(document_uri: &str, token: &str) -> Option<String> {
    if token.contains(['\n', '\r']) {
        return None;
    }
    let token = token.trim_start_matches(is_ecma_whitespace);
    let is_javascript = token
        .get(..JAVASCRIPT_SCHEME.len())
        .is_some_and(|prefix| prefix.eq_ignore_ascii_case(JAVASCRIPT_SCHEME));
    if is_javascript {
        return None;
    }
    if let Some(end) = scheme_end(token) {
        let scheme = token[..end].to_ascii_lowercase();
        return ABSOLUTE_SCHEMES
            .contains(&scheme.as_str())
            .then(|| token.to_owned());
    }
    if token.starts_with(FRAGMENT) {
        return Some(format!("{document_uri}{token}"));
    }
    if token.starts_with(PROTOCOL_RELATIVE) {
        let scheme = if document_uri.starts_with(HTTPS_PREFIX) {
            HTTPS
        } else {
            HTTP
        };
        return Some(format!("{scheme}:{token}"));
    }
    Some(token.to_owned())
}

fn utf16_string(units: &[u16]) -> Result<String, EditorError> {
    String::from_utf16(units).map_err(|_| EditorError::InvalidBoundary)
}

fn create_link(
    document_uri: &str,
    value: &str,
    bytes: Range<usize>,
    limits: Limits,
) -> Result<Option<Link>, EditorError> {
    let token = normalize_reference(value);
    if !is_valid_reference(token) {
        return Ok(None);
    }
    let bytes = if token.len() < value.len() {
        bytes.start + 1..bytes.end - 1
    } else {
        bytes
    };
    let Some(url) = workspace_url(document_uri, token) else {
        return Ok(None);
    };
    let document = document_uri.encode_utf16().collect::<Vec<_>>();
    let url = url.encode_utf16().collect::<Vec<_>>();
    let target = json_schema_uri::clean_link_target(&url, &document, limits.uri)?
        .map(|target| utf16_string(&target))
        .transpose()?;
    Ok(Some(Link { bytes, target }))
}

fn positions(text: &str, mut offsets: Vec<usize>) -> HashMap<usize, (usize, usize)> {
    offsets.sort_unstable();
    offsets.dedup();
    let mut found = HashMap::with_capacity(offsets.len());
    let mut offsets = offsets.into_iter().peekable();
    let mut line = 0;
    let mut column = 0;
    let mut after_carriage_return = false;
    for (byte, character) in text.char_indices() {
        while let Some(offset) = offsets.next_if(|offset| *offset <= byte) {
            found.insert(offset, (line, column));
        }
        match character {
            '\r' => {
                line += 1;
                column = 0;
                after_carriage_return = true;
            }
            '\n' if after_carriage_return => after_carriage_return = false,
            '\n' => {
                line += 1;
                column = 0;
            }
            _ => {
                column += character.len_utf16();
                after_carriage_return = false;
            }
        }
    }
    for offset in offsets {
        found.insert(offset, (line, column));
    }
    found
}

/// `findDocumentLinks` without a document context: the path attribute values of `text`, with
/// local `#id` links pointing at the line and column of that id in `document_uri`.
pub fn document_links(
    text: &str,
    document_uri: &str,
    limits: Limits,
) -> Result<Vec<Link>, EditorError> {
    if text.len() > limits.max_bytes {
        return Err(EditorError::Capacity);
    }
    let mut scanner = Scanner::new(text, 0, ScannerState::WithinContent, false);
    let mut links = Vec::new();
    let mut tag: Option<String> = None;
    let mut attribute: Option<String> = None;
    let mut is_after_base = false;
    let mut base: Option<String> = None;
    let mut ids = HashMap::new();
    let mut tokens = 0usize;
    loop {
        let token = scanner.scan();
        if token == TokenType::Eos {
            break;
        }
        tokens += 1;
        if tokens > limits.max_tokens {
            return Err(EditorError::Capacity);
        }
        match token {
            TokenType::StartTag => {
                let name = scanner.token_text().to_lowercase();
                if base.as_deref().is_none_or(str::is_empty) {
                    is_after_base = name == BASE_TAG;
                }
                tag = Some(name);
            }
            TokenType::AttributeName => {
                attribute = Some(scanner.token_text().to_lowercase());
            }
            TokenType::AttributeValue => {
                let is_path =
                    tag.as_deref()
                        .zip(attribute.as_deref())
                        .is_some_and(|(tag, attribute)| {
                            !tag.is_empty()
                                && !attribute.is_empty()
                                && is_path_attribute(tag, attribute)
                        });
                let value = scanner.token_text();
                if is_path {
                    if !is_after_base
                        && let Some(link) = create_link(
                            document_uri,
                            value,
                            scanner.token_offset()..scanner.token_end(),
                            limits,
                        )?
                    {
                        links.push(link);
                    }
                    if is_after_base && base.is_none() {
                        base = Some(normalize_reference(value).to_owned());
                    }
                    is_after_base = false;
                    attribute = None;
                } else if attribute.as_deref() == Some(ID_ATTRIBUTE) {
                    ids.insert(
                        normalize_reference(value).to_owned(),
                        scanner.token_offset(),
                    );
                }
            }
            _ => {}
        }
    }
    let local = format!("{document_uri}{FRAGMENT}");
    let local_id = |link: &Link| {
        link.target
            .as_deref()
            .and_then(|target| target.strip_prefix(local.as_str()))
            .map(|id| ids.get(id).copied())
    };
    let positions = positions(text, links.iter().filter_map(local_id).flatten().collect());
    for link in &mut links {
        let Some(offset) = local_id(&*link) else {
            continue;
        };
        link.target = Some(match offset.and_then(|offset| positions.get(&offset)) {
            Some((line, character)) => format!("{local}{},{}", line + 1, character + 1),
            None => document_uri.to_owned(),
        });
    }
    Ok(links)
}
