use egui::{Color32, Context, FontId, RawInput, Rect, Ui, Vec2};
use taide_native_editor::documentation::{Block, Inline, RichDocument, Span};
use taide_native_ui::editor_markup::{Colors, Provider, show, show_preview, show_preview_blocks};
use taide_native_ui::editor_surface::EditorAppearance;

const SCREEN: Vec2 = egui::vec2(400.0, 700.0);
const EDITOR_FONT_SIZE: f32 = 20.0;
const EDITOR_LINE_HEIGHT: f32 = 30.0;
const HEADING_SIZES: [f32; 3] = [24.0, 20.0, 18.0];
const PARAGRAPH_SIZE: f32 = 14.0;
const PARAGRAPH_LINE_HEIGHT: f32 = 22.75;
const QUOTE_BORDER_WIDTH: f32 = 2.0;
const CELL_BORDER_WIDTH: f32 = 1.0;
const TABLE_CELL_COUNT: usize = 2;
const CELL_BORDER_CENTER: f32 = CELL_BORDER_WIDTH / 2.0;
const CHECKBOX_SIZE: f32 = 12.0;
const BULLET_SIZE: f32 = 5.0;

struct Preview;
impl Provider for Preview {
    fn open_link(&mut self, _: &Ui, _: &str) -> bool {
        false
    }
}

fn colors() -> Colors {
    Colors {
        background: Color32::BLACK,
        foreground: Color32::WHITE,
        border: Color32::GREEN,
        highlight: Color32::BLUE,
        link: Color32::BLUE,
        code_background: Color32::DARK_GRAY,
        shadow: Color32::BLACK,
    }
}

fn appearance() -> EditorAppearance {
    EditorAppearance {
        font: FontId::monospace(EDITOR_FONT_SIZE),
        line_height: EDITOR_LINE_HEIGHT,
        horizontal_padding: 0.0,
        background: Color32::BLACK,
        foreground: Color32::WHITE,
        muted: Color32::GRAY,
        selection: Color32::BLUE,
        cursor: Color32::WHITE,
        current_line: Color32::BLACK,
        line_numbers: false,
        indent: String::new(),
    }
}

fn text(value: &str) -> Vec<Inline> {
    vec![Inline::Text(Span {
        text: value.into(),
        ..Default::default()
    })]
}

fn grid_line([start, end]: [egui::Pos2; 2]) -> [egui::Pos2; 2] {
    let along = (end - start).normalized() * CELL_BORDER_WIDTH;
    let across = egui::vec2(along.y, along.x) * CELL_BORDER_CENTER;
    if (start - across) != (start - across).floor() {
        return [start, end];
    }
    [start - across, end - along - across]
}

fn table_edges(output: &egui::FullOutput) -> Vec<[egui::Pos2; 2]> {
    output
        .shapes
        .iter()
        .flat_map(|shape| match &shape.shape {
            egui::Shape::LineSegment { points, stroke }
                if stroke.width == CELL_BORDER_WIDTH && stroke.color == colors().border =>
            {
                vec![grid_line(*points)]
            }
            egui::Shape::Rect(rect)
                if rect.stroke.width == CELL_BORDER_WIDTH
                    && rect.stroke.color == colors().border =>
            {
                vec![
                    [rect.rect.left_top(), rect.rect.right_top()],
                    [rect.rect.left_bottom(), rect.rect.right_bottom()],
                    [rect.rect.left_top(), rect.rect.left_bottom()],
                    [rect.rect.right_top(), rect.rect.right_bottom()],
                ]
            }
            _ => Vec::new(),
        })
        .collect()
}

fn table_bounds(
    edges: &[[egui::Pos2; 2]],
    column_count: usize,
    row_count: usize,
) -> (Vec<f32>, Vec<f32>) {
    let mut columns = edges
        .iter()
        .filter_map(|points| (points[0].x == points[1].x).then_some(points[0].x))
        .collect::<Vec<_>>();
    let mut rows = edges
        .iter()
        .filter_map(|points| (points[0].y == points[1].y).then_some(points[0].y))
        .collect::<Vec<_>>();
    columns.sort_by(f32::total_cmp);
    columns.dedup();
    rows.sort_by(f32::total_cmp);
    rows.dedup();
    assert_eq!(
        columns.len(),
        column_count + 1,
        "columns={columns:?}; rows={rows:?}"
    );
    assert_eq!(
        rows.len(),
        row_count + 1,
        "columns={columns:?}; rows={rows:?}"
    );
    for column in columns.windows(2) {
        for row in rows.windows(2) {
            for points in [
                [egui::pos2(column[0], row[0]), egui::pos2(column[1], row[0])],
                [egui::pos2(column[0], row[1]), egui::pos2(column[1], row[1])],
                [egui::pos2(column[0], row[0]), egui::pos2(column[0], row[1])],
                [egui::pos2(column[1], row[0]), egui::pos2(column[1], row[1])],
            ] {
                assert_eq!(edges.iter().filter(|edge| **edge == points).count(), 1);
            }
        }
    }
    (columns, rows)
}

#[test]
fn 미리보기는_암시_줄과_컨테이너_여백을_원본처럼_배치한다() {
    use taide_native_editor::documentation::ListItem;
    const EXPECTED_LINE_HEIGHT: f32 = 20.0;
    const EXPECTED_MARGIN: f32 = 8.0;
    let items = ["plain first", "plain second"]
        .into_iter()
        .map(|label| ListItem {
            checked: None,
            ordinal: None,
            marker_style: None,
            blocks: vec![Block::Inline(text(label))],
        })
        .collect();
    let document = RichDocument {
        blocks: vec![
            Block::List {
                start: None,
                items,
                style: Default::default(),
            },
            Block::Quote(vec![
                Block::Paragraph(text("quote first")),
                Block::Paragraph(text("quote second")),
            ]),
        ],
    };
    let context = Context::default();
    let mut output = context.run_ui(
        RawInput {
            screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, SCREEN)),
            ..Default::default()
        },
        |ui| show_preview(ui, &document, &appearance(), colors(), &mut Preview),
    );
    output.textures_delta.clear();
    let rect = |label| {
        output
            .shapes
            .iter()
            .find_map(|shape| match &shape.shape {
                egui::Shape::Text(text) if text.galley.job.text == label => {
                    Some(Rect::from_min_size(text.pos, text.galley.size()))
                }
                _ => None,
            })
            .unwrap()
    };
    assert_eq!(rect("plain first").height(), EXPECTED_LINE_HEIGHT);
    assert_eq!(
        rect("plain second").top() - rect("plain first").bottom(),
        0.0
    );
    assert_eq!(
        rect("quote second").top() - rect("quote first").bottom(),
        EXPECTED_MARGIN
    );
    let border = output
        .shapes
        .iter()
        .find_map(|shape| match &shape.shape {
            egui::Shape::Rect(rect) if rect.rect.width() == QUOTE_BORDER_WIDTH => Some(rect.rect),
            _ => None,
        })
        .unwrap();
    assert_eq!(border.top(), rect("quote first").top());
    assert_eq!(border.bottom(), rect("quote second").bottom());
}

#[test]
fn 미리보기_코드와_상속_굵기는_편집기_글꼴과_별개로_선택된다() {
    use taide_native_editor::documentation::{ListItem, Style};
    use taide_native_ui::font_families::{
        BOLD_FAMILY, CODE_BOLD_FAMILY, CODE_SEMIBOLD_FAMILY, SEMIBOLD_FAMILY,
    };
    let context = Context::default();
    let mut definitions = egui::FontDefinitions::default();
    for name in [BOLD_FAMILY, SEMIBOLD_FAMILY] {
        definitions.families.insert(
            egui::FontFamily::Name(name.into()),
            definitions.families[&egui::FontFamily::Proportional].clone(),
        );
    }
    for name in [CODE_BOLD_FAMILY, CODE_SEMIBOLD_FAMILY] {
        definitions.families.insert(
            egui::FontFamily::Name(name.into()),
            definitions.families[&egui::FontFamily::Monospace].clone(),
        );
    }
    context.set_fonts(definitions);
    let code = |label: &str, is_bold| {
        vec![Inline::Text(Span {
            text: label.into(),
            style: Style {
                code: true,
                bold: is_bold,
                ..Default::default()
            },
            ..Default::default()
        })]
    };
    let document = RichDocument {
        blocks: vec![
            Block::Paragraph(code("inline code", false)),
            Block::Paragraph(code("strong code", true)),
            Block::Heading {
                level: 1,
                contents: code("heading code", false),
            },
            Block::Heading {
                level: 1,
                contents: text("heading text"),
            },
            Block::Code {
                language: String::new(),
                text: "header code".into(),
                style: Style {
                    bold: true,
                    ..Default::default()
                },
            },
            Block::List {
                start: Some(1),
                items: vec![ListItem {
                    checked: None,
                    ordinal: None,
                    marker_style: None,
                    blocks: vec![Block::Inline(text("list text"))],
                }],
                style: Style {
                    bold: true,
                    ..Default::default()
                },
            },
        ],
    };
    let mut appearance = appearance();
    appearance.font = FontId::new(
        EDITOR_FONT_SIZE,
        egui::FontFamily::Name("unregistered-editor-setting".into()),
    );
    let mut output = context.run_ui(
        RawInput {
            screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, SCREEN)),
            ..Default::default()
        },
        |ui| show_preview(ui, &document, &appearance, colors(), &mut Preview),
    );
    output.textures_delta.clear();
    for (label, family) in [
        ("inline code", egui::FontFamily::Monospace),
        (
            "strong code",
            egui::FontFamily::Name(CODE_BOLD_FAMILY.into()),
        ),
        (
            "heading code",
            egui::FontFamily::Name(CODE_SEMIBOLD_FAMILY.into()),
        ),
        (
            "heading text",
            egui::FontFamily::Name(SEMIBOLD_FAMILY.into()),
        ),
        (
            "header code",
            egui::FontFamily::Name(CODE_BOLD_FAMILY.into()),
        ),
        ("1.", egui::FontFamily::Name(BOLD_FAMILY.into())),
    ] {
        let text = output
            .shapes
            .iter()
            .find_map(|shape| match &shape.shape {
                egui::Shape::Text(text) if text.galley.job.text == label => Some(text),
                _ => None,
            })
            .unwrap();
        assert!(
            text.galley
                .job
                .sections
                .iter()
                .all(|section| section.format.font_id.family == family),
            "wrong family {label}"
        );
    }
}

#[test]
fn 인접_문단의_세로_여백은_원본처럼_병합된다() {
    const EXPECTED_GAP: f32 = 8.0;
    let document = RichDocument {
        blocks: vec![
            Block::Paragraph(text("first flow paragraph")),
            Block::Paragraph(text("second flow paragraph")),
        ],
    };
    let context = Context::default();
    let mut output = context.run_ui(
        RawInput {
            screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, SCREEN)),
            ..Default::default()
        },
        |ui| show_preview(ui, &document, &appearance(), colors(), &mut Preview),
    );
    output.textures_delta.clear();
    let first = output
        .shapes
        .iter()
        .find_map(|shape| match &shape.shape {
            egui::Shape::Text(text) if text.galley.job.text == "first flow paragraph" => {
                Some(Rect::from_min_size(text.pos, text.galley.size()))
            }
            _ => None,
        })
        .unwrap();
    let second = output
        .shapes
        .iter()
        .find_map(|shape| match &shape.shape {
            egui::Shape::Text(text) if text.galley.job.text == "second flow paragraph" => {
                Some(Rect::from_min_size(text.pos, text.galley.size()))
            }
            _ => None,
        })
        .unwrap();
    assert_eq!(second.top() - first.bottom(), EXPECTED_GAP);
}

#[test]
fn 복합_셀의_블록과_중첩_표는_병합_영역과_현재_너비에_맞게_배치된다() {
    use taide_native_editor::documentation::{Alignment, ListItem, TableCell, TableLayout};
    const COLUMN_COUNT: usize = 2;
    const ROW_COUNT: usize = 2;
    const TOLERANCE: f32 = 1.0;
    const WIDTHS: [f32; 4] = [240.0, 520.0, 240.0, 520.0];
    const FIRST: &str = "first paragraph with enough words to wrap within the cell";
    let nested = Block::Table {
        columns: vec![],
        header: vec![],
        rows: vec![vec![text("nested table")]],
        layout: Some(TableLayout {
            caption_blocks: None,
            caption: vec![],
            column_count: 1,
            row_count: 1,
            cells: vec![vec![TableCell {
                column: 0,
                column_span: 1,
                row_span: 1,
                alignment: Alignment::Default,
                blocks: None,
                header: false,
            }]],
        }),
    };
    let body = vec![
        Block::Paragraph(text(FIRST)),
        Block::Paragraph(text("second paragraph")),
        Block::Heading {
            level: 1,
            contents: text("cell heading"),
        },
        Block::List {
            style: Default::default(),
            start: Some(-1),
            items: vec![ListItem {
                checked: None,
                ordinal: None,
                marker_style: None,
                blocks: vec![Block::Paragraph(text("list item"))],
            }],
        },
        Block::Code {
            style: Default::default(),
            language: String::new(),
            text: "let cell = 1;\nnext line".into(),
        },
        nested,
    ];
    let mut document = RichDocument {
        blocks: vec![Block::Table {
            columns: vec![],
            header: vec![],
            rows: vec![
                vec![vec![], text("neighbor")],
                vec![text("bottom neighbor")],
            ],
            layout: Some(TableLayout {
                caption_blocks: None,
                caption: vec![],
                column_count: COLUMN_COUNT,
                row_count: ROW_COUNT,
                cells: vec![
                    vec![
                        TableCell {
                            column: 0,
                            column_span: 1,
                            row_span: ROW_COUNT,
                            alignment: Alignment::Default,
                            blocks: Some(body),
                            header: false,
                        },
                        TableCell {
                            column: 1,
                            column_span: 1,
                            row_span: 1,
                            alignment: Alignment::Default,
                            blocks: None,
                            header: false,
                        },
                    ],
                    vec![TableCell {
                        column: 1,
                        column_span: 1,
                        row_span: 1,
                        alignment: Alignment::Default,
                        blocks: None,
                        header: false,
                    }],
                ],
            }),
        }],
    };
    let context = Context::default();
    let mut state_count = None;
    let mut paragraph_rows = Vec::new();
    let mut previous_height = 0.0;
    for width in WIDTHS {
        let mut output = context.run_ui(
            RawInput {
                screen_rect: Some(Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(width, SCREEN.y),
                )),
                ..Default::default()
            },
            |ui| show_preview(ui, &document, &appearance(), colors(), &mut Preview),
        );
        output.textures_delta.clear();
        let edges = table_edges(&output);
        let bounds = edges
            .iter()
            .map(|points| Rect::from_two_pos(points[0], points[1]))
            .reduce(|left, right| left.union(right))
            .unwrap()
            .expand(TOLERANCE);
        previous_height = bounds.height();
        let mut previous_bottom = bounds.top();
        for label in [
            FIRST,
            "second paragraph",
            "cell heading",
            "list item",
            "let cell = 1;\nnext line",
            "nested table",
        ] {
            let text = output
                .shapes
                .iter()
                .find_map(|shape| match &shape.shape {
                    egui::Shape::Text(text) if text.galley.job.text == label => Some(text),
                    _ => None,
                })
                .unwrap();
            let rect = Rect::from_min_size(text.pos, text.galley.size());
            assert!(bounds.contains_rect(rect), "outside table {label}");
            assert!(
                rect.top() + TOLERANCE >= previous_bottom,
                "overlapping block {label}"
            );
            previous_bottom = rect.bottom();
            if label == FIRST {
                paragraph_rows.push(text.galley.rows.len())
            }
            if label == "cell heading" {
                assert!(
                    text.galley
                        .job
                        .sections
                        .iter()
                        .all(|section| section.format.font_id.size == HEADING_SIZES[0])
                )
            }
        }
        for label in ["-1.", "neighbor", "bottom neighbor"] {
            assert!(output.shapes.iter().any(|shape| matches!(&shape.shape, egui::Shape::Text(text) if text.galley.job.text == label)));
        }
        let count = context.data(|data| data.len());
        if let Some(previous) = state_count {
            assert_eq!(count, previous)
        }
        state_count = Some(count);
    }
    assert!(paragraph_rows[0] > paragraph_rows[1]);
    assert_eq!(paragraph_rows[0], paragraph_rows[2]);
    assert_eq!(paragraph_rows[1], paragraph_rows[3]);
    for is_added in [true, false] {
        let Block::Table {
            layout: Some(layout),
            ..
        } = &mut document.blocks[0]
        else {
            panic!("expected table")
        };
        let blocks = layout.cells[0][0].blocks.as_mut().unwrap();
        if is_added {
            blocks.push(Block::Paragraph(text("inserted block")))
        } else {
            blocks.pop();
        }
        let mut output = context.run_ui(
            RawInput {
                screen_rect: Some(Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(WIDTHS[1], SCREEN.y),
                )),
                ..Default::default()
            },
            |ui| show_preview(ui, &document, &appearance(), colors(), &mut Preview),
        );
        output.textures_delta.clear();
        let edges = table_edges(&output);
        let bounds = edges
            .iter()
            .map(|points| Rect::from_two_pos(points[0], points[1]))
            .reduce(|left, right| left.union(right))
            .unwrap()
            .expand(TOLERANCE);
        assert_eq!(output.shapes.iter().any(|shape| matches!(&shape.shape, egui::Shape::Text(text) if text.galley.job.text == "inserted block")), is_added);
        if is_added {
            assert!(bounds.height() > previous_height)
        } else {
            assert!((bounds.height() - previous_height).abs() <= TOLERANCE)
        }
    }
    const CHECKBOX_INTERACT_SIZE: f32 = 60.0;
    let Block::Table {
        layout: Some(layout),
        ..
    } = &mut document.blocks[0]
    else {
        panic!("expected table")
    };
    layout.cells[0][0].blocks = Some(vec![Block::List {
        style: Default::default(),
        start: None,
        items: vec![ListItem {
            checked: Some(true),
            ordinal: None,
            marker_style: None,
            blocks: vec![Block::Paragraph(text("task item"))],
        }],
    }]);
    let mut output = context.run_ui(
        RawInput {
            screen_rect: Some(Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(WIDTHS[1], SCREEN.y),
            )),
            ..Default::default()
        },
        |ui| {
            ui.spacing_mut().interact_size.y = CHECKBOX_INTERACT_SIZE;
            show_preview(ui, &document, &appearance(), colors(), &mut Preview);
        },
    );
    output.textures_delta.clear();
    let mut columns = table_edges(&output)
        .iter()
        .filter_map(|points| (points[0].x == points[1].x).then_some(points[0].x))
        .collect::<Vec<_>>();
    columns.sort_by(f32::total_cmp);
    columns.dedup();
    assert_eq!(columns.len(), COLUMN_COUNT + 1);
    let text = output
        .shapes
        .iter()
        .find_map(|shape| match &shape.shape {
            egui::Shape::Text(text) if text.galley.job.text == "task item" => Some(text),
            _ => None,
        })
        .unwrap();
    assert!(
        text.pos.x + text.galley.size().x <= columns[1] + TOLERANCE,
        "checkbox item exceeds cell"
    );
    assert_eq!(
        text.galley.rows.len(),
        1,
        "checkbox squeezes a naturally fitting item"
    );
}

