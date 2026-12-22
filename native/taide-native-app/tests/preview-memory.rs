#![cfg(target_os = "macos")]

#[path = "support/idle-step-async.rs"]
mod idle_step;

use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, Instant};

use eframe::egui;
use image::codecs::jpeg::JpegEncoder;
use image::{ExtendedColorType, GrayImage, ImageEncoder, ImageFormat, Luma};
use taide_model::ids::ProjectId;
use taide_native_app::preview::{Cache, Display, Failure, prepare};

const JOB: &str = "TAIDE_PREVIEW_MEMORY_JOB";
const TARGET: &str = "TAIDE_PREVIEW_MEMORY_TARGET";
const CHILD: &str = "별도_프로세스에서_그림을_쓰거나_열어_최대_메모리를_출력한다";
const REPORT: &str = "preview-memory";
const DEADLINE: Duration = Duration::from_secs(60);
const PLAYED_FRAMES: usize = 60;
const RECORDING: [u16; 2] = [800, 600];
const RECORDING_FRAMES: usize = 400;
const FRAME_SECONDS: f64 = 0.1;
const PNG_SIGNATURE: [u8; 8] = [0x89, b'P', b'N', b'G', 0x0d, 0x0a, 0x1a, 0x0a];
const ADAM7: [[u32; 4]; 7] = [
    [0, 0, 8, 8],
    [4, 0, 8, 8],
    [0, 4, 4, 8],
    [2, 0, 4, 4],
    [0, 2, 2, 4],
    [1, 0, 2, 2],
    [0, 1, 1, 2],
];
const ROWS: [[u32; 4]; 1] = [[0, 0, 1, 1]];
const RGB: usize = 3;
const JPEG_BLOCK: u16 = 8;
const JPEG_PROGRESSIVE: u8 = 0xc2;
const STREAMED: usize = 64 * 1024 * 1024;
const PROGRESSIVE: usize = 128 * 1024 * 1024;
const REFUSED: usize = 32 * 1024 * 1024;

#[repr(C)]
#[derive(Default)]
struct Usage {
    times: [i64; 4],
    max_resident: i64,
    rest: [i64; 13],
}

unsafe extern "C" {
    fn getrusage(who: i32, usage: *mut Usage) -> i32;
}

fn peak_resident() -> usize {
    let mut usage = Usage::default();
    assert_eq!(unsafe { getrusage(0, &mut usage) }, 0);
    usize::try_from(usage.max_resident).unwrap()
}

fn write_photo(path: &Path, width: u32, height: u32) {
    let pixels = GrayImage::from_fn(width, height, |x, y| Luma([((x / 7) ^ (y / 5)) as u8]));
    let mut bytes = Vec::new();
    JpegEncoder::new(&mut bytes)
        .write_image(pixels.as_raw(), width, height, ExtendedColorType::L8)
        .unwrap();
    std::fs::write(path, bytes).unwrap();
}

fn write_progressive(path: &Path, width: u16, height: u16) {
    let segment = |kind: u8, data: &[u8]| {
        let length = u16::try_from(data.len() + 2).unwrap().to_be_bytes();
        [&[0xff, kind][..], &length, data].concat()
    };
    let blocks = [width, height].map(|side| usize::from(side.div_ceil(JPEG_BLOCK)));
    let [top, bottom] = height.to_be_bytes();
    let [left, right] = width.to_be_bytes();
    let channels = [3, 1, 0x11, 0, 2, 0x11, 0, 3, 0x11, 0];
    let bytes = [
        vec![0xff, 0xd8],
        segment(0xdb, &[&[0][..], &[1; 64]].concat()),
        segment(
            JPEG_PROGRESSIVE,
            &[&[8, top, bottom, left, right][..], &channels].concat(),
        ),
        segment(0xc4, &[&[0, 1][..], &[0; 16]].concat()),
        segment(0xc4, &[&[0x10, 1][..], &[0; 16]].concat()),
        segment(0xda, &[3, 1, 0, 2, 0, 3, 0, 0, 0, 0]),
        vec![0; (blocks[0] * blocks[1] * RGB).div_ceil(8)],
        [1, 2, 3]
            .map(|channel| {
                let scan = segment(0xda, &[1, channel, 0, 1, 63, 0]);
                [scan, vec![0; (blocks[0] * blocks[1]).div_ceil(8)]].concat()
            })
            .concat(),
        vec![0xff, 0xd9],
    ]
    .concat();
    std::fs::write(path, bytes).unwrap();
}

fn chunk(kind: &[u8; 4], data: &[u8]) -> Vec<u8> {
    let mut checked = kind.to_vec();
    checked.extend_from_slice(data);
    let mut crc = flate2::Crc::new();
    crc.update(&checked);
    [
        &u32::try_from(data.len()).unwrap().to_be_bytes()[..],
        &checked,
        &crc.sum().to_be_bytes(),
    ]
    .concat()
}

fn write_png(path: &Path, width: u32, height: u32, passes: &[[u32; 4]]) {
    let bytes: usize = passes
        .iter()
        .map(|[x, y, dx, dy]| {
            let columns = (width - x).div_ceil(*dx) as usize;
            let rows = (height - y).div_ceil(*dy) as usize;
            rows * (1 + columns * RGB)
        })
        .sum();
    let mut encoder = flate2::write::ZlibEncoder::new(Vec::new(), flate2::Compression::fast());
    std::io::copy(&mut std::io::repeat(0).take(bytes as u64), &mut encoder).unwrap();
    let is_interlaced = u8::from(passes.len() > 1);
    let header = [
        &width.to_be_bytes()[..],
        &height.to_be_bytes(),
        &[8, 2, 0, 0, is_interlaced],
    ]
    .concat();
    let file = [
        PNG_SIGNATURE.to_vec(),
        chunk(b"IHDR", &header),
        chunk(b"IDAT", &encoder.finish().unwrap()),
        chunk(b"IEND", &[]),
    ]
    .concat();
    assert_eq!(image::guess_format(&file).unwrap(), ImageFormat::Png);
    std::fs::write(path, file).unwrap();
}

