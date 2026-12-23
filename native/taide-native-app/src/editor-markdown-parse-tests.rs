use super::*;
use taide_native_editor::documentation::{Block, Inline};

#[test]
fn 인접한_code_요소와_요소_안의_스타일_경계는_보존된다() {
    let document = parse("<p><code>first</code><code>second</code><code><strong>bold</strong> plain <a href='https://example.com'>linked</a></code></p>", None).unwrap();
    let Block::Paragraph(values) = &document.blocks[0] else {
        panic!("expected paragraph")
    };
    assert_eq!(values.len(), 5);
    assert!(matches!(&values[0], Inline::Text(span) if span.text == "first" && span.style.code));
    assert!(matches!(&values[1], Inline::Text(span) if span.text == "second" && span.style.code));
    let elements = values
        .iter()
        .map(|value| match value {
            Inline::Text(span) => span.code_element.unwrap(),
            _ => panic!("expected span"),
        })
        .collect::<Vec<_>>();
    assert_ne!(elements[0], elements[1]);
    assert_ne!(elements[1], elements[2]);
    assert_eq!(elements[2..], [elements[2], elements[2], elements[2]]);
    assert_eq!(document, parse("<p><code>first</code><code>second</code><code><strong>bold</strong> plain <a href='https://example.com'>linked</a></code></p>", None).unwrap());
}

#[test]
fn kbd와_samp는_monospace지만_code_요소_박스가_아니다() {
    let document = parse(
        "<p><kbd>Ctrl</kbd> <samp>out</samp> <code>value</code> <code><kbd>inner</kbd></code></p>",
        None,
    )
    .unwrap();
    let Block::Paragraph(values) = &document.blocks[0] else {
        panic!("expected paragraph")
    };
    let span = |text: &str| {
        values
            .iter()
            .find_map(|value| match value {
                Inline::Text(span) if span.text == text => Some(span),
                _ => None,
            })
            .unwrap_or_else(|| panic!("{text}"))
    };
    for text in ["Ctrl", "out"] {
        assert!(span(text).style.code, "{text}");
        assert_eq!(span(text).code_element, None, "{text}");
    }
    assert!(span("value").code_element.is_some());
    assert!(span("inner").code_element.is_some());
    assert_ne!(span("value").code_element, span("inner").code_element);
}

#[test]
fn 앵커는_id를_name보다_먼저_찾고_최상위_블록_위치와_숨김_제외를_보존한다() {
    const BLOCK_COUNT: usize = 6;
    let (document, anchors) = parse_with_anchors(
        "<p><a href='#second'>jump</a> <span id='first-inline'>inline</span></p><div id='wrapper'><h2 id='second'>Second</h2><p id='second'>duplicate</p></div><ul><li><a name='named'>named</a></li></ul><p hidden id='hidden'>hidden</p><script id='script'></script><a name='second'>name</a>\n\ntail <a name='tail' id='tail-id'></a>",
        Some(Path::new("/workspace/doc.md")),
    )
    .unwrap();
    assert_eq!(document.blocks.len(), BLOCK_COUNT);
    for (fragment, block) in [
        ("first-inline", Some(0)),
        ("wrapper", Some(1)),
        ("second", Some(1)),
        ("named", Some(3)),
        ("hidden", None),
        ("script", None),
        ("tail", Some(5)),
        ("tail-id", Some(5)),
        ("missing", None),
    ] {
        assert_eq!(anchors.find(fragment), block, "{fragment}");
    }
    assert!(matches!(
        &document.blocks[1],
        Block::Heading { level: 2, .. }
    ));
    assert!(matches!(&document.blocks[4], Block::Inline(_)));
    let Block::Paragraph(values) = &document.blocks[0] else {
        panic!("expected paragraph")
    };
    assert!(
        matches!(&values[0], Inline::Text(span) if span.link.as_ref().is_some_and(|link| link.target == "file:///workspace/doc.md#second"))
    );
    let (untitled, _) = parse_with_anchors("[jump](#second)", None).unwrap();
    let Block::Paragraph(values) = &untitled.blocks[0] else {
        panic!("expected paragraph")
    };
    assert!(
        matches!(&values[0], Inline::Text(span) if span.link.as_ref().is_some_and(|link| link.target == "#second"))
    );
}

