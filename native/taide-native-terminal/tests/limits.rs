#![cfg(unix)]

use std::io::Write;
use std::sync::mpsc;
use std::time::{Duration, Instant};

use taide_infra::pty::PtySpawnConfig;
use taide_infra::terminal_scan::ScanEvent;
use taide_native_terminal::{
    Column, Effect, GridDimensions, Limits, Line, Point, Selection, SelectionType, Side, Size,
    TerminalCore, TerminalEvent,
    session::{Phase, SharedTerminal},
};

const NARROW: Size = Size {
    columns: 139,
    rows: 48,
};
const MIDDLE: Size = Size {
    columns: 250,
    rows: 60,
};
const WIDE: Size = Size {
    columns: 400,
    rows: 60,
};
const SPLIT: Size = Size {
    columns: 100,
    rows: 50,
};
const UNSPLIT: Size = Size {
    columns: 200,
    rows: 50,
};
const DEFAULT_SCROLLBACK: usize = 10_000;
const RAISED_SCROLLBACK: usize = 20_000;
const LARGEST_SCROLLBACK: usize = 100_000;
const LINES_PAST_LIMIT: usize = 2_000;
const WRAPPED_COLUMNS: usize = 300;
const TEXT_LIMIT: usize = 64 * 1024;
const SELECTION_BYTES: usize = 64 * 1024 * 1024;
const PALETTE_COLORS: usize = 256;
const REPEATED_TITLES: usize = 2_000;
const COMBINING_REPEAT: usize = 500;
const COMBINING_ROWS: usize = 1_000;
const HOSTILE_REPEAT: usize = 60_000;
const HOSTILE_WRITES: usize = 600;
const HOSTILE_ROUNDS: usize = 4;
const PTY_TIMEOUT: Duration = Duration::from_secs(120);

fn core(size: Size, history: usize) -> TerminalCore {
    TerminalCore::new(size, history, Limits::default()).unwrap()
}

fn feed(core: &mut TerminalCore, bytes: &[u8]) {
    for chunk in bytes.chunks(core.feed_limit()) {
        core.advance(chunk).unwrap();
    }
}

fn numbered(count: usize) -> String {
    (1..=count).map(|index| format!("{index}\r\n")).collect()
}

fn row_text(core: &TerminalCore, line: Line) -> String {
    let grid = core.grid().unwrap();
    (0..grid.columns())
        .map(|column| grid[line][Column(column)].c)
        .collect::<String>()
        .trim_end()
        .into()
}

fn screen_text(core: &TerminalCore) -> String {
    let rows = core.grid().unwrap().screen_lines() as i32;
    (0..rows)
        .map(|line| row_text(core, Line(line)))
        .collect::<Vec<_>>()
        .join("\n")
}

fn assert_contiguous_history(core: &TerminalCore, printed: usize) {
    let grid = core.grid().unwrap();
    let history = grid.history_size();
    let newest_in_history = printed + 1 - grid.screen_lines();
    assert_eq!(row_text(core, Line(-1)), newest_in_history.to_string());
    assert_eq!(
        row_text(core, grid.topmost_line()),
        (newest_in_history + 1 - history).to_string()
    );
}

fn assert_within_budget(core: &TerminalCore) {
    assert!(core.retained().unwrap().bytes <= Limits::default().retained_bytes);
}

#[test]
fn 기본_되돌려보기_줄수는_폭_139와_400에서_모두_차도_오래된_줄만_버린다() {
    for size in [NARROW, WIDE] {
        let mut core = core(size, DEFAULT_SCROLLBACK);
        let printed = DEFAULT_SCROLLBACK + LINES_PAST_LIMIT;
        feed(&mut core, numbered(printed).as_bytes());
        assert_eq!(core.grid().unwrap().history_size(), DEFAULT_SCROLLBACK);
        assert_contiguous_history(&core, printed);
        assert_within_budget(&core);
    }
}

