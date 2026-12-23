use egui::epaint::{RectShape, TextShape};
use egui::{Color32, Context, FontId, RawInput, Rect, Ui, Vec2};
use taide_native_editor::documentation::{
    Alignment, Block, Inline, Link, ListItem, RichDocument, Span, Style, TableCell, TableLayout,
};
use taide_native_ui::editor_markup::{Colors, Provider, show_preview_blocks};
use taide_native_ui::editor_surface::EditorAppearance;

const SCREEN: Vec2 = egui::vec2(400.0, 900.0);
const FOREGROUND: Color32 = Color32::from_rgb(205, 214, 244);
const LINK: Color32 = Color32::from_rgb(137, 180, 250);
const BORDER: Color32 = Color32::from_rgb(1, 250, 1);
const CONTROL_FILL: Color32 = Color32::from_rgb(248, 248, 248);
const PIXEL: f32 = 1.0;
const TOLERANCE: f32 = 0.01;
const ROW_PITCH: f32 = 29.0;
const LIST_INDENT: f32 = 20.0;
const TASK_SIZE: f32 = 12.0;
const TASK_DESCENT: f32 = 2.0;

struct Preview;
impl Provider for Preview {
    fn open_link(&mut self, _: &Ui, _: &str) -> bool {
        false
    }
}

fn appearance() -> EditorAppearance {
    EditorAppearance {
        font: FontId::monospace(20.0),
        line_height: 30.0,
        horizontal_padding: 0.0,
        background: Color32::BLACK,
        foreground: FOREGROUND,
        muted: Color32::GRAY,
        selection: Color32::BLUE,
        cursor: Color32::WHITE,
        current_line: Color32::BLACK,
        line_numbers: false,
        indent: String::new(),
    }
}

fn colors() -> Colors {
    Colors {
        background: Color32::BLACK,
        foreground: FOREGROUND,
        border: BORDER,
        highlight: Color32::BLUE,
        link: LINK,
        code_background: Color32::DARK_GRAY,
        shadow: Color32::BLACK,
    }
}

struct Painted {
    texts: Vec<TextShape>,
    rects: Vec<RectShape>,
    lines: Vec<[egui::Pos2; 2]>,
    paths: Vec<egui::epaint::PathShape>,
    blocks: Vec<Rect>,
    output: egui::FullOutput,
}

impl Painted {
    fn text(&self, label: &str) -> &TextShape {
        self.texts
            .iter()
            .find(|text| text.galley.text() == label)
            .unwrap_or_else(|| panic!("{label:?} is not painted"))
    }

    fn filled(&self, color: Color32) -> Vec<Rect> {
        self.rects
            .iter()
            .filter(|rect| rect.fill == color)
            .map(|rect| rect.rect)
            .collect()
    }
}

fn collect(shape: &egui::Shape, painted: &mut Painted) {
    match shape {
        egui::Shape::Vec(shapes) => shapes.iter().for_each(|shape| collect(shape, painted)),
        egui::Shape::Text(text) => painted.texts.push(text.clone()),
        egui::Shape::Rect(rect) => painted.rects.push(rect.clone()),
        egui::Shape::Path(path) => painted.paths.push(path.clone()),
        egui::Shape::LineSegment { points, .. } => painted.lines.push(*points),
        _ => {}
    }
}

fn paint_in(blocks: Vec<Block>, screen: Vec2) -> Painted {
    let context = Context::default();
    let document = RichDocument { blocks };
    let mut painted = Painted {
        texts: Vec::new(),
        rects: Vec::new(),
        lines: Vec::new(),
        paths: Vec::new(),
        blocks: Vec::new(),
        output: egui::FullOutput::default(),
    };
    for _ in 0..2 {
        let mut rects = Vec::new();
        painted.output = context.run_ui(
            RawInput {
                screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, screen)),
                ..Default::default()
            },
            |ui| {
                rects = show_preview_blocks(ui, &document, &appearance(), colors(), &mut Preview);
            },
        );
        painted.output.textures_delta.clear();
        painted.blocks = rects;
    }
    let shapes = std::mem::take(&mut painted.output.shapes);
    for clipped in &shapes {
        collect(&clipped.shape, &mut painted);
    }
    painted.output.shapes = shapes;
    painted
}