#[test]
fn 정렬을_적지_않은_표는_원본_marked처럼_align이_없어_머리글만_가운데로_온다() {
    use taide_native_editor::documentation::Alignment;
    let document = parse(
        "| a | b | c | d |\n| --- | :-- | --: | :-: |\n| 1 | 2 | 3 | 4 |",
        None,
    )
    .unwrap();
    let Block::Table {
        layout: Some(layout),
        ..
    } = &document.blocks[0]
    else {
        panic!("expected table")
    };
    let alignments = layout
        .cells
        .iter()
        .map(|row| row.iter().map(|cell| cell.alignment).collect::<Vec<_>>())
        .collect::<Vec<_>>();
    let explicit = [Alignment::Left, Alignment::Right, Alignment::Center];
    assert_eq!(
        alignments,
        [Alignment::Center, Alignment::Default]
            .map(|unset| [&[unset], explicit.as_slice()].concat())
    );
}

#[test]
fn 표_제목의_flow_구조와_셀없는_표의_이미지_링크를_보존한다() {
    let document = parse(
        "<table><caption><p>first</p><p>https://example.com/caption</p><ol start='-1'><li>item</li></ol><pre><code>first code\nsecond code</code></pre><blockquote><p><img src='./caption.png'><a href='./next.md'>next</a></p></blockquote></caption></table>",
        Some(std::path::Path::new("/workspace/readme.md")),
    ).unwrap();
    let Block::Table {
        rows,
        layout: Some(layout),
        ..
    } = &document.blocks[0]
    else {
        panic!("expected table")
    };
    assert!(rows.is_empty());
    assert_eq!(layout.column_count, 0);
    assert_eq!(layout.row_count, 0);
    assert!(layout.caption.is_empty());
    let blocks = layout.caption_blocks.as_ref().unwrap();
    assert_eq!(blocks.len(), 5);
    assert!(
        matches!(&blocks[0], Block::Paragraph(values) if matches!(&values[0], Inline::Text(span) if span.text == "first"))
    );
    assert!(
        matches!(&blocks[1], Block::Paragraph(values) if matches!(&values[0], Inline::Text(span) if span.link.as_ref().is_some_and(|link| link.target == "https://example.com/caption")))
    );
    assert!(matches!(
        &blocks[2],
        Block::List {
            start: Some(-1),
            ..
        }
    ));
    assert!(matches!(&blocks[3], Block::Code { text, .. } if text == "first code\nsecond code"));
    let Block::Quote(quote) = &blocks[4] else {
        panic!("expected quote")
    };
    let Block::Paragraph(values) = &quote[0] else {
        panic!("expected paragraph")
    };
    assert!(
        matches!(&values[0], Inline::Image { source, .. } if source == "file:///workspace/caption.png")
    );
    assert!(
        matches!(&values[1], Inline::Text(span) if span.link.as_ref().is_some_and(|link| link.target == "file:///workspace/next.md"))
    );
    let document = parse(
        "<table><caption hidden><p>hidden</p></caption><tr><td>body</td></tr></table>",
        None,
    )
    .unwrap();
    let Block::Table {
        layout: Some(layout),
        ..
    } = &document.blocks[0]
    else {
        panic!("expected table")
    };
    assert!(layout.caption.is_empty());
    assert!(layout.caption_blocks.is_none());
}

#[test]
fn html의_암시_인라인은_명시_문단으로_바뀌지_않는다() {
    let document = parse(
        "<ul><li>plain item</li><li><p>explicit paragraph</p></li></ul><div>plain container</div>",
        None,
    )
    .unwrap();
    let Block::List { items, .. } = &document.blocks[0] else {
        panic!("expected list")
    };
    assert!(
        matches!(&items[0].blocks[0], Block::Inline(_)),
        "implicit list text became a paragraph"
    );
    assert!(matches!(&items[1].blocks[0], Block::Paragraph(_)));
    assert!(matches!(&document.blocks[1], Block::Inline(_)));
    let document = parse("<div>&nbsp;</div><div> \n </div>", None).unwrap();
    assert_eq!(document.blocks.len(), 1);
    assert!(
        matches!(&document.blocks[0], Block::Inline(values) if matches!(&values[0], Inline::Text(span) if span.text == "\u{a0}"))
    );
}