#[test]
fn 가장_큰_되돌려보기_줄수는_메모리_상한까지만_남기고_계속_출력을_받는다() {
    for size in [NARROW, WIDE] {
        let mut core = core(size, LARGEST_SCROLLBACK);
        let printed = LARGEST_SCROLLBACK + LINES_PAST_LIMIT;
        feed(&mut core, numbered(printed).as_bytes());
        assert_eq!(core.history(), LARGEST_SCROLLBACK);
        assert!(core.grid().unwrap().history_size() >= DEFAULT_SCROLLBACK);
        assert_contiguous_history(&core, printed);
        assert_within_budget(&core);
    }
}

#[test]
fn 가장_큰_되돌려보기_줄수로도_모든_폭에서_열리고_실행중에도_받아들인다() {
    for size in [NARROW, MIDDLE, WIDE] {
        for history in [LARGEST_SCROLLBACK, usize::MAX] {
            let mut opened = core(size, history);
            feed(&mut opened, b"opened");
            assert_eq!(row_text(&opened, Line(0)), "opened");
        }
        let mut changed = core(size, DEFAULT_SCROLLBACK);
        assert!(changed.set_history(LARGEST_SCROLLBACK).unwrap());
        assert_eq!(changed.history(), LARGEST_SCROLLBACK);
        feed(&mut changed, b"changed");
        assert_eq!(row_text(&changed, Line(0)), "changed");
    }
}

#[test]
fn 큰_되돌려보기를_채운_뒤_폭을_바꿔도_최근_줄을_남기고_크기를_받아들인다() {
    let printed = LARGEST_SCROLLBACK / 2;
    for is_alternate in [false, true] {
        let mut core = core(NARROW, LARGEST_SCROLLBACK);
        feed(&mut core, numbered(printed).as_bytes());
        if is_alternate {
            feed(&mut core, b"\x1b[?1049halternate");
        }
        for size in [WIDE, NARROW, MIDDLE] {
            core.validate_resize(size).unwrap();
            core.resize(size).unwrap();
            assert_within_budget(&core);
        }
        if is_alternate {
            assert!(screen_text(&core).contains("alternate"));
            feed(&mut core, b"\x1b[?1049l");
        }
        assert!(core.grid().unwrap().history_size() >= DEFAULT_SCROLLBACK);
        assert!(screen_text(&core).contains(&printed.to_string()));
    }
}

#[test]
fn 폭을_줄였다가_다시_넓혀도_상한_안에_드는_되돌려보기는_한_줄도_버리지_않는다() {
    let halved_wide = Size {
        columns: UNSPLIT.columns,
        ..WIDE
    };
    for (size, narrower, history) in [
        (UNSPLIT, SPLIT, RAISED_SCROLLBACK),
        (WIDE, halved_wide, DEFAULT_SCROLLBACK),
    ] {
        for is_alternate in [false, true] {
            let mut core = core(size, history);
            let printed = history + LINES_PAST_LIMIT;
            feed(&mut core, numbered(printed).as_bytes());
            if is_alternate {
                feed(&mut core, b"\x1b[?1049halternate");
            }
            for next in [narrower, size, narrower, size] {
                core.resize(next).unwrap();
                assert_within_budget(&core);
            }
            if is_alternate {
                feed(&mut core, b"\x1b[?1049l");
            }
            assert_eq!(core.grid().unwrap().history_size(), history);
            assert_contiguous_history(&core, printed);
        }
    }
}

#[test]
fn 접힌_줄을_넓혀_합칠_때는_합친_뒤의_줄_수로_상한을_잰다() {
    let mut core = core(UNSPLIT, RAISED_SCROLLBACK);
    let output = (1..=RAISED_SCROLLBACK)
        .map(|index| format!("{index:0WRAPPED_COLUMNS$}\r\n"))
        .collect::<String>();
    feed(&mut core, output.as_bytes());
    let oldest = |core: &TerminalCore| {
        row_text(core, core.grid().unwrap().topmost_line())
            .parse::<usize>()
            .unwrap()
    };
    assert_eq!(core.grid().unwrap().history_size(), RAISED_SCROLLBACK);
    let before = oldest(&core);
    core.resize(Size {
        columns: WIDE.columns,
        ..UNSPLIT
    })
    .unwrap();
    assert_within_budget(&core);
    assert_eq!(oldest(&core), before);
}

