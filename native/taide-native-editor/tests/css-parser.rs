use taide_native_editor::css_colors;
use taide_native_editor::css_completion;
use taide_native_editor::css_hover;
use taide_native_editor::css_navigation;
use taide_native_editor::css_nodes::{Class, Field, Stylesheet};
use taide_native_editor::css_parser::{self, Limits};
use taide_native_editor::css_scanner::Dialect;
use taide_native_editor::css_selection;
use taide_native_editor::css_symbols;
use taide_native_editor::css_validation;
use taide_native_editor::document::EditorError;

include!("fixtures/css-parser-oracle.rs");
include!("fixtures/css-services-oracle.rs");

const LIMITS: Limits = Limits {
    max_bytes: 1 << 20,
    max_scans: 1 << 20,
    max_nodes: 1 << 20,
    max_depth: 128,
};
const DEEP_NESTING: usize = 512;
const BLOCKING_STACK_BYTES: usize = 2 * 1024 * 1024;
const SAMPLED_POSITIONS: usize = 64;
const MAX_COMPLETION_ITEMS: usize = 16 * 1024;
type DeepInput = fn(usize) -> String;
const DEEP_CONSTRUCTS: [(Dialect, &str, DeepInput); 10] = [
    (Dialect::Scss, "nested rules", |n| {
        format!("{}{}", "a{".repeat(n), "}".repeat(n))
    }),
    (Dialect::Css, "function", |n| {
        format!("a{{b:{}1{}}}", "f(".repeat(n), ")".repeat(n))
    }),
    (Dialect::Scss, "parenthesized term", |n| {
        format!("a{{b:{}1{}}}", "(".repeat(n), ")".repeat(n))
    }),
    (Dialect::Scss, "map", |n| {
        format!("$m:{}1{};", "(a:".repeat(n), ")".repeat(n))
    }),
    (Dialect::Scss, "else if", |n| {
        format!("@if $a {{}}{}", " @else if $a {}".repeat(n))
    }),
    (Dialect::Scss, "interpolation", |n| {
        format!("a{{b:{}c{}}}", "#{".repeat(n), "}".repeat(n))
    }),
    (Dialect::Css, "media condition", |n| {
        format!("@media {}a{} {{}}", "(".repeat(n), ")".repeat(n))
    }),
    (Dialect::Css, "supports condition", |n| {
        format!("@supports {}a:b{} {{}}", "(".repeat(n), ")".repeat(n))
    }),
    (Dialect::Css, "container query", |n| {
        format!("@container {}a{} {{}}", "(".repeat(n), ")".repeat(n))
    }),
    (Dialect::Css, "negation selector", |n| {
        format!("a{}b{}{{}}", ":not(".repeat(n), ")".repeat(n))
    }),
];

fn exercise_services(input: &str, dialect: Dialect, name: &str) {
    let language = match dialect {
        Dialect::Css => "css",
        Dialect::Scss => "scss",
    };
    assert!(
        css_symbols::document_symbols(
            input,
            dialect,
            css_symbols::Limits {
                parser: LIMITS,
                max_symbols: LIMITS.max_nodes,
                max_text_bytes: LIMITS.max_bytes,
            },
        )
        .is_ok(),
        "{name}"
    );
    let positions = (0..=input.len()).collect::<Vec<_>>();
    assert!(
        css_selection::selection_ranges(
            input,
            dialect,
            &positions,
            css_selection::Limits {
                parser: LIMITS,
                max_positions: positions.len(),
                max_ranges: LIMITS.max_nodes,
            },
        )
        .is_ok(),
        "{name}"
    );
    assert!(
        css_validation::diagnostics(
            input,
            dialect,
            language,
            css_validation::Limits {
                parser: LIMITS,
                max_diagnostics: LIMITS.max_nodes,
            },
        )
        .is_ok(),
        "{name}"
    );
    assert!(
        css_colors::document_colors(
            input,
            dialect,
            css_colors::Limits {
                parser: LIMITS,
                max_colors: LIMITS.max_nodes,
            },
        )
        .is_ok(),
        "{name}"
    );
    let navigation = css_navigation::Navigation::new(
        input,
        dialect,
        css_navigation::Limits {
            parser: LIMITS,
            max_results: LIMITS.max_nodes,
        },
    )
    .unwrap();
    let step = (input.len() / SAMPLED_POSITIONS).max(1);
    for offset in (0..=input.len()).step_by(step) {
        assert!(navigation.highlights(offset).is_ok(), "{name} {offset}");
        assert!(navigation.definition(offset).is_ok(), "{name} {offset}");
        assert_ne!(
            css_completion::complete(
                input,
                dialect,
                offset,
                css_completion::Limits {
                    parser: LIMITS,
                    max_items: MAX_COMPLETION_ITEMS,
                },
            )
            .err(),
            Some(EditorError::Capacity),
            "{name} {offset}"
        );
        assert_ne!(
            css_hover::hover(input, dialect, offset, css_hover::Limits { parser: LIMITS }).err(),
            Some(EditorError::Capacity),
            "{name} {offset}"
        );
    }
}

