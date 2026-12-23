use std::borrow::Cow;
use std::collections::HashSet;
use std::time::Instant;

use image::RgbaImage;

use super::*;
use crate::preview::{Cache, MAX_ANIMATION_BYTES, Request, prepare};

const DEADLINE: Duration = Duration::from_secs(10);
const CANVAS: [u16; 2] = [6, 4];
const MAX_SIDE: usize = 64;
const PATH: &str = "/root/animation";
const OTHER_PATH: &str = "/root/other";
const PALETTE: [u8; 12] = [255, 0, 0, 0, 255, 0, 0, 0, 255, 0, 0, 0];
const CLEAR: u8 = 3;
const TICK: Duration = Duration::from_millis(7);
const RIFF_HEADER: usize = 12;
const LONG_CANVAS: [u16; 2] = [640, 480];
const LONG_SIDE: usize = 1024;
const LONG_FRAMES: usize = 600;

fn gif_file(repeat: gif::Repeat, frames: usize) -> Vec<u8> {
    let mut bytes = Vec::new();
    let mut encoder = gif::Encoder::new(&mut bytes, CANVAS[0], CANVAS[1], &PALETTE).unwrap();
    encoder.set_repeat(repeat).unwrap();
    for index in 0..frames {
        let (left, top) = ((index % 3) as u16, (index % 2) as u16);
        let (width, height) = if index == 0 { (6, 4) } else { (3, 2) };
        let mut buffer = vec![(index % 3) as u8; usize::from(width * height)];
        if index > 0 {
            buffer[1] = CLEAR;
        }
        encoder
            .write_frame(&gif::Frame {
                left: if index == 0 { 0 } else { left },
                top: if index == 0 { 0 } else { top },
                width,
                height,
                delay: 2 + (index % 4) as u16 * 3,
                transparent: Some(CLEAR),
                dispose: [
                    gif::DisposalMethod::Keep,
                    gif::DisposalMethod::Previous,
                    gif::DisposalMethod::Background,
                ][index % 3],
                buffer: Cow::Owned(buffer),
                ..Default::default()
            })
            .unwrap();
    }
    drop(encoder);
    bytes
}

fn recording_file(frames: usize) -> Vec<u8> {
    let mut bytes = Vec::new();
    let [width, height] = LONG_CANVAS;
    let mut encoder = gif::Encoder::new(&mut bytes, width, height, &PALETTE).unwrap();
    encoder.set_repeat(gif::Repeat::Infinite).unwrap();
    for index in 0..frames {
        let [width, height] = if index == 0 { LONG_CANVAS } else { [1, 1] };
        encoder
            .write_frame(&gif::Frame {
                width,
                height,
                delay: 2,
                buffer: Cow::Owned(vec![
                    (index % 3) as u8;
                    usize::from(width) * usize::from(height)
                ]),
                ..Default::default()
            })
            .unwrap();
    }
    drop(encoder);
    bytes
}

fn apng_file(plays: u32) -> Vec<u8> {
    let [width, height] = CANVAS.map(u32::from);
    let mut bytes = Vec::new();
    let mut encoder = png::Encoder::new(&mut bytes, width, height);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    encoder.set_animated(4, plays).unwrap();
    encoder.set_frame_delay(3, 100).unwrap();
    let mut writer = encoder.write_header().unwrap();
    writer
        .write_image_data(&[9, 80, 200, 255].repeat((width * height) as usize))
        .unwrap();
    for (index, dispose, blend) in [
        (1u8, png::DisposeOp::Previous, png::BlendOp::Over),
        (2, png::DisposeOp::Background, png::BlendOp::Over),
        (3, png::DisposeOp::None, png::BlendOp::Source),
    ] {
        writer.set_frame_dimension(3, 2).unwrap();
        writer.set_frame_position(u32::from(index), 1).unwrap();
        writer.set_frame_delay(u16::from(index) * 4, 100).unwrap();
        writer.set_dispose_op(dispose).unwrap();
        writer.set_blend_op(blend).unwrap();
        writer
            .write_image_data(&[index * 60, 0, 90, 128].repeat(6))
            .unwrap();
    }
    writer.finish().unwrap();
    bytes
}

