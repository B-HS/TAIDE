use alacritty_terminal::{
    event::EventListener,
    grid::{Dimensions, Grid, Row},
    index::Line,
    term::{
        Term, TermMode,
        cell::{Cell, CellExtra},
    },
    vte::Params,
};
use taide_native_retained::{Error, Limits, Report, RetainedBytes, Visitor, measure};

const GRID_COUNT: usize = 2;
const CACHED_ROWS: usize = 1_000;
const ROW_BYTES: usize = 2 * size_of::<Row<Cell>>();
const INITIAL_COMBINING: usize = 4;
const COMBINING_BYTES: usize = 2 * size_of::<char>();
const CELL_EXTRA_BYTES: usize =
    2 * size_of::<usize>() + size_of::<CellExtra>() + INITIAL_COMBINING * size_of::<char>();
const INPUT_GROWTH: usize = 2;
const FIRST_WIDE: char = '\u{1100}';
const PUSH_TITLE: u16 = 22;
const UNDERLINE_COLOR: u16 = 58;
const HYPERLINK_PREFIX: &[u8] = b"8;";

pub(super) fn is_spacing(character: char) -> bool {
    matches!(
        character,
        '\0'..='\u{ac}'
            | '\u{ae}'..='\u{2ff}'
            | '\u{2010}'..='\u{2027}'
            | '\u{2100}'..='\u{2cee}'
            | '\u{4e00}'..='\u{9fff}'
            | '\u{ac00}'..='\u{d7a3}'
            | '\u{fffd}'
    )
}

/// Upper bound of the heap that the stream may have added outside the grid rows since the last
/// measurement. Plain text costs nothing here, so ordinary output never pays for a traversal.
#[derive(Default, RetainedBytes)]
pub(super) struct Growth {
    bytes: usize,
    title: usize,
    repeat: usize,
    is_decorated: bool,
}

impl Growth {
    fn add(&mut self, bytes: usize) {
        self.bytes = self.bytes.saturating_add(bytes);
    }

    pub(super) fn feed(&mut self, bytes: usize) {
        self.add(bytes.saturating_mul(INPUT_GROWTH));
    }

    pub(super) fn print(&mut self, character: char) {
        self.repeat = if !is_spacing(character) {
            COMBINING_BYTES
        } else if self.is_decorated && character >= FIRST_WIDE {
            CELL_EXTRA_BYTES
        } else {
            0
        };
        if self.repeat != 0 {
            self.add(CELL_EXTRA_BYTES);
        }
    }

    pub(super) fn csi(&mut self, params: &Params, intermediates: &[u8], action: char) {
        let first = params
            .iter()
            .next()
            .and_then(|values| values.first())
            .copied()
            .unwrap_or_default();
        match (action, intermediates) {
            ('b', []) => self.add(self.repeat.saturating_mul(usize::from(first.max(1)))),
            ('t', []) if first == PUSH_TITLE => self.add(self.title + size_of::<String>()),
            ('m', []) => {
                self.is_decorated |= params
                    .iter()
                    .any(|values| values.first() == Some(&UNDERLINE_COLOR));
                if self.is_decorated {
                    self.add(CELL_EXTRA_BYTES);
                }
            }
            _ => {}
        }
    }

    pub(super) fn payload(&mut self, payload: &[u8]) {
        self.is_decorated |= payload.starts_with(HYPERLINK_PREFIX);
        self.add(payload.len() + CELL_EXTRA_BYTES);
    }

    pub(super) fn title(&mut self, bytes: usize) {
        self.title = bytes;
    }

    pub(super) fn bytes(&self) -> usize {
        self.bytes
    }

    pub(super) fn settle(&mut self) {
        self.bytes = 0;
    }
}

struct Decorations<'grid>(&'grid Grid<Cell>);

impl RetainedBytes for Decorations<'_> {
    fn visit<'value>(&'value self, visitor: &mut Visitor<'value, '_>) -> Result<(), Error> {
        for line in 0..self.0.screen_lines() as i32 {
            for cell in &self.0[Line(line)] {
                visitor.push(&cell.extra)?;
            }
        }
        Ok(())
    }
}

struct Rows<'grid>(&'grid Grid<Cell>);

impl RetainedBytes for Rows<'_> {
    fn visit<'value>(&'value self, visitor: &mut Visitor<'value, '_>) -> Result<(), Error> {
        for line in self.0.topmost_line().0..=self.0.bottommost_line().0 {
            visitor.push(&self.0[Line(line)])?;
        }
        Ok(())
    }
}

struct RowExtras<'grid>(&'grid Grid<Cell>);