#[test]
fn 전체_선택은_기본_되돌려보기를_가득_채운_글을_모두_꺼낸다() {
    let mut core = core(NARROW, DEFAULT_SCROLLBACK);
    let printed = DEFAULT_SCROLLBACK + LINES_PAST_LIMIT;
    let line = "x".repeat(usize::from(NARROW.columns));
    feed(&mut core, format!("{line}\r\n").repeat(printed).as_bytes());
    let grid = core.grid().unwrap();
    let mut selection = Selection::new(
        SelectionType::Simple,
        Point::new(grid.topmost_line(), Column(0)),
        Side::Left,
    );
    selection.update(
        Point::new(grid.bottommost_line(), grid.last_column()),
        Side::Right,
    );
    let text = core
        .selection_text(&selection, SELECTION_BYTES)
        .unwrap()
        .unwrap();
    assert_eq!(
        text.lines().filter(|text| *text == line).count(),
        DEFAULT_SCROLLBACK + usize::from(NARROW.rows) - 1
    );
}

#[test]
fn utf8이_아닌_바이트는_대체_문자로_보이고_글_버퍼는_끝부분만_남긴다() {
    const EUC_KR: &[u8] = b"\xb0\xa1\xb3\xaa\xb4\xd9";
    let mut core = core(NARROW, DEFAULT_SCROLLBACK);
    let marker = b"\r\nEUC-KR END";
    let mut bytes = EUC_KR.repeat((core.feed_limit() - marker.len()) / EUC_KR.len());
    bytes.extend_from_slice(marker);
    core.advance(b"before\r\n").unwrap();
    let outcome = core.advance_outcome(&bytes).unwrap();
    assert!(outcome.text.len() <= TEXT_LIMIT);
    assert!(outcome.text.len() >= TEXT_LIMIT / 4);
    assert!(outcome.text.ends_with("EUC-KR END"));
    assert!(outcome.text.contains(char::REPLACEMENT_CHARACTER));
    assert_eq!(outcome.overlap, "");
    let screen = screen_text(&core);
    assert!(screen.contains(char::REPLACEMENT_CHARACTER));
    assert!(screen.contains("EUC-KR END"));
    let next = core.advance_outcome(b" next").unwrap();
    assert_eq!(next.text, " next");
    assert!(next.overlap.ends_with("EUC-KR END"));
}

#[test]
fn 동기화_출력이_글_버퍼보다_커도_화면을_한번에_그리고_끝부분만_남긴다() {
    let mut core = core(NARROW, DEFAULT_SCROLLBACK);
    let printed = LINES_PAST_LIMIT * 10;
    feed(&mut core, b"\x1b[?2026h");
    feed(&mut core, numbered(printed).as_bytes());
    let outcome = core.advance_outcome(b"\x1b[?2026l").unwrap();
    assert!(outcome.text.len() <= TEXT_LIMIT);
    assert!(outcome.text.trim_end().ends_with(&printed.to_string()));
    assert_contiguous_history(&core, printed);
}

#[test]
fn 몰린_벨은_하나로_합치고_제목은_최근_것을_남긴다() {
    let mut core = core(NARROW, DEFAULT_SCROLLBACK);
    let mut bytes = vec![7; core.feed_limit() / 2];
    bytes.extend_from_slice(b"\x1b[5n");
    bytes.extend_from_slice(&vec![7; core.feed_limit() / 4]);
    let effects = core.advance(&bytes).unwrap();
    let bells = effects
        .iter()
        .filter(|effect| matches!(effect, Effect::Terminal(TerminalEvent::Bell)))
        .count();
    assert_eq!(bells, 1);
    assert!(effects.iter().any(
        |effect| matches!(effect, Effect::Terminal(TerminalEvent::PtyWrite(text)) if text == "\x1b[0n")
    ));
    let titles = (1..=REPEATED_TITLES)
        .map(|index| format!("\x1b]2;title-{index}\x07"))
        .collect::<String>();
    let effects = core.advance(titles.as_bytes()).unwrap();
    assert!(!effects.is_empty() && effects.len() < REPEATED_TITLES);
    let latest = format!("title-{REPEATED_TITLES}");
    assert!(matches!(
        effects.last(),
        Some(Effect::Stream(ScanEvent::Title(title))) if *title == latest
    ));
    feed(&mut core, b"alive");
    assert_eq!(row_text(&core, Line(0)), "alive");
}