#[test]
fn 표_셀의_flow_구조는_문단_코드_목록_중첩_표와_상대_이미지를_보존한다() {
    let document = parse("<table><tr><th><p>first</p><p>second</p><h3>heading</h3><ol start='-1'><li>item</li></ol><pre><code class='language-rust'>let cell = 1;\nnext line</code></pre><blockquote><p><a href='https://example.com'>linked</a><img src='./nested.png'></p></blockquote><table><tr><td><p>https://example.com/nested</p></td></tr></table></th><td>plain <em>inline</em></td></tr></table>", Some(std::path::Path::new("/workspace/cell.md"))).unwrap();
    let Block::Table {
        rows,
        layout: Some(layout),
        ..
    } = &document.blocks[0]
    else {
        panic!("expected table")
    };
    assert!(rows[0][0].is_empty());
    assert!(layout.cells[0][1].blocks.is_none());
    assert!(
        matches!(&rows[0][1][1], Inline::Text(span) if span.text == "inline" && span.style.italic)
    );
    let blocks = layout.cells[0][0].blocks.as_ref().unwrap();
    assert!(
        matches!(&blocks[0], Block::Paragraph(values) if matches!(&values[0], Inline::Text(span) if span.text == "first" && span.style.bold))
    );
    assert!(
        matches!(&blocks[1], Block::Paragraph(values) if matches!(&values[0], Inline::Text(span) if span.text == "second" && span.style.bold))
    );
    assert!(matches!(&blocks[2], Block::Heading { level: 3, .. }));
    assert!(matches!(
        &blocks[3],
        Block::List {
            start: Some(-1),
            style,
            ..
        } if style.bold
    ));
    let Block::Code { style, .. } = &blocks[4] else {
        panic!("expected code")
    };
    assert!(style.bold);
    assert!(
        matches!(&blocks[4], Block::Code { language, text, style } if language == "rust" && text == "let cell = 1;\nnext line" && style.bold)
    );
    let Block::Quote(quote) = &blocks[5] else {
        panic!("expected quote")
    };
    let Block::Paragraph(values) = &quote[0] else {
        panic!("expected paragraph")
    };
    assert!(
        matches!(&values[0], Inline::Text(span) if span.link.as_ref().is_some_and(|link| link.target == "https://example.com/"))
    );
    assert!(
        matches!(&values[1], Inline::Image { source, .. } if source == "file:///workspace/nested.png")
    );
    let Block::Table {
        layout: Some(nested),
        ..
    } = &blocks[6]
    else {
        panic!("expected nested table")
    };
    let Block::Paragraph(values) = &nested.cells[0][0].blocks.as_ref().unwrap()[0] else {
        panic!("expected nested paragraph")
    };
    assert!(
        matches!(&values[0], Inline::Text(span) if span.link.as_ref().is_some_and(|link| link.target == "https://example.com/nested"))
    );
}

