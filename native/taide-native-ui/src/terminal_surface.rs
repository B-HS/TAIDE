use egui::{self, Color32, FontId, Rect, Stroke, Ui, pos2, vec2};
use taide_model::{
    error::{AppError, AppResult},
    theme::ResolvedTheme,
};
use taide_native_terminal_emulator::{
    CellFlags, Color, Colors, Column, CursorShape, GridDimensions, Line, NamedColor, Point, Rgb,
    TerminalCore,
    input::{InputAction, Key, Modifiers, NativeInput},
};

pub const MIN_FONT_SIZE: f32 = 6.0;
pub const INPUT_BYTES: usize = 64 * 1024;

const ANSI_KEYS: [&str; 16] = [
    "black",
    "red",
    "green",
    "yellow",
    "blue",
    "magenta",
    "cyan",
    "white",
    "brightBlack",
    "brightRed",
    "brightGreen",
    "brightYellow",
    "brightBlue",
    "brightMagenta",
    "brightCyan",
    "brightWhite",
];
const ANSI_COUNT: usize = 16;
const CUBE_END: usize = 232;
const INDEXED_END: usize = 256;
const CUBE_SIDE: usize = 6;
const CUBE_BASE: usize = 55;
const CUBE_STEP: usize = 40;
const GRAY_BASE: usize = 8;
const GRAY_STEP: usize = 10;
const DIM_FACTOR: f32 = 0.66;
const DIM_ALPHA: u8 = 128;
const COMMAND_HEX_LENGTH: usize = 7;
const CURSOR_WIDTH: f32 = 1.0;
const UNDERLINE_WIDTH_DIVISOR: f32 = 15.0;
const STRIKEOUT_WIDTH_DIVISOR: f32 = 10.0;
const MIN_COLUMNS: u16 = 3;
const MIN_ROWS: u16 = 2;

#[derive(Clone)]
pub struct Appearance {
    pub font: FontId,
    pub ansi: [Rgb; ANSI_COUNT],
    pub foreground: Rgb,
    pub background: Rgb,
    pub cursor: Rgb,
    pub selection: Color32,
    pub command_colors: taide_native_terminal_emulator::CommandColors,
    pub status: StatusColors,
}

#[derive(Clone, Copy)]
pub struct StatusColors {
    pub failed: Color32,
    pub exited: Color32,
}

#[derive(Clone, Copy)]
pub enum StatusKind {
    Failed,
    Exited,
}

impl Appearance {
    pub fn command_colors(&self) -> taide_native_terminal_emulator::CommandColors {
        self.command_colors
    }

    pub fn set_font_size(&mut self, size: u32) -> bool {
        let size = (size as f32).max(MIN_FONT_SIZE);
        if self.font.size == size {
            return false;
        }
        self.font.size = size;
        true
    }

    pub fn new(theme: &ResolvedTheme, font_size: u32) -> AppResult<Self> {
        let read = |key: &str| {
            let value = theme.terminal.get(key).ok_or_else(|| {
                AppError::Internal(format!("native terminal theme color is unavailable: {key}"))
            })?;
            crate::presentation::parse_color(value, key)
        };
        let rgb = |color: Color32| Rgb {
            r: color.r(),
            g: color.g(),
            b: color.b(),
        };
        let mut ansi = [Rgb { r: 0, g: 0, b: 0 }; ANSI_COUNT];
        for (entry, key) in ansi.iter_mut().zip(ANSI_KEYS) {
            *entry = rgb(read(key)?);
        }
        Ok(Self {
            font: FontId::monospace((font_size as f32).max(MIN_FONT_SIZE)),
            ansi,
            foreground: rgb(read("foreground")?),
            background: rgb(read("background")?),
            cursor: rgb(read("cursor")?),
            selection: read("selection")?,
            command_colors: taide_native_terminal_emulator::CommandColors {
                success: command_color(theme, "statusIndicator.success"),
                failure: command_color(theme, "statusIndicator.error"),
            },
            status: StatusColors {
                failed: crate::presentation::color(theme, "statusIndicator.error")?,
                exited: crate::presentation::color(theme, "appSidebar.iconDefault")?,
            },
        })
    }