fn paint(blocks: Vec<Block>) -> Painted {
    paint_in(blocks, SCREEN)
}

fn span(text: &str) -> Span {
    Span {
        text: text.into(),
        ..Default::default()
    }
}

fn text(value: &str) -> Vec<Inline> {
    vec![Inline::Text(span(value))]
}

fn link(value: &str) -> Inline {
    Inline::Text(Span {
        link: Some(Link {
            target: "https://example.invalid/".into(),
            title: String::new(),
        }),
        ..span(value)
    })
}

fn item(checked: Option<bool>, blocks: Vec<Block>) -> ListItem {
    ListItem {
        checked,
        ordinal: None,
        marker_style: None,
        blocks,
    }
}

fn list(start: Option<i64>, items: Vec<ListItem>) -> Block {
    Block::List {
        start,
        items,
        style: Style::default(),
    }
}

fn code(value: &str) -> Block {
    Block::Code {
        language: String::new(),
        text: value.into(),
        style: Style::default(),
    }
}

fn table(rows: &[&[&str]]) -> Block {
    let columns = rows[0].len();
    Block::Table {
        columns: vec![Alignment::Default; columns],
        header: Vec::new(),
        rows: rows
            .iter()
            .map(|row| row.iter().map(|cell| text(cell)).collect())
            .collect(),
        layout: Some(TableLayout {
            caption: Vec::new(),
            caption_blocks: None,
            column_count: columns,
            row_count: rows.len(),
            cells: rows
                .iter()
                .map(|row| {
                    (0..row.len())
                        .map(|column| TableCell {
                            column,
                            column_span: 1,
                            row_span: 1,
                            alignment: Alignment::Default,
                            blocks: None,
                            header: false,
                        })
                        .collect()
                })
                .collect(),
        }),
    }
}

fn mixed_with_code(before: &str, command: &str, after: &str) -> Vec<Inline> {
    vec![
        Inline::Text(span(before)),
        Inline::Text(Span {
            style: Style {
                code: true,
                ..Default::default()
            },
            code_element: Some(0),
            ..span(command)
        }),
        Inline::Text(span(after)),
    ]
}

fn aligned_cell(alignment: Alignment, contents: Vec<Block>) -> Block {
    Block::Table {
        columns: vec![alignment],
        header: Vec::new(),
        rows: vec![vec![Vec::new()]],
        layout: Some(TableLayout {
            caption: Vec::new(),
            caption_blocks: None,
            column_count: 1,
            row_count: 1,
            cells: vec![vec![TableCell {
                column: 0,
                column_span: 1,
                row_span: 1,
                alignment,
                blocks: Some(contents),
                header: false,
            }]],
        }),
    }
}

fn wrapped_spans(painted: &Painted) -> Vec<&str> {
    painted
        .texts
        .iter()
        .filter(|text| text.galley.rows.len() > 1)
        .map(|text| text.galley.text())
        .collect()
}

fn baseline(shape: &TextShape) -> f32 {
    let row = &shape.galley.rows[0];
    shape.pos.y + row.pos.y + row.glyphs[0].pos.y
}

fn glyphs_x(shape: &TextShape) -> egui::Rangef {
    let row = &shape.galley.rows[0];
    let left = shape.pos.x + row.pos.x;
    egui::Rangef::new(
        left + row.glyphs[0].pos.x,
        left + row.glyphs.last().unwrap().max_x(),
    )
}

fn assert_near(actual: f32, expected: f32, name: &str) {
    assert!(
        (actual - expected).abs() <= TOLERANCE,
        "{name}: {actual} is not {expected}"
    );
}

