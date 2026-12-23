use super::*;

const SIZE: Size = Size {
    columns: 80,
    rows: 24,
};
const HISTORY: usize = 500;
const RAISED_HISTORY: usize = 20_000;
const WIDE_COLUMNS: u16 = 200;
const COLUMN_STEP: u16 = 10;
const REPEATS: usize = 200;
const BLOCK: u32 = 4_096;

fn unsettled() -> TerminalCore {
    let mut core = TerminalCore::new(SIZE, HISTORY, Limits::default()).unwrap();
    core.allowance = usize::MAX;
    core
}

fn growth(core: &TerminalCore) -> usize {
    core.pending.lock().unwrap().growth.bytes()
}

fn grid_heap(core: &TerminalCore) -> usize {
    retention::grid_bytes(&SIZE, core.grid().unwrap().history_size())
}

#[test]
fn 증가_추정은_결합문자_반복_링크_밑줄색_제목이_실제로_늘린_메모리보다_작지_않다() {
    let link = format!(
        "\x1b]8;;https://example.invalid/{}\x1b\\",
        "s".repeat(REPEATS)
    );
    let inputs = [
        "plain text\r\n".repeat(REPEATS),
        "e\u{301}\u{302}\u{303}한\u{200d}\r\n".repeat(REPEATS),
        "a\u{301}\x1b[900b\r\n".repeat(REPEATS),
        format!("{link}한글 link\x1b]8;;\x1b\\\r\n").repeat(REPEATS),
        format!("{link}한\x1b[70b\r{}\r\n", "x".repeat(70)).repeat(REPEATS),
        "\x1b[4;58;5;9m밑줄\x1b[1;1H한\x1b[1;2Hx\x1b[58;2;1;2;3me\u{301}\r\n".repeat(REPEATS),
        format!(
            "\x1b]2;{}\x07{}",
            "t".repeat(4_000),
            "\x1b[22;0t".repeat(REPEATS)
        ),
        format!("\x1b]133;A\x07{}\r\n", "\x1b]133;C\x07").repeat(REPEATS),
        "\x1b]0;".to_owned() + &"unterminated ".repeat(REPEATS * 10),
    ];
    for input in inputs {
        let mut core = unsettled();
        let before = core.retained().unwrap().bytes;
        for chunk in input.as_bytes().chunks(core.feed_limit()) {
            core.advance(chunk).unwrap();
        }
        let after = core.retained().unwrap().bytes;
        assert!(
            after <= before + grid_heap(&core) + growth(&core),
            "{:?}: {before} -> {after}, estimated {}",
            input.chars().take(24).collect::<String>(),
            growth(&core)
        );
    }
}

#[test]
fn 일반_글과_한글과_상자_글자는_측정을_부르지_않는다() {
    let input = "plain \x1b[1;32m한글 漢字 ├─ ✓ ⠋ → “quoted”\x1b[0m\r\n".repeat(REPEATS);
    let mut core = unsettled();
    core.advance(input.as_bytes()).unwrap();
    assert_eq!(growth(&core), input.len() * 2);
}

#[test]
fn 폭이_있다고_본_글자는_모두_칸에_추가_메모리를_만들지_않는다() {
    for block in 0..=(u32::from(char::MAX) / BLOCK) {
        let characters = (block * BLOCK..(block + 1) * BLOCK)
            .filter_map(char::from_u32)
            .filter(|character| retention::is_spacing(*character) && !character.is_control())
            .collect::<String>();
        if characters.is_empty() {
            continue;
        }
        let mut core = TerminalCore::new(
            Size {
                columns: SIZE.columns,
                rows: u16::try_from(BLOCK / 8).unwrap(),
            },
            0,
            Limits::default(),
        )
        .unwrap();
        core.advance(characters.as_bytes()).unwrap();
        let grid = core.grid().unwrap();
        let combined = (0..grid.screen_lines() as i32)
            .flat_map(|line| &grid[Line(line)])
            .filter_map(|cell| cell.zerowidth())
            .flatten()
            .copied()
            .collect::<Vec<_>>();
        assert_eq!(combined, Vec::<char>::new());
    }
}