fn write_recording(path: &Path) {
    let [width, height] = RECORDING;
    let file = std::fs::File::create(path).unwrap();
    let mut encoder = gif::Encoder::new(file, width, height, &[0, 0, 0, 255, 255, 255]).unwrap();
    encoder.set_repeat(gif::Repeat::Infinite).unwrap();
    for index in 0..RECORDING_FRAMES {
        let side = if index == 0 { [width, height] } else { [2, 2] };
        let pixels = usize::from(side[0]) * usize::from(side[1]);
        encoder
            .write_frame(&gif::Frame {
                width: side[0],
                height: side[1],
                delay: (FRAME_SECONDS * 100.0) as u16,
                buffer: vec![(index % 2) as u8; pixels].into(),
                ..Default::default()
            })
            .unwrap();
    }
}

async fn show(path: &str, bytes: Vec<u8>) -> String {
    let display = Display {
        room: egui::vec2(1700.0, 1100.0),
        pixels_per_point: 2.0,
        max_side: 8192,
    };
    let result = prepare(bytes, display, None);
    let outcome = match &result {
        Ok(preview) => format!("{:?} of {:?}", preview.raster.size, preview.natural),
        Err(error) => format!("{error:?}"),
    };
    let is_animated = result.as_ref().is_ok_and(|preview| preview.is_animated());
    let context = egui::Context::default();
    let mut cache = Cache::default();
    let request = cache.begin(path, display).unwrap();
    cache.accept(&context, request, result.map_err(Failure::Decode));
    let deadline = Instant::now() + DEADLINE;
    let mut played = 0;
    while is_animated && played < PLAYED_FRAMES {
        assert!(Instant::now() < deadline);
        let input = egui::RawInput {
            time: Some(played as f64 * FRAME_SECONDS),
            max_texture_side: Some(display.max_side),
            ..Default::default()
        };
        let id = cache.texture(path).unwrap().id();
        let mut output = context.run_ui(input, |_| {
            cache.advance(path, &context).unwrap();
        });
        if output.textures_delta.set.contains_key(&id) {
            played += 1;
        } else {
            idle_step::idle_async(&context).await;
        }
        output.textures_delta.clear();
    }
    outcome
}

#[tokio::test]
async fn 별도_프로세스에서_그림을_쓰거나_열어_최대_메모리를_출력한다() {
    let (Ok(job), Ok(target)) = (std::env::var(JOB), std::env::var(TARGET)) else {
        return;
    };
    let target = PathBuf::from(target);
    if job == "write" {
        write_photo(&target.join("photo.jpg"), 6000, 4000);
        write_progressive(&target.join("progressive.jpg"), 12_000, 9000);
        write_progressive(&target.join("progressive-small.jpg"), 6000, 4000);
        write_png(&target.join("large.png"), 12_000, 9000, &ROWS);
        write_png(&target.join("interlaced.png"), 12_000, 9000, &ADAM7);
        write_recording(&target.join("recording.gif"));
        return;
    }
    let bytes = std::fs::read(&target).unwrap();
    let before = peak_resident();
    let outcome = show(target.to_str().unwrap(), bytes).await;
    println!("{REPORT} {} {outcome}", peak_resident() - before);
}

struct Fixture(PathBuf);
impl Drop for Fixture {
    fn drop(&mut self) {
        std::fs::remove_dir_all(&self.0).unwrap();
    }
}

fn child(job: &str, target: &Path) -> String {
    let output = Command::new(std::env::current_exe().unwrap())
        .args(["--exact", CHILD, "--nocapture"])
        .env(JOB, job)
        .env(TARGET, target)
        .output()
        .unwrap();
    assert!(output.status.success(), "{job} {target:?} {output:?}");
    String::from_utf8(output.stdout).unwrap()
}

#[test]
fn 큰_그림은_원본_크기_버퍼_없이_열고_통째로_풀어야_하는_그림만_상한에서_거절한다() {
    let fixture = Fixture(
        std::env::temp_dir().join(format!("taide-native-preview-memory-{}", ProjectId::new())),
    );
    std::fs::create_dir_all(&fixture.0).unwrap();
    child("write", &fixture.0);
    for (name, limit, outcome) in [
        ("photo.jpg", STREAMED, "[1650, 1100] of [6000, 4000]"),
        (
            "progressive-small.jpg",
            PROGRESSIVE,
            "[1650, 1100] of [6000, 4000]",
        ),
        ("progressive.jpg", STREAMED, "[1467, 1100] of [12000, 9000]"),
        ("large.png", STREAMED, "[1467, 1100] of [12000, 9000]"),
        ("recording.gif", STREAMED, "[800, 600] of [800, 600]"),
        ("interlaced.png", REFUSED, "exceeds the memory budget"),
    ] {
        let output = child("open", &fixture.0.join(name));
        let report = output
            .lines()
            .find_map(|line| line.split_once(REPORT))
            .map(|(_, report)| report.trim())
            .unwrap();
        println!("{name} {report}");
        let (grown, shown) = report.split_once(' ').unwrap();
        assert!(shown.contains(outcome), "{name} {shown}");
        assert!(grown.parse::<usize>().unwrap() < limit, "{name} {grown}");
    }
}