    pub fn indexed(&self, index: usize) -> AppResult<Rgb> {
        if let Some(color) = self.ansi.get(index) {
            return Ok(*color);
        }
        if index < CUBE_END {
            let cube = index - ANSI_COUNT;
            let component = |index| {
                if index == 0 {
                    0
                } else {
                    (CUBE_BASE + index * CUBE_STEP) as u8
                }
            };
            return Ok(Rgb {
                r: component(cube / (CUBE_SIDE * CUBE_SIDE)),
                g: component(cube / CUBE_SIDE % CUBE_SIDE),
                b: component(cube % CUBE_SIDE),
            });
        }
        if index < INDEXED_END {
            let value = (GRAY_BASE + (index - CUBE_END) * GRAY_STEP) as u8;
            return Ok(Rgb {
                r: value,
                g: value,
                b: value,
            });
        }
        match index {
            value if value == NamedColor::Foreground as usize => Ok(self.foreground),
            value if value == NamedColor::Background as usize => Ok(self.background),
            value if value == NamedColor::Cursor as usize => Ok(self.cursor),
            value if value == NamedColor::BrightForeground as usize => Ok(self.foreground),
            value if value == NamedColor::DimForeground as usize => Ok(dim(self.foreground)),
            value
                if (NamedColor::DimBlack as usize..=NamedColor::DimWhite as usize)
                    .contains(&value) =>
            {
                Ok(dim(self.ansi[value - NamedColor::DimBlack as usize]))
            }
            _ => Err(AppError::InvalidArgument(
                "invalid native terminal color index".into(),
            )),
        }
    }

    pub fn resolve(&self, colors: &Colors, color: Color, flags: CellFlags) -> AppResult<Color32> {
        let is_bright = flags.contains(CellFlags::BOLD);
        let resolved = match color {
            Color::Spec(rgb) => rgb,
            Color::Indexed(index) => {
                let index = usize::from(index);
                let index = if is_bright && index < ANSI_COUNT / 2 {
                    index + ANSI_COUNT / 2
                } else {
                    index
                };
                colors[index].unwrap_or(self.indexed(index)?)
            }
            Color::Named(named) => {
                let index = named as usize;
                let named = if is_bright && index < ANSI_COUNT / 2 {
                    named.to_bright()
                } else {
                    named
                };
                colors[named].unwrap_or(self.indexed(named as usize)?)
            }
        };
        if flags.contains(CellFlags::DIM) {
            return Ok(Color32::from_rgba_unmultiplied(
                resolved.r, resolved.g, resolved.b, DIM_ALPHA,
            ));
        }
        Ok(color32(resolved))
    }

    pub fn cell_size(&self, ui: &Ui) -> egui::Vec2 {
        let galley = ui
            .painter()
            .layout_no_wrap("M".to_owned(), self.font.clone(), Color32::WHITE);
        vec2(galley.size().x.max(1.0), galley.size().y.max(1.0))
    }
}

pub fn color32(color: Rgb) -> Color32 {
    Color32::from_rgb(color.r, color.g, color.b)
}

fn dim(color: Rgb) -> Rgb {
    Rgb {
        r: (f32::from(color.r) * DIM_FACTOR) as u8,
        g: (f32::from(color.g) * DIM_FACTOR) as u8,
        b: (f32::from(color.b) * DIM_FACTOR) as u8,
    }
}

fn command_color(theme: &ResolvedTheme, key: &str) -> Option<Rgb> {
    let raw = theme.colors.get(key)?;
    let normalized = raw.get(..COMMAND_HEX_LENGTH)?;
    let color = crate::presentation::parse_color(normalized, key).ok()?;
    Some(Rgb {
        r: color.r(),
        g: color.g(),
        b: color.b(),
    })
}

pub fn terminal_size(rect: Rect, cell: egui::Vec2) -> (u16, u16) {
    let columns = (rect.width() / cell.x).floor() as u32;
    let rows = (rect.height() / cell.y).floor() as u32;
    (
        columns.clamp(u32::from(MIN_COLUMNS), u32::from(u16::MAX)) as u16,
        rows.clamp(u32::from(MIN_ROWS), u32::from(u16::MAX)) as u16,
    )
}

