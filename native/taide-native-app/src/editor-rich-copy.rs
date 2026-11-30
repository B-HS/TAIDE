use eframe::egui::Color32;
use eframe::egui::os::OperatingSystem;
use taide_native_editor::document::DocumentSnapshot;
use taide_native_editor::editing::line_content_range;
use taide_native_editor::line_tokens::TokenStyle;
use taide_native_editor::view::SelectionSet;
use taide_native_ui::editor_surface::EditorTokens;

const PLAINTEXT_LANGUAGE: &str = "plaintext";
const MONOSPACE_FALLBACK_STACK: [&str; 5] = [
    "ui-monospace",
    "SFMono-Regular",
    "Menlo",
    "\"Apple SD Gothic Neo\"",
    "monospace",
];
const MAC_DEFAULT_FONT_FAMILY: &str = "Menlo, Monaco, 'Courier New', monospace";
const WINDOWS_DEFAULT_FONT_FAMILY: &str = "Consolas, 'Courier New', monospace";
const LINUX_DEFAULT_FONT_FAMILY: &str = "'Droid Sans Mono', monospace";
const UNSAFE_FONT_CHARACTERS: [char; 6] = [':', ';', '\\', '/', '<', '>'];
const DEFAULT_FONT_WEIGHT: &str = "normal";
const FULL_WIDTH_RANGES: [(u16, u16); 3] = [(0x2E80, 0xD7AF), (0xF900, 0xFAFF), (0xFF01, 0xFF5E)];
const FULL_WIDTH_COLUMNS: usize = 2;
const SPAN_FIELDS: usize = 2;
const REPLACED_UNITS: [u16; 4] = [0xFEFF, 0x2028, 0x2029, 0x0085];
const TAB: u16 = 0x09;
const CARRIAGE_RETURN: u16 = 0x0D;
const SPACE: u16 = 0x20;
const LESS_THAN: u16 = 0x3C;
const GREATER_THAN: u16 = 0x3E;
const AMPERSAND: u16 = 0x26;
const NULL: u16 = 0x00;

pub(crate) struct Style<'a> {
    pub(crate) font_family: Option<&'a str>,
    pub(crate) font_size: f32,
    pub(crate) line_height: f32,
    pub(crate) foreground: Color32,
    pub(crate) background: Color32,
    pub(crate) tab_size: usize,
    pub(crate) os: OperatingSystem,
}

fn hex(color: [u8; 3]) -> String {
    format!("#{:02x}{:02x}{:02x}", color[0], color[1], color[2])
}

fn color_hex(color: Color32) -> String {
    let [red, green, blue, _] = color.to_srgba_unmultiplied();
    hex([red, green, blue])
}

fn default_font_family(os: OperatingSystem) -> &'static str {
    match os {
        OperatingSystem::Mac | OperatingSystem::IOS => MAC_DEFAULT_FONT_FAMILY,
        OperatingSystem::Windows => WINDOWS_DEFAULT_FONT_FAMILY,
        _ => LINUX_DEFAULT_FONT_FAMILY,
    }
}

fn font_family(setting: Option<&str>, os: OperatingSystem) -> String {
    let fallback = MONOSPACE_FALLBACK_STACK.join(", ");
    let stack = match setting.filter(|family| !family.is_empty()) {
        Some(family) if family.contains(' ') => format!("\"{family}\", {fallback}"),
        Some(family) => format!("{family}, {fallback}"),
        None => fallback,
    };
    let default = default_font_family(os);
    if stack.contains(UNSAFE_FONT_CHARACTERS) || stack == default {
        return default.to_owned();
    }
    let family = stack.replace('"', "'");
    let family = if !family.contains([',', '\'']) && family.contains(['+', ' ']) {
        format!("'{family}'")
    } else {
        family
    };
    format!("{family}, {default}")
}

fn inline_style(style: TokenStyle) -> String {
    let [red, green, blue, _] = style.foreground;
    let mut result = format!("color: {};", hex([red, green, blue]));
    if style.is_italic {
        result.push_str("font-style: italic;");
    }
    if style.is_bold {
        result.push_str("font-weight: bold;");
    }
    let mut decoration = String::new();
    if style.is_underlined {
        decoration.push_str(" underline");
    }
    if style.is_struck_through {
        decoration.push_str(" line-through");
    }
    if !decoration.is_empty() {
        result.push_str(&format!("text-decoration:{decoration};"));
    }
    result
}

fn is_full_width(unit: u16) -> bool {
    FULL_WIDTH_RANGES
        .iter()
        .any(|(first, last)| (*first..=*last).contains(&unit))
}

fn tab_spaces(width: usize, tab_size: usize) -> usize {
    let remainder = width % tab_size;
    if remainder == 0 {
        tab_size
    } else {
        tab_size - remainder
    }
}