#[test]
fn html_목록은_원본_parent_css와_개별_type_정화_우선순위를_보존한다() {
    for tag in ["ol", "ul"] {
        for (kind, expected) in [
            ("a", Some("aa.")),
            ("A", Some("AA.")),
            ("i", Some("xxvii.")),
            ("I", Some("XXVII.")),
            ("1", Some("27.")),
            ("disc", Some("\u{2022}")),
            ("CiRcLe", Some("\u{25e6}")),
            ("SQUARE", Some("\u{25aa}")),
            ("NONE", None),
            (" a ", Some("aa.")),
            ("\u{feff}\u{a0}a\u{feff}", Some("aa.")),
        ] {
            let document = parse(
                &format!("<{tag} type='A'><li type='{kind}' value='27'>item</li></{tag}>"),
                None,
            )
            .unwrap();
            let Block::List { start, items, .. } = &document.blocks[0] else {
                panic!("expected list")
            };
            assert_eq!(items[0].marker(*start, 0).as_deref(), expected);
        }
        for kind in ["invalid", "aA", "", "\u{85}a\u{85}"] {
            let document = parse(
                &format!("<{tag} type='A'><li type='{kind}'>item</li></{tag}>"),
                None,
            )
            .unwrap();
            let Block::List { start, items, .. } = &document.blocks[0] else {
                panic!("expected list")
            };
            let expected = if tag == "ol" { "1." } else { "\u{2022}" };
            assert_eq!(items[0].marker(*start, 0).as_deref(), Some(expected));
        }
    }
    let document = parse("<ul><li value='27'>plain<li type='A'>alpha<li type='I' value='4'>roman<li type='none'>none<li type='a'>last</ul><ol reversed type='A'><li type='A'>first<li type='none'>hidden marker<li type='a'>last</ol>", None).unwrap();
    for (block, expected) in document.blocks.iter().zip([
        vec![Some("\u{2022}"), Some("AB."), Some("IV."), None, Some("f.")],
        vec![Some("C."), None, Some("a.")],
    ]) {
        let Block::List { start, items, .. } = block else {
            panic!("expected list")
        };
        assert_eq!(
            items
                .iter()
                .enumerate()
                .map(|(index, item)| item.marker(*start, index))
                .collect::<Vec<_>>(),
            expected
                .into_iter()
                .map(|value| value.map(str::to_owned))
                .collect::<Vec<_>>()
        );
    }
}

#[test]
fn html_표는_제목_머리_본문_꼬리와_행_그룹_병합을_보존한다() {
    const ROW_COUNT: usize = 4;
    const COLUMN_COUNT: usize = 2;
    const BODY_SECOND: usize = 2;
    const FOOT_ROW: usize = 3;
    let document = parse("<table><caption><strong>caption</strong> <a href='../next.md'>next</a></caption><tfoot><tr><td>footer</td></tr></tfoot><tbody><tr><td rowspan='0'>span</td><td>body first</td></tr><tr><td>body second</td></tr></tbody><thead><tr><th colspan='2'>head</th></tr></thead></table>", Some(Path::new("/synthetic/docs/readme.md"))).unwrap();
    let Block::Table {
        rows,
        layout: Some(layout),
        ..
    } = &document.blocks[0]
    else {
        panic!("expected table")
    };
    assert_eq!(
        (layout.row_count, layout.column_count),
        (ROW_COUNT, COLUMN_COUNT)
    );
    assert_eq!(layout.cells[0][0].column_span, COLUMN_COUNT);
    assert_eq!(layout.cells[1][0].row_span, COLUMN_COUNT);
    assert_eq!(layout.cells[BODY_SECOND][0].column, 1);
    assert_eq!(layout.cells[FOOT_ROW][0].column, 0);
    for (row, expected) in [
        (0, "head"),
        (1, "span"),
        (BODY_SECOND, "body second"),
        (FOOT_ROW, "footer"),
    ] {
        assert!(matches!(&rows[row][0][0], Inline::Text(span) if span.text == expected));
    }
    assert!(layout.caption.iter().any(
        |inline| matches!(inline, Inline::Text(span) if span.style.bold && span.text == "caption")
    ));
    assert!(layout.caption.iter().any(|inline| matches!(inline, Inline::Text(span) if span.link.as_ref().is_some_and(|link| link.target == "file:///synthetic/next.md"))));
}

#[test]
fn gfm과_html_표의_th는_머리_셀이고_td는_데이터_셀이다() {
    let headers = |source: &str| {
        let document = parse(source, None).unwrap();
        let Block::Table {
            layout: Some(layout),
            ..
        } = &document.blocks[0]
        else {
            panic!("expected table")
        };
        layout
            .cells
            .iter()
            .map(|row| row.iter().map(|cell| cell.header).collect::<Vec<_>>())
            .collect::<Vec<_>>()
    };
    assert_eq!(
        headers("| left | right |\n| --- | --- |\n| cell | value |\n"),
        vec![vec![true, true], vec![false, false]]
    );
    assert_eq!(
        headers("<table><tr><td>data</td><th>head</th></tr><tr><th>row head</th></tr></table>"),
        vec![vec![false, true], vec![true]]
    );
}