#[test]
fn 미리보기_제목과_본문은_편집기_글꼴_크기와_별개의_원본_크기를_사용한다() {
    let context = Context::default();
    let document = RichDocument {
        blocks: vec![
            Block::Heading {
                level: 1,
                contents: text("heading-one"),
            },
            Block::Heading {
                level: 2,
                contents: text("heading-two"),
            },
            Block::Heading {
                level: 3,
                contents: text("heading-three"),
            },
            Block::Paragraph(text("paragraph")),
        ],
    };
    let mut output = context.run_ui(
        RawInput {
            screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, SCREEN)),
            ..Default::default()
        },
        |ui| {
            show_preview(ui, &document, &appearance(), colors(), &mut Preview);
        },
    );
    output.textures_delta.clear();
    for (label, size) in ["heading-one", "heading-two", "heading-three"]
        .into_iter()
        .zip(HEADING_SIZES)
    {
        assert!(output.shapes.iter().any(|shape| matches!(&shape.shape, egui::Shape::Text(text) if text.galley.job.text == label && text.galley.job.sections.iter().all(|section| section.format.font_id.size == size))));
    }
    assert!(output.shapes.iter().any(|shape| matches!(&shape.shape, egui::Shape::Text(text) if text.galley.job.text == "paragraph" && text.galley.job.sections.iter().all(|section| section.format.font_id.size == PARAGRAPH_SIZE && section.format.line_height == Some(PARAGRAPH_LINE_HEIGHT)))));
}

#[test]
fn 인용과_표는_원본_테두리를_사용하고_긴_코드는_줄바꿈하지_않고_가로로_스크롤한다() {
    const CODE_REPEAT: usize = 100;
    const SCROLL_DELTA: f32 = 120.0;
    const FRAME_SECONDS: f64 = 1.0 / 60.0;
    let context = Context::default();
    let code = "long_code_".repeat(CODE_REPEAT);
    let document = RichDocument {
        blocks: vec![
            Block::Quote(vec![Block::Paragraph(text("quote"))]),
            Block::Table {
                layout: None,
                columns: vec![],
                header: vec![text("header")],
                rows: vec![vec![text("value")]],
            },
            Block::Code {
                style: Default::default(),
                language: String::new(),
                text: code.clone(),
            },
        ],
    };
    let paint = |events| {
        let mut output = context.run_ui(
            RawInput {
                screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, SCREEN)),
                time: Some(context.cumulative_frame_nr() as f64 * FRAME_SECONDS),
                events,
                ..Default::default()
            },
            |ui| {
                show_preview(ui, &document, &appearance(), colors(), &mut Preview);
            },
        );
        output.textures_delta.clear();
        output
    };
    let _ = paint(Vec::new());
    let output = paint(Vec::new());
    assert!(output.shapes.iter().any(|shape| matches!(&shape.shape, egui::Shape::Rect(rect) if rect.rect.width() == QUOTE_BORDER_WIDTH)));
    assert!(table_edges(&output).len() >= TABLE_CELL_COUNT);
    let (before, point) = output
        .shapes
        .iter()
        .find_map(|shape| match &shape.shape {
            egui::Shape::Text(text) if text.galley.job.text == code => {
                assert_eq!(text.galley.rows.len(), 1);
                assert!(text.galley.size().x > shape.clip_rect.width());
                Some((
                    text.pos.x,
                    egui::pos2(
                        shape.clip_rect.center().x,
                        text.pos.y + text.galley.size().y / 2.0,
                    ),
                ))
            }
            _ => None,
        })
        .unwrap();
    let _ = paint(vec![
        egui::Event::PointerMoved(point),
        egui::Event::MouseWheel {
            phase: egui::TouchPhase::Move,
            unit: egui::MouseWheelUnit::Point,
            delta: egui::vec2(-SCROLL_DELTA, 0.0),
            modifiers: egui::Modifiers::NONE,
        },
    ]);
    let output = paint(Vec::new());
    assert!(output.shapes.iter().any(|shape| matches!(&shape.shape, egui::Shape::Text(text) if text.galley.job.text == code && text.pos.x < before)));
}

#[test]
fn 코드_요소의_강조와_링크는_같은_프레임을_공유한다() {
    use taide_native_editor::documentation::{Link, Style};
    const FRAME_COUNT: usize = 3;
    const GROUP: usize = 2;
    const RADIUS: u8 = 4;
    const TARGET: &str = "https://example.com/code-group";
    struct Links(Vec<String>);
    impl Provider for Links {
        fn open_link(&mut self, _: &Ui, target: &str) -> bool {
            self.0.push(target.into());
            true
        }
    }
    let code = |label: &str, id, is_bold, link| {
        Inline::Text(Span {
            text: label.into(),
            style: Style {
                code: true,
                bold: is_bold,
                ..Default::default()
            },
            link,
            code_element: Some(id),
            code_parent: None,
        })
    };
    let document = RichDocument {
        blocks: vec![Block::Paragraph(vec![
            code("first", 0, false, None),
            code("second", 1, false, None),
            code("bold", GROUP, true, None),
            code(" plain ", GROUP, false, None),
            code(
                "linked",
                GROUP,
                false,
                Some(Link {
                    target: TARGET.into(),
                    title: String::new(),
                }),
            ),
        ])],
    };
    let context = Context::default();
    let mut links = Links(vec![]);
    let paint = |links: &mut Links, events| {
        let mut output = context.run_ui(
            RawInput {
                screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, SCREEN)),
                events,
                ..Default::default()
            },
            |ui| show_preview(ui, &document, &appearance(), colors(), links),
        );
        output.textures_delta.clear();
        output
    };
    let output = paint(&mut links, vec![]);
    let frames = output
        .shapes
        .iter()
        .filter_map(|shape| match &shape.shape {
            egui::Shape::Rect(rect)
                if rect.fill == colors().code_background && rect.corner_radius.nw == RADIUS =>
            {
                Some(rect.rect)
            }
            _ => None,
        })
        .collect::<Vec<_>>();
    assert_eq!(frames.len(), FRAME_COUNT);
    let bounds = |label: &str| {
        output
            .shapes
            .iter()
            .find_map(|shape| match &shape.shape {
                egui::Shape::Text(text) if text.galley.job.text == label => {
                    Some(text.galley.rows.iter().fold(Rect::NOTHING, |rect, row| {
                        row.glyphs.iter().fold(rect, |rect, glyph| {
                            rect.union(
                                content_rect(glyph)
                                    .translate(text.pos.to_vec2() + row.pos.to_vec2()),
                            )
                        })
                    }))
                }
                _ => None,
            })
            .unwrap()
    };
    for label in ["bold", " plain ", "linked"] {
        assert!(
            frames[GROUP].contains_rect(bounds(label)),
            "group frame does not contain {label}"
        );
    }
    for pressed in [true, false] {
        let position = bounds("linked").center();
        paint(
            &mut links,
            vec![
                egui::Event::PointerMoved(position),
                egui::Event::PointerButton {
                    pos: position,
                    button: egui::PointerButton::Primary,
                    pressed,
                    modifiers: egui::Modifiers::NONE,
                },
            ],
        );
    }
    assert_eq!(links.0, [TARGET]);
}

#[test]
fn 인라인_코드_프레임은_원본_둥근_배경과_링크_클릭을_보존한다() {
    const CODE_RADIUS: u8 = 4;
    const TARGET: &str = "https://example.com/code";
    #[derive(Default)]
    struct Links {
        targets: Vec<String>,
    }
    impl Provider for Links {
        fn open_link(&mut self, _: &Ui, target: &str) -> bool {
            self.targets.push(target.into());
            true
        }
    }
    let context = Context::default();
    let document = RichDocument {
        blocks: vec![Block::Paragraph(vec![Inline::Text(Span {
            text: "linked-code".into(),
            code_element: Some(0),
            style: taide_native_editor::documentation::Style {
                code: true,
                ..Default::default()
            },
            link: Some(taide_native_editor::documentation::Link {
                target: TARGET.into(),
                title: String::new(),
            }),
            code_parent: None,
        })])],
    };
    let mut links = Links::default();
    let mut paint = |events| {
        let mut output = context.run_ui(
            RawInput {
                screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, SCREEN)),
                events,
                ..Default::default()
            },
            |ui| {
                show_preview(ui, &document, &appearance(), colors(), &mut links);
            },
        );
        output.textures_delta.clear();
        output
    };
    let output = paint(Vec::new());
    assert!(output.shapes.iter().any(|shape| matches!(&shape.shape, egui::Shape::Rect(rect) if rect.fill == colors().code_background && rect.corner_radius.nw == CODE_RADIUS)));
    let position = output
        .shapes
        .iter()
        .find_map(|shape| match &shape.shape {
            egui::Shape::Text(text) if text.galley.job.text == "linked-code" => {
                Some(text.pos + text.galley.rect.center().to_vec2())
            }
            _ => None,
        })
        .unwrap();
    for pressed in [true, false] {
        let _ = paint(vec![
            egui::Event::PointerMoved(position),
            egui::Event::PointerButton {
                pos: position,
                button: egui::PointerButton::Primary,
                pressed,
                modifiers: egui::Modifiers::NONE,
            },
        ]);
    }
    assert_eq!(links.targets, [TARGET]);
}

#[test]
fn 미리보기_kbd와_samp는_코드_요소가_아니라_배경_없이_monospace만_쓴다() {
    let context = Context::default();
    let span = |text: &str, code_element| {
        Inline::Text(Span {
            text: text.into(),
            code_element,
            style: taide_native_editor::documentation::Style {
                code: true,
                ..Default::default()
            },
            link: None,
            code_parent: None,
        })
    };
    let paint = |contents: Vec<Inline>| {
        let document = RichDocument {
            blocks: vec![Block::Paragraph(contents)],
        };
        let mut output = context.run_ui(
            RawInput {
                screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, SCREEN)),
                ..Default::default()
            },
            |ui| {
                show_preview(ui, &document, &appearance(), colors(), &mut Preview);
            },
        );
        output.textures_delta.clear();
        output
    };
    let has_code_background = |output: &egui::FullOutput| {
        output.shapes.iter().any(|shape| {
            matches!(&shape.shape, egui::Shape::Rect(rect) if rect.fill == colors().code_background)
        })
    };
    let family = |output: &egui::FullOutput, text: &str| {
        output.shapes.iter().find_map(|shape| match &shape.shape {
            egui::Shape::Text(shape) if shape.galley.job.text == text => shape
                .galley
                .job
                .sections
                .first()
                .map(|section| section.format.font_id.family.clone()),
            _ => None,
        })
    };
    let key = paint(vec![span("Ctrl", None)]);
    assert!(!has_code_background(&key));
    assert_eq!(family(&key, "Ctrl"), Some(egui::FontFamily::Monospace));
    let code = paint(vec![span("value", Some(0))]);
    assert!(has_code_background(&code));
    assert_eq!(family(&code, "value"), Some(egui::FontFamily::Monospace));
}

#[test]
fn 표의_서로_다른_본문_폭과_높이에서도_모든_셀_경계는_같은_열과_행에_맞는다() {
    const WARMUP_FRAMES: usize = 1;
    const COLUMN_COUNT: usize = 2;
    const ROW_COUNT: usize = 3;
    let context = Context::default();
    let document = RichDocument {
        blocks: vec![Block::Table {
            layout: None,
            columns: vec![],
            header: vec![text("short"), text("header-two")],
            rows: vec![
                vec![
                    text("longer content in column one"),
                    vec![
                        Inline::Text(Span {
                            text: "first".into(),
                            ..Default::default()
                        }),
                        Inline::Break,
                        Inline::Text(Span {
                            text: "second".into(),
                            ..Default::default()
                        }),
                    ],
                ],
                vec![text("one"), text("last")],
            ],
        }],
    };
    let mut edges = Vec::new();
    for _ in 0..WARMUP_FRAMES {
        let mut output = context.run_ui(
            RawInput {
                screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, SCREEN)),
                ..Default::default()
            },
            |ui| {
                show_preview(ui, &document, &appearance(), colors(), &mut Preview);
            },
        );
        output.textures_delta.clear();
        edges = table_edges(&output);
    }
    table_bounds(&edges, COLUMN_COUNT, ROW_COUNT);
}

#[test]
fn 표의_내용과_viewport_변경은_첫_프레임부터_본문과_경계를_일치시킨다() {
    const NARROW_WIDTH: f32 = 240.0;
    const WIDE_WIDTH: f32 = 560.0;
    const TOLERANCE: f32 = 1.0;
    let context = Context::default();
    for (width, labels) in [
        (
            SCREEN.x,
            vec![
                vec!["first header is wider", "right header"],
                vec!["left body", "right body"],
            ],
        ),
        (
            SCREEN.x,
            vec![
                vec!["left", "right"],
                vec!["a", "b"],
                vec!["last left", "last right"],
            ],
        ),
        (
            NARROW_WIDTH,
            vec![
                vec!["narrow header", "other header"],
                vec![
                    "many words that wrap in a narrow viewport and remain readable",
                    "a shorter paragraph",
                ],
            ],
        ),
        (
            WIDE_WIDTH,
            vec![
                vec!["wide header", "final header"],
                vec!["changed body becomes wider again", "final paragraph"],
            ],
        ),
    ] {
        let document = RichDocument {
            blocks: vec![Block::Table {
                layout: None,
                columns: vec![],
                header: labels[0].iter().map(|label| text(label)).collect(),
                rows: labels
                    .iter()
                    .skip(1)
                    .map(|row| row.iter().map(|label| text(label)).collect())
                    .collect(),
            }],
        };
        let mut output = context.run_ui(
            RawInput {
                screen_rect: Some(Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(width, SCREEN.y),
                )),
                ..Default::default()
            },
            |ui| show_preview(ui, &document, &appearance(), colors(), &mut Preview),
        );
        output.textures_delta.clear();
        let (columns, rows) = table_bounds(&table_edges(&output), labels[0].len(), labels.len());
        for (row, labels) in labels.iter().enumerate() {
            for (column, label) in labels.iter().enumerate() {
                let text = output
                    .shapes
                    .iter()
                    .find_map(|shape| match &shape.shape {
                        egui::Shape::Text(text) if text.galley.job.text == *label => Some(text),
                        _ => None,
                    })
                    .unwrap();
                let rect = Rect::from_min_size(text.pos, text.galley.size());
                assert!(
                    rect.left() + TOLERANCE >= columns[column],
                    "left boundary: {label}"
                );
                assert!(
                    rect.right() <= columns[column + 1] + TOLERANCE,
                    "right boundary: {label}"
                );
                assert!(rect.top() + TOLERANCE >= rows[row], "top boundary: {label}");
                assert!(
                    rect.bottom() <= rows[row + 1] + TOLERANCE,
                    "bottom boundary: {label}"
                );
            }
        }
    }
}