fn chunk(kind: &[u8; 4], data: &[u8]) -> Vec<u8> {
    let length = u32::try_from(data.len()).unwrap().to_le_bytes();
    let padding = vec![0; data.len() % 2];
    [&kind[..], &length, data, &padding].concat()
}

fn webp_file(plays: u16) -> Vec<u8> {
    let side = |length: u32| (length - 1).to_le_bytes()[..3].to_vec();
    let [width, height] = CANVAS.map(u32::from);
    let mut content = b"WEBP".to_vec();
    content.extend(chunk(
        b"VP8X",
        &[vec![0x12, 0, 0, 0], side(width), side(height)].concat(),
    ));
    content.extend(chunk(
        b"ANIM",
        &[&[0; 4][..], &plays.to_le_bytes()].concat(),
    ));
    for index in 0..4u8 {
        let size = if index == 0 { [width, height] } else { [2, 2] };
        let mut encoded = Cursor::new(Vec::new());
        RgbaImage::from_pixel(size[0], size[1], image::Rgba([index * 60, 40, 90, 200]))
            .write_to(&mut encoded, ImageFormat::WebP)
            .unwrap();
        let delay = 30 + u32::from(index) * 20;
        let frame = [
            vec![index / 2, 0, 0, 0, 0, 0],
            side(size[0]),
            side(size[1]),
            delay.to_le_bytes()[..3].to_vec(),
            vec![index % 2],
            encoded.get_ref()[RIFF_HEADER..].to_vec(),
        ]
        .concat();
        content.extend(chunk(b"ANMF", &frame));
    }
    chunk(b"RIFF", &content)
}

fn format(bytes: &[u8]) -> ImageFormat {
    image::guess_format(bytes).unwrap()
}

fn collected(bytes: &[u8]) -> (Playback, [usize; 2]) {
    let raster = decode(bytes, format(bytes), MAX_SIDE).unwrap().unwrap();
    (
        Playback::new(raster.rgba, raster.animation.unwrap()).unwrap(),
        raster.size,
    )
}

fn color(size: [usize; 2], rgba: &[u8]) -> ColorImage {
    ColorImage::from_rgba_unmultiplied(size, rgba)
}

fn opened(bytes: Vec<u8>) -> (Reel, ColorImage) {
    let format = format(&bytes);
    let display = Display::natural(MAX_SIDE);
    let preview = Reel::open(Arc::new(bytes), format, display, None).unwrap();
    let first = color(preview.raster.size, &preview.raster.rgba);
    (preview.reel.unwrap(), first)
}

fn settle(reel: &mut Reel, context: &egui::Context, now: Duration) -> Option<Duration> {
    let deadline = Instant::now() + DEADLINE;
    loop {
        let delay = reel.step(now, context);
        if reel.is_current(now) {
            return delay;
        }
        assert!(Instant::now() < deadline, "{reel:?} at {now:?}");
        crate::idle_step::idle(context);
    }
}