#[test]
fn html_병합_속성은_0_무효값_상한과_암시된_행을_처리한다() {
    const COLUMN_MAX: usize = 1000;
    const ROW_MAX: usize = 65534;
    for (value, expected) in [
        ("0", 1),
        ("bad", 1),
        ("-2", 1),
        (" \t+2tail", 2),
        ("999999999999999999999999999", COLUMN_MAX),
    ] {
        let document = parse(
            &format!("<table><tr><td colspan='{value}'>cell</td></tr></table>"),
            None,
        )
        .unwrap();
        assert!(
            matches!(&document.blocks[0], Block::Table { layout: Some(layout), .. } if layout.cells[0][0].column_span == expected && layout.column_count == expected)
        );
    }
    let document = parse("<table><tbody><tr><td rowspan='999999999999999999999'>cell</td></tr></tbody><tbody><tr><td>next group</td></tr></tbody></table>", None).unwrap();
    let Block::Table {
        rows,
        layout: Some(layout),
        ..
    } = &document.blocks[0]
    else {
        panic!("expected table")
    };
    assert_eq!(layout.cells[0][0].row_span, ROW_MAX);
    assert_eq!(layout.row_count, ROW_MAX + 1);
    assert!(matches!(&rows[ROW_MAX][0][0], Inline::Text(span) if span.text == "next group"));
    assert_eq!(layout.cells[ROW_MAX][0].column, 0);
}

#[test]
fn html_열_병합은_실제_열_수를_보존한다() {
    const COLUMN_COUNT: usize = 3;
    let document = parse("<table><tr><td colspan='2'>wide</td><td rowspan='2'>tall</td></tr><tr><td>a</td><td>b</td></tr></table>", None).unwrap();
    assert!(
        matches!(&document.blocks[0], Block::Table { columns, .. } if columns.len() == COLUMN_COUNT)
    );
}

#[test]
fn html_목록의_역순과_항목_value는_후속_번호와_중첩_범위를_보존한다() {
    for (attributes, items, expected) in [
        (
            "reversed",
            "<li>first<li value='-4'>second<li>third",
            vec![3, -4, -5],
        ),
        (
            "reversed='false' start='+7tail'",
            "<li>first<li value='0'>second<li>third",
            vec![7, 0, -1],
        ),
        (
            "start='-2'",
            "<li>first<li value=' +7suffix'>second<li value='bad'>third",
            vec![-2, 7, 8],
        ),
        (
            "reversed start='bad'",
            "<li>first<li hidden>hidden<li>third",
            vec![2, 1],
        ),
    ] {
        let document = parse(&format!("<ol {attributes}>{items}</ol>"), None).unwrap();
        let Block::List { items, .. } = &document.blocks[0] else {
            panic!("expected list")
        };
        assert_eq!(
            items
                .iter()
                .map(|item| item.ordinal.unwrap())
                .collect::<Vec<_>>(),
            expected
        );
    }
    let document = parse("<ol reversed><li>outer<ol start='6'><li>nested<li value='-1'>reset</ol><li>last</ol><ul reversed><li value='7'>unordered</ul>", None).unwrap();
    let Block::List { items, .. } = &document.blocks[0] else {
        panic!("expected outer list")
    };
    assert_eq!(
        items
            .iter()
            .map(|item| item.ordinal.unwrap())
            .collect::<Vec<_>>(),
        vec![2, 1]
    );
    assert!(
        matches!(&items[0].blocks[1], Block::List { start: Some(6), items, .. } if items.iter().map(|item| item.ordinal.unwrap()).collect::<Vec<_>>() == vec![6, -1])
    );
    assert!(
        matches!(&document.blocks[1], Block::List { start: None, items, .. } if items[0].ordinal.is_none())
    );
}

