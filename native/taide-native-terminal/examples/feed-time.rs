use std::time::{Duration, Instant};

use taide_native_terminal::{GridDimensions, Limits, Size, TerminalCore};

const LINES: usize = 200_000;
const SCROLLBACK: usize = 10_000;
const ROWS: u16 = 48;
const LARGEST_SCROLLBACK: usize = 100_000;
const RESIZES: u16 = 20;
const RUNS: usize = 5;
const COLUMNS: [u16; 2] = [139, 400];
const CHUNK_BYTES: [usize; 2] = [4 * 1024, 64 * 1024];

fn opened(columns: u16, scrollback: usize) -> TerminalCore {
    TerminalCore::new(
        Size {
            columns,
            rows: ROWS,
        },
        scrollback,
        Limits::default(),
    )
    .unwrap()
}

fn resize_elapsed(scrollback: usize, bytes: &[u8]) -> Duration {
    let mut core = opened(COLUMNS[0], scrollback);
    for bytes in bytes.chunks(CHUNK_BYTES[1]) {
        core.advance(bytes).unwrap();
    }
    let started = Instant::now();
    for step in 1..=RESIZES {
        core.resize(Size {
            columns: COLUMNS[0] - step % 2,
            rows: ROWS,
        })
        .unwrap();
    }
    started.elapsed() / u32::from(RESIZES)
}

fn elapsed(columns: u16, chunk: usize, bytes: &[u8]) -> Duration {
    let mut core = opened(columns, SCROLLBACK);
    let started = Instant::now();
    for bytes in bytes.chunks(chunk) {
        core.advance(bytes).unwrap();
    }
    started.elapsed()
}

fn main() {
    let inputs = [
        (
            "seq",
            (1..=LINES)
                .map(|index| format!("{index}\r\n"))
                .collect::<String>(),
        ),
        (
            "korean",
            (1..=LINES / 4)
                .map(|index| format!("{index} 빌드를 마쳤습니다 e\u{301}\r\n"))
                .collect::<String>(),
        ),
        (
            "links",
            (1..=LINES / 8)
                .map(|index| {
                    format!(
                        "\x1b]8;;file:///tmp/{index}\x1b\\\x1b[32mfile-{index}\x1b[0m\x1b]8;;\x1b\\\r\n"
                    )
                })
                .collect::<String>(),
        ),
    ];
    for (name, input) in &inputs {
        for columns in COLUMNS {
            for chunk in CHUNK_BYTES {
                let mut runs = (0..RUNS)
                    .map(|_| elapsed(columns, chunk, input.as_bytes()))
                    .collect::<Vec<_>>();
                runs.sort();
                println!(
                    "{name} {} bytes, {columns} columns, {chunk} byte chunks: {} ms",
                    input.len(),
                    runs[RUNS / 2].as_millis()
                );
            }
        }
    }
    for scrollback in [SCROLLBACK, LARGEST_SCROLLBACK] {
        println!(
            "resize, {scrollback} scrollback lines: {:.1} ms",
            resize_elapsed(scrollback, inputs[0].1.as_bytes()).as_secs_f64() * 1_000.0
        );
    }
    for columns in COLUMNS {
        let mut core = opened(columns, LARGEST_SCROLLBACK);
        for bytes in inputs[0].1.as_bytes().chunks(CHUNK_BYTES[1]) {
            core.advance(bytes).unwrap();
        }
        println!(
            "{LARGEST_SCROLLBACK} scrollback lines, {columns} columns: {} rows kept",
            core.grid().unwrap().history_size()
        );
    }
}