#[test]
fn 재생하며_푼_프레임은_미리_모두_푼_결과와_시간_반복_투명_되돌리기가_같다() {
    let context = egui::Context::default();
    for (name, bytes, ends) in [
        ("gif twice", gif_file(gif::Repeat::Finite(1), 9), true),
        ("gif forever", gif_file(gif::Repeat::Infinite, 9), false),
        ("apng twice", apng_file(2), true),
        ("apng forever", apng_file(0), false),
        ("webp twice", webp_file(2), true),
        ("webp forever", webp_file(0), false),
    ] {
        let (mut playback, size) = collected(&bytes);
        let (mut reel, mut shown) = opened(bytes);
        let total: Duration = playback.frames.iter().map(|frame| frame.delay).sum();
        let mut now = Duration::ZERO;
        let mut changes = 0;
        while now < total * 3 {
            let (index, expected) = playback.step(now);
            let delay = settle(&mut reel, &context, now);
            if let Some(image) = reel.take_image() {
                shown = image;
                changes += 1;
            }
            assert_eq!(
                shown.pixels,
                color(size, &playback.frames[index].rgba).pixels,
                "{name} at {now:?}"
            );
            assert_eq!(reel.position().index, index, "{name} at {now:?}");
            if let Some(delay) = delay {
                assert_eq!(Some(delay), expected, "{name} at {now:?}");
            }
            now += TICK;
        }
        let plays = if ends { 2 } else { 3 };
        assert_eq!(changes, playback.frames.len() * plays - 1, "{name}");
        assert_eq!(settle(&mut reel, &context, now).is_none(), ends, "{name}");
    }
}

#[test]
fn 프레임은_몇_장만_앞서_풀고_놓으면_해석이_끝난다() {
    let context = egui::Context::default();
    let bytes = gif_file(gif::Repeat::Infinite, 40);
    let (mut reel, _) = opened(bytes);
    let wait = |ready: &dyn Fn() -> bool| {
        let deadline = Instant::now() + DEADLINE;
        while !ready() {
            assert!(Instant::now() < deadline);
            crate::idle_step::idle(&context);
        }
    };
    let shared = reel.shared.clone();
    wait(&|| shared.lock().shots.len() == FRAMES_AHEAD);
    reel.step(Duration::ZERO, &context);
    assert!(reel.take_image().is_none());
    assert_eq!(shared.lock().shots.len(), FRAMES_AHEAD);
    drop(reel);
    wait(&|| shared.lock().is_ended);
    assert!(shared.lock().shots.is_empty());
}

#[test]
fn 오래_멈췄던_재생은_빨리_감지_않고_보이던_프레임에서_이어진다() {
    let context = egui::Context::default();
    let bytes = gif_file(gif::Repeat::Infinite, 9);
    let (mut reel, _) = opened(bytes);
    let start = Duration::from_secs(1);
    settle(&mut reel, &context, start);
    assert_eq!(reel.position(), Position::default());
    settle(&mut reel, &context, start + RESYNC_LAG * 20);
    assert_eq!(reel.position(), Position { play: 0, index: 1 });
}

#[test]
fn 긴_애니메이션의_뒤쪽에서_크기를_바꿔도_첫_장만_풀고_답한다() {
    let bytes = recording_file(LONG_FRAMES);
    let display = Display::natural(LONG_SIDE);
    let resume = Position {
        play: 0,
        index: LONG_FRAMES - 1,
    };
    let started = Instant::now();
    let film = Film::open(&bytes, ImageFormat::Gif, decode_limits()).unwrap();
    assert_eq!(film.unwrap().count(), LONG_FRAMES);
    let whole = started.elapsed();
    let first = prepare(bytes.clone(), display, None).unwrap();
    let started = Instant::now();
    let late = prepare(bytes, display, Some(resume)).unwrap();
    let answered = started.elapsed();
    println!("whole {whole:?} answered {answered:?}");
    assert!(late.is_animated());
    assert!(late.raster.rgba == first.raster.rgba);
    assert!(answered < whole / 4, "{answered:?} of {whole:?}");
}

