use taide_native_editor::color::DocumentColor;
use taide_native_editor::css_colors::{self, Limits};
use taide_native_editor::css_parser;
use taide_native_editor::css_scanner::Dialect;
use taide_native_editor::document::EditorError;

include!("fixtures/css-colors-oracle.rs");

const LIMITS: Limits = Limits {
    parser: css_parser::Limits {
        max_bytes: 1 << 20,
        max_scans: 1 << 20,
        max_nodes: 1 << 20,
        max_depth: 128,
    },
    max_colors: 1 << 20,
};

fn number(value: f64) -> String {
    if value == value.trunc() && value.abs() < 1e21 {
        return format!("{}", value as i64);
    }
    if value != 0.0 && value.abs() < 1e-6 {
        let scientific = format!("{value:e}");
        let (mantissa, exponent) = scientific.split_once('e').unwrap();
        return format!("{mantissa}e{exponent}");
    }
    value.to_string()
}

fn channels(color: DocumentColor) -> String {
    [color.red, color.green, color.blue, color.alpha]
        .map(number)
        .join(",")
}

#[test]
fn css_색_목록과_색_표현은_원본_language_service의_결과와_같다() {
    for (dialect, input, expected) in COLOR_CASES {
        let actual = css_colors::document_colors(input, *dialect, LIMITS)
            .unwrap()
            .into_iter()
            .map(|information| {
                format!(
                    "{}..{}|{}|{}",
                    information.bytes.start,
                    information.bytes.end,
                    channels(information.color),
                    css_colors::color_presentations(information.color).join(";")
                )
            })
            .collect::<Vec<_>>()
            .join("\n");
        assert_eq!(actual, *expected, "{dialect:?} {input:?}");
    }
    for ([red, green, blue, alpha], expected) in PRESENTATION_CASES {
        let color = DocumentColor {
            red: *red,
            green: *green,
            blue: *blue,
            alpha: *alpha,
        };
        assert_eq!(
            css_colors::color_presentations(color).join(";"),
            *expected,
            "{color:?}"
        );
    }
}

#[test]
fn css_색_목록은_색_상한과_파서_상한을_넘으면_capacity로_거절한다() {
    let input = "a { color: red; background: #fff; border-color: rgb(1, 2, 3) }";
    let limited = Limits {
        max_colors: 2,
        ..LIMITS
    };
    assert_eq!(
        css_colors::document_colors(input, Dialect::Css, limited).err(),
        Some(EditorError::Capacity)
    );
    assert_eq!(
        css_colors::document_colors(input, Dialect::Css, LIMITS)
            .unwrap()
            .len(),
        3
    );
    let parser = Limits {
        parser: css_parser::Limits {
            max_bytes: input.len() - 1,
            ..LIMITS.parser
        },
        ..LIMITS
    };
    assert_eq!(
        css_colors::document_colors(input, Dialect::Css, parser).err(),
        Some(EditorError::Capacity)
    );
}