#[test]
fn 미리보기의_문단_제목_목록_인용_표_코드_글자는_원본_css처럼_줄_상자_가운데에_놓인다() {
    let painted = paint(vec![
        Block::Heading {
            level: 1,
            contents: text("heading one"),
        },
        Block::Heading {
            level: 3,
            contents: text("heading three"),
        },
        Block::Paragraph(vec![
            Inline::Text(span("plain ")),
            link("link"),
            Inline::Text(Span {
                style: Style {
                    code: true,
                    ..Default::default()
                },
                code_element: Some(0),
                ..span("inline code")
            }),
        ]),
        list(
            Some(1),
            vec![item(None, vec![Block::Inline(text("number item"))])],
        ),
        list(
            None,
            vec![
                item(None, vec![Block::Inline(text("disc item"))]),
                item(Some(true), vec![Block::Inline(text("done item"))]),
            ],
        ),
        Block::Quote(vec![Block::Paragraph(text("quote text"))]),
        table(&[&["cell"]]),
        code("code text"),
    ]);
    for label in [
        "heading one",
        "heading three",
        "plain ",
        "link",
        "inline code",
        "1.",
        "number item",
        "disc item",
        "done item",
        "quote text",
        "cell",
        "code text",
    ] {
        painted.text(label);
    }
    let findings = taide_native_ui::button_audit::line_box_findings(
        &painted.output,
        Rect::from_min_size(egui::Pos2::ZERO, SCREEN),
    );
    assert!(findings.is_empty(), "{findings:#?}");
}

#[test]
fn 미리보기_링크의_밑줄은_원본_webkit처럼_글자_baseline_1px_아래에_링크색_1px로_긋는다() {
    let painted = paint(vec![Block::Paragraph(vec![
        Inline::Text(span("before ")),
        link("linked"),
        Inline::Text(span(" after")),
    ])]);
    let label = painted.text("linked");
    assert!(
        label
            .galley
            .job
            .sections
            .iter()
            .all(|section| section.format.underline == egui::Stroke::NONE)
    );
    let underlines = painted.filled(LINK);
    let [underline] = underlines[..] else {
        panic!("{underlines:?}");
    };
    assert_near(underline.top(), baseline(label) + PIXEL, "underline top");
    assert_near(underline.height(), PIXEL, "underline height");
    assert_near(underline.left(), glyphs_x(label).min, "underline left");
    assert_near(underline.right(), glyphs_x(label).max, "underline right");
}

#[test]
fn 목록의_점은_원본_webkit_list_marker처럼_본문_16px_앞에_지름_5px로_그린다() {
    const DISC_OFFSET: f32 = 16.0;
    const DISC_RISE: f32 = 7.0;
    const DISC_SIZE: f32 = 5.0;
    let painted = paint(vec![list(
        None,
        vec![
            item(None, vec![Block::Inline(text("first"))]),
            item(
                None,
                vec![
                    Block::Inline(text("second")),
                    list(None, vec![item(None, vec![Block::Inline(text("nested"))])]),
                ],
            ),
        ],
    )]);
    let discs = painted.filled(FOREGROUND);
    assert_eq!(discs.len(), 3, "{discs:?}");
    for (disc, label) in discs.iter().zip(["first", "second", "nested"]) {
        let label = painted.text(label);
        assert_near(disc.left(), label.pos.x - DISC_OFFSET, "disc left");
        assert_near(disc.top(), baseline(label) - DISC_RISE, "disc top");
        assert_near(disc.width(), DISC_SIZE, "disc width");
        assert_near(disc.height(), DISC_SIZE, "disc height");
    }
    assert_near(
        painted.text("nested").pos.x - painted.text("second").pos.x,
        LIST_INDENT,
        "nested indent",
    );
}

#[test]
fn 인용은_원본_border_l_2와_pl_3처럼_2px_선_뒤_12px에서_본문을_시작한다() {
    const QUOTE_OPACITY: f32 = 0.8;
    const QUOTE_BORDER: f32 = 2.0;
    const QUOTE_TEXT_LEFT: f32 = 14.0;
    let painted = paint(vec![Block::Quote(vec![Block::Paragraph(text("quoted"))])]);
    let block = painted.blocks[0];
    let bars = painted.filled(BORDER.gamma_multiply(QUOTE_OPACITY));
    let [bar] = bars[..] else {
        panic!("{bars:?}");
    };
    assert_eq!(
        bar,
        Rect::from_min_max(
            block.left_top(),
            egui::pos2(block.left() + QUOTE_BORDER, block.bottom())
        )
    );
    assert_near(
        painted.text("quoted").pos.x,
        block.left() + QUOTE_TEXT_LEFT,
        "quote text",
    );
}