#[test]
fn 뒤가_잘린_gif는_읽힌_프레임까지_되풀이하고_한_장짜리는_움직이지_않는다() {
    let context = egui::Context::default();
    let whole = gif_file(gif::Repeat::Infinite, 9);
    let (_, size) = collected(&whole);
    let cut = whole[..whole.len() * 2 / 3].to_vec();
    assert!(decode(&cut, ImageFormat::Gif, MAX_SIDE).is_err());
    let (mut reel, _) = opened(cut);
    let mut played = HashSet::new();
    let mut now = Duration::ZERO;
    while reel.position().play < 2 {
        settle(&mut reel, &context, now);
        played.insert(reel.position().index);
        now += TICK;
    }
    assert!((2..9).contains(&played.len()), "{played:?}");
    let single = gif_file(gif::Repeat::Infinite, 1);
    let preview = prepare(single, Display::natural(MAX_SIDE), None).unwrap();
    assert!(!preview.is_animated());
    assert_eq!(preview.natural, size);
}

struct Screen {
    context: egui::Context,
    cache: Cache,
}

impl Screen {
    fn frame(&mut self, time: Duration, is_shown: bool) -> (Vec<ColorImage>, Duration) {
        let input = egui::RawInput {
            time: Some(time.as_secs_f64()),
            ..Default::default()
        };
        let (context, cache) = (&self.context, &mut self.cache);
        let mut output = context.run_ui(input, |_| {
            cache.begin_frame();
            if is_shown {
                cache.advance(PATH, context);
            }
        });
        let uploads = output
            .textures_delta
            .set
            .values()
            .flatten()
            .filter(|update| update.options == egui::TextureOptions::LINEAR)
            .map(|update| {
                let egui::ImageData::Color(image) = &update.image;
                ColorImage::clone(image)
            })
            .collect();
        output.textures_delta.clear();
        let delay = output.viewport_output[&egui::ViewportId::ROOT].repaint_delay;
        (uploads, delay)
    }

    fn answer(&mut self, bytes: &[u8], request: Request) {
        let preview = prepare(bytes.to_vec(), request.display, request.resume).unwrap();
        self.cache.accept(&self.context, request, Ok(preview));
    }
}

fn screen(bytes: &[u8], display: Display) -> Screen {
    let mut screen = Screen {
        context: egui::Context::default(),
        cache: Cache::default(),
    };
    let request = screen.cache.begin(PATH, display).unwrap();
    screen.answer(bytes, request);
    screen
}

#[test]
fn 가려진_탭의_애니메이션은_풀지도_다시_그리지도_않고_다시_보이면_처음부터_재생한다() {
    let bytes = gif_file(gif::Repeat::Infinite, 9);
    let (playback, size) = collected(&bytes);
    let display = Display::natural(MAX_SIDE);
    let mut screen = screen(&bytes, display);
    screen.frame(Duration::ZERO, true);
    let (_, delay) = screen.frame(Duration::from_millis(1), true);
    assert!(delay < Duration::from_secs(1), "{delay:?}");
    assert!(screen.cache.animation_bytes_beside(OTHER_PATH) > 0);
    let mut time = Duration::from_millis(1);
    for _ in 0..30 {
        time += Duration::from_millis(100);
        screen.frame(time, false);
    }
    let (uploads, delay) = screen.frame(time, false);
    assert!(uploads.is_empty());
    assert_eq!(delay, Duration::MAX);
    assert_eq!(screen.cache.animation_bytes_beside(OTHER_PATH), 0);
    screen.frame(time, true);
    let request = screen
        .cache
        .refresh(&screen.context, PATH, display)
        .unwrap();
    assert_eq!(request.resume, None);
    screen.answer(&bytes, request);
    let (uploads, _) = screen.frame(time, true);
    assert_eq!(
        uploads.last().unwrap().pixels,
        color(size, &playback.frames[0].rgba).pixels
    );
}

