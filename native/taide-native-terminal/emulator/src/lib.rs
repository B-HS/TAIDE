use std::collections::VecDeque;
use std::sync::{Arc, Mutex};

use alacritty_terminal::{
    event::{Event, EventListener},
    grid::{Dimensions, Grid, Scroll},
    term::{Config, Osc52, RenderableContent, Term, TermDamage, TermMode, cell::Cell},
    vte::{
        Params,
        ansi::{Processor, StreamObserver},
    },
};
use taide_model::error::{AppError, AppResult};
use taide_model::terminal_scan::{MAX_TITLE_BYTES, ScanEvent, classify_osc_payload};
use taide_native_retained::{Report, RetainedBytes, Visitor};

pub mod input;
mod reflow;
mod retention;
mod selection_bounds;
mod selection_text;
mod stream;

pub use alacritty_terminal::event::{
    ColorQuery, Event as TerminalEvent, TextAreaSizeQuery, WindowSize,
};
pub use alacritty_terminal::grid::Dimensions as GridDimensions;
pub use alacritty_terminal::index::{Column, Line, Point, Side};
pub use alacritty_terminal::selection::{Selection, SelectionRange, SelectionType};
pub use alacritty_terminal::term::NativeSelectionStamp as SelectionStamp;
pub use alacritty_terminal::term::native_commands::{
    CommandBlock, CommandColors, CommandDecoration, MAX_COMMAND_BLOCKS,
};
pub use alacritty_terminal::term::{TermMode as Mode, cell::Flags as CellFlags, color::Colors};
pub use alacritty_terminal::vte::ansi::{Color, CursorShape, CursorStyle, NamedColor, Rgb};
pub use selection_bounds::SelectionGranularity;

const DEFAULT_GRID_BYTES: usize = 128 * 1024 * 1024;
const DEFAULT_FEED_BYTES: usize = 64 * 1024;
const DEFAULT_EFFECT_BYTES: usize = 64 * 1024;
const DEFAULT_EFFECT_COUNT: usize = 1024;
const FEED_SLICE_BYTES: usize = 1024;
const HEADROOM_DIVISOR: usize = 16;
const SELECTION_CELL_VISITS: usize = 2;
const SELECTION_ROW_VISITS: usize = 8;

#[derive(Clone, Copy, Debug, PartialEq, Eq, RetainedBytes)]
pub struct Size {
    pub columns: u16,
    pub rows: u16,
}

impl Dimensions for Size {
    fn total_lines(&self) -> usize {
        self.screen_lines()
    }
    fn screen_lines(&self) -> usize {
        usize::from(self.rows)
    }
    fn columns(&self) -> usize {
        usize::from(self.columns)
    }
}

#[derive(Clone, Copy, RetainedBytes)]
pub struct Limits {
    pub grid_bytes: usize,
    pub feed_bytes: usize,
    pub effect_bytes: usize,
    pub effect_count: usize,
    pub retained_bytes: usize,
}

impl Default for Limits {
    fn default() -> Self {
        Self {
            grid_bytes: DEFAULT_GRID_BYTES,
            feed_bytes: DEFAULT_FEED_BYTES,
            effect_bytes: DEFAULT_EFFECT_BYTES,
            effect_count: DEFAULT_EFFECT_COUNT,
            retained_bytes: DEFAULT_GRID_BYTES,
        }
    }
}

pub enum Effect {
    Stream(ScanEvent),
    Terminal(Event),
}

impl RetainedBytes for Effect {
    fn visit<'value>(
        &'value self,
        visitor: &mut Visitor<'value, '_>,
    ) -> Result<(), taide_native_retained::Error> {
        match self {
            Self::Terminal(event) => visitor.push(event),
            Self::Stream(
                ScanEvent::Cwd(text)
                | ScanEvent::Title(text)
                | ScanEvent::AgentEvent(text)
                | ScanEvent::Notification9(text),
            ) => visitor.push(text),
            Self::Stream(ScanEvent::CommandMarker(marker)) => {
                match marker {
                    taide_model::terminal_scan::CommandMarker::OutputStart => {}
                    taide_model::terminal_scan::CommandMarker::Finished { exit_code } => {
                        visitor.push(exit_code)?
                    }
                }
                Ok(())
            }
        }
    }
}

#[derive(RetainedBytes)]
pub struct Outcome {
    pub effects: Vec<Effect>,
    pub text: String,
    pub overlap: String,
}

