use std::io::Cursor;

use image::codecs::jpeg::JpegEncoder;
use image::{ExtendedColorType, ImageEncoder, Rgb, RgbImage};

use super::*;

const MAX_SIDE: usize = 8192;
const LARGE: [usize; 2] = [6000, 4000];
const SMALL: [usize; 2] = [400, 300];
const EXIF_ROTATE_90: [u8; 36] = [
    0xff, 0xe1, 0, 34, b'E', b'x', b'i', b'f', 0, 0, b'I', b'I', 42, 0, 8, 0, 0, 0, 1, 0, 0x12, 1,
    3, 0, 1, 0, 0, 0, 6, 0, 0, 0, 0, 0, 0, 0,
];
const JPEG_START: usize = 2;
const PNG_HEADER: usize = 40;
const LOSSY: u8 = 8;
const SAME_COLOR: u8 = 2;
const POINT: f32 = 0.01;

fn display(room: [f32; 2], pixels_per_point: f32) -> Display {
    Display {
        room: egui::Vec2::from(room) * pixels_per_point,
        pixels_per_point,
        max_side: MAX_SIDE,
    }
}

fn raster(size: [usize; 2]) -> Raster {
    Raster {
        size,
        rgba: vec![u8::MAX; size[0] * size[1] * CHANNELS],
        animation: None,
    }
}

fn frame(cache: &mut Cache, context: &egui::Context, time: f64, shown: &[&str]) {
    let input = egui::RawInput {
        time: Some(time),
        max_texture_side: Some(MAX_SIDE),
        ..Default::default()
    };
    let mut output = context.run_ui(input, |_| {
        cache.begin_frame();
        for path in shown {
            cache.advance(path, context);
        }
    });
    output.textures_delta.clear();
}

fn answer(cache: &mut Cache, context: &egui::Context, request: Request, natural: [usize; 2]) {
    let texels = request.display.texels(natural, false);
    let preview = Preview::still(natural, false, raster(texels));
    cache.accept(context, request, Ok(preview));
}

fn load(cache: &mut Cache, context: &egui::Context, path: &str, display: Display) {
    let request = cache.begin(path, display).unwrap();
    answer(cache, context, request, LARGE);
}

#[test]
fn 텍스처는_표시할_물리_픽셀만큼이고_작은_그림은_원래_화소_그대로다() {
    let pane = [900.0, 600.0];
    for (scale, expected) in [(1.0, [900, 600]), (2.0, [1800, 1200])] {
        let display = display(pane, scale);
        assert_eq!(display.texels(LARGE, false), expected);
        let drawn = display.drawn(LARGE);
        assert!(
            (drawn - egui::Vec2::from(pane)).length() < POINT,
            "{drawn:?}"
        );
        assert_eq!(display.texels(SMALL, false), SMALL);
        assert_eq!(display.drawn(SMALL), egui::vec2(400.0, 300.0));
        assert_eq!(
            display.texels(SMALL, true),
            SMALL.map(|side| side * scale as usize)
        );
    }
    let retina = display(pane, 2.0);
    assert_eq!(retina.frame_texels([3000, 2000]), [3000, 2000]);
    assert_eq!(retina.frame_texels(LARGE), [1800, 1200]);
    assert_eq!(
        bounded([20_000, 10], MAX_SIDE, MAX_RGBA_BYTES),
        [MAX_SIDE, 4]
    );
    let [width, height] = bounded([8000, 8000], MAX_SIDE, MAX_RGBA_BYTES);
    assert!(width * height * CHANNELS <= MAX_RGBA_BYTES);
    assert_eq!([width, height], [4096, 4096]);
}

#[test]
fn 줄이기는_덮는_면적을_평균하고_투명한_화소의_색을_섞지_않는다() {
    const HIDDEN: [u8; 4] = [255, 255, 255, 0];
    let pixels = |colors: &[[u8; 4]], size| Raster {
        size,
        rgba: colors.concat(),
        animation: None,
    };
    let half = shrink(
        pixels(
            &[
                [0, 0, 0, 255],
                [200, 100, 50, 255],
                [10, 20, 30, 255],
                HIDDEN,
            ],
            [4, 1],
        ),
        [2, 1],
    );
    assert_eq!(half.rgba, [100, 50, 25, 255, 10, 20, 30, 128]);
    let thirds = shrink(
        pixels(&[[0; 4], [90, 90, 90, 255], [240, 240, 240, 255]], [1, 3]),
        [1, 2],
    );
    assert_eq!(thirds.rgba, [90, 90, 90, 85, 190, 190, 190, 255]);
    let flat = shrink(raster([7, 5]), [3, 2]);
    assert_eq!(flat.size, [3, 2]);
    assert_eq!(flat.rgba, vec![u8::MAX; 3 * 2 * CHANNELS]);
}

