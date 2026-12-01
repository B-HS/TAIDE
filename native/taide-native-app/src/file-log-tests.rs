use chrono::TimeZone;
use log::Level;

use super::*;

fn metadata(target: &str, level: Level) -> Metadata<'_> {
    Metadata::builder().target(target).level(level).build()
}

struct Scratch(PathBuf);

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn scratch() -> Scratch {
    Scratch(std::env::temp_dir().join(format!("taide-native-file-log-{}", uuid::Uuid::new_v4())))
}

#[test]
fn 검사_임시_디렉터리는_검사가_실패해도_남지_않는다() {
    let root = scratch();
    let path = root.0.clone();
    std::fs::create_dir_all(path.join("logs")).unwrap();
    let failed = std::panic::catch_unwind(std::panic::AssertUnwindSafe(move || {
        let _root = root;
        panic!("synthetic test failure");
    }));
    assert!(failed.is_err());
    assert!(!path.exists());
}

#[test]
fn 원본_플러그인처럼_utc_날짜와_시각_대상_수준_문구를_한_줄로_쓴다() {
    let now = Utc.with_ymd_and_hms(2026, 12, 1, 3, 4, 5).unwrap();
    assert_eq!(
        line(
            &Record::builder()
                .level(Level::Warn)
                .target("taide_native_app::bootstrap")
                .args(format_args!("restore warning"))
                .build(),
            now
        ),
        "[2026-12-01][03:04:05][taide_native_app::bootstrap][WARN] restore warning"
    );
}

#[test]
fn 원본_level_for의_웹소켓과_native_프레임_루프는_warn부터이고_나머지는_trace까지_기록한다() {
    for (target, level) in [
        ("tungstenite", Level::Warn),
        ("tokio_tungstenite::compat", Level::Error),
        ("taide_runtime::project_actions", Level::Trace),
        ("hyper::proto::h1", Level::Trace),
        ("tungstenite_extension", Level::Trace),
        ("wgpu_core::device", Level::Warn),
        ("winit::platform_impl::macos::view", Level::Warn),
    ] {
        assert!(is_recorded(&metadata(target, level)), "{target} {level}");
    }
    for (target, level) in [
        ("tungstenite::protocol", Level::Info),
        ("tokio_tungstenite", Level::Debug),
        ("eframe::native::run", Level::Trace),
        ("egui_wgpu::renderer", Level::Debug),
        ("wgpu", Level::Info),
        ("wgpu_hal::metal", Level::Trace),
        ("naga::front", Level::Trace),
    ] {
        assert!(!is_recorded(&metadata(target, level)), "{target} {level}");
    }
    assert!(!enabled(&metadata("taide", Level::Error)));
}

#[test]
fn 열린_파일_로그는_받는_기록만_원본_형식으로_쓰고_native_키_입력과_터미널_에뮬레이터의_낮은_수준_기록은_남기지_않는다()
 {
    let root = scratch();
    let directory = root.0.join("logs");
    let file_log = FileLog::open(&directory, MAX_FILE_SIZE).unwrap();
    let now = Utc.with_ymd_and_hms(2026, 12, 1, 3, 4, 5).unwrap();
    for (target, level, message) in [
        (
            "taide_runtime::project_actions",
            Level::Info,
            "restored projects",
        ),
        (
            "egui_winit",
            Level::Trace,
            "logical Character(\"synthetic-secret\") -> None",
        ),
        ("alacritty_terminal::term", Level::Trace, "Linefeed"),
        ("vte::ansi", Level::Debug, "[unhandled put]"),
        ("egui_winit", Level::Warn, "clipboard unavailable"),
    ] {
        file_log.write(
            &Record::builder()
                .target(target)
                .level(level)
                .args(format_args!("{message}"))
                .build(),
            now,
        );
    }
    assert_eq!(
        std::fs::read_to_string(directory.join(FILE_STEM).with_extension(FILE_EXTENSION)).unwrap(),
        "[2026-12-01][03:04:05][taide_runtime::project_actions][INFO] restored projects\n\
         [2026-12-01][03:04:05][egui_winit][WARN] clipboard unavailable\n"
    );
}

#[test]
fn 로그_파일은_append로_이어_쓰고_한도를_넘을_기록_전에_지우고_새로_시작하며_한도_이상인_기존_파일은_열_때_비운다()
 {
    const LIMIT: u64 = 16;
    let root = scratch();
    let directory = root.0.join("Logs").join("net.gumyo.taide");
    let path = directory.join("TAIDE.log");

    let mut file = RotatingFile::open(&directory, LIMIT).unwrap();
    file.write_line("first").unwrap();
    drop(file);
    let mut file = RotatingFile::open(&directory, LIMIT).unwrap();
    file.write_line("second").unwrap();
    assert_eq!(std::fs::read_to_string(&path).unwrap(), "first\nsecond\n");

    file.write_line("third").unwrap();
    assert_eq!(std::fs::read_to_string(&path).unwrap(), "third\n");
    drop(file);

    std::fs::write(&path, "x".repeat(LIMIT as usize)).unwrap();
    let mut file = RotatingFile::open(&directory, LIMIT).unwrap();
    assert_eq!(std::fs::read_to_string(&path).unwrap(), "");
    file.write_line("a line longer than the limit").unwrap();
    assert_eq!(
        std::fs::read_to_string(&path).unwrap(),
        "a line longer than the limit\n"
    );
    file.write_line("next").unwrap();
    assert_eq!(std::fs::read_to_string(&path).unwrap(), "next\n");
}