impl Effect {
    fn queued_bytes(&self) -> usize {
        let payload = match self {
            Self::Stream(
                ScanEvent::Cwd(text)
                | ScanEvent::Title(text)
                | ScanEvent::AgentEvent(text)
                | ScanEvent::Notification9(text),
            )
            | Self::Terminal(Event::PtyWrite(text)) => text.capacity(),
            Self::Terminal(Event::NativeColorRequest(_, query)) => {
                query.prefix.capacity() + query.terminator.capacity()
            }
            _ => 0,
        };
        payload + size_of::<Self>()
    }

    fn is_bell(&self) -> bool {
        matches!(self, Self::Terminal(Event::Bell))
    }

    fn is_reply(&self) -> bool {
        matches!(
            self,
            Self::Terminal(
                Event::PtyWrite(_)
                    | Event::NativeColorRequest(..)
                    | Event::NativeTextAreaSizeRequest(_)
            )
        )
    }
}

#[derive(RetainedBytes)]
struct Pending {
    effects: VecDeque<Effect>,
    bytes: usize,
    has_bell: bool,
    limits: Limits,
    stream: stream::NormalizedStream,
    growth: retention::Growth,
}

impl Pending {
    fn new(limits: Limits) -> Self {
        Self {
            effects: VecDeque::new(),
            bytes: 0,
            has_bell: false,
            limits,
            stream: stream::NormalizedStream::default(),
            growth: retention::Growth::default(),
        }
    }

    fn push(&mut self, effect: Effect) {
        let bytes = effect.queued_bytes();
        if bytes > self.limits.effect_bytes || (effect.is_bell() && self.has_bell) {
            return;
        }
        while self.bytes + bytes > self.limits.effect_bytes
            || self.effects.len() >= self.limits.effect_count
        {
            self.drop_oldest();
        }
        self.has_bell |= effect.is_bell();
        self.bytes += bytes;
        self.effects.push_back(effect);
    }

    fn drop_oldest(&mut self) {
        let index = self
            .effects
            .iter()
            .position(|effect| !effect.is_reply())
            .unwrap_or_default();
        let Some(dropped) = self.effects.remove(index) else {
            return;
        };
        self.bytes -= dropped.queued_bytes();
        self.has_bell &= !dropped.is_bell();
    }

    fn take_effects(&mut self) -> Vec<Effect> {
        self.bytes = 0;
        self.has_bell = false;
        std::mem::take(&mut self.effects).into()
    }
}

#[derive(Clone, RetainedBytes)]
struct Listener(Arc<Mutex<Pending>>);

impl EventListener for Listener {
    fn send_event(&self, event: Event) {
        if matches!(
            event,
            Event::ClipboardLoad(..)
                | Event::ClipboardStore(..)
                | Event::MouseCursorDirty
                | Event::Wakeup
                | Event::CursorBlinkingChange
        ) {
            return;
        }
        let mut pending = self.0.lock().unwrap_or_else(|error| error.into_inner());
        if let Event::Title(title) = &event {
            pending.growth.title(title.len());
            if title.len() <= MAX_TITLE_BYTES
                && let Some(effect) = classify_osc_payload(&format!("2;{title}"))
            {
                pending.push(Effect::Stream(effect));
            }
            return;
        }
        pending.push(Effect::Terminal(event));
    }
}

#[derive(RetainedBytes)]
struct Observer(Arc<Mutex<Pending>>);

impl std::fmt::Debug for Observer {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str("TerminalObserver")
    }
}

impl StreamObserver for Observer {
    fn visit_retained<'value>(
        &'value self,
        visitor: &mut Visitor<'value, '_>,
    ) -> Result<(), taide_native_retained::Error> {
        visitor.push(self)
    }

    fn observe(&mut self, _: &[&[u8]], _: bool) {}

    fn observe_print(&mut self, character: char) {
        let mut pending = self.0.lock().unwrap_or_else(|error| error.into_inner());
        pending.stream.print(character);
        pending.growth.print(character);
    }

    fn observe_execute(&mut self, byte: u8) {
        let mut pending = self.0.lock().unwrap_or_else(|error| error.into_inner());
        pending.stream.execute(byte);
    }

    fn observe_csi(
        &mut self,
        params: &Params,
        intermediates: &[u8],
        is_ignored: bool,
        action: char,
    ) {
        let mut pending = self.0.lock().unwrap_or_else(|error| error.into_inner());
        pending
            .stream
            .csi(params, intermediates, is_ignored, action);
        pending.growth.csi(params, intermediates, action);
    }

    fn observe_payload(&mut self, payload: &[u8], _: bool) {
        let mut pending = self.0.lock().unwrap_or_else(|error| error.into_inner());
        pending.growth.payload(payload);
        let Some(effect) = std::str::from_utf8(payload)
            .ok()
            .and_then(classify_osc_payload)
        else {
            return;
        };
        if !matches!(effect, ScanEvent::Title(_)) {
            pending.push(Effect::Stream(effect));
        }
    }
}

