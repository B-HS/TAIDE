use taide_native_editor::css_data;
use taide_native_editor::css_parser;
use taide_native_editor::css_scanner::Dialect;
use taide_native_editor::css_validation::{self, Limits};
use taide_native_editor::diagnostics::Severity;
use taide_native_editor::document::EditorError;

include!("fixtures/css-validation-oracle.rs");

const LIMITS: Limits = Limits {
    parser: css_parser::Limits {
        max_bytes: 1 << 20,
        max_scans: 1 << 20,
        max_nodes: 1 << 20,
        max_depth: 128,
    },
    max_diagnostics: 1 << 20,
};

fn describe(input: &str, dialect: Dialect) -> String {
    let source = match dialect {
        Dialect::Css => "css",
        Dialect::Scss => "scss",
    };
    css_validation::diagnostics(input, dialect, source, LIMITS)
        .unwrap()
        .iter()
        .map(|marker| {
            let message = &marker.message;
            assert_eq!(message.source.as_deref(), Some(source));
            let severity = match message.severity {
                Severity::Error => "E",
                Severity::Warning => "W",
                other => panic!("unexpected severity {other:?}"),
            };
            format!(
                "{}|{severity}|{}..{}|{}",
                message.code.as_deref().unwrap_or_default(),
                marker.bytes.start,
                marker.bytes.end,
                message.text
            )
        })
        .collect::<Vec<_>>()
        .join("\n")
}

#[test]
fn css_검증은_원본_language_service의_파서오류와_monaco_기본_lint_진단과_같다() {
    for (dialect, input, expected) in VALIDATION_CASES {
        assert_eq!(
            describe(input, *dialect),
            *expected,
            "{dialect:?} {input:?}"
        );
    }
}

#[test]
fn css_자료표는_이진_탐색을_위해_이름순으로_정렬되어_있다() {
    assert!(
        css_data::PROPERTIES
            .windows(2)
            .all(|pair| pair[0].0 < pair[1].0)
    );
    assert!(
        css_data::AT_DIRECTIVES
            .windows(2)
            .all(|pair| pair[0] < pair[1])
    );
}

#[test]
fn css_검증은_진단_상한과_파서_상한을_넘으면_capacity로_거절한다() {
    let input = "a { } b { } c { }";
    let limited = Limits {
        max_diagnostics: 2,
        ..LIMITS
    };
    assert_eq!(
        css_validation::diagnostics(input, Dialect::Css, "css", limited).err(),
        Some(EditorError::Capacity)
    );
    let parser = Limits {
        parser: css_parser::Limits {
            max_bytes: input.len() - 1,
            ..LIMITS.parser
        },
        ..LIMITS
    };
    assert_eq!(
        css_validation::diagnostics(input, Dialect::Css, "css", parser).err(),
        Some(EditorError::Capacity)
    );
}