#[test]
fn 표의_이미지_준비와_높이_변경은_경계와_링크_id_캐시_크기를_보존한다() {
    const INITIAL_SIZE: Vec2 = egui::vec2(40.0, 20.0);
    const TALL_SIZE: Vec2 = egui::vec2(40.0, 100.0);
    const TALL_INDEX: usize = 2;
    const CENTER_FRACTION: f32 = 0.5;
    const TARGET: &str = "https://example.com/table-image";
    const TOLERANCE: f32 = 1.0;
    struct Images {
        size: Option<Vec2>,
        rects: Vec<Rect>,
        opened: Vec<String>,
    }
    impl Provider for Images {
        fn open_link(&mut self, _: &Ui, target: &str) -> bool {
            self.opened.push(target.into());
            true
        }
        fn image_size(
            &self,
            _: &str,
            _: taide_native_editor::documentation::ImageDimensions,
        ) -> Option<Vec2> {
            self.size
        }
        fn image(
            &mut self,
            ui: &mut Ui,
            _: &str,
            _: &str,
            _: taide_native_editor::documentation::ImageDimensions,
        ) -> Option<egui::Response> {
            let size = self.size?;
            let size = size * (ui.available_width().max(0.0) / size.x).min(1.0);
            let response = ui.allocate_exact_size(size, egui::Sense::click()).1;
            if ui.is_visible() {
                self.rects.push(response.rect)
            }
            Some(response)
        }
    }
    for (is_html, has_blocks, has_caption) in [
        (false, false, false),
        (true, false, false),
        (true, true, false),
        (true, false, true),
    ] {
        let context = Context::default();
        let mut document = RichDocument {
            blocks: vec![Block::Table {
                layout: None,
                columns: vec![],
                header: vec![text("label"), text("picture")],
                rows: vec![vec![
                    text("content"),
                    vec![Inline::Image {
                        source: "synthetic-image".into(),
                        title: String::new(),
                        alt: "waiting image".into(),
                        link: Some(taide_native_editor::documentation::Link {
                            target: TARGET.into(),
                            title: String::new(),
                        }),
                        dimensions: Default::default(),
                    }],
                ]],
            }],
        };
        if is_html {
            let Block::Table {
                header,
                rows,
                layout,
                ..
            } = &mut document.blocks[0]
            else {
                panic!("expected table")
            };
            rows.insert(0, std::mem::take(header));
            *layout = Some(taide_native_editor::documentation::TableLayout {
                caption_blocks: None,
                caption: Vec::new(),
                column_count: rows[0].len(),
                row_count: rows.len(),
                cells: rows
                    .iter()
                    .map(|row| {
                        row.iter()
                            .enumerate()
                            .map(
                                |(column, _)| taide_native_editor::documentation::TableCell {
                                    column,
                                    column_span: 1,
                                    row_span: 1,
                                    alignment:
                                        taide_native_editor::documentation::Alignment::Default,
                                    blocks: None,
                                    header: false,
                                },
                            )
                            .collect()
                    })
                    .collect(),
            });
            if has_blocks {
                layout.as_mut().unwrap().cells[1][1].blocks =
                    Some(vec![Block::Quote(vec![Block::Paragraph(std::mem::take(
                        &mut rows[1][1],
                    ))])]);
            }
            if has_caption {
                layout.as_mut().unwrap().caption_blocks =
                    Some(vec![Block::Paragraph(std::mem::take(&mut rows[1][1]))]);
            }
        }
        let mut provider = Images {
            size: None,
            rects: Vec::new(),
            opened: Vec::new(),
        };
        let paint = |provider: &mut Images, events| {
            provider.rects.clear();
            let mut output = context.run_ui(
                RawInput {
                    screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, SCREEN)),
                    events,
                    ..Default::default()
                },
                |ui| show_preview(ui, &document, &appearance(), colors(), provider),
            );
            output.textures_delta.clear();
            output
        };
        let mut heights = Vec::new();
        let mut memory = None;
        for (index, size) in [
            None,
            Some(INITIAL_SIZE),
            Some(TALL_SIZE),
            Some(INITIAL_SIZE),
        ]
        .into_iter()
        .enumerate()
        {
            provider.size = size;
            let output = paint(&mut provider, Vec::new());
            let edges = table_edges(&output);
            let (columns, rows) = if is_html {
                let mut columns = edges
                    .iter()
                    .filter_map(|points| (points[0].x == points[1].x).then_some(points[0].x))
                    .collect::<Vec<_>>();
                let mut rows = edges
                    .iter()
                    .filter_map(|points| (points[0].y == points[1].y).then_some(points[0].y))
                    .collect::<Vec<_>>();
                columns.sort_by(f32::total_cmp);
                columns.dedup();
                rows.sort_by(f32::total_cmp);
                rows.dedup();
                (columns, rows)
            } else {
                table_bounds(&edges, 2, 2)
            };
            heights.push(if has_caption {
                rows[0]
            } else {
                rows.last().unwrap() - rows[1]
            });
            if let Some(size) = size {
                assert_eq!(provider.rects.len(), 1);
                let rect = provider.rects[0];
                assert!(
                    (rect.width() - rect.height() * size.x / size.y).abs() <= TOLERANCE,
                    "image rect={rect:?}; requested={size:?}"
                );
                assert!(rect.left() + TOLERANCE >= columns[usize::from(!has_caption)]);
                assert!(rect.right() <= columns.last().unwrap() + TOLERANCE);
                if has_caption {
                    assert!(rect.bottom() <= rows[0] + TOLERANCE);
                    assert!(
                        (rect.center().x
                            - (columns[0] + columns.last().unwrap()) * CENTER_FRACTION)
                            .abs()
                            <= TOLERANCE
                    );
                } else {
                    assert!(rect.top() + TOLERANCE >= rows[1]);
                    assert!(rect.bottom() <= rows.last().unwrap() + TOLERANCE);
                }
            }
            if index == 1 {
                memory = Some(context.data(|data| data.len()))
            }
        }
        assert!(heights[TALL_INDEX] > heights[1]);
        assert_eq!(heights.last().unwrap(), &heights[1]);
        assert_eq!(memory.unwrap(), context.data(|data| data.len()));
        let position = provider.rects[0].center();
        for pressed in [true, false] {
            paint(
                &mut provider,
                vec![
                    egui::Event::PointerMoved(position),
                    egui::Event::PointerButton {
                        pos: position,
                        button: egui::PointerButton::Primary,
                        pressed,
                        modifiers: egui::Modifiers::NONE,
                    },
                ],
            );
        }
        assert_eq!(provider.opened, [TARGET]);
    }
}

#[test]
fn 표는_내용의_자연_너비를_쓰고_공간이_부족할_때만_단어를_줄바꿈한다() {
    const NARROW_WIDTH: f32 = 240.0;
    const WIDE_WIDTH: f32 = 560.0;
    const BODY: &str = "many words remain on one line in a wide viewport";
    let context = Context::default();
    let document = RichDocument {
        blocks: vec![Block::Table {
            layout: None,
            columns: vec![],
            header: vec![text("body"), text("state")],
            rows: vec![vec![text(BODY), text("ready")]],
        }],
    };
    for width in [WIDE_WIDTH, NARROW_WIDTH, WIDE_WIDTH] {
        let mut output = context.run_ui(
            RawInput {
                screen_rect: Some(Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(width, SCREEN.y),
                )),
                ..Default::default()
            },
            |ui| show_preview(ui, &document, &appearance(), colors(), &mut Preview),
        );
        output.textures_delta.clear();
        let galley = output
            .shapes
            .iter()
            .find_map(|shape| match &shape.shape {
                egui::Shape::Text(text) if text.galley.job.text == BODY => Some(&text.galley),
                _ => None,
            })
            .unwrap();
        if width == WIDE_WIDTH {
            assert_eq!(galley.rows.len(), 1);
        } else {
            assert!(galley.rows.len() > 1);
        }
    }
}

#[test]
fn 표의_최소_너비는_공백없는_단어를_보존하고_한중일_문장을_줄바꿈한다() {
    const NARROW_WIDTH: f32 = 240.0;
    const WORD_REPEAT: usize = 40;
    const CJK_REPEAT: usize = 8;
    let long_word = "unbroken".repeat(WORD_REPEAT);
    for (body, should_wrap) in [
        (long_word, false),
        ("한글문장".repeat(CJK_REPEAT), true),
        ("日本語文".repeat(CJK_REPEAT), true),
        ("汉字句子".repeat(CJK_REPEAT), true),
    ] {
        let context = Context::default();
        let document = RichDocument {
            blocks: vec![Block::Table {
                layout: None,
                columns: vec![],
                header: vec![text("body"), text("state")],
                rows: vec![vec![text(&body), text("ready")]],
            }],
        };
        let mut output = context.run_ui(
            RawInput {
                screen_rect: Some(Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(NARROW_WIDTH, SCREEN.y),
                )),
                ..Default::default()
            },
            |ui| show_preview(ui, &document, &appearance(), colors(), &mut Preview),
        );
        output.textures_delta.clear();
        let galley = output
            .shapes
            .iter()
            .find_map(|shape| match &shape.shape {
                egui::Shape::Text(text) if text.galley.job.text.replace('\n', "") == body => {
                    Some(&text.galley)
                }
                _ => None,
            })
            .unwrap();
        assert_eq!(galley.rows.len() > 1, should_wrap, "body={body}");
        if !should_wrap {
            let edges = table_edges(&output);
            assert!(edges.iter().any(|points| points[0].x > NARROW_WIDTH));
        }
    }
}

#[test]
fn 병합_셀의_내부_경계는_없고_제목과_본문은_병합_영역에_배치된다() {
    use taide_native_editor::documentation::{Alignment, TableCell, TableLayout};
    const COLUMN_COUNT: usize = 3;
    const ROW_COUNT: usize = 2;
    const MERGED_SPAN: usize = 2;
    const EDGE_COUNT: usize = 7;
    const TOLERANCE: f32 = 1.0;
    const NARROW_WIDTH: f32 = 180.0;
    const WIDE_WIDTH: f32 = 600.0;
    const CENTER_FRACTION: f32 = 0.5;
    let context = Context::default();
    let document = RichDocument {
        blocks: vec![Block::Table {
            columns: vec![],
            header: vec![],
            rows: vec![
                vec![text("wide"), text("tall")],
                vec![text("first"), text("second")],
            ],
            layout: Some(TableLayout {
                caption_blocks: None,
                caption: text("table caption"),
                column_count: COLUMN_COUNT,
                row_count: ROW_COUNT,
                cells: vec![
                    vec![
                        TableCell {
                            column: 0,
                            column_span: MERGED_SPAN,
                            row_span: 1,
                            alignment: Alignment::Center,
                            blocks: None,
                            header: false,
                        },
                        TableCell {
                            column: MERGED_SPAN,
                            column_span: 1,
                            row_span: MERGED_SPAN,
                            alignment: Alignment::Default,
                            blocks: None,
                            header: false,
                        },
                    ],
                    vec![
                        TableCell {
                            column: 0,
                            column_span: 1,
                            row_span: 1,
                            alignment: Alignment::Default,
                            blocks: None,
                            header: false,
                        },
                        TableCell {
                            column: 1,
                            column_span: 1,
                            row_span: 1,
                            alignment: Alignment::Default,
                            blocks: None,
                            header: false,
                        },
                    ],
                ],
            }),
        }],
    };
    let mut memory = None;
    for width in [SCREEN.x, NARROW_WIDTH, WIDE_WIDTH, SCREEN.x] {
        let mut output = context.run_ui(
            RawInput {
                screen_rect: Some(Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(width, SCREEN.y),
                )),
                ..Default::default()
            },
            |ui| show_preview(ui, &document, &appearance(), colors(), &mut Preview),
        );
        output.textures_delta.clear();
        let edges = table_edges(&output);
        assert_eq!(edges.len(), EDGE_COUNT, "edges={edges:?}");
        let mut columns = edges
            .iter()
            .filter_map(|points| (points[0].x == points[1].x).then_some(points[0].x))
            .collect::<Vec<_>>();
        let mut rows = edges
            .iter()
            .filter_map(|points| (points[0].y == points[1].y).then_some(points[0].y))
            .collect::<Vec<_>>();
        columns.sort_by(f32::total_cmp);
        columns.dedup();
        rows.sort_by(f32::total_cmp);
        rows.dedup();
        assert_eq!(columns.len(), COLUMN_COUNT + 1);
        assert_eq!(rows.len(), ROW_COUNT + 1);
        for points in [
            [
                egui::pos2(columns[0], rows[0]),
                egui::pos2(columns[COLUMN_COUNT], rows[0]),
            ],
            [
                egui::pos2(columns[0], rows[1]),
                egui::pos2(columns[MERGED_SPAN], rows[1]),
            ],
            [
                egui::pos2(columns[0], rows[ROW_COUNT]),
                egui::pos2(columns[COLUMN_COUNT], rows[ROW_COUNT]),
            ],
            [
                egui::pos2(columns[1], rows[1]),
                egui::pos2(columns[1], rows[ROW_COUNT]),
            ],
        ] {
            assert_eq!(edges.iter().filter(|edge| **edge == points).count(), 1)
        }
        let bounds = |label: &str| {
            output
                .shapes
                .iter()
                .find_map(|shape| match &shape.shape {
                    egui::Shape::Text(text) if text.galley.job.text == label => {
                        Some(Rect::from_min_size(text.pos, text.galley.size()))
                    }
                    _ => None,
                })
                .unwrap()
        };
        let caption = bounds("table caption");
        assert!(caption.bottom() <= rows[0] + TOLERANCE);
        assert!(
            (caption.center().x - (columns[0] + columns[COLUMN_COUNT]) * CENTER_FRACTION).abs()
                <= TOLERANCE
        );
        let wide = bounds("wide");
        assert!(
            (wide.center().x - (columns[0] + columns[MERGED_SPAN]) * CENTER_FRACTION).abs()
                <= TOLERANCE
        );
        let tall = bounds("tall");
        assert!(
            (tall.center().y - (rows[0] + rows[ROW_COUNT]) * CENTER_FRACTION).abs() <= TOLERANCE
        );
        for (label, column) in [("first", 0), ("second", 1)] {
            let rect = bounds(label);
            assert!(
                rect.left() + TOLERANCE >= columns[column]
                    && rect.right() <= columns[column + 1] + TOLERANCE
            );
            assert!(
                rect.top() + TOLERANCE >= rows[1] && rect.bottom() <= rows[ROW_COUNT] + TOLERANCE
            );
        }
        let count = context.data(|data| data.len());
        if let Some(memory) = memory {
            assert_eq!(count, memory)
        }
        memory = Some(count);
    }
}