#[derive(RetainedBytes)]
pub struct TerminalCore {
    terminal: Option<Term<Listener>>,
    parser: Processor,
    pending: Arc<Mutex<Pending>>,
    size: Size,
    history: usize,
    kept_history: usize,
    other_bytes: usize,
    allowance: usize,
    spare_bytes: usize,
    limits: Limits,
}

fn invalid(message: &str) -> AppError {
    AppError::InvalidArgument(message.into())
}

fn retired() -> AppError {
    invalid("terminal core is retired")
}

fn admit(size: &impl Dimensions, limits: Limits) -> AppResult<()> {
    if size.columns() < alacritty_terminal::term::MIN_COLUMNS
        || size.screen_lines() < alacritty_terminal::term::MIN_SCREEN_LINES
        || limits.feed_bytes == 0
        || limits.effect_bytes == 0
        || limits.effect_count == 0
        || limits.retained_bytes == 0
    {
        return Err(invalid("terminal size or effect limits are invalid"));
    }
    if retention::cell_bytes(size, 0) > limits.grid_bytes {
        return Err(invalid("terminal grid exceeds its admission budget"));
    }
    Ok(())
}

fn selection_visits(grid: &Grid<Cell>) -> usize {
    grid.columns()
        .saturating_mul(SELECTION_CELL_VISITS)
        .saturating_add(SELECTION_ROW_VISITS)
        .saturating_mul(grid.total_lines())
}

impl TerminalCore {
    pub fn new(size: Size, history: usize, limits: Limits) -> AppResult<Self> {
        admit(&size, limits)?;
        let pending = Arc::new(Mutex::new(Pending::new(limits)));
        let config = Config {
            scrolling_history: 0,
            osc52: Osc52::Disabled,
            ..Default::default()
        };
        let terminal = Term::new(config, &size, Listener(pending.clone()));
        let mut parser = Processor::new();
        parser.set_stream_observer(Some(Box::new(Observer(pending.clone()))));
        let mut core = Self {
            terminal: Some(terminal),
            parser,
            pending,
            size,
            history,
            kept_history: 0,
            other_bytes: 0,
            allowance: 0,
            spare_bytes: 0,
            limits,
        };
        core.settle();
        Ok(core)
    }

    pub fn advance(&mut self, bytes: &[u8]) -> AppResult<Vec<Effect>> {
        Ok(self.advance_outcome(bytes)?.effects)
    }

    pub fn encode_input(
        &self,
        input: input::NativeInput<'_>,
        capacity: usize,
    ) -> Result<input::InputAction, input::InputError> {
        let mode = self.mode().map_err(|_| input::InputError::Retired)?;
        if let input::NativeInput::Mouse(mouse) = &input {
            let grid = self.grid().map_err(|_| input::InputError::Retired)?;
            if usize::from(mouse.column) >= grid.columns()
                || usize::from(mouse.row) >= grid.screen_lines()
            {
                return Ok(input::InputAction::Ignore);
            }
            let mut mouse_mode = input::MouseMode::from_mode(mode);
            if mode.contains(TermMode::MOUSE_X10) {
                mouse_mode.protocol = input::MouseProtocol::X10;
            }
            if mode.contains(TermMode::SGR_PIXEL_MOUSE) {
                mouse_mode.encoding = input::MouseEncoding::SgrPixels;
            }
            return input::encode_mouse(mouse_mode, *mouse, capacity);
        }
        input::encode_input(mode, input, capacity)
    }

    pub fn feed_limit(&self) -> usize {
        self.limits.feed_bytes
    }

