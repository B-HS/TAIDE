use crate::color::DocumentColor;
use crate::css_data;
use crate::css_nodes::{Field, NodeType, Stylesheet};
use crate::css_parser;
use crate::css_scanner::Dialect;
use crate::default_colors::ColorInformation;
use crate::document::EditorError;
use crate::json_symbols::number_string;

const CHANNEL_MAX: f64 = 255.0;
const PERCENT: f64 = 100.0;
const HUE_SECTOR: f64 = 60.0;
const HUE_SECTORS: f64 = 6.0;
const FULL_TURN: f64 = 360.0;
const HALF_TURN_DEGREES: f64 = 180.0;
const GRADIAN_DEGREES: f64 = 0.9;
const SHORT_HEX_FACTOR: f64 = 17.0;
const HEX_RADIX: u32 = 16;
const ALPHA_SLASH: &str = "/";
const NONE: &str = "none";
const NUMBER_SIGNS: [char; 2] = ['-', '+'];

#[derive(Debug, Clone, Copy)]
pub struct Limits {
    pub parser: css_parser::Limits,
    pub max_colors: usize,
}

fn hex_digit(character: u8) -> f64 {
    char::from(character)
        .to_digit(HEX_RADIX)
        .map_or(0.0, f64::from)
}

/// `colorFromHex`: the color of a `#rgb`, `#rgba`, `#rrggbb` or `#rrggbbaa` text.
pub fn color_from_hex(text: &str) -> Option<DocumentColor> {
    let bytes = text.as_bytes();
    if bytes.first() != Some(&b'#') {
        return None;
    }
    let short = |index: usize| hex_digit(bytes[index]) * SHORT_HEX_FACTOR / CHANNEL_MAX;
    let long = |index: usize| {
        (hex_digit(bytes[index]) * f64::from(HEX_RADIX) + hex_digit(bytes[index + 1])) / CHANNEL_MAX
    };
    match bytes.len() {
        4 => Some(DocumentColor {
            red: short(1),
            green: short(2),
            blue: short(3),
            alpha: 1.0,
        }),
        5 => Some(DocumentColor {
            red: short(1),
            green: short(2),
            blue: short(3),
            alpha: short(4),
        }),
        7 => Some(DocumentColor {
            red: long(1),
            green: long(3),
            blue: long(5),
            alpha: 1.0,
        }),
        9 => Some(DocumentColor {
            red: long(1),
            green: long(3),
            blue: long(5),
            alpha: long(7),
        }),
        _ => None,
    }
}

fn number_prefix(text: &str) -> Option<(f64, &str)> {
    let is_digit = |character: char| character.is_ascii_digit();
    let body = text.strip_prefix(NUMBER_SIGNS).unwrap_or(text);
    let after_integer = body.trim_start_matches(is_digit);
    let rest = match after_integer.strip_prefix('.') {
        Some(fraction) => {
            let rest = fraction.trim_start_matches(is_digit);
            if rest.len() == fraction.len() {
                return None;
            }
            rest
        }
        None if after_integer.len() < body.len() => after_integer,
        None => return None,
    };
    let number = &text[..text.len() - rest.len()];
    number.parse::<f64>().ok().map(|value| (value, rest))
}

fn numeric_value(text: &str, factor: f64) -> Option<f64> {
    let (value, unit) = number_prefix(text)?;
    let factor = match unit {
        "" => factor,
        "%" => PERCENT,
        _ => return None,
    };
    let result = value / factor;
    (0.0..=1.0).contains(&result).then_some(result)
}

fn angle(text: &str) -> Option<f64> {
    let (value, unit) = number_prefix(text)?;
    match unit {
        "" | "deg" => Some(value % FULL_TURN),
        "rad" => Some((value * HALF_TURN_DEGREES / std::f64::consts::PI) % FULL_TURN),
        "grad" => Some((value * GRADIAN_DEGREES) % FULL_TURN),
        "turn" => Some((value * FULL_TURN) % FULL_TURN),
        _ => None,
    }
}

fn hue_to_rgb(t1: f64, t2: f64, mut hue: f64) -> f64 {
    while hue < 0.0 {
        hue += HUE_SECTORS;
    }
    while hue >= HUE_SECTORS {
        hue -= HUE_SECTORS;
    }
    if hue < 1.0 {
        return (t2 - t1) * hue + t1;
    }
    if hue < 3.0 {
        return t2;
    }
    if hue < 4.0 {
        return (t2 - t1) * (4.0 - hue) + t1;
    }
    t1
}