#[test]
fn 작업_목록의_체크박스는_첫_줄에만_공간을_예약한다() {
    use taide_native_editor::documentation::{Alignment, Link, ListItem, TableCell, TableLayout};
    const WIDTH: f32 = 210.0;
    const INDENT: f32 = 20.0;
    const CENTER_FRACTION: f32 = 0.5;
    const TOLERANCE: f32 = 1.0;
    const BODY: &str =
        "many task words wrap across several lines and use the entire list item width";
    const TARGET: &str = "https://example.com/task";
    struct Links(Vec<String>);
    impl Provider for Links {
        fn open_link(&mut self, _: &Ui, target: &str) -> bool {
            self.0.push(target.into());
            true
        }
    }
    for centered in [false, true] {
        let list = Block::List {
            start: None,
            items: vec![ListItem {
                checked: Some(true),
                ordinal: None,
                marker_style: None,
                blocks: vec![Block::Inline(vec![Inline::Text(Span {
                    text: BODY.into(),
                    link: Some(Link {
                        target: TARGET.into(),
                        title: String::new(),
                    }),
                    ..Default::default()
                })])],
            }],
            style: Default::default(),
        };
        let body = if centered {
            Block::Table {
                columns: vec![],
                header: vec![],
                rows: vec![vec![text("table body")]],
                layout: Some(TableLayout {
                    caption: vec![],
                    caption_blocks: Some(vec![list]),
                    cells: vec![vec![TableCell {
                        column: 0,
                        column_span: 1,
                        row_span: 1,
                        alignment: Alignment::Default,
                        blocks: None,
                        header: false,
                    }]],
                    column_count: 1,
                    row_count: 1,
                }),
            }
        } else {
            list
        };
        let document = RichDocument {
            blocks: vec![Block::Inline(text("origin")), body],
        };
        let context = Context::default();
        let mut links = Links(vec![]);
        let paint = |links: &mut Links, events| {
            let mut output = context.run_ui(
                RawInput {
                    screen_rect: Some(Rect::from_min_size(
                        egui::Pos2::ZERO,
                        egui::vec2(WIDTH, SCREEN.y),
                    )),
                    events,
                    ..Default::default()
                },
                |ui| show_preview(ui, &document, &appearance(), colors(), links),
            );
            output.textures_delta.clear();
            output
        };
        let output = paint(&mut links, vec![]);
        let shape = output
            .shapes
            .iter()
            .find_map(|shape| match &shape.shape {
                egui::Shape::Text(text) if text.galley.job.text == BODY => Some(text),
                _ => None,
            })
            .unwrap();
        assert!(shape.galley.rows.len() > 1);
        let item_start = output
            .shapes
            .iter()
            .find_map(|shape| match &shape.shape {
                egui::Shape::Text(text) if text.galley.job.text == "origin" => {
                    Some(text.galley.rect.translate(text.pos.to_vec2()).left() + INDENT)
                }
                _ => None,
            })
            .unwrap();
        for row in shape.galley.rows.iter().skip(1) {
            let rect = row.rect().translate(shape.pos.to_vec2());
            if centered {
                let (columns, _) = table_bounds(&table_edges(&output), 1, 1);
                let center = (columns[0] + columns[1]) * CENTER_FRACTION + INDENT * CENTER_FRACTION;
                assert!((rect.center().x - center).abs() <= TOLERANCE);
            } else {
                assert!(
                    (rect.left() - item_start).abs() <= TOLERANCE,
                    "wrapped task line begins at {} instead of {item_start}",
                    rect.left()
                );
            }
        }
        let last = shape.galley.rows.last().unwrap();
        let link_point = last
            .glyphs
            .first()
            .unwrap()
            .logical_rect()
            .translate(shape.pos.to_vec2() + last.pos.to_vec2())
            .center();
        let checkbox = output
            .shapes
            .iter()
            .find_map(|shape| match &shape.shape {
                egui::Shape::Path(path)
                    if path.closed
                        && Rect::from_points(&path.points).size() == Vec2::splat(CHECKBOX_SIZE) =>
                {
                    Some(Rect::from_points(&path.points).center())
                }
                _ => None,
            })
            .unwrap();
        for (position, expected) in [(checkbox, 0), (link_point, 1)] {
            for pressed in [true, false] {
                paint(
                    &mut links,
                    vec![
                        egui::Event::PointerMoved(position),
                        egui::Event::PointerButton {
                            pos: position,
                            button: egui::PointerButton::Primary,
                            pressed,
                            modifiers: egui::Modifiers::NONE,
                        },
                    ],
                );
            }
            assert_eq!(
                links.0.len(),
                expected,
                "centered={centered}; checkbox={checkbox:?}; row={:?}; glyph={:?}; origin={:?}",
                shape.galley.rows[0].pos,
                shape.galley.rows[0].glyphs[0].pos,
                shape.pos
            );
        }
        assert_eq!(links.0, [TARGET]);
    }
}

#[test]
fn 미리보기_문단의_이미지는_앞뒤_텍스트와_독립된_블록으로_표시된다() {
    use taide_native_editor::documentation::ImageDimensions;
    const IMAGE: Vec2 = egui::vec2(40.0, 20.0);
    const EXPECTED_FLOW_HEIGHT: f32 = 65.5;
    const TOLERANCE: f32 = 1.0;
    struct Images(Option<Rect>);
    impl Provider for Images {
        fn open_link(&mut self, _: &Ui, _: &str) -> bool {
            false
        }
        fn image_size(&self, _: &str, _: ImageDimensions) -> Option<Vec2> {
            Some(IMAGE)
        }
        fn image(
            &mut self,
            ui: &mut Ui,
            _: &str,
            _: &str,
            _: ImageDimensions,
        ) -> Option<egui::Response> {
            let response = ui.allocate_exact_size(IMAGE, egui::Sense::hover()).1;
            self.0 = Some(response.rect);
            Some(response)
        }
    }
    let document = RichDocument {
        blocks: vec![Block::Paragraph(vec![
            Inline::Text(Span {
                text: "before".into(),
                ..Default::default()
            }),
            Inline::Image {
                source: "synthetic".into(),
                title: String::new(),
                alt: "image".into(),
                link: None,
                dimensions: Default::default(),
            },
            Inline::Text(Span {
                text: "after".into(),
                ..Default::default()
            }),
        ])],
    };
    let context = Context::default();
    let mut images = Images(None);
    let mut output = context.run_ui(
        RawInput {
            screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, SCREEN)),
            ..Default::default()
        },
        |ui| show_preview(ui, &document, &appearance(), colors(), &mut images),
    );
    output.textures_delta.clear();
    let bounds = |label: &str| {
        output
            .shapes
            .iter()
            .find_map(|shape| match &shape.shape {
                egui::Shape::Text(text) if text.galley.job.text == label => {
                    Some(text.galley.rect.translate(text.pos.to_vec2()))
                }
                _ => None,
            })
            .unwrap()
    };
    let image = images.0.unwrap();
    assert!(bounds("before").bottom() <= image.top());
    assert!(bounds("after").top() >= image.bottom());
    assert!(
        (bounds("after").bottom() - bounds("before").top() - EXPECTED_FLOW_HEIGHT).abs()
            <= TOLERANCE
    );
}

#[test]
fn 목록_본문은_마커_너비와_독립된_들여쓰기와_제목_정렬을_사용한다() {
    use taide_native_editor::documentation::{Alignment, ListItem, TableCell, TableLayout};
    const START: i64 = 9883;
    const INDENT: f32 = 20.0;
    const CENTER_FRACTION: f32 = 0.5;
    const TOLERANCE: f32 = 1.0;
    let list = |label: &str, start| Block::List {
        start,
        items: vec![ListItem {
            checked: None,
            ordinal: None,
            marker_style: None,
            blocks: vec![Block::Inline(text(label))],
        }],
        style: Default::default(),
    };
    let document = RichDocument {
        blocks: vec![
            Block::Table {
                columns: vec![],
                header: vec![],
                rows: vec![vec![text(
                    "wide body forces the caption to use a common column width",
                )]],
                layout: Some(TableLayout {
                    caption: vec![],
                    caption_blocks: Some(vec![
                        list("centered item", Some(START)),
                        Block::List {
                            start: None,
                            items: vec![ListItem {
                                checked: Some(false),
                                ordinal: None,
                                marker_style: None,
                                blocks: vec![Block::Inline(text("task item"))],
                            }],
                            style: Default::default(),
                        },
                        Block::Code {
                            language: String::new(),
                            text: "short\nlonger code line".into(),
                            style: Default::default(),
                        },
                    ]),
                    cells: vec![vec![TableCell {
                        column: 0,
                        column_span: 1,
                        row_span: 1,
                        alignment: Alignment::Default,
                        blocks: None,
                        header: false,
                    }]],
                    column_count: 1,
                    row_count: 1,
                }),
            },
            Block::Inline(text("origin")),
            list("short marker", Some(1)),
            list("wide marker", Some(START)),
        ],
    };
    let extra = [
        (
            3,
            "paragraph baseline",
            Block::Paragraph(text("paragraph baseline")),
        ),
        (
            4,
            "heading baseline",
            Block::Heading {
                level: 1,
                contents: text("heading baseline"),
            },
        ),
        (
            5,
            "code baseline",
            Block::Code {
                language: String::new(),
                text: "code baseline".into(),
                style: Default::default(),
            },
        ),
    ];
    let baseline_labels = extra
        .iter()
        .map(|(number, label, _)| (format!("{number}."), *label))
        .collect::<Vec<_>>();
    let document = RichDocument {
        blocks: document
            .blocks
            .into_iter()
            .chain(extra.into_iter().map(|(start, _, block)| Block::List {
                start: Some(start),
                items: vec![ListItem {
                    checked: None,
                    ordinal: None,
                    marker_style: None,
                    blocks: vec![block],
                }],
                style: Default::default(),
            }))
            .collect(),
    };
    let context = Context::default();
    let mut output = context.run_ui(
        RawInput {
            screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, SCREEN)),
            ..Default::default()
        },
        |ui| show_preview(ui, &document, &appearance(), colors(), &mut Preview),
    );
    output.textures_delta.clear();
    let bounds = |label: &str| {
        output
            .shapes
            .iter()
            .find_map(|shape| match &shape.shape {
                egui::Shape::Text(text) if text.galley.job.text == label => {
                    Some(text.galley.rect.translate(text.pos.to_vec2()))
                }
                _ => None,
            })
            .unwrap()
    };
    let baseline = |label: &str| {
        output
            .shapes
            .iter()
            .find_map(|shape| match &shape.shape {
                egui::Shape::Text(text) if text.galley.job.text == label => {
                    text.galley.rows.first().and_then(|row| {
                        row.glyphs
                            .first()
                            .map(|glyph| text.pos.y + row.pos.y + glyph.pos.y)
                    })
                }
                _ => None,
            })
            .unwrap()
    };
    for (marker, label) in baseline_labels {
        assert!(
            (baseline(&marker) - baseline(label)).abs() <= TOLERANCE,
            "{marker}/{label}"
        );
    }
    let origin = bounds("origin");
    for label in ["short marker", "wide marker"] {
        assert!(
            (bounds(label).left() - origin.left() - INDENT).abs() <= TOLERANCE,
            "{label}: {:?}",
            bounds(label)
        );
    }
    let (columns, _) = table_bounds(&table_edges(&output), 1, 1);
    let center = (columns[0] + columns[1]) * CENTER_FRACTION;
    let task_icon = output
        .shapes
        .iter()
        .find_map(|shape| match &shape.shape {
            egui::Shape::Path(path)
                if path.closed
                    && Rect::from_points(&path.points).size() == Vec2::splat(CHECKBOX_SIZE) =>
            {
                Some(Rect::from_points(&path.points))
            }
            _ => None,
        })
        .unwrap();
    assert!(
        (task_icon.union(bounds("task item")).center().x - center - INDENT * CENTER_FRACTION).abs()
            <= TOLERANCE
    );
    assert!(output.shapes.iter().any(|shape| matches!(&shape.shape, egui::Shape::Rect(rect) if rect.rect.size() == Vec2::splat(BULLET_SIZE))));
    assert!(
        (bounds("centered item").center().x - center - INDENT * CENTER_FRACTION).abs() <= TOLERANCE
    );
    let code = output
        .shapes
        .iter()
        .find_map(|shape| match &shape.shape {
            egui::Shape::Text(text) if text.galley.job.text == "short\nlonger code line" => {
                Some(text)
            }
            _ => None,
        })
        .unwrap();
    for row in &code.galley.rows {
        assert!((row.rect().translate(code.pos.to_vec2()).center().x - center).abs() <= TOLERANCE);
    }
}

#[test]
fn 복합_표_제목의_각_문단과_줄은_표의_중앙에_정렬된다() {
    use taide_native_editor::documentation::{Alignment, TableCell, TableLayout};
    const TOLERANCE: f32 = 1.0;
    const CENTER_FRACTION: f32 = 0.5;
    const WIDTHS: [f32; 2] = [210.0, 600.0];
    let context = Context::default();
    let document = RichDocument {
        blocks: vec![Block::Table {
            columns: vec![],
            header: vec![],
            rows: vec![vec![text("wide table body with several words")]],
            layout: Some(TableLayout {
                caption: vec![],
                caption_blocks: Some(vec![
                    Block::Paragraph(text("short")),
                    Block::Paragraph(vec![
                        Inline::Text(Span {
                            text: "long emphasized ".into(),
                            style: taide_native_editor::documentation::Style {
                                bold: true,
                                ..Default::default()
                            },
                            ..Default::default()
                        }),
                        Inline::Text(Span {
                            text: "caption paragraph wraps on a narrow table".into(),
                            ..Default::default()
                        }),
                    ]),
                ]),
                cells: vec![vec![TableCell {
                    column: 0,
                    column_span: 1,
                    row_span: 1,
                    alignment: Alignment::Default,
                    blocks: None,
                    header: false,
                }]],
                column_count: 1,
                row_count: 1,
            }),
        }],
    };
    for width in WIDTHS {
        let mut output = context.run_ui(
            RawInput {
                screen_rect: Some(Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(width, SCREEN.y),
                )),
                ..Default::default()
            },
            |ui| show_preview(ui, &document, &appearance(), colors(), &mut Preview),
        );
        output.textures_delta.clear();
        let (columns, rows) = table_bounds(&table_edges(&output), 1, 1);
        let center = (columns[0] + columns[1]) * CENTER_FRACTION;
        let mut paragraphs = 0;
        for shape in &output.shapes {
            if let egui::Shape::Text(text) = &shape.shape
                && matches!(
                    text.galley.job.text.as_str(),
                    "short" | "long emphasized caption paragraph wraps on a narrow table"
                )
            {
                paragraphs += 1;
                for row in &text.galley.rows {
                    let rect = row.rect().translate(text.pos.to_vec2());
                    assert!(
                        (rect.center().x - center).abs() <= TOLERANCE,
                        "caption row center {} != table {center}; {}",
                        rect.center().x,
                        text.galley.job.text
                    );
                    assert!(rect.bottom() <= rows[0]);
                }
            }
        }
        assert_eq!(paragraphs, 2);
    }
}

#[test]
fn 복합_제목의_여러줄_링크는_실제_문자_영역에서만_열린다() {
    use taide_native_editor::documentation::{Link, Style, TableLayout};
    const TARGET: &str = "https://example.com/rich-caption";
    const CAPTION: &str = "강조 prefix\ncaption link tail";
    struct Links(Vec<String>);
    impl Provider for Links {
        fn open_link(&mut self, _: &Ui, target: &str) -> bool {
            self.0.push(target.into());
            true
        }
    }
    let context = Context::default();
    let document = RichDocument {
        blocks: vec![Block::Table {
            columns: vec![],
            header: vec![],
            rows: vec![],
            layout: Some(TableLayout {
                caption: vec![],
                cells: vec![],
                column_count: 0,
                row_count: 0,
                caption_blocks: Some(vec![Block::Paragraph(vec![
                    Inline::Text(Span {
                        text: "강조 prefix".into(),
                        style: Style {
                            bold: true,
                            ..Default::default()
                        },
                        ..Default::default()
                    }),
                    Inline::Break,
                    Inline::Text(Span {
                        text: "caption link".into(),
                        link: Some(Link {
                            target: TARGET.into(),
                            title: "caption title".into(),
                        }),
                        ..Default::default()
                    }),
                    Inline::Text(Span {
                        text: " tail".into(),
                        ..Default::default()
                    }),
                ])]),
            }),
        }],
    };
    let mut links = Links(vec![]);
    let paint = |links: &mut Links, events| {
        let mut output = context.run_ui(
            RawInput {
                screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, SCREEN)),
                events,
                ..Default::default()
            },
            |ui| show_preview(ui, &document, &appearance(), colors(), links),
        );
        output.textures_delta.clear();
        output
    };
    let output = paint(&mut links, vec![]);
    let shape = output
        .shapes
        .iter()
        .find_map(|shape| match &shape.shape {
            egui::Shape::Text(text) if text.galley.job.text == CAPTION => Some(text),
            _ => None,
        })
        .unwrap();
    let prefix = shape.galley.rows[0].glyphs[0]
        .logical_rect()
        .translate(shape.pos.to_vec2() + shape.galley.rows[0].pos.to_vec2())
        .center();
    let link = shape.galley.rows[1].glyphs[0]
        .logical_rect()
        .translate(shape.pos.to_vec2() + shape.galley.rows[1].pos.to_vec2())
        .center();
    let tail = shape.galley.rows[1]
        .glyphs
        .last()
        .unwrap()
        .logical_rect()
        .translate(shape.pos.to_vec2() + shape.galley.rows[1].pos.to_vec2())
        .center();
    for (position, expected) in [(prefix, 0), (tail, 0), (link, 1)] {
        for pressed in [true, false] {
            paint(
                &mut links,
                vec![
                    egui::Event::PointerMoved(position),
                    egui::Event::PointerButton {
                        pos: position,
                        button: egui::PointerButton::Primary,
                        pressed,
                        modifiers: egui::Modifiers::NONE,
                    },
                ],
            );
        }
        assert_eq!(links.0.len(), expected);
    }
    assert_eq!(links.0, [TARGET]);
    assert!(table_edges(&output).is_empty());
}