    pub fn advance_outcome(&mut self, bytes: &[u8]) -> AppResult<Outcome> {
        if bytes.len() > self.limits.feed_bytes {
            return Err(invalid("terminal feed exceeds its chunk limit"));
        }
        for slice in bytes.chunks(FEED_SLICE_BYTES) {
            let terminal = self.terminal.as_mut().ok_or_else(retired)?;
            self.parser.advance(terminal, slice);
            self.account(slice.len());
        }
        self.drain()
    }

    pub fn flush_sync(&mut self) -> AppResult<Vec<Effect>> {
        Ok(self.flush_sync_outcome()?.effects)
    }

    pub fn flush_sync_outcome(&mut self) -> AppResult<Outcome> {
        let terminal = self.terminal.as_mut().ok_or_else(retired)?;
        self.parser.stop_sync(terminal);
        self.account(0);
        self.drain()
    }

    pub fn sync_deadline(&self) -> Option<std::time::Instant> {
        self.parser.sync_timeout().sync_timeout()
    }

    fn drain(&mut self) -> AppResult<Outcome> {
        self.terminal
            .as_mut()
            .ok_or_else(retired)?
            .native_prune_commands();
        let mut pending = self
            .pending
            .lock()
            .unwrap_or_else(|error| error.into_inner());
        let (text, overlap) = pending.stream.take();
        Ok(Outcome {
            effects: pending.take_effects(),
            text,
            overlap,
        })
    }

    pub fn resize(&mut self, size: Size) -> AppResult<()> {
        self.resize_terminal(size)
    }

    pub fn clear_current_row(&mut self) -> AppResult<bool> {
        Ok(self
            .terminal
            .as_mut()
            .ok_or_else(retired)?
            .native_clear_current_row())
    }

    pub fn validate_resize(&self, size: Size) -> AppResult<()> {
        admit(&size, self.limits)
    }

    pub fn history(&self) -> usize {
        self.history
    }

    /// Changes the scrollback line limit of the running core, trimming the oldest history rows
    /// when it shrinks. Returns `Ok(false)` for an unchanged limit. A limit that needs more memory
    /// than the core may hold is accepted and keeps as many of the newest rows as fit.
    pub fn set_history(&mut self, lines: usize) -> AppResult<bool> {
        self.grid()?;
        if lines == self.history {
            return Ok(false);
        }
        self.history = lines;
        self.settle();
        Ok(true)
    }

    pub fn resize_outcome(&mut self, size: Size) -> AppResult<Outcome> {
        self.resize_terminal(size)?;
        self.drain()
    }

    fn resize_terminal(&mut self, size: Size) -> AppResult<()> {
        self.validate_resize(size)?;
        let limit = self.resized_history(size);
        let terminal = self.terminal.as_mut().ok_or_else(retired)?;
        let joined = retention::with_primary(terminal, |grid| {
            reflow::joined_history(grid, size.columns(), limit)
        });
        self.keep(limit.max(joined));
        self.reserve(size);
        reflow::resize(
            self.terminal.as_mut().ok_or_else(retired)?,
            size,
            self.kept_history,
        );
        self.keep(limit);
        if self.size.columns != size.columns {
            let terminal = self.terminal.as_mut().ok_or_else(retired)?;
            self.spare_bytes =
                retention::with_primary(terminal, |grid| retention::spare_bytes(grid));
        }
        self.size = size;
        self.settle();
        Ok(())
    }

    fn resized_history(&mut self, size: Size) -> usize {
        let headroom = self.headroom();
        let estimated = self.fitting_history(size, headroom);
        if estimated == self.history {
            return estimated;
        }
        self.measure_other();
        self.fitting_history(size, headroom)
    }

    fn reserve(&mut self, size: Size) {
        let added = size.columns().saturating_sub(self.size.columns());
        let doubled = Size {
            columns: size.columns.saturating_mul(2),
            ..size
        };
        if added == 0 || self.fitting_history(doubled, self.headroom()) == self.history {
            return;
        }
        let spare = self.spare_bytes;
        if let Some(terminal) = self.terminal.as_mut() {
            retention::with_primary(terminal, |grid| {
                if grid.total_lines() * added * size_of::<Cell>() > spare {
                    retention::reserve(grid, size.columns());
                }
            });
        }
    }

    fn compact(&mut self) {
        self.spare_bytes = 0;
        if let Some(terminal) = self.terminal.as_mut() {
            retention::with_primary(terminal, retention::compact);
        }
    }