pub fn show_grid(
    ui: &mut Ui,
    rect: Rect,
    core: &TerminalCore,
    appearance: &Appearance,
    focused: bool,
) -> AppResult<()> {
    let content = core.content()?;
    let grid = core.grid()?;
    let cell = appearance.cell_size(ui);
    let painter = ui.painter().with_clip_rect(rect);
    painter.rect_filled(
        rect,
        0.0,
        appearance.resolve(
            content.colors,
            Color::Named(NamedColor::Background),
            CellFlags::empty(),
        )?,
    );
    let rows = grid
        .screen_lines()
        .min((rect.height() / cell.y).ceil() as usize);
    let columns = grid.columns().min((rect.width() / cell.x).ceil() as usize);
    for row in 0..rows {
        for column in 0..columns {
            let point = Point::new(Line(row as i32), Column(column));
            let terminal_cell = &grid[point];
            let origin = rect.min + vec2(column as f32 * cell.x, row as f32 * cell.y);
            let width = if terminal_cell.flags.contains(CellFlags::WIDE_CHAR) {
                cell.x * 2.0
            } else {
                cell.x
            };
            let cell_rect = Rect::from_min_size(origin, vec2(width, cell.y));
            let (foreground_color, background_color) =
                if terminal_cell.flags.contains(CellFlags::INVERSE) {
                    (terminal_cell.bg, terminal_cell.fg)
                } else {
                    (terminal_cell.fg, terminal_cell.bg)
                };
            painter.rect_filled(
                cell_rect,
                0.0,
                appearance.resolve(content.colors, background_color, CellFlags::empty())?,
            );
            if terminal_cell.flags.intersects(
                CellFlags::WIDE_CHAR_SPACER
                    | CellFlags::LEADING_WIDE_CHAR_SPACER
                    | CellFlags::HIDDEN,
            ) {
                continue;
            }
            let mut text = terminal_cell.c.to_string();
            if let Some(extra) = terminal_cell.zerowidth() {
                text.extend(extra);
            }
            let foreground =
                appearance.resolve(content.colors, foreground_color, terminal_cell.flags)?;
            painter.text(
                origin,
                egui::Align2::LEFT_TOP,
                text,
                appearance.font.clone(),
                foreground,
            );
            if terminal_cell.flags.intersects(CellFlags::ALL_UNDERLINES) {
                let line_width = (appearance.font.size / UNDERLINE_WIDTH_DIVISOR).max(1.0);
                painter.line_segment(
                    [
                        pos2(cell_rect.left(), cell_rect.bottom() - line_width),
                        pos2(cell_rect.right(), cell_rect.bottom() - line_width),
                    ],
                    Stroke::new(line_width, foreground),
                );
            }
            if terminal_cell.flags.contains(CellFlags::STRIKEOUT) {
                let line_width = (appearance.font.size / STRIKEOUT_WIDTH_DIVISOR).max(1.0);
                painter.line_segment(
                    [
                        pos2(cell_rect.left(), cell_rect.center().y),
                        pos2(cell_rect.right(), cell_rect.center().y),
                    ],
                    Stroke::new(line_width, foreground),
                );
            }
        }
    }
    let cursor = content.cursor;
    if cursor.shape != CursorShape::Hidden {
        let origin = rect.min
            + vec2(
                cursor.point.column.0 as f32 * cell.x,
                cursor.point.line.0 as f32 * cell.y,
            );
        let cursor_rect = Rect::from_min_size(origin, cell);
        let color = appearance.resolve(
            content.colors,
            Color::Named(NamedColor::Cursor),
            CellFlags::empty(),
        )?;
        if !focused || cursor.shape == CursorShape::HollowBlock {
            painter.rect_stroke(
                cursor_rect,
                0.0,
                Stroke::new(CURSOR_WIDTH, color),
                egui::StrokeKind::Inside,
            );
        } else {
            match cursor.shape {
                CursorShape::Beam => {
                    painter.line_segment(
                        [cursor_rect.left_top(), cursor_rect.left_bottom()],
                        Stroke::new(CURSOR_WIDTH, color),
                    );
                }
                CursorShape::Underline => {
                    painter.line_segment(
                        [cursor_rect.left_bottom(), cursor_rect.right_bottom()],
                        Stroke::new(CURSOR_WIDTH, color),
                    );
                }
                _ => {
                    painter.rect_filled(cursor_rect, 0.0, color);
                }
            }
        }
    }
    Ok(())
}

pub fn encode_event(core: &TerminalCore, event: &egui::Event) -> Option<Vec<u8>> {
    let input = match event {
        egui::Event::Text(text) => NativeInput::CommittedText(text),
        egui::Event::Paste(text) => NativeInput::Paste(text),
        egui::Event::Key {
            key,
            pressed: true,
            modifiers,
            ..
        } => {
            if modifiers.command {
                return None;
            }
            let key = native_key(*key)?;
            if matches!(key, Key::Character(_)) && !modifiers.ctrl && !modifiers.alt {
                return None;
            }
            NativeInput::Key {
                key,
                modifiers: native_modifiers(*modifiers),
            }
        }
        _ => return None,
    };
    match core.encode_input(input, INPUT_BYTES).ok()? {
        InputAction::Write(bytes) => Some(bytes),
        InputAction::PageUp | InputAction::PageDown | InputAction::SelectAll => None,
        InputAction::ClipboardShortcut | InputAction::Ignore => None,
    }
}