#[test]
fn 셀이_없는_표의_제목도_표시하고_링크_id를_유지한다() {
    const TARGET: &str = "https://example.com/caption";
    const CAPTION: &str = "caption without cells";
    struct Links(Vec<String>);
    impl Provider for Links {
        fn open_link(&mut self, _: &Ui, target: &str) -> bool {
            self.0.push(target.into());
            true
        }
    }
    let context = Context::default();
    let document = RichDocument {
        blocks: vec![Block::Table {
            columns: vec![],
            header: vec![],
            rows: vec![],
            layout: Some(taide_native_editor::documentation::TableLayout {
                caption_blocks: None,
                caption: vec![Inline::Text(Span {
                    text: CAPTION.into(),
                    link: Some(taide_native_editor::documentation::Link {
                        target: TARGET.into(),
                        title: String::new(),
                    }),
                    ..Default::default()
                })],
                cells: vec![],
                column_count: 0,
                row_count: 0,
            }),
        }],
    };
    let mut links = Links(Vec::new());
    let paint = |links: &mut Links, events| {
        let mut output = context.run_ui(
            RawInput {
                screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, SCREEN)),
                events,
                ..Default::default()
            },
            |ui| show_preview(ui, &document, &appearance(), colors(), links),
        );
        output.textures_delta.clear();
        output
    };
    let output = paint(&mut links, Vec::new());
    let position = output
        .shapes
        .iter()
        .find_map(|shape| match &shape.shape {
            egui::Shape::Text(text) if text.galley.job.text == CAPTION => {
                Some(Rect::from_min_size(text.pos, text.galley.size()).center())
            }
            _ => None,
        })
        .unwrap();
    assert!(table_edges(&output).is_empty());
    for pressed in [true, false] {
        paint(
            &mut links,
            vec![
                egui::Event::PointerMoved(position),
                egui::Event::PointerButton {
                    pos: position,
                    button: egui::PointerButton::Primary,
                    pressed,
                    modifiers: egui::Modifiers::NONE,
                },
            ],
        );
    }
    assert_eq!(links.0, [TARGET]);
}

#[test]
fn 순서_목록은_음수에서_0을_거쳐_증가하고_큰_번호에서도_overflow하지_않는다() {
    const NEGATIVE_START: i64 = -1;
    let context = Context::default();
    let document = RichDocument {
        blocks: vec![Block::List {
            style: Default::default(),
            start: Some(NEGATIVE_START),
            items: vec![
                taide_native_editor::documentation::ListItem {
                    checked: None,
                    ordinal: None,
                    marker_style: None,
                    blocks: vec![Block::Paragraph(text("first"))],
                },
                taide_native_editor::documentation::ListItem {
                    checked: None,
                    ordinal: None,
                    marker_style: None,
                    blocks: vec![Block::Paragraph(text("second"))],
                },
                taide_native_editor::documentation::ListItem {
                    checked: None,
                    ordinal: None,
                    marker_style: None,
                    blocks: vec![Block::Paragraph(text("third"))],
                },
            ],
        }],
    };
    let mut output = context.run_ui(
        RawInput {
            screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, SCREEN)),
            ..Default::default()
        },
        |ui| {
            show_preview(ui, &document, &appearance(), colors(), &mut Preview);
        },
    );
    output.textures_delta.clear();
    for number in ["-1.", "0.", "1."] {
        assert!(output.shapes.iter().any(|shape| matches!(&shape.shape, egui::Shape::Text(text) if text.galley.job.text == number)));
    }
    assert_eq!(
        taide_native_editor::documentation::list_ordinal(i64::MAX, 1),
        i64::MAX
    );
}

#[test]
fn 항목별_ordinal은_미리보기와_일반_표시에서_역순과_번호_재지정을_보존한다() {
    const ORDINALS: [i64; 3] = [3, -4, -5];
    let document = RichDocument {
        blocks: vec![Block::List {
            style: Default::default(),
            start: Some(ORDINALS[0]),
            items: ORDINALS
                .into_iter()
                .map(|ordinal| taide_native_editor::documentation::ListItem {
                    checked: None,
                    ordinal: Some(ordinal),
                    marker_style: None,
                    blocks: vec![Block::Paragraph(text("item"))],
                })
                .collect(),
        }],
    };
    for is_preview in [false, true] {
        let context = Context::default();
        let mut output = context.run_ui(
            RawInput {
                screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, SCREEN)),
                ..Default::default()
            },
            |ui| {
                if is_preview {
                    show_preview(ui, &document, &appearance(), colors(), &mut Preview);
                    return;
                }
                show(ui, &document, &appearance(), colors(), &mut Preview);
            },
        );
        output.textures_delta.clear();
        for ordinal in ORDINALS {
            let number = format!("{ordinal}.");
            assert!(output.shapes.iter().any(|shape| matches!(&shape.shape, egui::Shape::Text(text) if text.galley.job.text == number)));
        }
    }
}

#[test]
fn 항목별_type은_두_표시에서_번호_도형_생략을_그린다() {
    use taide_native_editor::documentation::{ListItem, ListMarkerStyle};
    const ORDINAL: i64 = 27;
    let styles = [
        (ListMarkerStyle::UpperAlpha, Some("AA.")),
        (ListMarkerStyle::LowerRoman, Some("xxvii.")),
        (ListMarkerStyle::Circle, Some("\u{25e6}")),
        (ListMarkerStyle::Square, Some("\u{25aa}")),
        (ListMarkerStyle::None, None),
    ];
    for is_preview in [false, true] {
        for (style, marker) in styles {
            let document = RichDocument {
                blocks: vec![Block::List {
                    style: Default::default(),
                    start: None,
                    items: vec![ListItem {
                        checked: None,
                        ordinal: Some(ORDINAL),
                        marker_style: Some(style),
                        blocks: vec![Block::Paragraph(text("typed item"))],
                    }],
                }],
            };
            let context = Context::default();
            let mut output = context.run_ui(
                RawInput {
                    screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, SCREEN)),
                    ..Default::default()
                },
                |ui| {
                    if is_preview {
                        show_preview(ui, &document, &appearance(), colors(), &mut Preview);
                        return;
                    }
                    show(ui, &document, &appearance(), colors(), &mut Preview);
                },
            );
            output.textures_delta.clear();
            let labels = output
                .shapes
                .iter()
                .filter_map(|shape| match &shape.shape {
                    egui::Shape::Text(text) => Some(text.galley.job.text.as_str()),
                    _ => None,
                })
                .collect::<Vec<_>>();
            assert!(labels.contains(&"typed item"));
            let is_bullet = matches!(style, ListMarkerStyle::Circle | ListMarkerStyle::Square);
            if is_preview && is_bullet {
                assert!(output.shapes.iter().any(|shape| matches!(&shape.shape, egui::Shape::Rect(rect) if rect.rect.size() == Vec2::splat(BULLET_SIZE))));
            } else if let Some(marker) = marker {
                assert!(labels.contains(&marker));
            } else {
                assert_eq!(labels, vec!["typed item"]);
            }
        }
    }
}

fn text_rect(output: &egui::FullOutput, label: &str) -> Rect {
    output
        .shapes
        .iter()
        .find_map(|shape| match &shape.shape {
            egui::Shape::Text(text) if text.galley.job.text == label => {
                Some(Rect::from_min_size(text.pos, text.galley.size()))
            }
            _ => None,
        })
        .unwrap_or_else(|| panic!("{label}"))
}

#[test]
fn 미리보기_br은_같은_문단의_다음_줄에서_시작하고_연속_br은_빈_줄을_남긴다() {
    let document = RichDocument {
        blocks: vec![Block::Paragraph(
            [
                text("first line"),
                vec![Inline::Break],
                text("second line"),
                vec![Inline::Break, Inline::Break],
                text("fourth line"),
            ]
            .concat(),
        )],
    };
    let context = Context::default();
    let mut output = context.run_ui(
        RawInput {
            screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, SCREEN)),
            ..Default::default()
        },
        |ui| show_preview(ui, &document, &appearance(), colors(), &mut Preview),
    );
    output.textures_delta.clear();
    let first = text_rect(&output, "first line");
    let second = text_rect(&output, "second line");
    let fourth = text_rect(&output, "fourth line");
    let pixel = 1.0 / context.pixels_per_point();
    assert_eq!(second.left(), first.left());
    assert_eq!(fourth.left(), first.left());
    for (advance, lines) in [
        (second.top() - first.top(), 1.0),
        (fourth.top() - second.top(), 2.0),
    ] {
        assert!(
            (advance - lines * PARAGRAPH_LINE_HEIGHT).abs() <= pixel,
            "advance={advance} lines={lines}"
        );
    }
}

#[test]
fn 미리보기_글이_없는_목록_항목도_번호와_점과_체크_상자마다_한_줄을_차지한다() {
    use taide_native_editor::documentation::ListItem;
    const LINE_HEIGHT: f32 = 20.0;
    const FIRST: &str = "first item";
    const THIRD: &str = "third item";
    const AFTER: &str = "after the list";
    let item = |checked, blocks| ListItem {
        checked,
        ordinal: None,
        marker_style: None,
        blocks,
    };
    for (start, checked) in [(Some(1), None), (None, None), (None, Some(false))] {
        for empty in [vec![], vec![Block::Inline(vec![])]] {
            let document = RichDocument {
                blocks: vec![
                    Block::List {
                        start,
                        items: vec![
                            item(checked, vec![Block::Inline(text(FIRST))]),
                            item(checked, empty.clone()),
                            item(checked, vec![Block::Inline(text(THIRD))]),
                            item(checked, empty.clone()),
                        ],
                        style: Default::default(),
                    },
                    Block::Inline(text(AFTER)),
                ],
            };
            let output = paint_preview(&Context::default(), Some(&document), Vec::new());
            let top = |label: &str| text_rect(&output, label).top();
            let case = format!("start={start:?} checked={checked:?} empty={empty:?}");
            assert_eq!(top(THIRD) - top(FIRST), LINE_HEIGHT * 2.0, "{case}");
            assert_eq!(top(AFTER) - top(THIRD), LINE_HEIGHT * 2.0, "{case}");
            if start.is_some() {
                assert_eq!(top("2.") - top("1."), LINE_HEIGHT, "{case}");
                assert_eq!(top("4.") - top("1."), LINE_HEIGHT * 3.0, "{case}");
            }
            if checked.is_some() {
                let boxes = output
                    .shapes
                    .iter()
                    .filter(|shape| {
                        matches!(&shape.shape, egui::Shape::Path(path)
                            if path.closed
                                && Rect::from_points(&path.points).size()
                                    == Vec2::splat(CHECKBOX_SIZE))
                    })
                    .count();
                assert!(boxes >= 4, "{case}: {boxes}");
            }
        }
    }
}

#[test]
fn 미리보기_첫_블록은_자기_위_여백만_쓰고_표와_목록은_여백이_없다() {
    use taide_native_editor::documentation::{Alignment, ListItem};
    const PARAGRAPH_MARGIN: f32 = 8.0;
    const LARGE_HEADING_MARGIN: f32 = 16.0;
    const SMALL_HEADING_MARGIN: f32 = 12.0;
    const RULE_MARGIN: f32 = 16.0;
    const RENDER_PASSES: usize = 2;
    let cases = [
        (Block::Paragraph(text("first")), PARAGRAPH_MARGIN),
        (
            Block::Heading {
                level: 1,
                contents: text("first"),
            },
            LARGE_HEADING_MARGIN,
        ),
        (
            Block::Heading {
                level: 3,
                contents: text("first"),
            },
            SMALL_HEADING_MARGIN,
        ),
        (
            Block::Code {
                language: String::new(),
                text: "first".into(),
                style: Default::default(),
            },
            PARAGRAPH_MARGIN,
        ),
        (Block::Rule, RULE_MARGIN),
        (
            Block::Quote(vec![Block::Paragraph(text("first"))]),
            PARAGRAPH_MARGIN,
        ),
        (
            Block::List {
                start: None,
                items: vec![ListItem {
                    checked: None,
                    ordinal: None,
                    marker_style: None,
                    blocks: vec![Block::Inline(text("first"))],
                }],
                style: Default::default(),
            },
            0.0,
        ),
        (
            Block::Table {
                columns: vec![Alignment::Default],
                header: vec![text("first")],
                rows: vec![vec![text("cell")]],
                layout: None,
            },
            0.0,
        ),
    ];
    for (block, margin) in cases {
        let document = RichDocument {
            blocks: vec![block, Block::Paragraph(text("after"))],
        };
        let context = Context::default();
        let mut origin = 0.0;
        let mut block_rects = Vec::new();
        for _ in 0..RENDER_PASSES {
            let mut output = context.run_ui(
                RawInput {
                    screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, SCREEN)),
                    ..Default::default()
                },
                |ui| {
                    origin = ui.max_rect().top();
                    block_rects =
                        show_preview_blocks(ui, &document, &appearance(), colors(), &mut Preview);
                },
            );
            output.textures_delta.clear();
        }
        assert_eq!(block_rects.len(), 2, "{:?}", document.blocks[0]);
        assert_eq!(
            block_rects[0].top() - origin,
            margin,
            "{:?}",
            document.blocks[0]
        );
    }
}

#[test]
fn 미리보기_목록은_list와_listitem_접근성_역할로_항목을_묶는다() {
    use egui::accesskit::Role;
    use taide_native_editor::documentation::ListItem;
    let item = |label: &str, blocks: Vec<Block>| ListItem {
        checked: None,
        ordinal: None,
        marker_style: None,
        blocks: [vec![Block::Inline(text(label))], blocks].concat(),
    };
    let document = RichDocument {
        blocks: vec![Block::List {
            start: None,
            items: vec![
                item(
                    "outer first",
                    vec![Block::List {
                        start: Some(1),
                        items: vec![item("nested", Vec::new())],
                        style: Default::default(),
                    }],
                ),
                item("outer second", Vec::new()),
            ],
            style: Default::default(),
        }],
    };
    let context = Context::default();
    context.enable_accesskit();
    let mut output = context.run_ui(
        RawInput {
            screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, SCREEN)),
            ..Default::default()
        },
        |ui| show_preview(ui, &document, &appearance(), colors(), &mut Preview),
    );
    output.textures_delta.clear();
    let tree = output.platform_output.accesskit_update.as_ref().unwrap();
    let nodes = tree
        .nodes
        .iter()
        .map(|(id, node)| (*id, node))
        .collect::<std::collections::HashMap<_, _>>();
    let mut item_counts = tree
        .nodes
        .iter()
        .filter(|(_, node)| node.role() == Role::List)
        .map(|(_, list)| {
            assert!(
                list.children()
                    .iter()
                    .all(|child| nodes[child].role() == Role::ListItem)
            );
            list.children().len()
        })
        .collect::<Vec<_>>();
    item_counts.sort_unstable();
    assert_eq!(item_counts, vec![1, 2]);
    assert!(
        tree.nodes
            .iter()
            .filter(|(_, node)| node.role() == Role::ListItem)
            .all(|(_, item)| !item.children().is_empty())
    );
}