impl RetainedBytes for RowExtras<'_> {
    fn visit<'value>(&'value self, visitor: &mut Visitor<'value, '_>) -> Result<(), Error> {
        for line in self.0.topmost_line().0..=self.0.bottommost_line().0 {
            let row = &self.0[Line(line)];
            if let Some(marker) = row.native_marker_ref() {
                visitor.push(marker)?;
            }
            for cell in row {
                visitor.push(&cell.extra)?;
            }
        }
        Ok(())
    }
}

/// Bytes that a column change left allocated behind the cells of each row.
pub(super) fn spare_bytes(grid: &Grid<Cell>) -> usize {
    let (Ok(rows), Ok(extras)) = (measured(&Rows(grid)), measured(&RowExtras(grid))) else {
        return 0;
    };
    let shown = grid.total_lines() * grid.columns() * size_of::<Cell>();
    rows.bytes
        .saturating_sub(extras.bytes)
        .saturating_sub(shown)
}

pub(super) fn measured(value: &impl RetainedBytes) -> Result<Report, Error> {
    measure(
        value,
        Limits {
            bytes: usize::MAX,
            visits: usize::MAX,
        },
    )
}

/// Bytes of the cells in both screens and the given history rows.
pub(super) fn cell_bytes(size: &impl Dimensions, history: usize) -> usize {
    size.screen_lines()
        .saturating_mul(GRID_COUNT)
        .saturating_add(history)
        .saturating_mul(size.columns())
        .saturating_mul(size_of::<Cell>())
}

/// Largest allocation of both grids once the given history is full.
pub(super) fn grid_bytes(size: &impl Dimensions, history: usize) -> usize {
    size.screen_lines()
        .saturating_mul(GRID_COUNT)
        .saturating_add(CACHED_ROWS)
        .saturating_add(history)
        .saturating_mul(row_bytes(size))
}

/// Number of history rows whose full grid allocation stays within the given bytes.
pub(super) fn history_rows(size: &impl Dimensions, bytes: usize) -> usize {
    (bytes / row_bytes(size)).saturating_sub(size.screen_lines() * GRID_COUNT + CACHED_ROWS)
}

fn row_bytes(size: &impl Dimensions) -> usize {
    size.columns()
        .saturating_mul(size_of::<Cell>())
        .saturating_add(ROW_BYTES)
}

/// Runs `visit` on the grid that owns the history. While the alternate screen is shown its grid is
/// set aside first, because swapping screens clears it.
pub(super) fn with_primary<T: EventListener, R>(
    terminal: &mut Term<T>,
    visit: impl FnOnce(&mut Grid<Cell>) -> R,
) -> R {
    if !terminal.mode().contains(TermMode::ALT_SCREEN) {
        return visit(terminal.grid_mut());
    }
    let blank = Grid::new(terminal.screen_lines(), terminal.columns(), 0);
    let alternate = std::mem::replace(terminal.grid_mut(), blank);
    terminal.swap_alt();
    let result = visit(terminal.grid_mut());
    terminal.swap_alt();
    *terminal.grid_mut() = alternate;
    result
}

fn strip(grid: &mut Grid<Cell>, limit: usize) {
    if measured(&Decorations(grid)).is_ok_and(|report| report.bytes <= limit) {
        return;
    }
    for line in 0..grid.screen_lines() as i32 {
        for cell in &mut grid[Line(line)] {
            cell.extra = None;
        }
    }
}

/// Drops combining characters, links and underline colors from a screen that holds more than
/// `limit` bytes of them, and clears the alternate screen while it is hidden.
pub(super) fn release_screens<T: EventListener>(terminal: &mut Term<T>, limit: usize) {
    with_primary(terminal, |grid| strip(grid, limit));
    if terminal.mode().contains(TermMode::ALT_SCREEN) {
        strip(terminal.grid_mut(), limit);
        return;
    }
    let saved = terminal.grid().saved_cursor.clone();
    terminal.swap_alt();
    terminal.swap_alt();
    terminal.grid_mut().saved_cursor = saved;
}

/// Moves the first row of each wrapped line into an allocation of exactly `columns` cells, because
/// a row that grows in place doubles its allocation.
pub(super) fn reserve(grid: &mut Grid<Cell>, columns: usize) {
    let mut is_first = true;
    for line in grid.topmost_line().0..=grid.bottommost_line().0 {
        let is_wrapped = crate::reflow::is_wrapped(grid, Line(line));
        if std::mem::replace(&mut is_first, !is_wrapped) {
            grid[Line(line)].append_front(Vec::with_capacity(columns));
        }
    }
}

/// Moves each row into an allocation of its own length, which gives back the spare bytes. The rows
/// keep their command block anchors.
pub(super) fn compact(grid: &mut Grid<Cell>) {
    grid.truncate();
    for line in grid.topmost_line().0..=grid.bottommost_line().0 {
        let row = &mut grid[Line(line)];
        row.append_front(Vec::with_capacity(row.len()));
    }
}