#[test]
fn 크기가_바뀐_애니메이션은_보이던_프레임부터_새_크기로_바뀌고_그때까지_지금_것을_그린다() {
    const FRAMES: usize = 40;
    let pane = |side: f32| Display {
        room: egui::Vec2::splat(side),
        pixels_per_point: 1.0,
        max_side: MAX_SIDE,
    };
    let width = |screen: &Screen| screen.cache.texture(PATH).unwrap().size()[0];
    for (repeat, tick, warm_up) in [
        (gif::Repeat::Infinite, 20, 90),
        (gif::Repeat::Infinite, 130, 18),
        (gif::Repeat::Finite(1), 100, 60),
    ] {
        let name = format!("{repeat:?} every {tick}ms");
        let tick = Duration::from_millis(tick);
        let bytes = gif_file(repeat, FRAMES);
        let (mut playback, _) = collected(&bytes);
        let mut screen = screen(&bytes, pane(2.0));
        let mut time = Duration::ZERO;
        let deadline = Instant::now() + DEADLINE;
        let settled = |screen: &mut Screen, time| loop {
            let (uploads, _) = screen.frame(time, true);
            if screen.cache.is_current(PATH, time) {
                break uploads;
            }
            assert!(Instant::now() < deadline, "{name}");
            crate::idle_step::idle(&screen.context);
        };
        settled(&mut screen, time);
        playback.step(time);
        for _ in 0..warm_up {
            time += tick;
            settled(&mut screen, time);
        }
        assert_eq!(width(&screen), 2);
        let mut resumed = Vec::new();
        let caught_up = loop {
            assert!(Instant::now() < deadline, "{name}");
            time += tick;
            let uploads = if resumed.is_empty() {
                settled(&mut screen, time)
            } else {
                screen.frame(time, true).0
            };
            if width(&screen) == 6 {
                break uploads;
            }
            if let Some(request) = screen.cache.refresh(&screen.context, PATH, pane(6.0)) {
                assert_eq!(request.resume, screen.cache.position(PATH));
                resumed.extend(request.resume);
                screen.answer(&bytes, request);
                assert_eq!(width(&screen), 2);
            }
            crate::idle_step::idle(&screen.context);
        };
        let [resumed] = resumed[..] else {
            panic!("{name}: {resumed:?}");
        };
        let shown = screen.cache.position(PATH).unwrap();
        assert!(
            resumed.index > 0 && shown >= resumed,
            "{name}: {resumed:?} {shown:?}"
        );
        assert_eq!(
            caught_up.last().unwrap().pixels,
            color([6, 4], &playback.frames[shown.index].rgba).pixels,
            "{name}"
        );
        for _ in 0..FRAMES {
            time += tick;
            let (index, _) = playback.step(time);
            let uploads = settled(&mut screen, time);
            assert_eq!(screen.cache.position(PATH).unwrap().index, index, "{name}");
            if let Some(image) = uploads.last() {
                assert_eq!(
                    image.pixels,
                    color([6, 4], &playback.frames[index].rgba).pixels,
                    "{name}"
                );
            }
        }
        if repeat != gif::Repeat::Infinite {
            let last = Position {
                play: 1,
                index: FRAMES - 1,
            };
            assert_eq!([resumed, shown], [last; 2], "{name}");
        }
    }
}

#[test]
fn 파일이_짧아져_보이던_프레임이_없으면_따라잡기를_그만두고_지금_것을_계속_그린다() {
    let context = egui::Context::default();
    let (mut shown, _) = opened(gif_file(gif::Repeat::Infinite, 9));
    let mut now = Duration::ZERO;
    settle(&mut shown, &context, now);
    while shown.position().index < 7 {
        now += TICK;
        settle(&mut shown, &context, now);
    }
    let shorter = Reel::open(
        Arc::new(gif_file(gif::Repeat::Infinite, 4)),
        ImageFormat::Gif,
        Display::natural(MAX_SIDE),
        Some(shown.position()),
    );
    let mut incoming = shorter.unwrap().reel.unwrap();
    let deadline = Instant::now() + DEADLINE;
    while incoming.meet(&shown, &context) != Meeting::Lost {
        assert!(Instant::now() < deadline);
        crate::idle_step::idle(&context);
    }
}