#[test]
fn 미리보기_표는_table_row와_머리_셀_데이터_셀_접근성_역할로_행과_병합_셀을_묶는다() {
    use egui::accesskit::Role;
    use taide_native_editor::documentation::{Alignment, TableCell, TableLayout};
    const COLUMN_COUNT: usize = 2;
    const ROW_COUNT: usize = 3;
    const MERGED_SPAN: usize = 2;
    const SETTLED_FRAMES: usize = 2;
    let cell = |column, row_span, header| TableCell {
        column,
        column_span: 1,
        row_span,
        alignment: Alignment::Default,
        blocks: None,
        header,
    };
    let document = RichDocument {
        blocks: vec![Block::Table {
            columns: vec![],
            header: vec![],
            rows: vec![
                vec![text("first head"), text("second head")],
                vec![text("tall data"), text("plain data")],
                vec![text("last data")],
            ],
            layout: Some(TableLayout {
                caption_blocks: None,
                caption: text("table caption"),
                column_count: COLUMN_COUNT,
                row_count: ROW_COUNT,
                cells: vec![
                    vec![cell(0, 1, true), cell(1, 1, true)],
                    vec![cell(0, MERGED_SPAN, false), cell(1, 1, false)],
                    vec![cell(1, 1, false)],
                ],
            }),
        }],
    };
    let context = Context::default();
    context.enable_accesskit();
    let mut update = None;
    for _ in 0..SETTLED_FRAMES {
        let mut output = context.run_ui(
            RawInput {
                screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, SCREEN)),
                ..Default::default()
            },
            |ui| show_preview(ui, &document, &appearance(), colors(), &mut Preview),
        );
        output.textures_delta.clear();
        update = output.platform_output.accesskit_update;
    }
    let tree = update.unwrap();
    let nodes = tree
        .nodes
        .iter()
        .map(|(id, node)| (*id, node))
        .collect::<std::collections::HashMap<_, _>>();
    let tables = tree
        .nodes
        .iter()
        .filter(|(_, node)| node.role() == Role::Table)
        .map(|(_, node)| node)
        .collect::<Vec<_>>();
    assert_eq!(tables.len(), 1);
    assert_eq!(tables[0].row_count(), Some(ROW_COUNT));
    assert_eq!(tables[0].column_count(), Some(COLUMN_COUNT));
    let rows = tables[0]
        .children()
        .iter()
        .map(|child| nodes[child])
        .filter(|node| node.role() == Role::Row)
        .collect::<Vec<_>>();
    assert_eq!(
        rows.iter().map(|row| row.row_index()).collect::<Vec<_>>(),
        (0..ROW_COUNT).map(Some).collect::<Vec<_>>()
    );
    let cells = rows
        .iter()
        .map(|row| {
            row.children()
                .iter()
                .map(|child| {
                    let cell = nodes[child];
                    (
                        cell.role(),
                        cell.row_index(),
                        cell.column_index(),
                        cell.row_span(),
                        cell.column_span(),
                        !cell.children().is_empty(),
                    )
                })
                .collect::<Vec<_>>()
        })
        .collect::<Vec<_>>();
    let one = Some(1);
    assert_eq!(
        cells,
        vec![
            vec![
                (Role::ColumnHeader, Some(0), Some(0), one, one, true),
                (Role::ColumnHeader, Some(0), Some(1), one, one, true),
            ],
            vec![
                (Role::Cell, Some(1), Some(0), Some(MERGED_SPAN), one, true),
                (Role::Cell, Some(1), Some(1), one, one, true),
            ],
            vec![(Role::Cell, Some(2), Some(1), one, one, true)],
        ]
    );
}

fn code_fragments(output: &egui::FullOutput) -> Vec<(usize, egui::epaint::RectShape)> {
    fn collect(
        shape: &egui::Shape,
        index: usize,
        found: &mut Vec<(usize, egui::epaint::RectShape)>,
    ) {
        match shape {
            egui::Shape::Rect(rect) if rect.fill == colors().code_background => {
                found.push((index, rect.clone()))
            }
            egui::Shape::Vec(shapes) => {
                for shape in shapes {
                    collect(shape, index, found)
                }
            }
            _ => {}
        }
    }
    let mut found = Vec::new();
    for (index, shape) in output.shapes.iter().enumerate() {
        collect(&shape.shape, index, &mut found);
    }
    found
}

fn glyph_rects(output: &egui::FullOutput, label: &str) -> Vec<Rect> {
    let mut rects = Vec::new();
    for shape in &output.shapes {
        let egui::Shape::Text(text) = &shape.shape else {
            continue;
        };
        if text.galley.job.text != label {
            continue;
        }
        for row in &text.galley.rows {
            for glyph in row.glyphs.iter().filter(|glyph| !glyph.chr.is_whitespace()) {
                rects.push(content_rect(glyph).translate(text.pos.to_vec2() + row.pos.to_vec2()));
            }
        }
    }
    rects
}

fn content_rect(glyph: &egui::epaint::text::Glyph) -> Rect {
    Rect::from_min_size(
        glyph.pos - egui::vec2(0.0, glyph.font_ascent),
        egui::vec2(glyph.advance_width, glyph.font_height),
    )
}

#[test]
fn 미리보기_줄을_넘는_혼합_code는_줄마다_배경을_나누고_시작과_끝_조각만_여백과_둥근_모서리를_쓴다()
{
    use taide_native_editor::documentation::Style;
    const PADDING_X: f32 = 4.0;
    const PADDING_Y: f32 = 2.0;
    const RADIUS: u8 = 4;
    const LEAD: &str = "lead ";
    const REGULAR: &str = "alpha beta gamma delta epsilon zeta ";
    const BOLD: &str = "eta theta iota kappa lambda mu nu xi omicron pi rho sigma tau";
    let code = |label: &str, bold| {
        Inline::Text(Span {
            text: label.into(),
            style: Style {
                code: true,
                bold,
                ..Default::default()
            },
            code_element: Some(0),
            ..Default::default()
        })
    };
    let document = RichDocument {
        blocks: vec![Block::Paragraph(
            [text(LEAD), vec![code(REGULAR, false), code(BOLD, true)]].concat(),
        )],
    };
    let context = Context::default();
    let mut output = context.run_ui(
        RawInput {
            screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, SCREEN)),
            ..Default::default()
        },
        |ui| show_preview(ui, &document, &appearance(), colors(), &mut Preview),
    );
    output.textures_delta.clear();
    let pixel = 1.0 / context.pixels_per_point();
    let mut fragments = code_fragments(&output)
        .into_iter()
        .map(|(_, shape)| shape)
        .collect::<Vec<_>>();
    fragments.sort_by(|left, right| left.rect.top().total_cmp(&right.rect.top()));
    assert!(fragments.len() >= 2, "{fragments:?}");
    let glyphs = [glyph_rects(&output, REGULAR), glyph_rects(&output, BOLD)].concat();
    let lead = glyph_rects(&output, LEAD)[0];
    let last_index = fragments.len() - 1;
    for (index, fragment) in fragments.iter().enumerate() {
        let is_first = index == 0;
        let is_last = index == last_index;
        let radius = fragment.corner_radius;
        assert_eq!(
            [radius.nw, radius.sw, radius.ne, radius.se],
            [
                if is_first { RADIUS } else { 0 },
                if is_first { RADIUS } else { 0 },
                if is_last { RADIUS } else { 0 },
                if is_last { RADIUS } else { 0 },
            ],
            "fragment {index}"
        );
        let line = glyphs
            .iter()
            .filter(|glyph| fragment.rect.y_range().contains(glyph.center().y))
            .fold(Rect::NOTHING, |line, glyph| line.union(*glyph));
        assert!(line.is_positive(), "fragment {index} has no glyphs");
        let expected = Rect::from_min_max(
            egui::pos2(
                line.left() - if is_first { PADDING_X } else { 0.0 },
                line.top() - PADDING_Y,
            ),
            egui::pos2(
                line.right() + if is_last { PADDING_X } else { 0.0 },
                line.bottom() + PADDING_Y,
            ),
        );
        for (actual, expected) in [
            (fragment.rect.left(), expected.left()),
            (fragment.rect.top(), expected.top()),
            (fragment.rect.right(), expected.right()),
            (fragment.rect.bottom(), expected.bottom()),
        ] {
            assert!(
                (actual - expected).abs() <= pixel,
                "fragment {index}: {:?} != {expected:?}",
                fragment.rect
            );
        }
    }
    for pair in fragments.windows(2) {
        assert!(
            pair[1].rect.top() >= pair[0].rect.bottom(),
            "{:?} overlaps {:?}",
            pair[0].rect,
            pair[1].rect
        );
        assert!((pair[1].rect.left() - lead.left()).abs() <= pixel);
    }
    assert!(glyphs.iter().all(|glyph| {
        fragments
            .iter()
            .any(|fragment| fragment.rect.contains_rect(*glyph))
    }));
}

fn text_shape(output: &egui::FullOutput, label: &str) -> (usize, Rect, f32) {
    output
        .shapes
        .iter()
        .enumerate()
        .find_map(|(index, shape)| match &shape.shape {
            egui::Shape::Text(text) if text.galley.job.text == label => {
                let row = &text.galley.rows[0];
                Some((
                    index,
                    Rect::from_min_size(text.pos, text.galley.size()),
                    text.pos.x + row.pos.x + row.glyphs[0].pos.x,
                ))
            }
            _ => None,
        })
        .unwrap_or_else(|| panic!("{label}"))
}

#[test]
fn 미리보기_중첩_code는_바깥_상자_안에_안쪽_상자를_그리고_상자마다_시작과_끝에_여백을_둔다() {
    use taide_native_editor::documentation::Style;
    const PADDING_X: f32 = 4.0;
    const RADIUS: u8 = 4;
    let code = |label: &str, element, parent| {
        Inline::Text(Span {
            text: label.into(),
            style: Style {
                code: true,
                ..Default::default()
            },
            code_element: Some(element),
            code_parent: parent,
            ..Default::default()
        })
    };
    let document = RichDocument {
        blocks: vec![Block::Paragraph(
            [
                text("before "),
                vec![
                    code("outer ", 0, None),
                    code("inner", 1, Some(0)),
                    code(" tail", 0, None),
                ],
            ]
            .concat(),
        )],
    };
    let context = Context::default();
    let mut output = context.run_ui(
        RawInput {
            screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, SCREEN)),
            ..Default::default()
        },
        |ui| show_preview(ui, &document, &appearance(), colors(), &mut Preview),
    );
    output.textures_delta.clear();
    let pixel = 1.0 / context.pixels_per_point();
    let mut fragments = code_fragments(&output);
    assert_eq!(fragments.len(), 2, "{fragments:?}");
    fragments.sort_by(|left, right| left.1.rect.left().total_cmp(&right.1.rect.left()));
    let (outer_index, outer) = (fragments[0].0, &fragments[0].1);
    let (inner_index, inner) = (fragments[1].0, &fragments[1].1);
    for fragment in [outer, inner] {
        assert_eq!(fragment.corner_radius, egui::CornerRadius::same(RADIUS));
    }
    let (outer_text_index, outer_text, outer_pen) = text_shape(&output, "outer ");
    let (inner_text_index, inner_text, inner_pen) = text_shape(&output, "inner");
    let (_, tail_text, tail_pen) = text_shape(&output, " tail");
    for (actual, expected) in [
        (outer.rect.left(), outer_pen - PADDING_X),
        (inner.rect.left(), outer_text.right()),
        (inner_pen, inner.rect.left() + PADDING_X),
        (inner.rect.right(), inner_text.right() + PADDING_X),
        (tail_pen, inner.rect.right()),
        (outer.rect.right(), tail_text.right() + PADDING_X),
        (inner.rect.top(), outer.rect.top()),
        (inner.rect.bottom(), outer.rect.bottom()),
    ] {
        assert!(
            (actual - expected).abs() <= pixel,
            "{actual} != {expected}: outer={:?} inner={:?}",
            outer.rect,
            inner.rect
        );
    }
    assert!(outer_index < outer_text_index);
    assert!(outer_index < inner_index);
    assert!(inner_index < inner_text_index);
}

#[test]
fn 미리보기_raw_input은_text와_button을_테두리와_배경_없는_상자로_checkbox와_radio를_기본_모양으로_그린다()
 {
    use egui::accesskit::{Role, Toggled};
    use taide_native_editor::documentation::InputKind;
    const DEFAULT_SIZE: u32 = 20;
    const SHORT_SIZE: u32 = 5;
    const PLACEHOLDER_OPACITY: f32 = 0.5;
    const TYPED: &str = "typed";
    const HINT: &str = "hint";
    const SEND: &str = "Send";
    let input = |kind, checked, value: &str, placeholder: &str, size| Inline::Input {
        kind,
        checked,
        value: value.into(),
        placeholder: placeholder.into(),
        size,
    };
    let document = RichDocument {
        blocks: vec![Block::Paragraph(
            [
                text("name "),
                vec![input(InputKind::Text, false, TYPED, "", DEFAULT_SIZE)],
                text(" "),
                vec![
                    input(InputKind::Text, false, "", HINT, SHORT_SIZE),
                    input(InputKind::Button, false, SEND, "", DEFAULT_SIZE),
                    input(InputKind::Checkbox, true, "", "", DEFAULT_SIZE),
                    input(InputKind::Radio, false, "", "", DEFAULT_SIZE),
                ],
                text(" end"),
            ]
            .concat(),
        )],
    };
    let context = Context::default();
    context.enable_accesskit();
    let mut zero_width = 0.0;
    let mut output = context.run_ui(
        RawInput {
            screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, SCREEN)),
            ..Default::default()
        },
        |ui| {
            zero_width = ui.fonts_mut(|fonts| {
                fonts
                    .layout_no_wrap(
                        "0".into(),
                        FontId::proportional(PARAGRAPH_SIZE),
                        Color32::WHITE,
                    )
                    .size()
                    .x
            });
            show_preview(ui, &document, &appearance(), colors(), &mut Preview)
        },
    );
    output.textures_delta.clear();
    let pixel = 1.0 / context.pixels_per_point();
    for (label, color) in [
        (TYPED, colors().foreground),
        (
            HINT,
            colors().foreground.gamma_multiply(PLACEHOLDER_OPACITY),
        ),
        (SEND, colors().foreground),
    ] {
        let shape = output
            .shapes
            .iter()
            .find_map(|shape| match &shape.shape {
                egui::Shape::Text(text) if text.galley.job.text == label => Some(text),
                _ => None,
            })
            .unwrap_or_else(|| panic!("{label}"));
        assert_eq!(shape.fallback_color, color, "{label}");
        let center = Rect::from_min_size(shape.pos, shape.galley.size()).center();
        assert!(
            !output.shapes.iter().any(|shape| matches!(&shape.shape, egui::Shape::Rect(rect) if rect.rect.contains(center))),
            "{label} has a box"
        );
    }
    let tree = output.platform_output.accesskit_update.as_ref().unwrap();
    let nodes = |role| {
        tree.nodes
            .iter()
            .filter(move |(_, node)| node.role() == role)
            .map(|(_, node)| node)
            .collect::<Vec<_>>()
    };
    let mut text_inputs = nodes(Role::TextInput)
        .into_iter()
        .map(|node| {
            let bounds = node.bounds().unwrap();
            (
                node.value().unwrap_or_default().to_owned(),
                node.placeholder().unwrap_or_default().to_owned(),
                (bounds.x1 - bounds.x0) as f32,
                node.is_disabled(),
            )
        })
        .collect::<Vec<_>>();
    text_inputs.sort_by(|left, right| left.0.cmp(&right.0));
    assert_eq!(text_inputs.len(), 2);
    for ((value, placeholder, width, is_disabled), (expected_value, expected_placeholder, size)) in
        text_inputs
            .into_iter()
            .zip([("", HINT, SHORT_SIZE), (TYPED, "", DEFAULT_SIZE)])
    {
        assert_eq!(value, expected_value);
        assert_eq!(placeholder, expected_placeholder);
        assert!(is_disabled);
        assert!(
            (width - zero_width * size as f32).abs() <= pixel,
            "{width} for size {size}"
        );
    }
    let buttons = nodes(Role::Button);
    assert_eq!(buttons.len(), 1);
    assert_eq!(buttons[0].label(), Some(SEND));
    let checkboxes = nodes(Role::CheckBox);
    assert_eq!(checkboxes.len(), 1);
    assert_eq!(checkboxes[0].toggled(), Some(Toggled::True));
    assert!(checkboxes[0].is_disabled());
    let radios = nodes(Role::RadioButton);
    assert_eq!(radios.len(), 1);
    assert_eq!(radios[0].toggled(), Some(Toggled::False));
    assert!(radios[0].is_disabled());
    let name = text_shape(&output, "name ").1;
    let end = text_shape(&output, " end").1;
    assert!(
        (end.top() - name.top()).abs() <= pixel,
        "inputs stay on one line"
    );
}