#[test]
fn 색_256개를_한번에_물어도_모든_질의에_순서대로_답할_수_있다() {
    let mut core = core(NARROW, DEFAULT_SCROLLBACK);
    let mut queries = (0..PALETTE_COLORS)
        .map(|index| format!("\x1b]4;{index};?\x07"))
        .collect::<String>();
    queries.push_str("\x1b[c");
    let effects = core.advance(queries.as_bytes()).unwrap();
    let asked = effects
        .iter()
        .filter_map(|effect| match effect {
            Effect::Terminal(TerminalEvent::NativeColorRequest(index, _)) => Some(*index),
            _ => None,
        })
        .collect::<Vec<_>>();
    assert_eq!(asked, (0..PALETTE_COLORS).collect::<Vec<_>>());
    assert!(matches!(
        effects.last(),
        Some(Effect::Terminal(TerminalEvent::PtyWrite(_)))
    ));
}

#[test]
fn 칸마다_결합_문자를_쌓는_출력은_오래된_줄을_버려_상한_안에_머문다() {
    let mut core = core(NARROW, DEFAULT_SCROLLBACK);
    let cell = format!("a\u{301}\x1b[{COMBINING_REPEAT}b");
    let row = format!("{}\r\n", cell.repeat(usize::from(NARROW.columns)));
    for _ in 0..COMBINING_ROWS {
        core.advance(row.as_bytes()).unwrap();
    }
    assert_within_budget(&core);
    let history = core.grid().unwrap().history_size();
    assert!(history > 0 && history < COMBINING_ROWS);
    feed(&mut core, b"alive\r\n");
    feed(&mut core, numbered(DEFAULT_SCROLLBACK * 2).as_bytes());
    assert_within_budget(&core);
    assert_eq!(core.grid().unwrap().history_size(), DEFAULT_SCROLLBACK);
}

#[test]
fn 보이는_칸과_대체_화면_뒤에_숨긴_칸의_결합_문자도_상한을_넘지_못한다() {
    let bomb = format!(
        "a\u{301}{}",
        format!("\x1b[{HOSTILE_REPEAT}b").repeat(HOSTILE_WRITES)
    );
    let mut visible = core(NARROW, DEFAULT_SCROLLBACK);
    visible.advance(bomb.as_bytes()).unwrap();
    assert_within_budget(&visible);
    assert_eq!(row_text(&visible, Line(0)), "a");
    let mut hidden = core(NARROW, DEFAULT_SCROLLBACK);
    for _ in 0..HOSTILE_ROUNDS {
        let round = format!("\x1b[?1049l{bomb}\r\n\x1b[?1049hshown");
        hidden.advance(round.as_bytes()).unwrap();
        assert_within_budget(&hidden);
        assert!(screen_text(&hidden).contains("shown"));
    }
    feed(&mut hidden, b"\x1b[?1049l");
    assert!(screen_text(&hidden).starts_with("a\na"));
    let mut left = core(NARROW, DEFAULT_SCROLLBACK);
    feed(&mut left, numbered(LINES_PAST_LIMIT).as_bytes());
    for _ in 0..HOSTILE_ROUNDS {
        left.advance(format!("\x1b[?1049h{bomb}\x1b[?1049l").as_bytes())
            .unwrap();
        assert_within_budget(&left);
        assert_contiguous_history(&left, LINES_PAST_LIMIT);
    }
}

struct Shell {
    terminal: SharedTerminal,
    pty: taide_infra::pty::PtySession,
    frames: mpsc::Receiver<()>,
    home: std::path::PathBuf,
}