fn field_name(field: Field) -> &'static str {
    match field {
        Field::Arguments => "arguments",
        Field::Content => "content",
        Field::Declarations => "declarations",
        Field::DefaultValue => "defaultValue",
        Field::ElseClause => "elseClause",
        Field::Expression => "expression",
        Field::Identifier => "identifier",
        Field::Key => "key",
        Field::Keyword => "keyword",
        Field::Left => "left",
        Field::Name => "name",
        Field::Names => "names",
        Field::NamespacePrefix => "namespacePrefix",
        Field::NestedProperties => "nestedProperties",
        Field::Operator => "operator",
        Field::Parameters => "parameters",
        Field::Property => "property",
        Field::PropertySet => "propertySet",
        Field::Right => "right",
        Field::Selectors => "selectors",
        Field::Value => "value",
        Field::Variable => "variable",
        Field::Variables => "variables",
    }
}

fn serialize(stylesheet: &Stylesheet) -> String {
    let mut order = vec![None; stylesheet.nodes.len()];
    let mut preorder = Vec::new();
    let mut pending = vec![(stylesheet.root, 0usize)];
    while let Some((node, depth)) = pending.pop() {
        order[node] = Some(preorder.len());
        preorder.push((node, depth));
        pending.extend(
            stylesheet.nodes[node]
                .children
                .iter()
                .rev()
                .map(|child| (*child, depth + 1)),
        );
    }
    preorder
        .iter()
        .map(|&(index, depth)| {
            let node = &stylesheet.nodes[index];
            let class = match node.class {
                Class::Plain => "",
                Class::Nodelist => "[L]",
                Class::Medialist => "[M]",
            };
            let custom = if node.is_custom_property { "*" } else { "" };
            let mut fields = node
                .fields
                .iter()
                .map(|(field, target)| {
                    let target = order[*target].map_or_else(|| "?".to_owned(), |at| at.to_string());
                    format!("{}>{target}", field_name(*field))
                })
                .collect::<Vec<_>>();
            fields.sort();
            let fields = if fields.is_empty() {
                String::new()
            } else {
                format!("{{{}}}", fields.join(","))
            };
            let issues = node
                .issues
                .iter()
                .map(|issue| {
                    format!(
                        "!{}@{}+{}",
                        issue.error.describe().0,
                        issue.bytes.start,
                        issue.bytes.end - issue.bytes.start
                    )
                })
                .collect::<String>();
            format!(
                "{depth}:{:?}{class}{custom}@{}+{}{fields}{issues}",
                node.kind, node.offset, node.length
            )
        })
        .collect::<Vec<_>>()
        .join("\n")
}