/// `colorFromHSL` with the hue in degrees and the other channels in `0..=1`.
pub fn color_from_hsl(hue: f64, saturation: f64, light: f64, alpha: f64) -> DocumentColor {
    let hue = hue / HUE_SECTOR;
    if saturation == 0.0 {
        return DocumentColor {
            red: light,
            green: light,
            blue: light,
            alpha,
        };
    }
    let t2 = if light <= 0.5 {
        light * (saturation + 1.0)
    } else {
        light + saturation - (light * saturation)
    };
    let t1 = light * 2.0 - t2;
    DocumentColor {
        red: hue_to_rgb(t1, t2, hue + 2.0),
        green: hue_to_rgb(t1, t2, hue),
        blue: hue_to_rgb(t1, t2, hue - 2.0),
        alpha,
    }
}

fn color_from_hwb(hue: f64, white: f64, black: f64, alpha: f64) -> DocumentColor {
    if white + black >= 1.0 {
        let gray = white / (white + black);
        return DocumentColor {
            red: gray,
            green: gray,
            blue: gray,
            alpha,
        };
    }
    let rgb = color_from_hsl(hue, 1.0, 0.5, alpha);
    let mix = |channel: f64| channel * (1.0 - white - black) + white;
    DocumentColor {
        red: mix(rgb.red),
        green: mix(rgb.green),
        blue: mix(rgb.blue),
        alpha,
    }
}

struct Hsl {
    h: f64,
    s: f64,
    l: f64,
}

fn hsl_from_color(color: DocumentColor) -> Hsl {
    let (r, g, b) = (color.red, color.green, color.blue);
    let max = r.max(g).max(b);
    let min = r.min(g).min(b);
    let l = (min + max) / 2.0;
    let chroma = max - min;
    if chroma <= 0.0 {
        return Hsl { h: 0.0, s: 0.0, l };
    }
    let s = (if l <= 0.5 {
        chroma / (2.0 * l)
    } else {
        chroma / (2.0 - (2.0 * l))
    })
    .min(1.0);
    let sector = if max == r {
        (g - b) / chroma + if g < b { HUE_SECTORS } else { 0.0 }
    } else if max == g {
        (b - r) / chroma + 2.0
    } else {
        (r - g) / chroma + 4.0
    };
    Hsl {
        h: (sector * HUE_SECTOR).round(),
        s,
        l,
    }
}

fn two_digit_hex(value: f64) -> String {
    format!("{:02x}", value as u32)
}

/// `getColorPresentations`: the `rgb`, hex, `hsl` and `hwb` labels for a color.
pub fn color_presentations(color: DocumentColor) -> [String; 4] {
    let red = (color.red * CHANNEL_MAX).round();
    let green = (color.green * CHANNEL_MAX).round();
    let blue = (color.blue * CHANNEL_MAX).round();
    let opaque = color.alpha == 1.0;
    let alpha = number_string(color.alpha);
    let (r, g, b) = (
        number_string(red),
        number_string(green),
        number_string(blue),
    );
    let rgb = if opaque {
        format!("rgb({r}, {g}, {b})")
    } else {
        format!("rgba({r}, {g}, {b}, {alpha})")
    };
    let hex = format!(
        "#{}{}{}{}",
        two_digit_hex(red),
        two_digit_hex(green),
        two_digit_hex(blue),
        if opaque {
            String::new()
        } else {
            two_digit_hex((color.alpha * CHANNEL_MAX).round())
        }
    );
    let hsl_value = hsl_from_color(color);
    let (hue, saturation, light) = (
        number_string(hsl_value.h),
        number_string((hsl_value.s * PERCENT).round()),
        number_string((hsl_value.l * PERCENT).round()),
    );
    let hsl = if opaque {
        format!("hsl({hue}, {saturation}%, {light}%)")
    } else {
        format!("hsla({hue}, {saturation}%, {light}%, {alpha})")
    };
    let white = number_string((color.red.min(color.green).min(color.blue) * PERCENT).round());
    let black =
        number_string(((1.0 - color.red.max(color.green).max(color.blue)) * PERCENT).round());
    let hwb = if opaque {
        format!("hwb({hue} {white}% {black}%)")
    } else {
        format!("hwb({hue} {white}% {black}% / {alpha})")
    };
    [rgb, hex, hsl, hwb]
}

struct Colors<'a> {
    input: &'a str,
    stylesheet: &'a Stylesheet,
}