#[test]
fn 대체_화면을_비켜두고_primary를_고쳐도_두_화면의_내용과_커서를_보존한다() {
    for prefix in ["", "\x1b[?1049h\x1b[3;4Halternate\x1b7"] {
        let mut core = TerminalCore::new(SIZE, HISTORY, Limits::default()).unwrap();
        core.advance("line\r\n".repeat(HISTORY).as_bytes()).unwrap();
        core.advance(b"\x1b[5;6Hprimary\x1b7").unwrap();
        core.advance(prefix.as_bytes()).unwrap();
        let state = |core: &TerminalCore| {
            let grid = core.grid().unwrap();
            (
                grid.cursor.point,
                grid.saved_cursor.point,
                grid.history_size(),
                grid.iter_from(Point::new(grid.topmost_line(), Column(0)))
                    .map(|cell| cell.c)
                    .collect::<String>(),
            )
        };
        let before = state(&core);
        let terminal = core.terminal.as_mut().unwrap();
        let history = retention::with_primary(terminal, |grid| {
            retention::compact(grid);
            grid.history_size()
        });
        assert!(history > 0);
        retention::release_screens(terminal, usize::MAX);
        assert!(state(&core) == before);
        core.advance(b"\x1b[?1049l").unwrap();
        let (cursor, _, returned, text) = state(&core);
        assert_eq!(cursor, Point::new(Line(4), Column(12)));
        assert_eq!(returned, history);
        assert!(text.contains("primary"));
    }
}

#[test]
fn 줄인_폭의_빈_칸은_명령_표식이_있는_행에서도_돌려받고_표식은_제자리에_남는다() {
    let mut core = TerminalCore::new(SIZE, HISTORY, Limits::default()).unwrap();
    let command = "\x1b]133;A\x07$ run\x1b]133;C\x07\r\nout\r\n\x1b]133;D;0\x07";
    core.advance(command.repeat(REPEATS).as_bytes()).unwrap();
    let columns = SIZE.columns / 2;
    core.resize(Size { columns, ..SIZE }).unwrap();
    let anchors = core.command_start_lines().unwrap();
    assert_eq!(anchors.len(), REPEATS);
    let spare = usize::from(SIZE.columns - columns)
        * size_of::<Cell>()
        * core.grid().unwrap().total_lines();
    assert_eq!(core.spare_bytes, spare);
    let before = core.retained().unwrap().bytes;
    core.compact();
    assert_eq!(core.retained().unwrap().bytes, before - spare);
    assert_eq!(core.command_start_lines().unwrap(), anchors);
}

#[test]
fn 폭을_조금씩_넓히면_남은_칸을_다시_쓰고_상한_가까이에서는_딱_맞게_늘린다() {
    let wide = Size {
        columns: WIDE_COLUMNS,
        ..SIZE
    };
    let mut core = TerminalCore::new(wide, RAISED_HISTORY, Limits::default()).unwrap();
    let output = "line\r\n".repeat(RAISED_HISTORY + REPEATS);
    for chunk in output.as_bytes().chunks(core.feed_limit()) {
        core.advance(chunk).unwrap();
    }
    let row_count = core.grid().unwrap().total_lines();
    let half = WIDE_COLUMNS / 2;
    for columns in (half..=WIDE_COLUMNS).step_by(usize::from(COLUMN_STEP)) {
        core.resize(Size { columns, ..SIZE }).unwrap();
        let spare = usize::from(WIDE_COLUMNS - columns) * size_of::<Cell>();
        assert_eq!(core.spare_bytes, row_count * spare, "{columns}");
    }
    for columns in WIDE_COLUMNS + 1..=WIDE_COLUMNS + COLUMN_STEP {
        core.resize(Size { columns, ..SIZE }).unwrap();
        assert_eq!(core.spare_bytes, 0, "{columns}");
    }
    assert_eq!(core.grid().unwrap().total_lines(), row_count);
}

#[test]
fn 답이_필요한_질의는_몰린_제목보다_늦게_버린다() {
    let mut core = TerminalCore::new(SIZE, HISTORY, Limits::default()).unwrap();
    let titles = "\x1b]2;title\x07".repeat(Limits::default().effect_count * 2);
    let effects = core.advance(format!("\x1b[5n{titles}").as_bytes()).unwrap();
    assert!(matches!(
        effects.first(),
        Some(Effect::Terminal(Event::PtyWrite(text))) if text == "\x1b[0n"
    ));
    assert!(effects.len() <= Limits::default().effect_count);
}