#[test]
fn 해석_버퍼는_텍스처와_따로_세고_상한을_넘는_애니메이션은_첫_장만_멈춘_채_보인다() {
    let largest = taide_model::file::READ_ONLY_FILE_BYTES as usize
        + MAX_RGBA_BYTES * (DECODER_CANVASES + frames_ahead(MAX_RGBA_BYTES) + 1);
    assert!(largest <= MAX_ANIMATION_BYTES);
    assert_eq!(frames_ahead(2880 * 1800 * 4), FRAMES_AHEAD);

    let bytes = gif_file(gif::Repeat::Infinite, 9);
    let display = Display::natural(MAX_SIDE);
    let texture = usize::from(CANVAS[0]) * usize::from(CANVAS[1]) * 4;
    let mut screen = Screen {
        context: egui::Context::default(),
        cache: Cache::default(),
    };
    let load = |screen: &mut Screen, request: Request, buffers: usize| {
        let mut preview = prepare(bytes.clone(), request.display, request.resume).unwrap();
        preview.reel.as_mut().unwrap().bytes = buffers;
        screen.cache.accept(&screen.context, request, Ok(preview));
    };
    let request = screen.cache.begin(OTHER_PATH, display).unwrap();
    load(&mut screen, request, MAX_ANIMATION_BYTES);
    let request = screen.cache.begin(PATH, display).unwrap();
    load(&mut screen, request, 1);
    assert_eq!(screen.cache.retained_bytes(), texture * 2);
    assert!(screen.cache.error(PATH).is_none());
    assert!(screen.cache.position(OTHER_PATH).is_some());
    assert_eq!(screen.cache.position(PATH), None);
    let mut time = Duration::ZERO;
    for _ in 0..3 {
        time += Duration::from_secs(1);
        screen.frame(time, true);
    }
    let (uploads, delay) = screen.frame(time, true);
    assert!(uploads.is_empty());
    assert_eq!(delay, Duration::MAX);
    assert_eq!(screen.cache.animation_bytes_beside(PATH), 0);
    for is_shown in [false, false, true] {
        screen.frame(time, is_shown);
    }
    let request = screen
        .cache
        .refresh(&screen.context, PATH, display)
        .unwrap();
    load(&mut screen, request, 1);
    assert!(screen.cache.position(PATH).is_some());
}

#[test]
fn 모두_푼_애니메이션은_프레임_상한과_0_지연과_0회_재생을_거절한다() {
    let frame = |delay| Frame {
        rgba: vec![0; 4],
        delay,
    };
    let accepted = |count: usize, first_delay, plays| {
        let frames = (0..count).map(|_| frame(DEFAULT_DELAY)).collect();
        Playback::new(
            vec![0; 4],
            Animation {
                first_delay,
                frames,
                plays,
            },
        )
        .is_ok()
    };
    assert!(accepted(1, DEFAULT_DELAY, Some(1)));
    assert!(!accepted(MAX_FRAMES, DEFAULT_DELAY, Some(1)));
    assert!(!accepted(1, Duration::ZERO, Some(1)));
    assert!(!accepted(1, DEFAULT_DELAY, Some(0)));
}

#[test]
fn 재생할_수_없는_16비트_apng는_첫_그림을_멈춘_채_보인다() {
    let mut bytes = Vec::new();
    let mut encoder = png::Encoder::new(&mut bytes, 2, 1);
    encoder.set_color(png::ColorType::Rgb);
    encoder.set_depth(png::BitDepth::Sixteen);
    encoder.set_animated(2, 0).unwrap();
    let mut writer = encoder.write_header().unwrap();
    for level in [u8::MAX, 0] {
        writer.write_image_data(&[level; 12]).unwrap();
    }
    writer.finish().unwrap();
    assert!(decode(&bytes, ImageFormat::Png, MAX_SIDE).is_err());
    let preview = prepare(bytes, Display::natural(MAX_SIDE), None).unwrap();
    assert!(!preview.is_animated());
    assert_eq!(preview.raster.rgba, [u8::MAX; 8]);
}