fn line_html(
    units: &[u16],
    tokens: &[(usize, TokenStyle)],
    start: usize,
    end: usize,
    style: &Style<'_>,
) -> String {
    let uses_nbsp = style.os == OperatingSystem::Windows;
    let mut result = String::from("<div>");
    let mut index = 0;
    let mut width = 0;
    let mut previous_is_space = true;
    for (token_end, token_style) in tokens {
        let mut part = Vec::new();
        let push = |text: &str, part: &mut Vec<u16>| part.extend(text.encode_utf16());
        while index < *token_end && index < end {
            let unit = units[index];
            let is_tab = unit == TAB;
            width += if is_full_width(unit) {
                FULL_WIDTH_COLUMNS
            } else {
                usize::from(!is_tab)
            };
            if index < start {
                if is_tab {
                    width += tab_spaces(width, style.tab_size);
                }
                index += 1;
                continue;
            }
            match unit {
                TAB => {
                    let spaces = tab_spaces(width, style.tab_size);
                    width += spaces;
                    for _ in 0..spaces {
                        if uses_nbsp && previous_is_space {
                            push("&#160;", &mut part);
                            previous_is_space = false;
                        } else {
                            push(" ", &mut part);
                            previous_is_space = true;
                        }
                    }
                }
                SPACE => {
                    if uses_nbsp && previous_is_space {
                        push("&#160;", &mut part);
                        previous_is_space = false;
                    } else {
                        push(" ", &mut part);
                        previous_is_space = true;
                    }
                }
                _ => {
                    match unit {
                        LESS_THAN => push("&lt;", &mut part),
                        GREATER_THAN => push("&gt;", &mut part),
                        AMPERSAND => push("&amp;", &mut part),
                        NULL => push("&#00;", &mut part),
                        CARRIAGE_RETURN => push("&#8203", &mut part),
                        unit if REPLACED_UNITS.contains(&unit) => push("\u{fffd}", &mut part),
                        unit => part.push(unit),
                    }
                    previous_is_space = false;
                }
            }
            index += 1;
        }
        if *token_end <= start {
            continue;
        }
        result.push_str(&format!(
            "<span style=\"{}\">{}</span>",
            inline_style(*token_style),
            String::from_utf16_lossy(&part)
        ));
        if *token_end > end || index >= end || start >= end {
            break;
        }
    }
    result.push_str("</div>");
    result
}

fn line_tokens(
    text: &str,
    spans: &[u32],
    tokens: Option<&EditorTokens<'_>>,
) -> Vec<(usize, TokenStyle)> {
    let utf16_at = |byte: usize| text[..byte.min(text.len())].encode_utf16().count();
    let length = utf16_at(text.len());
    let Some(tokens) = tokens else {
        return Vec::new();
    };
    let default = tokens.styles.default_style();
    let pairs = spans.as_chunks::<SPAN_FIELDS>().0;
    let mut result = Vec::new();
    if pairs.first().is_none_or(|[start, _]| *start > 0) {
        let end = pairs
            .first()
            .map_or(length, |[start, _]| utf16_at(*start as usize));
        result.push((end, default));
    }
    for (index, [_, style]) in pairs.iter().enumerate() {
        let end = pairs
            .get(index + 1)
            .map_or(length, |[start, _]| utf16_at(*start as usize));
        result.push((end, tokens.styles.style(*style)));
    }
    result
}

pub(crate) fn html(
    document: &DocumentSnapshot,
    selection: &SelectionSet,
    tokens: Option<EditorTokens<'_>>,
    style: &Style<'_>,
) -> Option<String> {
    if document.metadata.language_id == PLAINTEXT_LANGUAGE || selection.selections.len() != 1 {
        return None;
    }
    let tokens = tokens.filter(|tokens| {
        tokens.revision == document.revision
            && tokens.lines.line_count() == document.rope.len_lines()
    });
    let selected = selection.selections[0];
    let rope = &document.rope;
    let (start, end) = if selected.anchor == selected.head {
        let line = rope.byte_to_line(selected.head);
        let content = line_content_range(document, line);
        (content.start, content.end)
    } else {
        (
            selected.anchor.min(selected.head),
            selected.anchor.max(selected.head),
        )
    };
    let (first_line, last_line) = (rope.byte_to_line(start), rope.byte_to_line(end));
    let mut lines = String::new();
    for line in first_line..=last_line {
        let content = line_content_range(document, line);
        let text = rope.byte_slice(content.clone()).to_string();
        if text.is_empty() {
            lines.push_str("<br>");
            continue;
        }
        let units = text.encode_utf16().collect::<Vec<_>>();
        let utf16_at = |byte: usize| {
            text[..byte.saturating_sub(content.start).min(text.len())]
                .encode_utf16()
                .count()
        };
        let line_start = if line == first_line {
            utf16_at(start)
        } else {
            0
        };
        let line_end = if line == last_line {
            utf16_at(end)
        } else {
            units.len()
        };
        let spans = tokens
            .as_ref()
            .map_or(&[][..], |tokens| tokens.lines.spans(line));
        let mut styled = line_tokens(&text, spans, tokens.as_ref());
        if styled.is_empty() {
            styled.push((
                units.len(),
                TokenStyle {
                    foreground: style.foreground.to_srgba_unmultiplied(),
                    is_italic: false,
                    is_bold: false,
                    is_underlined: false,
                    is_struck_through: false,
                    kind: taide_native_editor::syntax::TokenKind::Other,
                },
            ));
        }
        lines.push_str(&line_html(&units, &styled, line_start, line_end, style));
    }
    Some(format!(
        "<div style=\"color: {};background-color: {};font-family: {};font-weight: {DEFAULT_FONT_WEIGHT};font-size: {}px;line-height: {}px;white-space: pre;\">{lines}</div>",
        color_hex(style.foreground),
        color_hex(style.background),
        font_family(style.font_family, style.os),
        style.font_size,
        style.line_height,
    ))
}

#[cfg(test)]
#[path = "editor-rich-copy-tests.rs"]
mod tests;