#[test]
fn 미리보기_details는_접힌_summary와_펼침_표식을_그리고_클릭으로_토글하며_내용이_바뀌면_open_속성으로_돌아간다()
 {
    const CLOSED_MARKER: char = '\u{25b8}';
    const OPEN_MARKER: char = '\u{25be}';
    const PARAGRAPH_MARGIN: f32 = 8.0;
    const SUMMARY: &str = "Summary line";
    const BODY: &str = "Hidden body";
    let details = |open, after: &str| RichDocument {
        blocks: vec![
            Block::Details {
                summary: text(SUMMARY),
                body: vec![Block::Paragraph(text(BODY))],
                open,
            },
            Block::Paragraph(text(after)),
        ],
    };
    let context = Context::default();
    let paint = |document: &RichDocument, events: Vec<egui::Event>| {
        let mut output = context.run_ui(
            RawInput {
                screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, SCREEN)),
                events,
                ..Default::default()
            },
            |ui| show_preview(ui, document, &appearance(), colors(), &mut Preview),
        );
        output.textures_delta.clear();
        output
    };
    let has_text = |output: &egui::FullOutput, label: &str| {
        output.shapes.iter().any(
            |shape| matches!(&shape.shape, egui::Shape::Text(text) if text.galley.job.text == label),
        )
    };
    let has_marker = |output: &egui::FullOutput, marker: char| {
        output.shapes.iter().any(
            |shape| matches!(&shape.shape, egui::Shape::Text(text) if text.galley.job.text.contains(marker)),
        )
    };
    let click = |document: &RichDocument, output: &egui::FullOutput| {
        let position = text_shape(output, SUMMARY).1.center();
        for pressed in [true, false] {
            paint(
                document,
                vec![
                    egui::Event::PointerMoved(position),
                    egui::Event::PointerButton {
                        pos: position,
                        button: egui::PointerButton::Primary,
                        pressed,
                        modifiers: egui::Modifiers::NONE,
                    },
                ],
            );
        }
        paint(document, Vec::new())
    };
    let pixel = 1.0 / context.pixels_per_point();
    let closed = details(false, "after");
    let output = paint(&closed, Vec::new());
    assert!(has_text(&output, SUMMARY));
    assert!(has_marker(&output, CLOSED_MARKER));
    assert!(!has_marker(&output, OPEN_MARKER));
    assert!(!has_text(&output, BODY));
    let summary = text_shape(&output, SUMMARY).1;
    let gap = text_shape(&output, "after").1.top() - summary.bottom();
    assert!((gap - PARAGRAPH_MARGIN).abs() <= pixel, "closed gap {gap}");
    let output = click(&closed, &output);
    assert!(has_text(&output, BODY));
    assert!(has_marker(&output, OPEN_MARKER));
    assert!(!has_marker(&output, CLOSED_MARKER));
    let body = text_shape(&output, BODY).1;
    for (gap, label) in [
        (body.top() - summary.bottom(), "summary to body"),
        (
            text_shape(&output, "after").1.top() - body.bottom(),
            "body to after",
        ),
    ] {
        assert!((gap - PARAGRAPH_MARGIN).abs() <= pixel, "{label} {gap}");
    }
    let output = paint(&closed, Vec::new());
    assert!(
        has_text(&output, BODY),
        "unchanged content keeps the toggle"
    );
    let output = click(&closed, &output);
    assert!(!has_text(&output, BODY));
    let output = click(&closed, &output);
    assert!(has_text(&output, BODY));
    let changed = details(false, "changed after");
    let output = paint(&changed, Vec::new());
    assert!(
        !has_text(&output, BODY),
        "changed content restores open=false"
    );
    let opened = details(true, "after");
    let output = paint(&opened, Vec::new());
    assert!(has_text(&output, BODY));
    let output = click(&opened, &output);
    assert!(!has_text(&output, BODY));
    let output = paint(&details(true, "changed after"), Vec::new());
    assert!(
        has_text(&output, BODY),
        "changed content restores open=true"
    );
}

const DETAILS_SUMMARY: &str = "Summary line";
const DETAILS_BODY: &str = "Hidden body";

fn closed_details(after: &str) -> RichDocument {
    RichDocument {
        blocks: vec![
            Block::Details {
                summary: text(DETAILS_SUMMARY),
                body: vec![Block::Paragraph(text(DETAILS_BODY))],
                open: false,
            },
            Block::Paragraph(text(after)),
        ],
    }
}

fn paint_preview(
    context: &Context,
    document: Option<&RichDocument>,
    events: Vec<egui::Event>,
) -> egui::FullOutput {
    let mut output = context.run_ui(
        RawInput {
            screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, SCREEN)),
            events,
            ..Default::default()
        },
        |ui| {
            if let Some(document) = document {
                show_preview(ui, document, &appearance(), colors(), &mut Preview)
            }
        },
    );
    output.textures_delta.clear();
    output
}

fn has_details_body(output: &egui::FullOutput) -> bool {
    output.shapes.iter().any(
        |shape| matches!(&shape.shape, egui::Shape::Text(text) if text.galley.job.text == DETAILS_BODY),
    )
}

fn click_preview(context: &Context, document: &RichDocument, position: egui::Pos2) {
    for pressed in [true, false] {
        paint_preview(
            context,
            Some(document),
            vec![
                egui::Event::PointerMoved(position),
                egui::Event::PointerButton {
                    pos: position,
                    button: egui::PointerButton::Primary,
                    pressed,
                    modifiers: egui::Modifiers::NONE,
                },
            ],
        );
    }
}

#[test]
fn 미리보기_details_펼침은_다른_내용이나_미리보기를_그리지_않은_프레임을_거치면_open_속성으로_돌아간다()
 {
    let context = Context::default();
    let original = closed_details("after");
    let output = paint_preview(&context, Some(&original), Vec::new());
    assert!(!has_details_body(&output));
    let summary = text_shape(&output, DETAILS_SUMMARY).1.center();
    let expand = || {
        click_preview(&context, &original, summary);
        assert!(has_details_body(&paint_preview(
            &context,
            Some(&original),
            Vec::new()
        )));
    };
    expand();
    paint_preview(&context, Some(&closed_details("changed after")), Vec::new());
    assert!(
        !has_details_body(&paint_preview(&context, Some(&original), Vec::new())),
        "returning to the earlier content restores open=false"
    );
    expand();
    let other_tab = RichDocument {
        blocks: vec![Block::Paragraph(text("other tab"))],
    };
    paint_preview(&context, Some(&other_tab), Vec::new());
    assert!(
        !has_details_body(&paint_preview(&context, Some(&original), Vec::new())),
        "a document without details in between restores open=false"
    );
    expand();
    paint_preview(&context, None, Vec::new());
    assert!(
        !has_details_body(&paint_preview(&context, Some(&original), Vec::new())),
        "a frame without the preview restores open=false"
    );
}

#[test]
fn 미리보기_details_summary는_줄_전체_클릭과_키보드로_토글하고_접근성_펼침_상태를_알린다() {
    use egui::accesskit::Role;
    const ROW_END_INSET: f32 = 2.0;
    let context = Context::default();
    context.enable_accesskit();
    let document = closed_details("after");
    let output = paint_preview(&context, Some(&document), Vec::new());
    let disclosure = |output: &egui::FullOutput| {
        let nodes = output
            .platform_output
            .accesskit_update
            .as_ref()
            .unwrap()
            .nodes
            .iter()
            .filter(|(_, node)| node.role() == Role::DisclosureTriangle)
            .map(|(_, node)| (node.label().map(str::to_owned), node.is_expanded()))
            .collect::<Vec<_>>();
        assert_eq!(nodes.len(), 1);
        nodes[0].clone()
    };
    assert_eq!(
        disclosure(&output),
        (Some(DETAILS_SUMMARY.to_owned()), Some(false))
    );
    let summary = text_shape(&output, DETAILS_SUMMARY).1;
    let row_end = egui::pos2(SCREEN.x - ROW_END_INSET, summary.center().y);
    assert!(row_end.x > summary.right());
    click_preview(&context, &document, row_end);
    let output = paint_preview(&context, Some(&document), Vec::new());
    assert!(
        has_details_body(&output),
        "the summary row toggles beyond its text"
    );
    assert_eq!(
        disclosure(&output),
        (Some(DETAILS_SUMMARY.to_owned()), Some(true))
    );
    let key = |key| egui::Event::Key {
        key,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: egui::Modifiers::NONE,
    };
    paint_preview(&context, Some(&document), vec![key(egui::Key::Tab)]);
    paint_preview(&context, Some(&document), vec![key(egui::Key::Enter)]);
    let output = paint_preview(&context, Some(&document), Vec::new());
    assert!(
        !has_details_body(&output),
        "Enter on the focused summary toggles"
    );
    assert_eq!(
        disclosure(&output),
        (Some(DETAILS_SUMMARY.to_owned()), Some(false))
    );
}

const CURSOR_PLAIN: &str = "plain words ";
const CURSOR_LINKED: &str = "linked";
const CURSOR_CODE: &str = "code block";
const CURSOR_IMAGE_ALT: &str = "linked image";
const CURSOR_TARGET: &str = "https://example.com/preview-cursor";
const SELECT_INSET: f32 = 1.0;

#[derive(Default)]
struct OpenedLinks(Vec<String>);

impl Provider for OpenedLinks {
    fn open_link(&mut self, _: &Ui, target: &str) -> bool {
        self.0.push(target.into());
        true
    }
}

fn cursor_document() -> RichDocument {
    use taide_native_editor::documentation::{Link, Style};
    RichDocument {
        blocks: vec![
            Block::Paragraph(vec![
                Inline::Text(Span {
                    text: CURSOR_PLAIN.into(),
                    ..Default::default()
                }),
                Inline::Text(Span {
                    text: CURSOR_LINKED.into(),
                    link: Some(Link {
                        target: CURSOR_TARGET.into(),
                        title: String::new(),
                    }),
                    ..Default::default()
                }),
            ]),
            Block::Code {
                language: String::new(),
                text: CURSOR_CODE.into(),
                style: Style::default(),
            },
            Block::Paragraph(vec![Inline::Image {
                source: String::new(),
                title: String::new(),
                alt: CURSOR_IMAGE_ALT.into(),
                link: Some(Link {
                    target: CURSOR_TARGET.into(),
                    title: String::new(),
                }),
                dimensions: Default::default(),
            }]),
        ],
    }
}

fn paint_markup(
    context: &Context,
    document: &RichDocument,
    is_preview: bool,
    links: &mut OpenedLinks,
    events: Vec<egui::Event>,
) -> egui::FullOutput {
    let mut output = context.run_ui(
        RawInput {
            screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, SCREEN)),
            events,
            ..Default::default()
        },
        |ui| {
            if is_preview {
                show_preview(ui, document, &appearance(), colors(), links);
            } else {
                show(ui, document, &appearance(), colors(), links);
            }
        },
    );
    output.textures_delta.clear();
    output
}

fn markup_hover(
    context: &Context,
    document: &RichDocument,
    is_preview: bool,
    position: egui::Pos2,
) -> egui::CursorIcon {
    let mut links = OpenedLinks::default();
    paint_markup(
        context,
        document,
        is_preview,
        &mut links,
        vec![egui::Event::PointerMoved(position)],
    );
    paint_markup(context, document, is_preview, &mut links, Vec::new())
        .platform_output
        .cursor_icon
}

fn markup_drag_copy(
    context: &Context,
    document: &RichDocument,
    is_preview: bool,
    label: &str,
) -> Vec<String> {
    let mut links = OpenedLinks::default();
    let output = paint_markup(context, document, is_preview, &mut links, Vec::new());
    let glyphs = glyph_rects(&output, label);
    let start = glyphs.first().unwrap().left_center() + egui::vec2(SELECT_INSET, 0.0);
    let end = glyphs.last().unwrap().right_center() - egui::vec2(SELECT_INSET, 0.0);
    let button = |pos, pressed| egui::Event::PointerButton {
        pos,
        button: egui::PointerButton::Primary,
        pressed,
        modifiers: egui::Modifiers::NONE,
    };
    for events in [
        vec![egui::Event::PointerMoved(start), button(start, true)],
        vec![egui::Event::PointerMoved(end)],
        vec![button(end, false)],
    ] {
        paint_markup(context, document, is_preview, &mut links, events);
    }
    paint_markup(
        context,
        document,
        is_preview,
        &mut links,
        vec![egui::Event::Copy],
    )
    .platform_output
    .commands
    .into_iter()
    .filter_map(|command| match command {
        egui::OutputCommand::CopyText(text) => Some(text),
        _ => None,
    })
    .collect()
}

fn label_center(output: &egui::FullOutput, label: &str) -> egui::Pos2 {
    glyph_rects(output, label)
        .into_iter()
        .reduce(Rect::union)
        .unwrap_or_else(|| panic!("{label}"))
        .center()
}

#[test]
fn 미리보기_글자와_코드_블록은_선택되지_않는_화살표이고_링크만_손가락이며_눌러_연다() {
    let document = cursor_document();
    let context = Context::default();
    let mut links = OpenedLinks::default();
    let output = paint_markup(&context, &document, true, &mut links, Vec::new());
    let [plain, linked, code, image] = [CURSOR_PLAIN, CURSOR_LINKED, CURSOR_CODE, CURSOR_IMAGE_ALT]
        .map(|label| label_center(&output, label));
    assert_eq!(
        markup_hover(&context, &document, true, plain),
        egui::CursorIcon::Default
    );
    assert_eq!(
        markup_hover(&context, &document, true, code),
        egui::CursorIcon::Default
    );
    for link in [linked, image] {
        assert_eq!(
            markup_hover(&context, &document, true, link),
            egui::CursorIcon::PointingHand
        );
    }
    for label in [CURSOR_PLAIN, CURSOR_CODE] {
        assert_eq!(
            markup_drag_copy(&context, &document, true, label),
            Vec::<String>::new(),
            "{label}"
        );
    }
    for pressed in [true, false] {
        paint_markup(
            &context,
            &document,
            true,
            &mut links,
            vec![
                egui::Event::PointerMoved(linked),
                egui::Event::PointerButton {
                    pos: linked,
                    button: egui::PointerButton::Primary,
                    pressed,
                    modifiers: egui::Modifiers::NONE,
                },
            ],
        );
    }
    assert_eq!(links.0, [CURSOR_TARGET]);
}

#[test]
fn 일반_markup_표시의_링크는_손가락이고_글자_선택과_복사는_유지한다() {
    let document = cursor_document();
    let context = Context::default();
    let output = paint_markup(
        &context,
        &document,
        false,
        &mut OpenedLinks::default(),
        Vec::new(),
    );
    let linked = label_center(&output, CURSOR_LINKED);
    assert_eq!(
        markup_hover(&context, &document, false, linked),
        egui::CursorIcon::PointingHand
    );
    let copied = markup_drag_copy(&context, &document, false, CURSOR_PLAIN);
    assert!(
        copied.iter().any(|text| !text.trim().is_empty()),
        "{copied:?}"
    );
}

const ORIGINAL_SCROLLBAR_SIZE: f32 = 10.0;
const ORIGINAL_PRE_PADDING: f32 = 12.0;
const ORIGINAL_CODE_LINE_HEIGHT: f32 = 20.0;
const SCROLLBAR_THUMB: Color32 = Color32::from_rgb(0x21, 0x43, 0x65);
const SCROLLBAR_THUMB_HOVER: Color32 = Color32::from_rgb(0x87, 0x65, 0x43);
const SCROLLBAR_TRACK: Color32 = Color32::from_rgb(0x13, 0x57, 0x9b);
const SCROLLBAR_TOLERANCE: f32 = 0.5;
const OVERFLOWING_CODE_REPEAT: usize = 100;
const FITTING_CODE: &str = "short code";

fn code_document(text: &str) -> RichDocument {
    RichDocument {
        blocks: vec![Block::Code {
            style: Default::default(),
            language: String::new(),
            text: text.into(),
        }],
    }
}

fn paint_code(
    context: &Context,
    document: &RichDocument,
    events: Vec<egui::Event>,
) -> egui::FullOutput {
    let mut output = context.run_ui(
        RawInput {
            screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, SCREEN)),
            events,
            ..Default::default()
        },
        |ui| {
            show_preview(ui, document, &appearance(), colors(), &mut Preview);
        },
    );
    output.textures_delta.clear();
    output
}

fn filled(output: &egui::FullOutput, fill: Color32) -> Vec<Rect> {
    output
        .shapes
        .iter()
        .filter_map(|clipped| match &clipped.shape {
            egui::Shape::Rect(rect) if rect.fill == fill => Some(rect.rect),
            _ => None,
        })
        .collect()
}

fn galley_rect(output: &egui::FullOutput, text: &str) -> Option<Rect> {
    output
        .shapes
        .iter()
        .find_map(|clipped| match &clipped.shape {
            egui::Shape::Text(shape) if shape.galley.job.text == text => {
                Some(shape.galley.rect.translate(shape.pos.to_vec2()))
            }
            _ => None,
        })
}