    fn measure_other(&mut self) -> bool {
        let Some(terminal) = self.terminal.as_mut() else {
            return false;
        };
        let history = retention::with_primary(terminal, |grid| {
            grid.truncate();
            grid.history_size()
        });
        let Ok(report) = self.retained() else {
            return false;
        };
        self.other_bytes = report
            .bytes
            .saturating_sub(retention::cell_bytes(&self.size, history))
            .saturating_sub(self.spare_bytes);
        true
    }

    /// Measures the memory the core owns.
    pub fn retained(&self) -> AppResult<Report> {
        retention::measured(self)
            .map_err(|_| invalid("terminal retained payload cannot be measured"))
    }

    fn headroom(&self) -> usize {
        self.limits.retained_bytes / HEADROOM_DIVISOR
    }

    fn fitting_history(&self, size: Size, headroom: usize) -> usize {
        let bytes = self
            .limits
            .retained_bytes
            .saturating_sub(self.other_bytes)
            .saturating_sub(headroom)
            .min(self.limits.grid_bytes);
        retention::history_rows(&size, bytes).min(self.history)
    }

    fn keep(&mut self, lines: usize) -> bool {
        let Some(terminal) = self.terminal.as_mut() else {
            return false;
        };
        if lines == self.kept_history {
            return false;
        }
        self.kept_history = lines;
        let is_trimmed = retention::with_primary(terminal, |grid| grid.history_size()) > lines;
        terminal.native_set_scrolling_history(lines);
        if is_trimmed {
            retention::with_primary(terminal, Grid::truncate);
        }
        is_trimmed
    }

    fn account(&mut self, fed: usize) {
        let growth = {
            let mut pending = self
                .pending
                .lock()
                .unwrap_or_else(|error| error.into_inner());
            pending.growth.feed(fed);
            pending.growth.bytes()
        };
        if growth > self.allowance {
            self.settle();
        }
    }

    fn settle(&mut self) {
        let headroom = self.headroom();
        let mut is_released = false;
        self.keep(self.kept_history.min(self.history));
        loop {
            if !self.measure_other() {
                return;
            }
            let spare = self.spare_bytes;
            let target = self.fitting_history(self.size, headroom + spare);
            let is_over = self.kept_history > self.fitting_history(self.size, headroom / 2 + spare);
            if spare != 0 && target < self.history && (is_over || spare > headroom / 2) {
                self.compact();
                continue;
            }
            if is_over && !is_released {
                is_released = true;
                if let Some(terminal) = self.terminal.as_mut() {
                    retention::release_screens(terminal, headroom);
                }
                continue;
            }
            if (is_over || target > self.kept_history) && self.keep(target) {
                continue;
            }
            break;
        }
        self.allowance = self
            .limits
            .retained_bytes
            .saturating_sub(self.other_bytes)
            .saturating_sub(self.spare_bytes)
            .saturating_sub(retention::grid_bytes(&self.size, self.kept_history))
            .max(headroom / 2);
        self.pending
            .lock()
            .unwrap_or_else(|error| error.into_inner())
            .growth
            .settle();
    }

    pub fn retire(&mut self) {
        self.terminal = None;
        self.parser = Processor::new();
        *self
            .pending
            .lock()
            .unwrap_or_else(|error| error.into_inner()) = Pending::new(self.limits);
    }