#[test]
fn html_역순_목록은_항목_수에서_시작한다() {
    let document = parse(
        "<ol reversed><li>first</li><li>second</li><li>third</li></ol>",
        None,
    )
    .unwrap();
    assert!(matches!(
        &document.blocks[0],
        Block::List { start: Some(3), .. }
    ));
}

#[test]
fn html_순서_목록은_음수와_0의_시작_값을_보존한다() {
    for start in ["-3", "0", "7"] {
        let document = parse(
            &format!("<ol start='{start}'><li>first</li><li>second</li></ol>"),
            None,
        )
        .unwrap();
        assert!(
            matches!(&document.blocks[0], Block::List { start: Some(number), items, .. } if number.to_string() == start && items.len() > 1)
        );
    }
    for (value, expected) in [(" \t-3tail", -3), ("+7suffix", 7), ("bad", 1), ("-", 1)] {
        let document = parse(&format!("<ol start='{value}'><li>first</li></ol>"), None).unwrap();
        assert!(
            matches!(&document.blocks[0], Block::List { start: Some(number), .. } if *number == expected)
        );
    }
}

#[test]
fn gfm과_html의_인용_목록_체크박스_표와_코드는_내용과_정렬을_보존한다() {
    let document = parse(
        "> quote\n\n3. first\n   - [x] checked\n\n| left | right |\n| :--- | ---: |\n| cell | value |\n\n```rust\n<&>  code\n```\n\n<table><tr><td>plain</td><th>bold</th></tr></table>\n",
        None,
    ).unwrap();
    assert!(
        matches!(&document.blocks[0], Block::Quote(contents) if matches!(&contents[0], Block::Paragraph(_)))
    );
    assert!(
        matches!(&document.blocks[1], Block::List { start: Some(3), items, .. } if matches!(&items[0].blocks[1], Block::List { items, .. } if items[0].checked == Some(true)))
    );
    assert!(
        matches!(&document.blocks[2], Block::Table { columns, rows, .. } if columns == &vec![taide_native_editor::documentation::Alignment::Left, taide_native_editor::documentation::Alignment::Right] && rows.len() == 2)
    );
    assert!(
        matches!(&document.blocks[3], Block::Code { language, text, .. } if language == "rust" && text == "<&>  code\n")
    );
    assert!(
        matches!(&document.blocks[4], Block::Table { rows, .. } if matches!(&rows[0][0][0], Inline::Text(span) if span.text == "plain" && !span.style.bold) && matches!(&rows[0][1][0], Inline::Text(span) if span.text == "bold" && span.style.bold))
    );
}

#[test]
fn html_이벤트_위험_uri_숨김_요소와_따옴표는_native_실행_경계를_열지_않는다() {
    let document = parse(
        "<p><a href='javascript:alert(1)' onclick='evil()'>safe label</a><img src='data:text/html,evil' alt='blocked image'><span hidden>private text</span><strong>bold &amp; text</strong></p>\n\n`<script>visible code</script>`\n",
        None,
    ).unwrap();
    let rendered = format!("{document:?}");
    assert!(!rendered.contains("javascript:"));
    assert!(!rendered.contains("onclick"));
    assert!(!rendered.contains("data:text"));
    assert!(!rendered.contains("private text"));
    assert!(rendered.contains("safe label"));
    assert!(rendered.contains("blocked image"));
    assert!(rendered.contains("bold & text"));
    assert!(rendered.contains("<script>visible code</script>"));
    let source = "[label](https://example.com \"a & title\")";
    let document = parse(source, None).unwrap();
    assert!(
        matches!(&document.blocks[0], Block::Paragraph(contents) if matches!(&contents[0], Inline::Text(span) if span.link.as_ref().is_some_and(|link| link.title == "a & title")))
    );
}