#[test]
fn 표는_원본_border_collapse처럼_이웃_칸이_1px_선_하나를_쓰고_행_주기가_29px이다() {
    const CELL_LEFT: f32 = 9.0;
    const HALF: f32 = 0.5;
    let painted = paint(vec![table(&[&["aa", "bbbb"], &["cc", "dddd"]])]);
    let block = painted.blocks[0];
    assert_near(block.height(), ROW_PITCH * 2.0 + PIXEL, "table height");
    let mut rows = painted
        .lines
        .iter()
        .filter(|points| points[0].y == points[1].y)
        .map(|points| points[0].y)
        .collect::<Vec<_>>();
    rows.sort_by(f32::total_cmp);
    rows.dedup();
    assert_eq!(
        rows,
        [0.0, ROW_PITCH, ROW_PITCH * 2.0].map(|offset| block.top() + offset + HALF)
    );
    let mut columns = painted
        .lines
        .iter()
        .filter(|points| points[0].x == points[1].x)
        .map(|points| points[0].x)
        .collect::<Vec<_>>();
    columns.sort_by(f32::total_cmp);
    columns.dedup();
    assert_eq!(columns.len(), 3, "{columns:?}");
    assert_near(columns[0], block.left() + HALF, "first line");
    assert_near(columns[2], block.right() - HALF, "last line");
    for (label, line) in [("aa", columns[0]), ("bbbb", columns[1])] {
        let label = painted.text(label);
        assert_near(label.pos.x, line - HALF + CELL_LEFT, "cell text");
        assert_near(
            columns[1..]
                .iter()
                .copied()
                .find(|next| *next > line)
                .unwrap(),
            label.pos.x + label.galley.size().x.ceil() + CELL_LEFT - HALF,
            "next line",
        );
    }
}

#[test]
fn 코드_블록은_원본_pre처럼_마지막_줄바꿈_하나로_빈_줄을_만들지_않는다() {
    const PADDING: f32 = 24.0;
    const LINE: f32 = 20.0;
    for (value, lines) in [
        ("one", 1.0),
        ("one\n", 1.0),
        ("one\n\n", 2.0),
        ("a\nb\n", 2.0),
    ] {
        let painted = paint(vec![code(value)]);
        assert_near(painted.blocks[0].height(), PADDING + LINE * lines, value);
    }
}

#[test]
fn 할_일_체크_상자는_원본_캡처처럼_12px_흰_상자이고_끝난_일에만_회색_체크를_그린다() {
    const UNCHECKED_SIZE: f32 = 9.8;
    let painted = paint(vec![list(
        None,
        vec![
            item(Some(true), vec![Block::Inline(text("done"))]),
            item(Some(false), vec![Block::Inline(text("left"))]),
        ],
    )]);
    let boxes = |fill: Color32| {
        painted
            .paths
            .iter()
            .filter(|path| path.closed && path.fill == fill)
            .map(|path| Rect::from_points(&path.points))
            .collect::<Vec<_>>()
    };
    let checked = boxes(CONTROL_FILL);
    let unchecked = boxes(Color32::WHITE);
    assert_eq!((checked.len(), unchecked.len()), (1, 1));
    for (control, label, size) in [
        (checked[0], "done", TASK_SIZE),
        (unchecked[0], "left", UNCHECKED_SIZE),
    ] {
        let label = painted.text(label);
        assert_near(control.width(), size, "control width");
        assert_near(control.height(), size, "control height");
        assert_near(
            control.center().x,
            label.pos.x + TASK_SIZE / 2.0,
            "control center",
        );
        assert_near(
            control.center().y,
            baseline(label) + TASK_DESCENT - TASK_SIZE / 2.0,
            "control middle",
        );
    }
    let marks = painted
        .paths
        .iter()
        .filter(|path| !path.closed)
        .collect::<Vec<_>>();
    assert_eq!(marks.len(), 1);
    assert!(checked[0].contains_rect(Rect::from_points(&marks[0].points)));
}