#[test]
fn 미리보기_코드_블록이_가로로_넘치면_원본_pre_p_3_overflow_x_auto처럼_padding_상자_아래에_배경_전체_폭의_10px_기본_막대를_두고_넘치지_않으면_막대가_없다()
 {
    let context = Context::default();
    taide_native_ui::ui_tokens::Tokens {
        scrollbar_thumb: SCROLLBAR_THUMB,
        scrollbar_thumb_hover: SCROLLBAR_THUMB_HOVER,
        scrollbar_track: SCROLLBAR_TRACK,
        ..taide_native_ui::ui_tokens::Tokens::from_visuals(&egui::Visuals::dark())
    }
    .store(&context);
    let near = |actual: f32, expected: f32| (actual - expected).abs() <= SCROLLBAR_TOLERANCE;

    let fitting = paint_code(&context, &code_document(FITTING_CODE), Vec::new());
    let [pre] = filled(&fitting, colors().code_background)[..] else {
        panic!("one code background");
    };
    assert!(
        filled(&fitting, SCROLLBAR_THUMB).is_empty(),
        "no bar while the code fits"
    );
    assert!(
        near(
            pre.height(),
            2.0 * ORIGINAL_PRE_PADDING + ORIGINAL_CODE_LINE_HEIGHT
        ),
        "p-3 around one 20px line: {pre:?}"
    );

    let long = "long_code_".repeat(OVERFLOWING_CODE_REPEAT);
    let overflowing = paint_code(&context, &code_document(&long), Vec::new());
    let [pre] = filled(&overflowing, colors().code_background)[..] else {
        panic!("one code background");
    };
    let text = galley_rect(&overflowing, &long).expect("the code text");
    let thumbs = filled(&overflowing, SCROLLBAR_THUMB);
    let [thumb] = thumbs[..] else {
        panic!(
            "one horizontal scrollbar.thumb thumb in the first overflowing frame: {thumbs:?} {pre:?}"
        );
    };
    assert!(
        near(thumb.height(), ORIGINAL_SCROLLBAR_SIZE)
            && near(thumb.bottom(), pre.bottom())
            && near(thumb.left(), pre.left()),
        "the 10px bar sits at the bottom of the pre's padding box, from its left edge: {thumb:?} {pre:?}"
    );
    let bar = Rect::from_min_max(
        egui::pos2(pre.left(), pre.bottom() - ORIGINAL_SCROLLBAR_SIZE),
        pre.right_bottom(),
    );
    let tracks = filled(&overflowing, SCROLLBAR_TRACK);
    assert!(
        tracks.iter().any(|track| near(track.left(), bar.left())
            && near(track.right(), bar.right())
            && near(track.top(), bar.top())
            && near(track.bottom(), bar.bottom())),
        "the scrollbar.track track spans the whole pre width: {tracks:?} {bar:?}"
    );
    assert!(
        near(text.left(), pre.left() + ORIGINAL_PRE_PADDING)
            && near(text.top(), pre.top() + ORIGINAL_PRE_PADDING)
            && near(text.height(), ORIGINAL_CODE_LINE_HEIGHT)
            && near(bar.top() - text.bottom(), ORIGINAL_PRE_PADDING),
        "p-3 stays around the code and the bar comes below the bottom padding: {text:?} {pre:?}"
    );

    let hovered = paint_code(
        &context,
        &code_document(&long),
        vec![egui::Event::PointerMoved(thumb.center())],
    );
    assert!(
        filled(&hovered, SCROLLBAR_THUMB).is_empty()
            && filled(&hovered, SCROLLBAR_THUMB_HOVER)
                .iter()
                .any(|rect| near(rect.left(), thumb.left()) && near(rect.top(), thumb.top())),
        "a hovered thumb is scrollbar.thumbHover"
    );

    let shrunk = paint_code(&context, &code_document(FITTING_CODE), Vec::new());
    assert!(
        filled(&shrunk, SCROLLBAR_THUMB).is_empty()
            && filled(&shrunk, SCROLLBAR_THUMB_HOVER).is_empty(),
        "the bar leaves in the frame the code fits again"
    );
}

#[test]
fn 정렬된_요소_안의_제목_문단_인용_목록_표는_상속한_쪽에_놓이고_안쪽_정렬이_이기며_세로_자리는_그대로다()
 {
    use taide_native_editor::documentation::{Alignment, ListItem, TableCell, TableLayout};

    const TOLERANCE: f32 = 1.0;
    const LIST_INDENT: f32 = 20.0;
    const QUOTE_INDENT: f32 = 14.0;
    let item = |value: &str| ListItem {
        checked: None,
        ordinal: None,
        marker_style: None,
        blocks: vec![Block::Inline(text(value))],
    };
    let cell = |column: usize| TableCell {
        column,
        column_span: 1,
        row_span: 1,
        alignment: Alignment::Default,
        blocks: None,
        header: false,
    };
    let contents = || {
        vec![
            Block::Heading {
                level: 2,
                contents: text("aligned heading"),
            },
            Block::Paragraph(text("aligned paragraph")),
            Block::Quote(vec![Block::Paragraph(text("aligned quote"))]),
            Block::List {
                start: None,
                items: vec![item("aligned item")],
                style: Default::default(),
            },
            Block::Table {
                columns: vec![Alignment::Default],
                header: Vec::new(),
                rows: vec![
                    vec![text("wide enough cell content")],
                    vec![text("short cell")],
                ],
                layout: Some(TableLayout {
                    caption: Vec::new(),
                    caption_blocks: None,
                    cells: vec![vec![cell(0)], vec![cell(0)]],
                    column_count: 1,
                    row_count: 2,
                }),
            },
            Block::Aligned {
                alignment: Alignment::Left,
                blocks: vec![Block::Paragraph(text("own alignment"))],
            },
        ]
    };
    let paint = |blocks: Vec<Block>| {
        let document = RichDocument { blocks };
        let context = Context::default();
        let mut output = context.run_ui(
            RawInput {
                screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, SCREEN)),
                ..Default::default()
            },
            |ui| show_preview(ui, &document, &appearance(), colors(), &mut Preview),
        );
        output.textures_delta.clear();
        output
    };
    let ink = |output: &egui::FullOutput, label: &str| {
        output
            .shapes
            .iter()
            .find_map(|shape| match &shape.shape {
                egui::Shape::Text(text) if text.galley.text() == label => Some(
                    text.galley
                        .rows
                        .iter()
                        .fold(Rect::NOTHING, |rect, row| rect.union(row.rect()))
                        .translate(text.pos.to_vec2()),
                ),
                _ => None,
            })
            .unwrap_or_else(|| panic!("{label} is not painted"))
    };
    let labels = [
        ("aligned heading", 0.0),
        ("aligned paragraph", 0.0),
        ("aligned quote", QUOTE_INDENT),
        ("aligned item", LIST_INDENT),
        ("wide enough cell content", 0.0),
    ];
    let plain = paint(contents());
    let bar = |output: &egui::FullOutput| {
        output
            .shapes
            .iter()
            .find_map(|shape| match &shape.shape {
                egui::Shape::Rect(rect) if rect.rect.width() == QUOTE_BORDER_WIDTH => {
                    Some(rect.rect)
                }
                _ => None,
            })
            .expect("the quote bar")
    };
    for alignment in [Alignment::Center, Alignment::Right, Alignment::Left] {
        let output = paint(
            contents()
                .into_iter()
                .map(|block| Block::Aligned {
                    alignment,
                    blocks: vec![block],
                })
                .collect(),
        );
        for (label, indent) in labels {
            let (rect, original) = (ink(&output, label), ink(&plain, label));
            assert!(
                (rect.top() - original.top()).abs() <= TOLERANCE,
                "{alignment:?} {label} moved down from {original:?} to {rect:?}"
            );
            let is_table = label == "wide enough cell content";
            let inset = if is_table { original.left() } else { 0.0 };
            let (actual, wanted) = match alignment {
                Alignment::Center => (rect.center().x, (indent + SCREEN.x) / 2.0),
                Alignment::Right => (rect.right(), SCREEN.x - inset),
                Alignment::Left | Alignment::Default => (rect.left(), original.left()),
            };
            assert!(
                (actual - wanted).abs() <= TOLERANCE,
                "{alignment:?} {label}: {actual} instead of {wanted}"
            );
        }
        let (wide, short) = (
            ink(&output, "wide enough cell content"),
            ink(&output, "short cell"),
        );
        let (actual, wanted) = match alignment {
            Alignment::Center => (short.center().x, wide.center().x),
            Alignment::Right => (short.right(), wide.right()),
            Alignment::Left | Alignment::Default => (short.left(), wide.left()),
        };
        assert!(
            (actual - wanted).abs() <= TOLERANCE,
            "{alignment:?}: {short:?}"
        );
        assert_eq!(ink(&output, "own alignment"), ink(&plain, "own alignment"));
        assert_eq!(bar(&output), bar(&plain));
    }
}

fn code_line_ink(output: &egui::FullOutput, code: &str) -> Vec<Rect> {
    output
        .shapes
        .iter()
        .find_map(|clipped| match &clipped.shape {
            egui::Shape::Text(shape) if shape.galley.job.text == code => Some(
                shape
                    .galley
                    .rows
                    .iter()
                    .map(|row| {
                        row.glyphs
                            .iter()
                            .filter(|glyph| !glyph.chr.is_whitespace())
                            .fold(Rect::NOTHING, |ink, glyph| ink.union(glyph.logical_rect()))
                            .translate(shape.pos.to_vec2() + row.pos.to_vec2())
                    })
                    .collect(),
            ),
            _ => None,
        })
        .unwrap_or_default()
}

#[test]
fn 정렬된_요소_안의_코드_블록은_넘치는_줄을_첫_글자부터_보여_끝까지_스크롤하고_들어가는_줄만_정렬한다()
 {
    use taide_native_editor::documentation::Alignment;

    const TOLERANCE: f32 = 1.0;
    const INDENT: &str = "        ";
    const LONG_REPEAT: usize = 20;
    const WHEEL: f32 = 100_000.0;
    const SCROLL_FRAMES: usize = 60;
    let long = "long_code_".repeat(LONG_REPEAT);
    let overflowing = format!("{long}\nshort");
    let fitting = format!("fitting line\n{INDENT}inner");
    let document = |alignment: Alignment, code: &str| RichDocument {
        blocks: vec![Block::Aligned {
            alignment,
            blocks: code_document(code).blocks,
        }],
    };
    let mut found = Vec::new();
    for alignment in [Alignment::Left, Alignment::Center, Alignment::Right] {
        let mut check = |label: &str, actual: f32, wanted: f32| {
            if (actual - wanted).abs() > TOLERANCE {
                found.push(format!(
                    "{alignment:?} {label}: {actual} instead of {wanted}"
                ));
            }
        };
        let context = Context::default();
        let output = paint_code(&context, &document(alignment, &overflowing), Vec::new());
        let [pre] = filled(&output, colors().code_background)[..] else {
            panic!("one code background");
        };
        let inner = pre.x_range().shrink(ORIGINAL_PRE_PADDING);
        let place = |ink: Rect| match alignment {
            Alignment::Center => (ink.center().x, inner.center()),
            Alignment::Right => (ink.right(), inner.max),
            Alignment::Left | Alignment::Default => (ink.left(), inner.min),
        };
        let [first, short] = code_line_ink(&output, &overflowing)[..] else {
            panic!("two code lines");
        };
        check("first glyph of the long line", first.left(), inner.min);
        let (actual, wanted) = place(short);
        check("short line below the long one", actual, wanted);

        paint_code(
            &context,
            &document(alignment, &overflowing),
            vec![
                egui::Event::PointerMoved(pre.center()),
                egui::Event::MouseWheel {
                    phase: egui::TouchPhase::Move,
                    unit: egui::MouseWheelUnit::Point,
                    delta: egui::vec2(-WHEEL, 0.0),
                    modifiers: egui::Modifiers::NONE,
                },
            ],
        );
        for _ in 0..SCROLL_FRAMES {
            paint_code(&context, &document(alignment, &overflowing), Vec::new());
        }
        let output = paint_code(&context, &document(alignment, &overflowing), Vec::new());
        check(
            "last glyph of the scrolled long line",
            code_line_ink(&output, &overflowing)
                .first()
                .map_or(f32::INFINITY, Rect::right),
            inner.max,
        );

        let output = paint_code(
            &Context::default(),
            &document(alignment, &fitting),
            Vec::new(),
        );
        let [first, indented] = code_line_ink(&output, &fitting)[..] else {
            panic!("two code lines");
        };
        let (actual, wanted) = place(first);
        check("fitting line", actual, wanted);
        let plain = paint_code(&Context::default(), &code_document(&fitting), Vec::new());
        let indent = code_line_ink(&plain, &fitting)[1].left() - inner.min;
        let (actual, wanted) = place(Rect::from_min_max(
            egui::pos2(indented.left() - indent, indented.top()),
            indented.max,
        ));
        check("indented line", actual, wanted);
        let [pre] = filled(&output, colors().code_background)[..] else {
            panic!("one code background");
        };
        check(
            "height without a scrollbar",
            pre.height(),
            2.0 * (ORIGINAL_PRE_PADDING + ORIGINAL_CODE_LINE_HEIGHT),
        );
    }
    assert!(found.is_empty(), "{found:#?}");
}

#[test]
fn 정렬된_문단은_인라인_코드가_있어도_줄마다_정렬하고_코드_배경이_글자를_따라간다() {
    use taide_native_editor::documentation::Alignment;

    const TOLERANCE: f32 = 1.0;
    const CODE_SIDE_PADDING: f32 = 4.0;
    let plain = |value: &str| {
        Inline::Text(Span {
            text: value.into(),
            ..Default::default()
        })
    };
    let code = |element: usize, value: &str| {
        Inline::Text(Span {
            text: value.into(),
            style: taide_native_editor::documentation::Style {
                code: true,
                ..Default::default()
            },
            code_element: Some(element),
            ..Default::default()
        })
    };
    let wrapping = vec![
        plain("Install the command line tool first, then run "),
        code(0, "taide open"),
        plain(" in the project folder to look at every changed file and leave it with "),
        code(1, "taide close --all"),
    ];
    let broken = vec![
        code(0, "bun install"),
        Inline::Break,
        plain("or "),
        code(1, "pnpm add --global taide"),
        Inline::Break,
        plain("both work"),
    ];
    let lines = |contents: &[Inline], alignment: Alignment| {
        let output = paint_code(
            &Context::default(),
            &RichDocument {
                blocks: vec![Block::Aligned {
                    alignment,
                    blocks: vec![Block::Paragraph(contents.to_vec())],
                }],
            },
            Vec::new(),
        );
        let glyphs = output
            .shapes
            .iter()
            .filter_map(|clipped| match &clipped.shape {
                egui::Shape::Text(shape) => Some(shape),
                _ => None,
            })
            .flat_map(|shape| {
                shape.galley.rows.iter().flat_map(|row| {
                    row.glyphs
                        .iter()
                        .filter(|glyph| !glyph.chr.is_whitespace())
                        .map(|glyph| {
                            glyph
                                .logical_rect()
                                .translate(shape.pos.to_vec2() + row.pos.to_vec2())
                        })
                })
            })
            .collect::<Vec<_>>();
        let mut frames = Vec::new();
        let mut pending = output
            .shapes
            .iter()
            .map(|clipped| &clipped.shape)
            .collect::<Vec<_>>();
        while let Some(shape) = pending.pop() {
            match shape {
                egui::Shape::Vec(shapes) => pending.extend(shapes),
                egui::Shape::Rect(rect) if rect.fill == colors().code_background => {
                    frames.push(rect.rect)
                }
                _ => {}
            }
        }
        let mut lines: Vec<Rect> = Vec::new();
        for rect in glyphs.iter().chain(&frames) {
            match lines
                .iter_mut()
                .find(|line| line.y_range().contains(rect.center().y))
            {
                Some(line) => *line = line.union(*rect),
                None => lines.push(*rect),
            }
        }
        (lines, frames)
    };
    let mut found = Vec::new();
    for (name, contents, code_lengths) in [
        (
            "wrapping",
            &wrapping,
            vec!["taide open", "taide close --all"],
        ),
        (
            "broken",
            &broken,
            vec!["bun install", "pnpm add --global taide"],
        ),
    ] {
        let (original, original_frames) = lines(contents, Alignment::Left);
        assert!(original.len() > 1, "{name} takes several lines");
        assert_eq!(original_frames.len(), code_lengths.len(), "{name}");
        for alignment in [Alignment::Center, Alignment::Right] {
            let (actual, frames) = lines(contents, alignment);
            if actual.len() != original.len() {
                found.push(format!(
                    "{alignment:?} {name}: {} lines instead of {}",
                    actual.len(),
                    original.len()
                ));
            }
            for line in &actual {
                let (position, wanted) = if alignment == Alignment::Center {
                    (line.center().x, SCREEN.x / 2.0)
                } else {
                    (line.right(), SCREEN.x)
                };
                if (position - wanted).abs() > TOLERANCE {
                    found.push(format!(
                        "{alignment:?} {name} {line:?}: {position} instead of {wanted}"
                    ));
                }
            }
            let mut widths = frames.iter().map(|frame| frame.width()).collect::<Vec<_>>();
            let mut wanted = original_frames
                .iter()
                .map(|frame| frame.width())
                .collect::<Vec<_>>();
            widths.sort_by(f32::total_cmp);
            wanted.sort_by(f32::total_cmp);
            if widths.len() != wanted.len()
                || widths
                    .iter()
                    .zip(&wanted)
                    .any(|(actual, wanted)| (actual - wanted).abs() > CODE_SIDE_PADDING / 2.0)
            {
                found.push(format!(
                    "{alignment:?} {name}: {widths:?} instead of {wanted:?}"
                ));
            }
        }
    }
    assert!(found.is_empty(), "{found:#?}");
}