impl Colors<'_> {
    fn text(&self, node: usize) -> &str {
        self.stylesheet.text(self.input, node)
    }

    fn field(&self, node: usize, field: Field) -> Option<usize> {
        self.stylesheet.node(node).field(field)
    }

    fn function_color(&self, node: usize) -> Option<DocumentColor> {
        let name = self
            .field(node, Field::Identifier)
            .map_or("", |identifier| self.text(identifier));
        let mut values = self
            .field(node, Field::Arguments)
            .map(|arguments| self.stylesheet.node(arguments).children.clone())
            .unwrap_or_default();
        if let [argument] = values[..]
            && let [expression] = self.stylesheet.node(argument).children[..]
            && self.stylesheet.node(expression).kind == NodeType::Expression
        {
            values = self.stylesheet.node(expression).children.clone();
            if let [first, second, last] = values[..]
                && self.stylesheet.node(last).kind == NodeType::BinaryExpression
                && let Some(left) = self.field(last, Field::Left)
                && let Some(right) = self.field(last, Field::Right)
                && let Some(operator) = self.field(last, Field::Operator)
                && self.stylesheet.node(operator).bytes().is_some()
                && self.text(operator) == ALPHA_SLASH
            {
                values = vec![first, second, left, right];
            }
        }
        if name.is_empty() || !(3..=4).contains(&values.len()) {
            return None;
        }
        let alpha = match values.get(3) {
            Some(&value) => numeric_value(self.text(value), 1.0)?,
            None => 1.0,
        };
        let text = |index: usize| self.text(values[index]);
        match name {
            "rgb" | "rgba" => Some(DocumentColor {
                red: numeric_value(text(0), CHANNEL_MAX)?,
                green: numeric_value(text(1), CHANNEL_MAX)?,
                blue: numeric_value(text(2), CHANNEL_MAX)?,
                alpha,
            }),
            "hsl" | "hsla" => Some(color_from_hsl(
                angle(text(0))?,
                numeric_value(text(1), PERCENT)?,
                numeric_value(text(2), PERCENT)?,
                alpha,
            )),
            "hwb" => Some(color_from_hwb(
                angle(text(0))?,
                numeric_value(text(1), PERCENT)?,
                numeric_value(text(2), PERCENT)?,
                alpha,
            )),
            _ => None,
        }
    }

    fn identifier_color(&self, node: usize) -> Option<DocumentColor> {
        let parent = self.stylesheet.node(node).parent;
        if let Some(term) = parent {
            if self.stylesheet.node(term).kind != NodeType::Term {
                return None;
            }
            if let Some(expression) = self.stylesheet.node(term).parent
                && self.stylesheet.node(expression).kind == NodeType::BinaryExpression
                && let Some(entry) = self.stylesheet.node(expression).parent
                && self.stylesheet.node(entry).kind == NodeType::ListEntry
                && self.field(entry, Field::Key) == Some(expression)
            {
                return None;
            }
        }
        let candidate = self.text(node).to_lowercase();
        if candidate == NONE {
            return None;
        }
        let index = css_data::NAMED_COLORS
            .binary_search_by(|(name, _)| (*name).cmp(candidate.as_str()))
            .ok()?;
        color_from_hex(css_data::NAMED_COLORS[index].1)
    }

    fn color(&self, node: usize) -> Option<DocumentColor> {
        match self.stylesheet.node(node).kind {
            NodeType::HexColorValue => color_from_hex(self.text(node)),
            NodeType::Function => self.function_color(node),
            NodeType::Identifier => self.identifier_color(node),
            _ => None,
        }
    }
}

/// `findDocumentColors`: every hex color, `rgb`/`hsl`/`hwb` function and named color of the
/// stylesheet in document order, with its byte range.
pub fn document_colors(
    input: &str,
    dialect: Dialect,
    limits: Limits,
) -> Result<Vec<ColorInformation>, EditorError> {
    let stylesheet = css_parser::parse(input, dialect, limits.parser)?;
    let colors = Colors {
        input,
        stylesheet: &stylesheet,
    };
    let mut result = Vec::new();
    let mut pending = vec![stylesheet.root];
    while let Some(index) = pending.pop() {
        let node = stylesheet.node(index);
        if let Some(color) = colors.color(index)
            && let Some(bytes) = node.bytes()
        {
            if result.len() >= limits.max_colors {
                return Err(EditorError::Capacity);
            }
            result.push(ColorInformation { bytes, color });
        }
        pending.extend(node.children.iter().rev().copied());
    }
    Ok(result)
}