fn native_modifiers(modifiers: egui::Modifiers) -> Modifiers {
    Modifiers {
        shift: modifiers.shift,
        alt: modifiers.alt,
        control: modifiers.ctrl,
        command: modifiers.mac_cmd,
    }
}

fn native_key(key: egui::Key) -> Option<Key> {
    Some(match key {
        egui::Key::ArrowUp => Key::ArrowUp,
        egui::Key::ArrowDown => Key::ArrowDown,
        egui::Key::ArrowLeft => Key::ArrowLeft,
        egui::Key::ArrowRight => Key::ArrowRight,
        egui::Key::Home => Key::Home,
        egui::Key::End => Key::End,
        egui::Key::Insert => Key::Insert,
        egui::Key::Delete => Key::Delete,
        egui::Key::PageUp => Key::PageUp,
        egui::Key::PageDown => Key::PageDown,
        egui::Key::Tab => Key::Tab,
        egui::Key::Backspace => Key::Backspace,
        egui::Key::Enter => Key::Enter,
        egui::Key::Escape => Key::Escape,
        egui::Key::F1 => Key::Function(1),
        egui::Key::F2 => Key::Function(2),
        egui::Key::F3 => Key::Function(3),
        egui::Key::F4 => Key::Function(4),
        egui::Key::F5 => Key::Function(5),
        egui::Key::F6 => Key::Function(6),
        egui::Key::F7 => Key::Function(7),
        egui::Key::F8 => Key::Function(8),
        egui::Key::F9 => Key::Function(9),
        egui::Key::F10 => Key::Function(10),
        egui::Key::F11 => Key::Function(11),
        egui::Key::F12 => Key::Function(12),
        egui::Key::A => Key::Character('a'),
        egui::Key::B => Key::Character('b'),
        egui::Key::C => Key::Character('c'),
        egui::Key::D => Key::Character('d'),
        egui::Key::E => Key::Character('e'),
        egui::Key::F => Key::Character('f'),
        egui::Key::G => Key::Character('g'),
        egui::Key::H => Key::Character('h'),
        egui::Key::I => Key::Character('i'),
        egui::Key::J => Key::Character('j'),
        egui::Key::K => Key::Character('k'),
        egui::Key::L => Key::Character('l'),
        egui::Key::M => Key::Character('m'),
        egui::Key::N => Key::Character('n'),
        egui::Key::O => Key::Character('o'),
        egui::Key::P => Key::Character('p'),
        egui::Key::Q => Key::Character('q'),
        egui::Key::R => Key::Character('r'),
        egui::Key::S => Key::Character('s'),
        egui::Key::T => Key::Character('t'),
        egui::Key::U => Key::Character('u'),
        egui::Key::V => Key::Character('v'),
        egui::Key::W => Key::Character('w'),
        egui::Key::X => Key::Character('x'),
        egui::Key::Y => Key::Character('y'),
        egui::Key::Z => Key::Character('z'),
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn indexed_색은_ansi_큐브_그레이_순서로_해석한다() {
        let appearance = Appearance {
            font: FontId::monospace(12.0),
            ansi: [Rgb { r: 1, g: 2, b: 3 }; ANSI_COUNT],
            foreground: Rgb {
                r: 10,
                g: 20,
                b: 30,
            },
            background: Rgb { r: 0, g: 0, b: 0 },
            cursor: Rgb {
                r: 40,
                g: 50,
                b: 60,
            },
            selection: Color32::BLUE,
            command_colors: taide_native_terminal_emulator::CommandColors {
                success: None,
                failure: None,
            },
            status: StatusColors {
                failed: Color32::RED,
                exited: Color32::GRAY,
            },
        };
        assert_eq!(appearance.indexed(0).unwrap(), Rgb { r: 1, g: 2, b: 3 });
        assert_eq!(appearance.indexed(16).unwrap(), Rgb { r: 0, g: 0, b: 0 });
        assert_eq!(
            appearance.indexed(231).unwrap(),
            Rgb {
                r: 255,
                g: 255,
                b: 255
            }
        );
        assert_eq!(appearance.indexed(232).unwrap(), Rgb { r: 8, g: 8, b: 8 });
        assert_eq!(
            appearance.indexed(255).unwrap(),
            Rgb {
                r: 238,
                g: 238,
                b: 238
            }
        );
        assert!(appearance.indexed(269).is_err());
    }
}
