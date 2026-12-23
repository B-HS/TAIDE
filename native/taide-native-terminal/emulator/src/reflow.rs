use std::sync::{Arc, atomic::AtomicUsize};

use alacritty_terminal::{
    event::EventListener,
    grid::{Dimensions, Grid, GridCell, Row},
    index::{Column, Line},
    term::{
        Term,
        cell::{Cell, Flags},
    },
};

use crate::{Size, retention::with_primary};

struct HeldRow {
    row: Row<Cell>,
    is_wrapped: bool,
}

struct CursorLine {
    rows: Vec<HeldRow>,
    below: usize,
    column: usize,
    anchor: Arc<AtomicUsize>,
}

pub(super) fn is_wrapped(grid: &Grid<Cell>, line: Line) -> bool {
    grid[line][grid.last_column()]
        .flags
        .contains(Flags::WRAPLINE)
}

fn fit(row: &mut Row<Cell>, columns: usize, is_wrapped: bool) {
    if let Some(last) = row.last_mut() {
        last.flags.remove(Flags::WRAPLINE);
    }
    drop(row.shrink(columns));
    row.grow(columns);
    let last = &mut row[Column(columns - 1)];
    if last.flags.contains(Flags::WIDE_CHAR) {
        *last = Cell::default();
    }
    last.flags.set(Flags::WRAPLINE, is_wrapped);
}

impl CursorLine {
    fn take(grid: &mut Grid<Cell>) -> Self {
        let cursor = grid.cursor.point.line;
        let mut first = cursor;
        while first > grid.topmost_line() && is_wrapped(grid, first - 1) {
            first -= 1;
        }
        let mut last = cursor;
        while last < grid.bottommost_line() && is_wrapped(grid, last) {
            last += 1;
        }
        let columns = grid.columns();
        let rows = (first.0..=last.0)
            .map(|line| {
                let is_wrapped = is_wrapped(grid, Line(line));
                let row = std::mem::replace(&mut grid[Line(line)], Row::new(columns));
                HeldRow { row, is_wrapped }
            })
            .collect();
        let column = grid.cursor.point.column.0 + usize::from(grid.cursor.input_needs_wrap);
        grid.cursor.point.column = Column(0);
        grid.cursor.input_needs_wrap = false;
        Self {
            rows,
            below: (last.0 - cursor.0) as usize,
            column,
            anchor: grid[last].native_marker(),
        }
    }

    fn put_back(self, grid: &mut Grid<Cell>) -> Line {
        let columns = grid.columns();
        grid.cursor.point.column = Column(self.column.min(columns - 1));
        let last = (grid.topmost_line().0..=grid.bottommost_line().0)
            .rev()
            .map(Line)
            .find(|line| {
                grid[*line]
                    .native_marker_ref()
                    .is_some_and(|marker| Arc::ptr_eq(marker, &self.anchor))
            });
        let Some(last) = last else {
            return grid.cursor.point.line;
        };
        let lines = (grid.topmost_line().0..=last.0).rev().map(Line);
        for (line, mut held) in lines.zip(self.rows.into_iter().rev()) {
            fit(&mut held.row, columns, held.is_wrapped);
            grid[line] = held.row;
        }
        last - self.below
    }
}

fn resize_rows<T: EventListener>(terminal: &mut Term<T>, rows: u16, columns: u16) {
    let (history, is_at_bottom) = with_primary(terminal, |grid| {
        (
            grid.history_size(),
            grid.cursor.point.line == grid.bottommost_line(),
        )
    });
    terminal.resize(Size { columns, rows });
    if is_at_bottom {
        return;
    }
    with_primary(terminal, |grid| {
        let pulled = history.saturating_sub(grid.history_size());
        if pulled == 0 {
            return;
        }
        let template = std::mem::take(&mut grid.cursor.template);
        let screen = Line(0)..grid.bottommost_line() + 1;
        grid.scroll_up(&screen, pulled);
        grid.cursor.template = template;
        grid.cursor.point.line -= pulled;
        grid.saved_cursor.point.line -= pulled;
    });
}

fn occupied(row: &Row<Cell>) -> usize {
    row.into_iter()
        .rposition(|cell| !cell.is_empty())
        .map_or(0, |last| last + 1)
}

/// Number of the newest history rows that take at most `limit` rows once wrapped rows join on a
/// screen of `columns` columns.
pub(super) fn joined_history(grid: &Grid<Cell>, columns: usize, limit: usize) -> usize {
    let history = grid.history_size();
    if history <= limit {
        return history;
    }
    let mut available = limit + grid.screen_lines();
    let mut line = grid.bottommost_line();
    while available > 0 && line >= grid.topmost_line() {
        let last = line;
        while line > grid.topmost_line() && is_wrapped(grid, line - 1) {
            line -= 1;
        }
        let wrapped = (last - line).0 as usize * grid.columns();
        let joined = if wrapped == 0 {
            1
        } else {
            (wrapped + occupied(&grid[last])).div_ceil(columns)
        };
        if joined > available {
            line = last - available * columns / grid.columns();
            break;
        }
        available -= joined;
        line -= 1;
    }
    usize::try_from(-1 - line.0).unwrap_or_default()
}

fn use_blank_rows(grid: &mut Grid<Cell>, cursor: Line) -> usize {
    let blank = (cursor.0.max(0) + 1..=grid.bottommost_line().0)
        .rev()
        .take_while(|line| grid[Line(*line)].is_clear())
        .count();
    let pulled = grid.history_size().min(blank);
    let (lines, columns) = (grid.screen_lines(), grid.columns());
    grid.resize(false, lines - pulled, columns);
    grid.resize(false, lines, columns);
    pulled
}

/// Resizes both screens the way xterm does. The line with the cursor is cut or padded instead of
/// reflowed because the shell redraws its prompt from the row where it began. Rows that a narrower
/// screen adds use the blank rows below the cursor while nothing has scrolled off yet, and a taller
/// screen brings rows back only when the cursor is on the last row.
pub(super) fn resize<T: EventListener>(terminal: &mut Term<T>, size: Size, history: usize) {
    if terminal.screen_lines() != size.screen_lines() {
        let columns = terminal.columns() as u16;
        resize_rows(terminal, size.rows, columns);
    }
    if terminal.columns() == size.columns() {
        return;
    }
    let (cursor_line, is_unscrolled) = with_primary(terminal, |grid| {
        (CursorLine::take(grid), grid.history_size() == 0)
    });
    if is_unscrolled {
        terminal.native_set_scrolling_history(history + size.screen_lines());
    }
    terminal.resize(size);
    with_primary(terminal, |grid| {
        let cursor = cursor_line.put_back(grid);
        grid.cursor.point.line = cursor.max(Line(0));
        let pulled = if is_unscrolled {
            use_blank_rows(grid, cursor)
        } else {
            0
        };
        grid.cursor.point.line = (cursor + pulled).max(Line(0));
    });
    if is_unscrolled {
        terminal.native_set_scrolling_history(history);
    }
}