#[test]
fn html_중첩과_출력_용량_초과는_부분_출력이나_panic_대신_오류를_반환한다() {
    const DEEP_NESTING: usize = 256;
    let source = format!(
        "{}safe{}",
        "<div>".repeat(DEEP_NESTING),
        "</div>".repeat(DEEP_NESTING)
    );
    assert!(parse(&source, None).is_err());
    let mut output = Output(String::new());
    let chunk = "a".repeat(RESERVE_BYTES);
    for _ in 0..crate::preview_web_document::MAX_OUTPUT_BYTES / RESERVE_BYTES {
        output.write_str(&chunk).unwrap();
    }
    assert!(output.write_str("a").is_err());
    assert_eq!(
        output.0.len(),
        crate::preview_web_document::MAX_OUTPUT_BYTES
    );
    assert!(output.0.capacity() <= crate::preview_web_document::MAX_OUTPUT_BYTES);
}

#[test]
fn markdown의_html_제목_강조_상대_링크와_이미지는_구조로_표시하고_스크립트를_제외한다() {
    let path = Path::new("/synthetic/project/docs/readme.md");
    let document = parse(
        "<h2>html heading</h2>\n\nHello <strong>bold</strong> and [next](../next.md). ![diagram](./image.png)\n\n<script>alert('hidden')</script>\n",
        Some(path),
    ).unwrap();
    assert!(
        matches!(&document.blocks[0], Block::Heading {level: 2, contents} if matches!(&contents[0], Inline::Text(span) if span.text == "html heading"))
    );
    let Block::Paragraph(contents) = &document.blocks[1] else {
        panic!("expected paragraph")
    };
    assert!(contents.iter().any(
        |inline| matches!(inline, Inline::Text(span) if span.text == "bold" && span.style.bold)
    ));
    assert!(contents.iter().any(|inline| matches!(inline, Inline::Text(span) if span.link.as_ref().is_some_and(|link| link.target == "file:///synthetic/project/next.md"))));
    assert!(contents.iter().any(|inline| matches!(inline, Inline::Image { source, alt, .. } if source == "file:///synthetic/project/docs/image.png" && alt == "diagram")));
    assert!(!format!("{document:?}").contains("hidden"));
}

#[test]
fn 중첩_code는_안쪽_요소에_바깥_요소_식별자를_남긴다() {
    let document = parse(
        "<p><code>outer <code>inner <code>deep</code></code> tail</code> <code>next</code></p>",
        None,
    )
    .unwrap();
    let Block::Paragraph(contents) = &document.blocks[0] else {
        panic!("expected paragraph")
    };
    let spans = contents
        .iter()
        .filter_map(|inline| match inline {
            Inline::Text(span) if span.style.code => {
                Some((span.text.as_str(), span.code_element, span.code_parent))
            }
            _ => None,
        })
        .collect::<Vec<_>>();
    assert_eq!(
        spans,
        [
            ("outer ", Some(0), None),
            ("inner ", Some(1), Some(0)),
            ("deep", Some(2), Some(1)),
            (" tail", Some(0), None),
            ("next", Some(3), None),
        ]
    );
}

#[test]
fn raw_input은_종류별_값과_크기를_보존하고_작업_목록_checkbox는_한번만_표시한다() {
    use taide_native_editor::documentation::InputKind;
    const DEFAULT_SIZE: u32 = 20;
    const SHORT_SIZE: u32 = 5;
    let document = parse(
        "<p>a <input type='text' value='typed' placeholder='hint' size='5'><input value='plain' size='0'><input type='PASSWORD' value='abc'><input type='hidden' value='secret'><input type='checkbox' checked><input type='radio'><input type='submit' value='Send'></p>\n\n- [x] done <input type='checkbox'>\n",
        None,
    )
    .unwrap();
    let Block::Paragraph(contents) = &document.blocks[0] else {
        panic!("expected paragraph")
    };
    let inputs = contents
        .iter()
        .filter_map(|inline| match inline {
            Inline::Input {
                kind,
                checked,
                value,
                placeholder,
                size,
            } => Some((*kind, *checked, value.as_str(), placeholder.as_str(), *size)),
            _ => None,
        })
        .collect::<Vec<_>>();
    assert_eq!(
        inputs,
        [
            (InputKind::Text, false, "typed", "hint", SHORT_SIZE),
            (InputKind::Text, false, "plain", "", DEFAULT_SIZE),
            (
                InputKind::Text,
                false,
                "\u{2022}\u{2022}\u{2022}",
                "",
                DEFAULT_SIZE
            ),
            (InputKind::Checkbox, true, "", "", DEFAULT_SIZE),
            (InputKind::Radio, false, "", "", DEFAULT_SIZE),
            (InputKind::Button, false, "Send", "", DEFAULT_SIZE),
        ]
    );
    assert!(!format!("{document:?}").contains("secret"));
    let Block::List { items, .. } = &document.blocks[1] else {
        panic!("expected task list")
    };
    assert_eq!(items[0].checked, Some(true));
    let inputs = format!("{:?}", items[0].blocks);
    assert_eq!(inputs.matches("Input {").count(), 1, "{inputs}");
    assert!(inputs.contains("checked: false"));
}

