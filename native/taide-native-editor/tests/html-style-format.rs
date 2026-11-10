use taide_native_editor::html_format;
use taide_native_editor::indent::IndentOptions;

include!("fixtures/html-style-format-oracle.rs");

const LIMITS: html_format::Limits = html_format::Limits {
    max_bytes: 1 << 20,
    max_output_bytes: 1 << 20,
    max_indent_width: 1024,
    max_tokens: 1 << 20,
    max_depth: 1024,
};
const WRAP_LINE_LENGTH: usize = 120;

#[test]
fn html_style_안의_css는_원본처럼_120열을_넘는_선언도_감싸지_않는다() {
    for (input, tab_size, insert_spaces, expected) in STYLE_FORMAT_CASES {
        let edits = html_format::format(
            input,
            None,
            html_format::Options {
                indentation: IndentOptions {
                    tab_size: *tab_size,
                    insert_spaces: *insert_spaces,
                },
            },
            LIMITS,
        )
        .unwrap();
        let mut output = (*input).to_owned();
        for edit in edits.into_iter().rev() {
            output.replace_range(edit.bytes, &edit.text);
        }
        assert_eq!(output, *expected, "{input:?} {tab_size} {insert_spaces}");
        assert!(
            output
                .lines()
                .any(|line| line.chars().count() > WRAP_LINE_LENGTH)
        );
    }
}
