use taide_native_terminal::{CellFlags, Column, GridDimensions, Limits, Line, Size, TerminalCore};

const FIXTURE: &str = include_str!("fixtures/xterm-resize.txt");
const SCROLLBACK: usize = 1_000;
const HEX_RADIX: u32 = 16;
const SCREEN: Size = Size {
    columns: 80,
    rows: 24,
};
const DRAGGED: [(u16, u16); 12] = [
    (61, 24),
    (33, 24),
    (47, 9),
    (12, 24),
    (80, 30),
    (7, 24),
    (140, 24),
    (25, 6),
    (26, 24),
    (90, 24),
    (19, 40),
    (80, 24),
];
const RANDOM_ROUNDS: usize = 4_000;
const RANDOM_COLUMNS: u32 = 40;
const RANDOM_ROWS: u32 = 12;
const RANDOM_HISTORY: usize = 16;

fn size(columns: &str, rows: &str) -> Size {
    Size {
        columns: columns.parse().unwrap(),
        rows: rows.parse().unwrap(),
    }
}

fn bytes(hex: &str) -> Vec<u8> {
    hex.as_bytes()
        .chunks(2)
        .map(|pair| u8::from_str_radix(std::str::from_utf8(pair).unwrap(), HEX_RADIX).unwrap())
        .collect()
}

fn row_text(core: &TerminalCore, line: Line) -> String {
    let grid = core.grid().unwrap();
    (0..grid.columns())
        .map(|column| &grid[line][Column(column)])
        .filter(|cell| {
            !cell
                .flags
                .intersects(CellFlags::WIDE_CHAR_SPACER | CellFlags::LEADING_WIDE_CHAR_SPACER)
        })
        .map(|cell| cell.c)
        .collect::<String>()
        .trim_end()
        .into()
}

fn rows(core: &TerminalCore) -> Vec<String> {
    let grid = core.grid().unwrap();
    let is_wrapped = |line: i32| {
        line > grid.topmost_line().0
            && grid[Line(line - 1)][grid.last_column()]
                .flags
                .contains(CellFlags::WRAPLINE)
    };
    let mut rows: Vec<String> = (grid.topmost_line().0..=grid.bottommost_line().0)
        .map(|line| {
            let prefix = if is_wrapped(line) { '+' } else { '|' };
            format!("{prefix}{}", row_text(core, Line(line)))
        })
        .collect();
    let cursor = grid.history_size() + grid.cursor.point.line.0 as usize;
    while rows.len() > cursor + 1 && rows.last().is_some_and(|row| row == "|") {
        rows.pop();
    }
    rows
}

fn state(core: &TerminalCore) -> Vec<String> {
    let grid = core.grid().unwrap();
    let cursor = &grid.cursor;
    let column = cursor.point.column.0 + usize::from(cursor.input_needs_wrap);
    let mut state = vec![format!(
        "state {} {column} {}",
        grid.history_size(),
        cursor.point.line
    )];
    state.extend(rows(core));
    state
}

fn logical_lines(core: &TerminalCore) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();
    for row in rows(core) {
        match (row.strip_prefix('+'), lines.last_mut()) {
            (Some(rest), Some(line)) => line.push_str(rest),
            _ => lines.push(row[1..].into()),
        }
    }
    lines
}