    pub fn content(&self) -> AppResult<RenderableContent<'_>> {
        Ok(self
            .terminal
            .as_ref()
            .ok_or_else(|| invalid("terminal core is retired"))?
            .renderable_content())
    }

    pub fn cursor_style(&self) -> AppResult<CursorStyle> {
        Ok(self
            .terminal
            .as_ref()
            .ok_or_else(|| invalid("terminal core is retired"))?
            .cursor_style())
    }

    pub fn set_default_cursor_style(&mut self, style: CursorStyle) -> AppResult<()> {
        self.terminal
            .as_mut()
            .ok_or_else(|| invalid("terminal core is retired"))?
            .set_default_cursor_style(style);
        Ok(())
    }

    pub fn observe_focus(&mut self, focused: bool) -> Result<(), input::InputError> {
        self.terminal
            .as_mut()
            .ok_or(input::InputError::Retired)?
            .is_focused = focused;
        Ok(())
    }

    pub fn grid(&self) -> AppResult<&Grid<Cell>> {
        Ok(self
            .terminal
            .as_ref()
            .ok_or_else(|| invalid("terminal core is retired"))?
            .grid())
    }

    pub fn command_blocks(&self) -> AppResult<Vec<CommandBlock>> {
        Ok(self
            .terminal
            .as_ref()
            .ok_or_else(|| invalid("terminal core is retired"))?
            .native_command_blocks())
    }

    pub fn configure_command_colors(&mut self, colors: CommandColors) -> AppResult<()> {
        self.terminal
            .as_mut()
            .ok_or_else(|| invalid("terminal core is retired"))?
            .native_set_command_colors(colors);
        Ok(())
    }

    pub fn command_start_lines(&self) -> AppResult<Vec<usize>> {
        Ok(self
            .terminal
            .as_ref()
            .ok_or_else(|| invalid("terminal core is retired"))?
            .native_command_start_lines())
    }

    pub fn command_decorations(
        &self,
        range: std::ops::Range<Line>,
    ) -> AppResult<Vec<CommandDecoration>> {
        Ok(self
            .terminal
            .as_ref()
            .ok_or_else(|| invalid("terminal core is retired"))?
            .native_command_decorations(range))
    }

    pub fn selection_range(&self, selection: &Selection) -> AppResult<Option<SelectionRange>> {
        selection_text::range(self.grid()?, selection)
    }

    pub fn selection_at(
        &self,
        point: Point,
        granularity: SelectionGranularity,
    ) -> AppResult<SelectionRange> {
        let grid = self.grid()?;
        selection_bounds::bounds(grid, point, granularity, selection_visits(grid))
    }

    pub fn selection_stamp(&self) -> AppResult<SelectionStamp> {
        self.terminal
            .as_ref()
            .and_then(|terminal| terminal.native_selection_stamp())
            .ok_or_else(|| invalid("terminal selection state is unavailable"))
    }

    pub fn record_user_input(&mut self) -> AppResult<()> {
        let recorded = self
            .terminal
            .as_mut()
            .is_some_and(Term::native_record_user_input);
        if recorded {
            return Ok(());
        }
        self.retire();
        Err(invalid("terminal user input sequence is exhausted"))
    }

    pub fn rebase_selection(
        &self,
        selection: &Selection,
        previous: SelectionStamp,
    ) -> AppResult<Option<Selection>> {
        let current = self.selection_stamp()?;
        if current.buffer_epoch != previous.buffer_epoch
            || current.rows_epoch != previous.rows_epoch
            || current.input_epoch != previous.input_epoch
        {
            return Ok(None);
        }
        let delta = current
            .origin
            .checked_sub(previous.origin)
            .ok_or_else(|| invalid("terminal selection movement overflow"))?;
        Ok(selection
            .clone()
            .native_rebase(delta, self.grid()?.topmost_line()))
    }

    pub fn selection_text(
        &self,
        selection: &Selection,
        capacity: usize,
    ) -> AppResult<Option<String>> {
        let Some(range) = selection_text::slice(self.grid()?, selection)? else {
            return Ok(None);
        };
        if capacity > self.limits.retained_bytes {
            return Err(invalid(
                "terminal selection byte limit exceeds the core budget",
            ));
        }
        let grid = self.grid()?;
        let visits = selection_visits(grid).saturating_add(capacity);
        selection_text::text(grid, range, capacity, visits).map(Some)
    }

    pub fn mode(&self) -> AppResult<TermMode> {
        Ok(*self
            .terminal
            .as_ref()
            .ok_or_else(|| invalid("terminal core is retired"))?
            .mode())
    }

    pub fn has_scrollback(&self) -> AppResult<bool> {
        Ok(!self.mode()?.contains(TermMode::ALT_SCREEN) && self.history != 0)
    }

    pub fn scroll(&mut self, scroll: Scroll) -> AppResult<()> {
        self.terminal
            .as_mut()
            .ok_or_else(|| invalid("terminal core is retired"))?
            .scroll_display(scroll);
        Ok(())
    }

    pub fn damage(&mut self) -> AppResult<TermDamage<'_>> {
        Ok(self
            .terminal
            .as_mut()
            .ok_or_else(|| invalid("terminal core is retired"))?
            .damage())
    }

    pub fn reset_damage(&mut self) -> AppResult<()> {
        self.terminal
            .as_mut()
            .ok_or_else(|| invalid("terminal core is retired"))?
            .reset_damage();
        Ok(())
    }
}

#[cfg(test)]
#[path = "retention-tests.rs"]
mod retention_tests;