#[test]
fn 세로로_찍은_큰_jpeg는_바로_세운_크기로_줄여_읽는다() {
    let [width, height] = [4800u32, 3600];
    let pixels = RgbImage::from_fn(width, height, |x, _| {
        Rgb(if x < width / 2 {
            [250, 0, 0]
        } else {
            [0, 0, 250]
        })
    });
    let mut jpeg = Vec::new();
    JpegEncoder::new(&mut jpeg)
        .write_image(&pixels, width, height, ExtendedColorType::Rgb8)
        .unwrap();
    let jpeg = [&jpeg[..JPEG_START], &EXIF_ROTATE_90, &jpeg[JPEG_START..]].concat();
    let display = display([600.0, 400.0], 2.0);
    let preview = prepare(jpeg, display, None).unwrap();
    assert_eq!(preview.natural, [3600, 4800]);
    assert_eq!(preview.raster.size, [600, 800]);
    let pixel = |x: usize, y: usize| &preview.raster.rgba[(y * 600 + x) * CHANNELS..][..CHANNELS];
    for (y, expected) in [(100, [250, 0, 0, 255]), (700, [0, 0, 250, 255])] {
        for x in [50, 550] {
            let near = pixel(x, y)
                .iter()
                .zip(expected)
                .all(|(actual, expected): (&u8, u8)| actual.abs_diff(expected) <= LOSSY);
            assert!(near, "{x},{y}: {:?}", pixel(x, y));
        }
    }
}

#[test]
fn 화소가_많은_그림은_같은_색으로_줄여_읽고_그림이_아닌_파일은_실패로_남긴다() {
    let encoded = |image: DynamicImage| {
        let mut png = Cursor::new(Vec::new());
        image.write_to(&mut png, ImageFormat::Png).unwrap();
        png.into_inner()
    };
    let png = encoded(DynamicImage::ImageLuma8(image::GrayImage::from_pixel(
        5000,
        4000,
        image::Luma([128]),
    )));
    let display = display([500.0, 500.0], 1.0);
    let header = png[..PNG_HEADER].to_vec();
    let preview = prepare(png, display, None).unwrap();
    assert_eq!(preview.natural, [5000, 4000]);
    assert_eq!(preview.raster.size, [500, 400]);
    let color = encoded(DynamicImage::ImageRgba8(image::RgbaImage::from_pixel(
        1200,
        900,
        image::Rgba([200, 100, 50, 128]),
    )));
    let color = prepare(color, display, None).unwrap();
    assert_eq!(color.raster.size, [500, 375]);
    for (raster, expected) in [
        (&preview.raster, [128, 128, 128, 255]),
        (&color.raster, [200, 100, 50, 128]),
    ] {
        let pixels = raster.rgba.as_chunks::<CHANNELS>().0;
        for pixel in [pixels[0], pixels[pixels.len() / 2]] {
            let near = pixel
                .iter()
                .zip(expected)
                .all(|(actual, expected): (&u8, u8)| actual.abs_diff(expected) <= SAME_COLOR);
            assert!(near, "{pixel:?} {expected:?}");
        }
    }
    for broken in [header, b"not an image".to_vec()] {
        assert!(prepare(broken, display, None).is_err());
    }
}

#[test]
fn 화소가_상한을_넘는_작은_파일은_풀지_않고_거절한다() {
    const ROW_BYTES: usize = 5000;
    const ROWS: usize = 8000;
    let mut bytes = Vec::new();
    let mut encoder = png::Encoder::new(&mut bytes, ROW_BYTES as u32 * u8::BITS, ROWS as u32);
    encoder.set_color(png::ColorType::Grayscale);
    encoder.set_depth(png::BitDepth::One);
    let mut writer = encoder.write_header().unwrap();
    writer.write_image_data(&vec![0; ROW_BYTES * ROWS]).unwrap();
    writer.finish().unwrap();
    assert!(bytes.len() < LARGE[0] * LARGE[1] / 100);
    let outcome = prepare(bytes, display([500.0, 500.0], 1.0), None)
        .map(|preview| preview.natural)
        .map_err(|error| format!("{error:?}"));
    assert!(
        outcome
            .as_ref()
            .is_err_and(|error| error.contains("memory budget")),
        "{outcome:?}"
    );
}