#[test]
fn 미리보기의_한글_문단은_원본_webkit처럼_낱말_가운데의_글자_사이에서도_줄을_바꾼다() {
    const WORD: &str = "가나다라마바사아자차카타파하";
    let glyph = {
        let painted = paint(vec![Block::Paragraph(text("가"))]);
        painted.text("가").galley.size().x
    };
    let screen = egui::vec2(glyph * 10.5, SCREEN.y);
    for blocks in [
        vec![Block::Paragraph(text(WORD))],
        vec![Block::Paragraph(vec![
            Inline::Text(span("가나 ")),
            Inline::Text(span(WORD)),
        ])],
    ] {
        let painted = paint_in(blocks, screen);
        let label = painted
            .texts
            .iter()
            .find(|text| text.galley.text().starts_with("가나다라"))
            .unwrap();
        let first = label.galley.rows[0].glyphs.len();
        assert!(first > 0, "the first line keeps the start of the word");
        assert!(label.galley.rows.len() > 1);
        assert_eq!(
            label
                .galley
                .rows
                .iter()
                .map(|row| row.glyphs.len())
                .sum::<usize>(),
            WORD.chars().count()
        );
        assert!(label.galley.rows[0].rect().right() <= screen.x);
    }
}

#[test]
fn 자기_폭에_맞춘_자리의_한글은_폭의_반올림_때문에_마지막_글자를_다음_줄로_넘기지_않는다() {
    const PHRASES: [(&str, &str, &str); 8] = [
        ("설치는 ", "make", " 한 줄이면 됩니다"),
        ("먼저 ", "cargo build", " 명령을 실행합니다"),
        ("값은 ", "true", "입니다"),
        ("이 파일은 ", "src/main.rs", "에서 불러옵니다"),
        ("기본 포트는 ", "3000", "번입니다"),
        ("끝나면 ", "exit", "를 입력하세요"),
        ("가", "b", "나"),
        ("설정을 바꾸려면 ", "config.toml", " 파일을 고칩니다"),
    ];
    let mut wrapped = Vec::new();
    for (before, command, after) in PHRASES {
        let contents = || vec![Block::Paragraph(mixed_with_code(before, command, after))];
        for (place, block) in [
            ("task", list(None, vec![item(Some(true), contents())])),
            ("center", aligned_cell(Alignment::Center, contents())),
            ("right", aligned_cell(Alignment::Right, contents())),
        ] {
            let painted = paint(vec![block]);
            painted.text(before);
            wrapped.extend(
                wrapped_spans(&painted)
                    .into_iter()
                    .map(|text| (place, text.to_owned())),
            );
        }
    }
    assert!(wrapped.is_empty(), "{wrapped:#?}");
}

#[test]
fn 코드가_든_할_일의_체크_상자도_글만_있는_할_일처럼_글자_baseline에_맞춘다() {
    for is_checked in [true, false] {
        let painted = paint(vec![list(
            None,
            vec![
                item(Some(is_checked), vec![Block::Inline(text("plain"))]),
                item(
                    Some(is_checked),
                    vec![Block::Inline(mixed_with_code("mixed ", "code", " end"))],
                ),
            ],
        )]);
        let fill = if is_checked {
            CONTROL_FILL
        } else {
            Color32::WHITE
        };
        let boxes = painted
            .paths
            .iter()
            .filter(|path| path.closed && path.fill == fill)
            .map(|path| Rect::from_points(&path.points))
            .collect::<Vec<_>>();
        let [plain, mixed] = boxes[..] else {
            panic!("{boxes:?}");
        };
        let offset = |control: Rect, label: &str| {
            let label = painted.text(label);
            control.center() - egui::pos2(glyphs_x(label).min, baseline(label))
        };
        let expected = offset(plain, "plain");
        let actual = offset(mixed, "mixed ");
        assert_near(actual.y, expected.y, "control middle");
        assert!(
            (actual.x - expected.x).abs() < PIXEL / 2.0,
            "{actual:?} {expected:?}"
        );
    }
}