#[test]
fn css와_scss_파서는_원본_parsestylesheet의_노드_종류_위치_필드_오류를_재현한다() {
    for (dialect, input, expected) in CASES {
        let stylesheet = css_parser::parse(input, *dialect, LIMITS).unwrap();
        assert_eq!(serialize(&stylesheet), *expected, "{dialect:?} {input:?}");
    }
}

#[test]
fn css_문서_심볼과_선택_확장은_원본_language_service의_평면_심볼과_모든_위치의_범위_사슬과_같다() {
    for (dialect, input, symbols, selections) in SERVICE_CASES {
        let actual = css_symbols::document_symbols(
            input,
            *dialect,
            css_symbols::Limits {
                parser: LIMITS,
                max_symbols: LIMITS.max_nodes,
                max_text_bytes: LIMITS.max_bytes,
            },
        )
        .unwrap()
        .into_iter()
        .map(|symbol| {
            format!(
                "{}\t{:?}\t{}..{}",
                symbol.name, symbol.kind, symbol.bytes.start, symbol.bytes.end
            )
        })
        .collect::<Vec<_>>()
        .join("\n");
        assert_eq!(actual, *symbols, "{dialect:?} {input:?}");
        let positions = (0..=input.len())
            .filter(|byte| input.is_char_boundary(*byte))
            .collect::<Vec<_>>();
        let actual = css_selection::selection_ranges(
            input,
            *dialect,
            &positions,
            css_selection::Limits {
                parser: LIMITS,
                max_positions: positions.len(),
                max_ranges: LIMITS.max_nodes,
            },
        )
        .unwrap()
        .into_iter()
        .zip(&positions)
        .map(|(ranges, position)| {
            let ranges = ranges
                .iter()
                .map(|range| format!("{}..{}", range.start, range.end))
                .collect::<Vec<_>>()
                .join(";");
            format!("{position}:{ranges}")
        })
        .collect::<Vec<_>>()
        .join("\n");
        assert_eq!(actual, *selections, "{dialect:?} {input:?}");
    }
}

#[test]
fn css_파서는_중첩_깊이와_작업량과_노드와_입력_상한을_넘으면_capacity로_거절한다() {
    let nested = format!("{}{}", "a{".repeat(DEEP_NESTING), "}".repeat(DEEP_NESTING));
    assert_eq!(
        css_parser::parse(&nested, Dialect::Css, LIMITS),
        Err(EditorError::Capacity)
    );
    let chained = format!("a{{b:{}1}}", "1+".repeat(DEEP_NESTING));
    assert_eq!(
        css_parser::parse(&chained, Dialect::Scss, LIMITS),
        Err(EditorError::Capacity)
    );
    let source = "a { b: c; d: e }";
    assert!(css_parser::parse(source, Dialect::Css, LIMITS).is_ok());
    for limits in [
        Limits {
            max_scans: 4,
            ..LIMITS
        },
        Limits {
            max_nodes: 4,
            ..LIMITS
        },
        Limits {
            max_bytes: source.len() - 1,
            ..LIMITS
        },
    ] {
        assert_eq!(
            css_parser::parse(source, Dialect::Css, limits),
            Err(EditorError::Capacity)
        );
    }
}

#[test]
fn css_파서와_서비스는_재귀_구성별_깊이_상한_입력을_blocking_스레드_스택에서_넘침없이_처리한다() {
    std::thread::Builder::new()
        .stack_size(BLOCKING_STACK_BYTES)
        .spawn(|| {
            for (dialect, name, build) in DEEP_CONSTRUCTS {
                assert_eq!(
                    css_parser::parse(&build(DEEP_NESTING), dialect, LIMITS).err(),
                    Some(EditorError::Capacity),
                    "{name}"
                );
                let deepest = (1..DEEP_NESTING)
                    .take_while(|nesting| {
                        css_parser::parse(&build(*nesting), dialect, LIMITS).is_ok()
                    })
                    .last()
                    .expect(name);
                exercise_services(&build(deepest), dialect, name);
            }
        })
        .unwrap()
        .join()
        .unwrap();
}
