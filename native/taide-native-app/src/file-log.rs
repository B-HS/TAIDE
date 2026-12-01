use std::fs::{File, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock, PoisonError};

use chrono::{DateTime, Utc};
use log::{LevelFilter, Metadata, Record};

/// `tauri-plugin-log` 2.9.0 `DEFAULT_MAX_FILE_SIZE`: the bytes a log file may hold before it is
/// removed and started again (`RotationStrategy::KeepOne`).
pub const MAX_FILE_SIZE: u64 = 40_000;
/// The Tauri package name (`productName` in `src-tauri/tauri.conf.json`), which the plugin's
/// `LogDir` target uses as the file stem.
pub const FILE_STEM: &str = "TAIDE";
const FILE_EXTENSION: &str = "log";
const LINE_SEPARATOR: &str = "\n";
const TIME_FORMAT: &str = "[%Y-%m-%d][%H:%M:%S]";
const DEFAULT_LEVEL: LevelFilter = LevelFilter::Trace;
const MODULE_LEVELS: [(&str, LevelFilter); 12] = [
    ("tungstenite", LevelFilter::Warn),
    ("tokio_tungstenite", LevelFilter::Warn),
    ("eframe", LevelFilter::Warn),
    ("egui_wgpu", LevelFilter::Warn),
    ("egui_winit", LevelFilter::Warn),
    ("wgpu", LevelFilter::Warn),
    ("wgpu_core", LevelFilter::Warn),
    ("wgpu_hal", LevelFilter::Warn),
    ("naga", LevelFilter::Warn),
    ("winit", LevelFilter::Warn),
    ("alacritty_terminal", LevelFilter::Warn),
    ("vte", LevelFilter::Warn),
];

static FILE: OnceLock<FileLog> = OnceLock::new();

struct FileLog {
    file: Mutex<RotatingFile>,
}

struct RotatingFile {
    path: PathBuf,
    max_size: u64,
    size: u64,
    file: Option<File>,
}

impl RotatingFile {
    fn open(directory: &Path, max_size: u64) -> std::io::Result<Self> {
        std::fs::create_dir_all(directory)?;
        let mut rotating = Self {
            path: directory.join(FILE_STEM).with_extension(FILE_EXTENSION),
            max_size,
            size: 0,
            file: None,
        };
        rotating.reopen()?;
        if rotating.size >= rotating.max_size {
            rotating.rotate()?;
        }
        Ok(rotating)
    }

    fn reopen(&mut self) -> std::io::Result<()> {
        let file = OpenOptions::new()
            .create(true)
            .append(true)
            .open(&self.path)?;
        self.size = file.metadata()?.len();
        self.file = Some(file);
        Ok(())
    }

    fn rotate(&mut self) -> std::io::Result<()> {
        self.file = None;
        if self.path.exists() {
            std::fs::remove_file(&self.path)?;
        }
        self.reopen()
    }

    fn write_line(&mut self, line: &str) -> std::io::Result<()> {
        let entry = format!("{line}{LINE_SEPARATOR}");
        let length = entry.len() as u64;
        if self.file.is_none() {
            self.reopen()?;
        }
        if self.size != 0 && self.size + length > self.max_size {
            self.rotate()?;
        }
        if let Some(file) = self.file.as_mut() {
            file.write_all(entry.as_bytes())?;
            self.size += length;
            file.flush()?;
        }
        Ok(())
    }
}

fn module_level(target: &str) -> LevelFilter {
    MODULE_LEVELS
        .iter()
        .find(|(module, _)| {
            target
                .strip_prefix(module)
                .is_some_and(|rest| rest.is_empty() || rest.starts_with("::"))
        })
        .map_or(DEFAULT_LEVEL, |(_, level)| *level)
}

fn is_recorded(metadata: &Metadata<'_>) -> bool {
    metadata.level() <= module_level(metadata.target())
}

fn line(record: &Record<'_>, now: DateTime<Utc>) -> String {
    format!(
        "{}[{}][{}] {}",
        now.format(TIME_FORMAT),
        record.target(),
        record.level(),
        record.args()
    )
}

impl FileLog {
    fn open(directory: &Path, max_size: u64) -> std::io::Result<Self> {
        Ok(Self {
            file: Mutex::new(RotatingFile::open(directory, max_size)?),
        })
    }

    fn write(&self, record: &Record<'_>, now: DateTime<Utc>) {
        if !is_recorded(record.metadata()) {
            return;
        }
        let line = line(record, now);
        let mut file = self.file.lock().unwrap_or_else(PoisonError::into_inner);
        if let Err(error) = file.write_line(&line) {
            eprintln!("native file log failed: {}", error.kind());
        }
    }
}

/// Opens `<directory>/TAIDE.log` the way the Tauri log plugin's `LogDir` target does and starts
/// writing every record it accepts there, at its trace level.
pub fn attach(directory: &Path) -> std::io::Result<()> {
    FILE.set(FileLog::open(directory, MAX_FILE_SIZE)?)
        .map_err(|_| std::io::Error::other("native file log is already attached"))?;
    log::set_max_level(DEFAULT_LEVEL);
    Ok(())
}

/// Whether the attached file log takes records like `metadata`.
pub fn enabled(metadata: &Metadata<'_>) -> bool {
    FILE.get().is_some() && is_recorded(metadata)
}

/// Writes `record` to the attached file log, stamped in UTC like the plugin's default format.
pub fn log(record: &Record<'_>) {
    if let Some(file) = FILE.get() {
        file.write(record, Utc::now());
    }
}

#[cfg(test)]
#[path = "file-log-tests.rs"]
mod tests;