#[test]
fn 크기를_바꾸면_xterm처럼_커서가_있는_줄은_접지_않고_비어_있는_아래쪽부터_쓴다() {
    let mut failures = Vec::new();
    for case in FIXTURE.split("case ").skip(1) {
        let mut lines = case.lines().peekable();
        let header: Vec<&str> = lines.next().unwrap().split(' ').collect();
        let [name, columns, rows] = header[..] else {
            panic!("{header:?}");
        };
        let mut core =
            TerminalCore::new(size(columns, rows), SCROLLBACK, Limits::default()).unwrap();
        let mut steps = Vec::new();
        while let Some(step) = lines.next() {
            match step.split(' ').collect::<Vec<_>>()[..] {
                ["resize", columns, rows] => {
                    core.resize(size(columns, rows)).unwrap();
                    steps.push(step);
                }
                ["write", hex] => {
                    core.advance(&bytes(hex)).unwrap();
                    steps.push("write");
                }
                _ => panic!("{step}"),
            }
            let mut expected = vec![lines.next().unwrap().to_owned()];
            while let Some(row) =
                lines.next_if(|line| line.starts_with('|') || line.starts_with('+'))
            {
                expected.push(format!("{}{}", &row[..1], row[1..].trim_end()));
            }
            let actual = state(&core);
            if actual != expected {
                failures.push(format!(
                    "{name}: {}\n--- xterm\n{}\n--- native\n{}",
                    steps.join(", "),
                    expected.join("\n"),
                    actual.join("\n")
                ));
                break;
            }
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n\n"));
}

#[test]
fn 폭과_높이를_여러_번_바꿔도_앞선_출력은_한_줄도_사라지지_않는다() {
    let lines: Vec<String> = (0..60)
        .map(|index| format!("{index}:{}|", "가b".repeat(index)))
        .collect();
    for printed in [3, 12, 60] {
        let mut core = TerminalCore::new(SCREEN, SCROLLBACK, Limits::default()).unwrap();
        let expected: Vec<String> = lines[..printed]
            .iter()
            .cloned()
            .chain(["$".into()])
            .collect();
        core.advance(expected.join("\r\n").as_bytes()).unwrap();
        for _ in 0..2 {
            for (columns, rows) in DRAGGED {
                core.resize(Size { columns, rows }).unwrap();
                assert_eq!(logical_lines(&core), expected, "{columns}x{rows}");
            }
        }
    }
}

#[test]
fn 되돌려_보기가_없어도_아래에_빈_줄이_있으면_접힌_출력을_버리지_않는다() {
    let mut core = TerminalCore::new(SCREEN, 0, Limits::default()).unwrap();
    let expected = ["first line".to_owned(), "x".repeat(70), "$".into()];
    core.advance(expected.join("\r\n").as_bytes()).unwrap();
    for columns in [30, 80, 25, 80] {
        core.resize(Size { columns, ..SCREEN }).unwrap();
        assert_eq!(logical_lines(&core), expected);
    }
}

#[test]
fn 커서_아래에_글이_있으면_그_글을_지우지_않고_커서는_자기_줄에_남는다() {
    let mut core = TerminalCore::new(SCREEN, SCROLLBACK, Limits::default()).unwrap();
    let expected = [
        "top".to_owned(),
        "input".into(),
        "y".repeat(70),
        "z".repeat(75),
        "status".into(),
    ];
    core.advance(expected.join("\r\n").as_bytes()).unwrap();
    core.advance(b"\x1b[2;3H").unwrap();
    for columns in [30, 20, 80, 40] {
        core.resize(Size { columns, ..SCREEN }).unwrap();
        assert_eq!(logical_lines(&core), expected);
        assert_eq!(state(&core)[0], "state 0 2 1");
    }
}

#[test]
fn 아무_화면에서나_크기를_바꿔도_커서와_화면이_어긋나지_않는다() {
    let mut seed = 0x2545_f491_u32;
    let mut next = |bound: u32| {
        seed ^= seed << 13;
        seed ^= seed >> 17;
        seed ^= seed << 5;
        seed % bound
    };
    let mut core = TerminalCore::new(SCREEN, RANDOM_HISTORY, Limits::default()).unwrap();
    for round in 0..RANDOM_ROUNDS {
        let output = match next(8) {
            0 => format!("\x1b[{};{}H", next(RANDOM_ROWS), next(RANDOM_COLUMNS)),
            1 => "\x1b[?1049h".into(),
            2 => "\x1b[?1049l".into(),
            3 => "\r\n".repeat(next(RANDOM_ROWS) as usize),
            4 => "\x1b[J".into(),
            5 => "가나다".repeat(next(RANDOM_COLUMNS) as usize),
            6 => "\x1b[44mab \x1b[0m".repeat(next(RANDOM_COLUMNS) as usize),
            _ => "\x1b7\x1b[3;3Hc\x1b8".into(),
        };
        core.advance(output.as_bytes()).unwrap();
        let resized = Size {
            columns: next(RANDOM_COLUMNS) as u16 + 2,
            rows: next(RANDOM_ROWS) as u16 + 1,
        };
        core.resize(resized).unwrap();
        let grid = core.grid().unwrap();
        assert_eq!(grid.columns(), usize::from(resized.columns), "{round}");
        assert_eq!(grid.screen_lines(), usize::from(resized.rows), "{round}");
        assert!(grid.history_size() <= RANDOM_HISTORY, "{round}");
        for cursor in [&grid.cursor, &grid.saved_cursor] {
            assert!(
                (0..i32::from(resized.rows)).contains(&cursor.point.line.0)
                    && cursor.point.column.0 < grid.columns(),
                "{round} {:?}",
                cursor.point
            );
        }
        for line in grid.topmost_line().0..=grid.bottommost_line().0 {
            assert_eq!(grid[Line(line)].len(), grid.columns(), "{round} {line}");
        }
    }
}