#[test]
fn 크기가_바뀌는_동안은_기다리고_멈춘_뒤_한_번만_다시_읽으며_그동안_지금_그림을_그린다() {
    const PATH: &str = "/root/photo.png";
    let context = egui::Context::default();
    let mut cache = Cache::default();
    frame(&mut cache, &context, 0.0, &[]);
    load(&mut cache, &context, PATH, display([300.0, 200.0], 1.0));
    let mut time = 0.0;
    for width in 301..340 {
        time += 0.1;
        frame(&mut cache, &context, time, &[PATH]);
        let wanted = display([width as f32, width as f32 * 2.0 / 3.0], 1.0);
        assert!(cache.refresh(&context, PATH, wanted).is_none(), "{width}");
        assert_eq!(cache.texture(PATH).unwrap().size(), [300, 200]);
    }
    let wanted = display([600.0, 400.0], 1.0);
    let mut requests = Vec::new();
    for _ in 0..10 {
        time += 0.1;
        frame(&mut cache, &context, time, &[PATH]);
        requests.extend(cache.refresh(&context, PATH, wanted));
        assert_eq!(cache.texture(PATH).unwrap().size(), [300, 200]);
    }
    let [request] = <[Request; 1]>::try_from(requests).unwrap();
    assert_eq!(request.display, wanted);
    answer(&mut cache, &context, request, LARGE);
    assert_eq!(cache.texture(PATH).unwrap().size(), [600, 400]);

    let mut until_due = |cache: &mut Cache, wanted| {
        (0..10).find_map(|_| {
            time += 0.1;
            frame(cache, &context, time, &[PATH]);
            cache.refresh(&context, PATH, wanted)
        })
    };
    assert!(until_due(&mut cache, display([300.0, 200.0], 1.0)).is_none());
    let request = until_due(&mut cache, display([270.0, 180.0], 1.0)).unwrap();
    cache.accept(
        &context,
        request,
        Err(Failure::Decode(invalid("synthetic refresh failure"))),
    );
    assert!(cache.error(PATH).is_none());
    assert_eq!(cache.texture(PATH).unwrap().size(), [600, 400]);
    assert!(until_due(&mut cache, display([270.0, 180.0], 1.0)).is_none());
    let request = until_due(&mut cache, display([300.0, 200.0], 3.0)).unwrap();
    assert_eq!(request.display.texels(LARGE, false), [900, 600]);
}

#[test]
fn 여러_창이_같은_그림을_다른_크기로_보이면_가장_큰_크기로_한_번만_다시_읽고_멈춘다() {
    const PATH: &str = "/root/photo.png";
    const STEP: f64 = 0.05;
    const FRAMES: usize = 20;
    let context = egui::Context::default();
    let mut cache = Cache::default();
    let small = display([300.0, 200.0], 1.0);
    let large = display([900.0, 600.0], 2.0);
    load(&mut cache, &context, PATH, small);
    let mut time = 0.0;
    let mut windows = |cache: &mut Cache, displays: [Display; 2]| {
        time += STEP;
        let input = egui::RawInput {
            time: Some(time),
            max_texture_side: Some(MAX_SIDE),
            ..Default::default()
        };
        let mut request = None;
        let mut output = context.run_ui(input, |_| {
            cache.begin_frame();
            for display in displays {
                cache.advance(PATH, &context);
                cache.want(PATH.into(), display);
            }
            request = cache.request_wanted(&context);
        });
        output.textures_delta.clear();
        let delay = output.viewport_output[&egui::ViewportId::ROOT].repaint_delay;
        (request, delay)
    };
    for (displays, texels) in [([small, large], [1800, 1200]), ([small, small], [300, 200])] {
        let mut requests = Vec::new();
        for index in 0..FRAMES {
            let mut displays = displays;
            displays.rotate_left(index % 2);
            requests.extend(windows(&mut cache, displays).0);
        }
        let [request] = <[Request; 1]>::try_from(requests).unwrap();
        assert_eq!(request.display.texels(LARGE, false), texels);
        answer(&mut cache, &context, request, LARGE);
        assert_eq!(cache.texture(PATH).unwrap().size(), texels);
        for _ in 0..FRAMES {
            let (request, delay) = windows(&mut cache, displays);
            assert!(request.is_none());
            assert_eq!(delay, Duration::MAX);
        }
    }
}

#[test]
fn 상한에_닿으면_오래_가려진_탭부터_비우고_보이는_탭은_남기며_다시_보이면_다시_읽는다() {
    const PATHS: [&str; 4] = ["/root/1.png", "/root/2.png", "/root/3.png", "/root/4.png"];
    let context = egui::Context::default();
    let mut cache = Cache::default();
    let pane = display([600.0, 400.0], 1.0);
    let bytes = 600 * 400 * CHANNELS;
    let mut time = 0.0;
    for path in PATHS {
        time += 0.1;
        frame(&mut cache, &context, time, &[]);
        load(&mut cache, &context, path, pane);
        time += 0.1;
        frame(&mut cache, &context, time, &[path]);
    }
    time += 0.1;
    frame(&mut cache, &context, time, &[PATHS[0], PATHS[3]]);
    time += 0.1;
    frame(&mut cache, &context, time, &[PATHS[0], PATHS[3]]);
    assert_eq!(cache.retained_bytes(), bytes * PATHS.len());
    let kept = |cache: &Cache| PATHS.map(|path| cache.texture(path).is_some());
    cache.make_room(bytes * 4);
    assert_eq!(kept(&cache), [true; 4]);
    cache.make_room(bytes * 3);
    assert_eq!(kept(&cache), [true, false, true, true]);
    cache.make_room(0);
    assert_eq!(kept(&cache), [true, false, false, true]);
    assert!(PATHS.iter().all(|path| cache.error(path).is_none()));
    load(&mut cache, &context, PATHS[1], pane);
    assert!(cache.texture(PATHS[1]).is_some());
}