impl Drop for Shell {
    fn drop(&mut self) {
        drop(self.pty.kill());
        drop(std::fs::remove_dir_all(&self.home));
    }
}

impl Shell {
    fn open(name: &str, size: Size, history: usize) -> Self {
        let home = std::env::temp_dir().join(format!(
            "taide-native-terminal-limits-{name}-{}-{}",
            size.columns,
            std::process::id()
        ));
        std::fs::create_dir_all(&home).unwrap();
        let terminal = SharedTerminal::new(size, history, Limits::default()).unwrap();
        let (sender, frames) = mpsc::channel();
        let pty = terminal
            .spawn(
                PtySpawnConfig {
                    shell: Some("/bin/sh".into()),
                    cwd: home.to_str().unwrap().into(),
                    cols: size.columns,
                    rows: size.rows,
                    extra_env: vec![
                        ("HOME".into(), home.to_str().unwrap().into()),
                        ("HISTFILE".into(), "/dev/null".into()),
                    ],
                },
                move |_| sender.send(()).is_ok(),
            )
            .unwrap();
        let shell = Self {
            terminal,
            pty,
            frames,
            home,
        };
        shell.run("unset HISTFILE; echo ready-$((40+2))", "ready-42");
        shell
    }

    fn run(&self, command: &str, answer: &str) {
        let writer = self.pty.writer_handle();
        writeln!(writer.lock(), "{command}").unwrap();
        let deadline = Instant::now() + PTY_TIMEOUT;
        loop {
            let (phase, is_answered) = self
                .terminal
                .snapshot(|state| {
                    let is_answered = state.phase == Phase::Running
                        && screen_text(state.core).lines().any(|line| line == answer);
                    (state.phase, is_answered)
                })
                .unwrap();
            assert_eq!(phase, Phase::Running, "{command}");
            if is_answered {
                return;
            }
            let remaining = deadline.saturating_duration_since(Instant::now());
            self.frames.recv_timeout(remaining).unwrap();
        }
    }
}

#[test]
fn 실제_pty는_긴_출력과_euc_kr_1mb와_벨_10만개_뒤에도_같은_셸로_답한다() {
    for size in [NARROW, WIDE] {
        let shell = Shell::open("default", size, DEFAULT_SCROLLBACK);
        let identity = shell.home.join("shell.pid");
        shell.run("echo $$ > shell.pid; echo saved-$((40+2))", "saved-42");
        let before = std::fs::read_to_string(&identity).unwrap();
        shell.run("seq 200000; echo lines-$((40+2))", "lines-42");
        assert_eq!(
            shell
                .terminal
                .snapshot(|state| state.core.grid().unwrap().history_size())
                .unwrap(),
            DEFAULT_SCROLLBACK
        );
        std::fs::write(
            shell.home.join("euc-kr.log"),
            b"\xb7\xce\xb1\xd7 \xc7\xd1 \xc1\xd9\n".repeat(100_000),
        )
        .unwrap();
        shell.run("cat euc-kr.log; echo bytes-$((40+2))", "bytes-42");
        shell.run(
            "head -c 100000 /dev/zero | tr '\\0' '\\7'; echo; echo bells-$((40+2))",
            "bells-42",
        );
        shell.run(
            "test $$ = $(cat shell.pid) && echo same-$((40+2))",
            "same-42",
        );
        assert_eq!(std::fs::read_to_string(&identity).unwrap(), before);
    }
}

#[test]
fn 실제_pty는_가장_큰_되돌려보기에서도_열리고_긴_출력_뒤에_답한다() {
    for size in [NARROW, WIDE] {
        let shell = Shell::open("largest", size, LARGEST_SCROLLBACK);
        shell.run("seq 200000; echo lines-$((40+2))", "lines-42");
        shell
            .terminal
            .snapshot(|state| {
                assert!(state.core.grid().unwrap().history_size() >= DEFAULT_SCROLLBACK);
                assert_within_budget(state.core);
            })
            .unwrap();
    }
}
