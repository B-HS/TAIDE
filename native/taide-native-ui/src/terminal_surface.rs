use egui::{Color32, FontId};
use taide_model::{
    error::{AppError, AppResult},
    theme::ResolvedTheme,
};
use taide_native_terminal_emulator::{CellFlags, Color, Colors, NamedColor, Rgb};

pub const MIN_FONT_SIZE: f32 = 6.0;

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