#[test]
fn details는_첫_summary와_나머지_본문과_open_속성을_블록으로_보존한다() {
    let document = parse(
        "<details open><summary>More <b>info</b></summary><p>Body</p>loose text<summary>second</summary></details>\n\n<details><p>no summary</p></details>\n",
        None,
    )
    .unwrap();
    let Block::Details {
        summary,
        body,
        open,
    } = &document.blocks[0]
    else {
        panic!("expected details: {:?}", document.blocks)
    };
    assert!(*open);
    assert!(
        matches!(summary.as_slice(), [Inline::Text(more), Inline::Text(info)] if more.text == "More " && info.text == "info" && info.style.bold)
    );
    assert!(
        matches!(&body[0], Block::Paragraph(contents) if matches!(&contents[0], Inline::Text(span) if span.text == "Body"))
    );
    assert!(
        matches!(&body[1], Block::Inline(contents) if contents.iter().any(|inline| matches!(inline, Inline::Text(span) if span.text.contains("second"))))
    );
    assert!(matches!(
        &document.blocks[1],
        Block::Details { summary, body, open: false } if summary.is_empty() && body.len() == 1
    ));
}

#[test]
fn html_align은_제목_문단_div_center에서만_대소문자_없이_읽고_최상위_블록_수와_앵커_자리를_바꾸지_않는다()
 {
    use taide_native_editor::documentation::Alignment;
    let source = "<h1 align='center'>a</h1>\n\n<p align='RIGHT'>b</p>\n\n<div align='middle' id='box'><h2 id='inner'>c</h2><p align='left'>d</p>text</div>\n\n<center>e</center>\n\n<p align='justify'>f</p>\n\n<p align='top'>g</p>\n\n<section align='center'><p>h</p></section>\n\n<blockquote align='right'><p>i</p></blockquote>\n";
    let (document, anchors) = parse_with_anchors(source, None).unwrap();
    assert_eq!(anchors.find("box"), Some(2));
    assert_eq!(anchors.find("inner"), Some(2));
    let name = |block: &Block| match block {
        Block::Heading { .. } => "heading",
        Block::Paragraph(_) => "paragraph",
        Block::Inline(_) => "inline",
        Block::Quote(_) => "quote",
        _ => "other",
    };
    let shape = document
        .blocks
        .iter()
        .map(|block| match block {
            Block::Aligned { alignment, blocks } => {
                assert_eq!(blocks.len(), 1);
                match &blocks[0] {
                    Block::Aligned {
                        alignment: own,
                        blocks,
                    } => (Some(*alignment), Some(*own), name(&blocks[0])),
                    block => (Some(*alignment), None, name(block)),
                }
            }
            block => (None, None, name(block)),
        })
        .collect::<Vec<_>>();
    let (left, center, right) = (
        Some(Alignment::Left),
        Some(Alignment::Center),
        Some(Alignment::Right),
    );
    assert_eq!(
        shape,
        [
            (center, None, "heading"),
            (right, None, "paragraph"),
            (center, None, "heading"),
            (center, left, "paragraph"),
            (center, None, "inline"),
            (center, None, "inline"),
            (left, None, "paragraph"),
            (None, None, "paragraph"),
            (None, None, "paragraph"),
            (None, None, "quote"),
        ]
    );
}
