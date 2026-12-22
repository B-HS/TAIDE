use std::borrow::Cow;
use std::io::Cursor;
use std::path::Path;
use std::time::{Duration, Instant};

use eframe::egui;
use image::codecs::jpeg::JpegEncoder;
use image::{ExtendedColorType, GrayImage, ImageEncoder, ImageFormat, Luma, Rgba, RgbaImage};

use taide_model::ids::PaneId;
use taide_model::layout::{PaneNode, SplitDir};

use crate::application::NativeApplication;
use crate::application::auxiliary_window_tests::{
    auxiliary_window, install_viewports, viewport_of,
};
use crate::application::preview_tests::{file_tab, leaf, open, open_windows, pdf};
use crate::application::project_rail_tests::{node_rect, pointer};

const DEADLINE: Duration = Duration::from_secs(60);
const MAX_TEXTURE_SIDE: usize = 8192;
const WINDOW: egui::Vec2 = egui::vec2(1000.0, 700.0);
const TAB_BAR_BOTTOM: f32 =
    taide_native_ui::shell::TITLE_HEIGHT + taide_native_ui::shell::TAB_HEIGHT;
const PADDING: f32 = 16.0;
const RETINA: f32 = 2.0;
const CHANNELS: usize = 4;
const OLD_PIXEL_BUDGET: usize = 64 * 1024 * 1024;
const OLD_TEXTURE_BUDGET: usize = 128 * 1024 * 1024;
const PHOTO: [u32; 2] = [4200, 4000];
const SCREENSHOT: [u32; 2] = [3456, 2234];
const STRIPES: [u32; 2] = [8000, 2000];
const STRIPE_TOLERANCE: u8 = 12;
const RECORDING: [u16; 2] = [800, 600];
const RECORDING_FRAMES: usize = 40;
const FRAME_DELAY_MS: u16 = 100;
const PIXEL: f32 = 1.0;
const RED: [u8; CHANNELS] = [255, 0, 0, 255];
const BLUE: [u8; CHANNELS] = [0, 0, 255, 255];
const ICON: egui::Vec2 = egui::vec2(24.0, 24.0);
const BLANK_HWP: &[u8] = include_bytes!("../../vendor/rhwp/saved/blank2010.hwp");

struct Painted {
    output: egui::FullOutput,
    uploads: Vec<(egui::TextureId, std::sync::Arc<egui::ColorImage>)>,
}

fn frame(
    application: &mut NativeApplication,
    context: &egui::Context,
    window: egui::Vec2,
    scale: f32,
    events: Vec<egui::Event>,
) -> Painted {
    eframe::App::logic(application, context, &mut eframe::Frame::_new_kittest());
    let mut input = egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, window)),
        max_texture_side: Some(MAX_TEXTURE_SIDE),
        events,
        ..Default::default()
    };
    input
        .viewports
        .entry(egui::ViewportId::ROOT)
        .or_default()
        .native_pixels_per_point = Some(scale);
    let mut output = context.run_ui(input, |ui| {
        eframe::App::ui(application, ui, &mut eframe::Frame::_new_kittest())
    });
    let uploads = output
        .textures_delta
        .set
        .iter()
        .flat_map(|(id, updates)| updates.iter().map(move |update| (*id, update)))
        .map(|(id, update)| {
            let egui::ImageData::Color(image) = &update.image;
            (id, image.clone())
        })
        .collect();
    output.textures_delta.clear();
    Painted { output, uploads }
}

fn until(
    application: &mut NativeApplication,
    context: &egui::Context,
    window: egui::Vec2,
    scale: f32,
    phase: &str,
    mut ready: impl FnMut(&NativeApplication, &Painted) -> bool,
) -> Painted {
    let deadline = Instant::now() + DEADLINE;
    loop {
        let painted = frame(application, context, window, scale, Vec::new());
        if ready(application, &painted) {
            return painted;
        }
        assert!(Instant::now() < deadline, "phase={phase}");
        crate::idle_step::idle(context);
    }
}

fn image_rect(painted: &Painted, texture: egui::TextureId) -> Option<egui::Rect> {
    image_rect_in(&painted.output, texture)
}

fn image_rect_in(output: &egui::FullOutput, texture: egui::TextureId) -> Option<egui::Rect> {
    output
        .shapes
        .iter()
        .find(|clipped| clipped.shape.texture_id() == texture)
        .map(|clipped| clipped.shape.visual_bounding_rect())
}

fn text(path: &Path) -> String {
    path.to_str().unwrap().to_owned()
}

fn shown_image(
    application: &mut NativeApplication,
    context: &egui::Context,
    window: egui::Vec2,
    scale: f32,
    path: &str,
) -> (egui::Rect, [usize; 2]) {
    let mut found = None;
    until(
        application,
        context,
        window,
        scale,
        path,
        |application, painted| {
            let previews = &application.preview_state.previews;
            assert!(
                previews.error(path).is_none(),
                "{path}: {:?}",
                previews.error(path)
            );
            found = previews
                .texture(path)
                .and_then(|texture| Some((image_rect(painted, texture.id())?, texture.size())));
            found.is_some()
        },
    );
    found.unwrap()
}

fn select(
    application: &mut NativeApplication,
    context: &egui::Context,
    window: egui::Vec2,
    scale: f32,
    name: &str,
) {
    let painted = frame(application, context, window, scale, Vec::new());
    let bar = egui::Rect::from_min_max(egui::Pos2::ZERO, egui::pos2(f32::INFINITY, TAB_BAR_BOTTOM));
    let tab = node_rect(&painted.output, name, bar).unwrap_or_else(|| panic!("tab {name}"));
    frame(
        application,
        context,
        window,
        scale,
        pointer(tab.center(), egui::PointerButton::Primary),
    );
}

fn contained(natural: [u32; 2], room: egui::Vec2) -> egui::Vec2 {
    let natural = egui::vec2(natural[0] as f32, natural[1] as f32);
    natural * (room.x / natural.x).min(room.y / natural.y).min(1.0)
}

fn png(image: impl Into<image::DynamicImage>) -> Vec<u8> {
    let mut bytes = Cursor::new(Vec::new());
    image.into().write_to(&mut bytes, ImageFormat::Png).unwrap();
    bytes.into_inner()
}

fn photo_jpeg() -> Vec<u8> {
    let mut bytes = Vec::new();
    let pixels = vec![128; PHOTO[0] as usize * PHOTO[1] as usize];
    JpegEncoder::new(&mut bytes)
        .write_image(&pixels, PHOTO[0], PHOTO[1], ExtendedColorType::L8)
        .unwrap();
    bytes
}

fn recording_gif() -> Vec<u8> {
    gif_file(RECORDING, RECORDING_FRAMES)
}

fn gif_file(canvas: [u16; 2], frames: usize) -> Vec<u8> {
    let palette = [RED, BLUE]
        .map(|color| [color[0], color[1], color[2]])
        .concat();
    let [width, height] = canvas;
    let mut bytes = Vec::new();
    let mut encoder = gif::Encoder::new(&mut bytes, width, height, &palette).unwrap();
    encoder.set_repeat(gif::Repeat::Infinite).unwrap();
    for index in 0..frames {
        let side = if index == 0 { [width, height] } else { [1, 1] };
        encoder
            .write_frame(&gif::Frame {
                width: side[0],
                height: side[1],
                delay: FRAME_DELAY_MS / 10,
                buffer: Cow::Owned(vec![
                    (index % 2) as u8;
                    usize::from(side[0]) * usize::from(side[1])
                ]),
                ..Default::default()
            })
            .unwrap();
    }
    drop(encoder);
    bytes
}

fn recording_apng() -> Vec<u8> {
    let [width, height] = RECORDING.map(u32::from);
    let mut bytes = Vec::new();
    let mut encoder = png::Encoder::new(&mut bytes, width, height);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    encoder.set_animated(RECORDING_FRAMES as u32, 0).unwrap();
    encoder.set_frame_delay(FRAME_DELAY_MS, 1000).unwrap();
    let mut writer = encoder.write_header().unwrap();
    writer
        .write_image_data(&RED.repeat((width * height) as usize))
        .unwrap();
    writer.set_frame_dimension(1, 1).unwrap();
    for index in 1..RECORDING_FRAMES {
        writer
            .write_image_data(if index % 2 == 0 { &RED } else { &BLUE })
            .unwrap();
    }
    writer.finish().unwrap();
    bytes
}

fn chunk(kind: &[u8; 4], data: &[u8]) -> Vec<u8> {
    let mut bytes = kind.to_vec();
    bytes.extend_from_slice(&u32::try_from(data.len()).unwrap().to_le_bytes());
    bytes.extend_from_slice(data);
    if !data.len().is_multiple_of(2) {
        bytes.push(0);
    }
    bytes
}

fn recording_webp() -> Vec<u8> {
    const RIFF_HEADER: usize = 12;
    let side = |length: u32| (length - 1).to_le_bytes()[..3].to_vec();
    let [width, height] = RECORDING.map(u32::from);
    let mut content = b"WEBP".to_vec();
    content.extend(chunk(
        b"VP8X",
        &[vec![0x12, 0, 0, 0], side(width), side(height)].concat(),
    ));
    content.extend(chunk(b"ANIM", &[0; 6]));
    for index in 0..RECORDING_FRAMES {
        let [width, height] = if index == 0 { [width, height] } else { [2, 1] };
        let color = Rgba(if index % 2 == 0 { RED } else { BLUE });
        let mut encoded = Cursor::new(Vec::new());
        RgbaImage::from_pixel(width, height, color)
            .write_to(&mut encoded, ImageFormat::WebP)
            .unwrap();
        let mut frame = [vec![0; 6], side(width), side(height)].concat();
        frame.extend_from_slice(&u32::from(FRAME_DELAY_MS).to_le_bytes()[..3]);
        frame.push(2);
        frame.extend_from_slice(&encoded.get_ref()[RIFF_HEADER..]);
        content.extend(chunk(b"ANMF", &frame));
    }
    [chunk(b"RIFF", &content)].concat()
}

#[test]
fn 실제_app_1677만_화소를_넘는_png와_jpeg는_표시_크기로_줄여_그린다() {
    const PNG_FILE: &str = "photo.png";
    const JPEG_FILE: &str = "photo.jpg";
    assert!(PHOTO[0] as usize * PHOTO[1] as usize * CHANNELS > OLD_PIXEL_BUDGET);
    let (mut fixture, context, _) = open("preview-photo", |root| {
        let pixels = GrayImage::from_pixel(PHOTO[0], PHOTO[1], Luma([128]));
        std::fs::write(root.join(PNG_FILE), png(pixels)).unwrap();
        std::fs::write(root.join(JPEG_FILE), photo_jpeg()).unwrap();
        leaf(vec![
            file_tab(&root.join(PNG_FILE)),
            file_tab(&root.join(JPEG_FILE)),
        ])
    });
    let root = fixture.directory.join("alpha");
    let application = fixture.application.as_mut().unwrap();
    for name in [PNG_FILE, JPEG_FILE] {
        select(application, &context, WINDOW, 1.0, name);
        let (rect, texture) =
            shown_image(application, &context, WINDOW, 1.0, &text(&root.join(name)));
        let (viewport, _) =
            taide_native_ui::ui_scroll::inspection_area_at(&context, rect.center()).unwrap();
        let expected = contained(PHOTO, viewport.size() - egui::Vec2::splat(PADDING * 2.0));
        assert!(
            (rect.size() - expected).abs().max_elem() <= PIXEL,
            "{name} {rect:?} {expected:?}"
        );
        let texture = egui::vec2(texture[0] as f32, texture[1] as f32);
        assert!(
            (texture - rect.size()).abs().max_elem() <= PIXEL,
            "{name} {texture:?} {rect:?}"
        );
    }
}

#[test]
fn 실제_app_8000px_줄무늬는_표시_크기로_미리_줄여_자글거림_없이_고르게_보인다() {
    const FILE: &str = "stripes.png";
    let (mut fixture, context, _) = open("preview-stripes", |root| {
        let pixels = GrayImage::from_fn(STRIPES[0], STRIPES[1], |x, _| Luma([(x % 2) as u8 * 255]));
        std::fs::write(root.join(FILE), png(pixels)).unwrap();
        leaf(vec![file_tab(&root.join(FILE))])
    });
    let path = text(&fixture.directory.join("alpha").join(FILE));
    let application = fixture.application.as_mut().unwrap();
    let mut pixels = None;
    let painted = until(
        application,
        &context,
        WINDOW,
        1.0,
        FILE,
        |application, painted| {
            let previews = &application.preview_state.previews;
            assert!(
                previews.error(&path).is_none(),
                "{:?}",
                previews.error(&path)
            );
            let Some(texture) = previews.texture(&path) else {
                return false;
            };
            pixels = painted
                .uploads
                .iter()
                .find(|(id, _)| *id == texture.id())
                .map(|(id, image)| (*id, image.clone()))
                .or(pixels.take());
            image_rect(painted, texture.id()).is_some()
        },
    );
    let (id, image) = pixels.unwrap();
    let rect = image_rect(&painted, id).unwrap();
    assert!(
        (image.size[0] as f32 - rect.width()).abs() <= PIXEL,
        "{:?} {rect:?}",
        image.size
    );
    let row = &image.pixels[image.size[0] * (image.size[1] / 2)..][..image.size[0]];
    let inner = &row[2..row.len() - 2];
    let darkest = inner.iter().map(egui::Color32::r).min().unwrap();
    let lightest = inner.iter().map(egui::Color32::r).max().unwrap();
    assert!(
        lightest - darkest <= STRIPE_TOLERANCE,
        "{darkest}..{lightest}"
    );
}

#[test]
fn 실제_app_프레임_합이_64mib를_넘는_gif_apng_webp는_재생된다() {
    let bytes = usize::from(RECORDING[0]) * usize::from(RECORDING[1]) * CHANNELS;
    assert!(bytes * RECORDING_FRAMES > OLD_PIXEL_BUDGET);
    let files = [
        ("recording.gif", recording_gif()),
        ("recording.png", recording_apng()),
        ("recording.webp", recording_webp()),
    ];
    let names = files.each_ref().map(|(name, _)| *name);
    let (mut fixture, context, _) = open("preview-recording", |root| {
        for (name, bytes) in &files {
            std::fs::write(root.join(name), bytes).unwrap();
        }
        leaf(names.map(|name| file_tab(&root.join(name))).to_vec())
    });
    let root = fixture.directory.join("alpha");
    let application = fixture.application.as_mut().unwrap();
    for name in names {
        select(application, &context, WINDOW, 1.0, name);
        let path = text(&root.join(name));
        shown_image(application, &context, WINDOW, 1.0, &path);
        let mut corners = Vec::new();
        until(
            application,
            &context,
            WINDOW,
            1.0,
            name,
            |application, painted| {
                let texture = application.preview_state.previews.texture(&path).unwrap();
                for (_, image) in painted.uploads.iter().filter(|(id, _)| *id == texture.id()) {
                    corners.push(image.pixels[0]);
                }
                corners.contains(&egui::Color32::BLUE) && corners.contains(&egui::Color32::RED)
            },
        );
    }
}

#[test]
fn 실제_app_큰_그림_탭_다섯_개를_차례로_열고_되돌아와도_모두_그려지고_합계는_상한_안이다() {
    const FILES: [&str; 5] = ["s1.png", "s2.png", "s3.png", "s4.png", "s5.png"];
    const LARGE_WINDOW: egui::Vec2 = egui::vec2(1800.0, 1200.0);
    let (mut fixture, context, _) = open("preview-five", |root| {
        let pixels = png(GrayImage::from_pixel(
            SCREENSHOT[0],
            SCREENSHOT[1],
            Luma([64]),
        ));
        for name in FILES {
            std::fs::write(root.join(name), &pixels).unwrap();
        }
        leaf(FILES.map(|name| file_tab(&root.join(name))).to_vec())
    });
    let root = fixture.directory.join("alpha");
    let application = fixture.application.as_mut().unwrap();
    let mut shown = 0;
    for name in FILES.into_iter().chain(FILES) {
        select(application, &context, LARGE_WINDOW, RETINA, name);
        let (_, texture) = shown_image(
            application,
            &context,
            LARGE_WINDOW,
            RETINA,
            &text(&root.join(name)),
        );
        shown = texture[0] * texture[1] * CHANNELS;
    }
    assert!(shown * FILES.len() > OLD_TEXTURE_BUDGET, "{shown}");
    let previews = &application.preview_state.previews;
    let kept = FILES
        .iter()
        .filter(|name| previews.texture(&text(&root.join(name))).is_some())
        .count();
    assert_eq!(kept, OLD_TEXTURE_BUDGET / shown);
}

#[test]
fn 실제_app_배율_2의_svg는_고유_크기로_놓이고_물리_픽셀로_구워지며_배율이_바뀌면_다시_굽는다() {
    const FILE: &str = "icon.svg";
    let (mut fixture, context, _) = open("preview-svg-scale", |root| {
        std::fs::write(
            root.join(FILE),
            "<svg xmlns='http://www.w3.org/2000/svg' width='24' height='24'><circle cx='12' cy='12' r='9' fill='red'/></svg>",
        )
        .unwrap();
        leaf(vec![file_tab(&root.join(FILE))])
    });
    let path = text(&fixture.directory.join("alpha").join(FILE));
    let application = fixture.application.as_mut().unwrap();
    application
        .preview_state
        .open_with
        .set(path.clone(), crate::open_with::Mode::Preview);
    let (rect, texture) = shown_image(application, &context, WINDOW, RETINA, &path);
    assert_eq!(rect.size(), ICON);
    assert_eq!(texture, [48, 48]);
    for (scale, side) in [(1.0, 24), (RETINA, 48)] {
        let painted = until(
            application,
            &context,
            WINDOW,
            scale,
            "scale change",
            |application, painted| {
                let texture = application
                    .preview_state
                    .previews
                    .texture(&path)
                    .expect("the current texture stays until the next one arrives");
                assert!(image_rect(painted, texture.id()).is_some());
                texture.size()[0] >= side
            },
        );
        let texture = application.preview_state.previews.texture(&path).unwrap();
        assert_eq!(image_rect(&painted, texture.id()).unwrap().size(), ICON);
    }
}

#[test]
fn 실제_app_배율_2의_hwp는_쪽을_물리_픽셀로_굽고_같은_크기로_놓는다() {
    const FILE: &str = "page.hwp";
    const PAGE_WINDOW: egui::Vec2 = egui::vec2(1400.0, 900.0);
    let (mut fixture, context, project) = open("preview-hwp-scale", |root| {
        std::fs::write(root.join(FILE), BLANK_HWP).unwrap();
        leaf(vec![file_tab(&root.join(FILE))])
    });
    let application = fixture.application.as_mut().unwrap();
    let tab = crate::tabs::tabs_in(&application.services.state.layouts.read()[&project].root)
        .first()
        .map(|tab| tab.id.clone())
        .unwrap();
    let mut shown = Vec::new();
    for scale in [1.0, RETINA] {
        let mut found = None;
        until(
            application,
            &context,
            PAGE_WINDOW,
            scale,
            "hwp page",
            |application, painted| {
                let previews = &application.preview_state.hwp_previews;
                assert!(previews.error(&tab).is_none(), "{:?}", previews.error(&tab));
                found = previews.texture(&tab).and_then(|texture| {
                    Some((image_rect(painted, texture.id())?.size(), texture.size()))
                });
                found.is_some_and(|(size, texture)| texture[0] as f32 >= size.x * scale - PIXEL)
            },
        );
        shown.push(found.unwrap());
    }
    let [(natural, single), (retina, double)] = shown[..] else {
        panic!("{shown:?}");
    };
    assert_eq!(natural, retina);
    assert_eq!(single.map(|side| side * 2), double);
}

#[test]
fn 실제_app_다른_탭에_가려진_gif는_다시_그리지_않고_돌아오면_다시_재생한다() {
    const MOVING: &str = "recording.gif";
    const STILL: &str = "still.png";
    const HIDDEN_FRAMES: usize = 30;
    let (mut fixture, context, _) = open("preview-hidden", |root| {
        std::fs::write(root.join(MOVING), recording_gif()).unwrap();
        std::fs::write(root.join(STILL), png(GrayImage::new(8, 8))).unwrap();
        leaf(vec![
            file_tab(&root.join(MOVING)),
            file_tab(&root.join(STILL)),
        ])
    });
    let root = fixture.directory.join("alpha");
    let path = text(&root.join(MOVING));
    let application = fixture.application.as_mut().unwrap();
    let moves = |application: &mut NativeApplication, phase: &str| {
        shown_image(application, &context, WINDOW, 1.0, &path);
        let mut uploads = 0;
        until(
            application,
            &context,
            WINDOW,
            1.0,
            phase,
            |application, painted| {
                let texture = application.preview_state.previews.texture(&path).unwrap();
                uploads += painted
                    .uploads
                    .iter()
                    .filter(|(id, _)| *id == texture.id())
                    .count();
                uploads >= 3
            },
        );
    };
    moves(application, "first showing");
    select(application, &context, WINDOW, 1.0, STILL);
    shown_image(application, &context, WINDOW, 1.0, &text(&root.join(STILL)));
    let hidden = application
        .preview_state
        .previews
        .texture(&path)
        .unwrap()
        .id();
    for _ in 0..HIDDEN_FRAMES {
        let painted = frame(application, &context, WINDOW, 1.0, Vec::new());
        assert!(painted.uploads.iter().all(|(id, _)| *id != hidden));
        assert!(image_rect(&painted, hidden).is_none());
    }
    select(application, &context, WINDOW, 1.0, MOVING);
    moves(application, "second showing");
}

#[test]
fn 실제_app_좁은_칸의_hwp는_쪽_폭을_칸에_맞춰_줄인_물리_픽셀로_굽는다() {
    const FILE: &str = "page.hwp";
    const NARROW: egui::Vec2 = egui::vec2(480.0, 700.0);
    let (mut fixture, context, project) = open("preview-hwp-narrow", |root| {
        std::fs::write(root.join(FILE), BLANK_HWP).unwrap();
        leaf(vec![file_tab(&root.join(FILE))])
    });
    let application = fixture.application.as_mut().unwrap();
    let tab = crate::tabs::tabs_in(&application.services.state.layouts.read()[&project].root)
        .first()
        .map(|tab| tab.id.clone())
        .unwrap();
    let mut found = None;
    until(
        application,
        &context,
        NARROW,
        RETINA,
        FILE,
        |application, painted| {
            found = application
                .preview_state
                .hwp_previews
                .texture(&tab)
                .and_then(|texture| {
                    Some((image_rect(painted, texture.id())?.size(), texture.size()))
                });
            found.is_some()
        },
    );
    let (size, texture) = found.unwrap();
    assert!(size.x < NARROW.x, "{size:?}");
    let texture = egui::vec2(texture[0] as f32, texture[1] as f32);
    assert!(
        (texture - size * RETINA).abs().max_elem() <= PIXEL,
        "{texture:?} {size:?}"
    );
}

#[test]
fn 실제_app_재생_중인_gif는_창을_넓히면_보이던_그림을_둔_채_새_크기로_바뀌어_이어_재생한다() {
    const MOVING: &str = "recording.gif";
    const NARROW: egui::Vec2 = egui::vec2(400.0, 400.0);
    let (mut fixture, context, _) = open("preview-gif-resize", |root| {
        std::fs::write(root.join(MOVING), recording_gif()).unwrap();
        leaf(vec![file_tab(&root.join(MOVING))])
    });
    let path = text(&fixture.directory.join("alpha").join(MOVING));
    let application = fixture.application.as_mut().unwrap();
    let (_, narrow) = shown_image(application, &context, NARROW, 1.0, &path);
    assert!(narrow[0] * 2 < usize::from(RECORDING[0]), "{narrow:?}");
    let mut uploads = 0;
    until(
        application,
        &context,
        WINDOW,
        1.0,
        MOVING,
        |application, painted| {
            let previews = &application.preview_state.previews;
            assert!(previews.error(&path).is_none());
            let texture = previews.texture(&path).unwrap();
            assert!(image_rect(painted, texture.id()).is_some());
            if texture.size() != RECORDING.map(usize::from) {
                assert_eq!(texture.size(), narrow);
                return false;
            }
            uploads += painted
                .uploads
                .iter()
                .filter(|(id, _)| *id == texture.id())
                .count();
            uploads > 3
        },
    );
}

#[test]
fn 실제_app_두_창에_열린_같은_사진은_더_큰_창에_맞춰_다시_읽고_그대로_머문다() {
    const FILE: &str = "photo.png";
    const SMALL_WINDOW: egui::Vec2 = egui::vec2(500.0, 360.0);
    const SLOT: u32 = 1;
    const SETTLED_FRAMES: usize = 40;
    let (mut fixture, context, project) = open_windows("preview-two-windows", |root| {
        let pixels = GrayImage::from_pixel(PHOTO[0], PHOTO[1], Luma([128]));
        std::fs::write(root.join(FILE), png(pixels)).unwrap();
        let tab = || file_tab(&root.join(FILE));
        (leaf(vec![tab()]), vec![auxiliary_window(SLOT, &tab())])
    });
    let viewports = install_viewports(&context);
    let path = text(&fixture.directory.join("alpha").join(FILE));
    let application = fixture.application.as_mut().unwrap();
    let auxiliary = viewport_of(application, &project, SLOT);
    let mut shown = None;
    until(
        application,
        &context,
        SMALL_WINDOW,
        1.0,
        "sharp in both windows",
        |application, painted| {
            let Some(texture) = application.preview_state.previews.texture(&path) else {
                return false;
            };
            let Some(main) = image_rect(painted, texture.id()) else {
                return false;
            };
            let Some(large) = viewports
                .borrow()
                .outputs
                .get(&auxiliary)
                .and_then(|output| image_rect_in(output, texture.id()))
            else {
                return false;
            };
            assert!(large.width() > main.width() * 2.0, "{main:?} {large:?}");
            shown = Some(texture.id());
            texture.size()[0] as f32 >= large.width() - PIXEL
        },
    );
    for _ in 0..SETTLED_FRAMES {
        frame(application, &context, SMALL_WINDOW, 1.0, Vec::new());
        crate::idle_step::idle(&context);
        let texture = application.preview_state.previews.texture(&path).unwrap();
        assert_eq!(Some(texture.id()), shown);
    }
}

#[test]
fn 실제_app_큰_gif가_보이는_동안에도_옆_칸의_hwp와_pdf가_열린다() {
    const MOVING: &str = "screen.gif";
    const HWP_FILE: &str = "page.hwp";
    const PDF_FILE: &str = "page.pdf";
    const CANVAS: [u16; 2] = [2880, 1800];
    const FRAMES: usize = 4;
    const WIDE: egui::Vec2 = egui::vec2(2200.0, 1200.0);
    let (mut fixture, context, _) = open("preview-large-gif", |root| {
        std::fs::write(root.join(MOVING), gif_file(CANVAS, FRAMES)).unwrap();
        std::fs::write(root.join(HWP_FILE), BLANK_HWP).unwrap();
        let page = pdf(&[("/MediaBox [0 0 600 800]", "1 0 0 rg 0 0 600 800 re f")]);
        std::fs::write(root.join(PDF_FILE), page).unwrap();
        PaneNode::Split {
            id: PaneId::new(),
            dir: SplitDir::Horizontal,
            sizes: vec![0.5, 0.5],
            children: vec![
                leaf(vec![file_tab(&root.join(MOVING))]),
                leaf(vec![
                    file_tab(&root.join(HWP_FILE)),
                    file_tab(&root.join(PDF_FILE)),
                ]),
            ],
        }
    });
    let moving = text(&fixture.directory.join("alpha").join(MOVING));
    let application = fixture.application.as_mut().unwrap();
    let tabs = [HWP_FILE, PDF_FILE].map(|name| {
        let layouts = application.services.state.layouts.read();
        layouts
            .values()
            .flat_map(|layout| crate::tabs::tabs_in(&layout.root))
            .find(|tab| tab.title == name)
            .map(|tab| tab.id.clone())
            .unwrap()
    });
    let (_, texture) = shown_image(application, &context, WIDE, RETINA, &moving);
    assert_eq!(texture, CANVAS.map(usize::from));
    let [hwp, pdf] = &tabs;
    for (name, tab) in [(HWP_FILE, hwp), (PDF_FILE, pdf)] {
        select(application, &context, WIDE, RETINA, name);
        let mut uploads = 0;
        until(
            application,
            &context,
            WIDE,
            RETINA,
            name,
            |application, painted| {
                let state = &application.preview_state;
                let (error, page) = if name == HWP_FILE {
                    (
                        state.hwp_previews.error(tab),
                        state.hwp_previews.texture(tab),
                    )
                } else {
                    (
                        state.pdf_previews.error(tab),
                        state.pdf_previews.texture(tab),
                    )
                };
                assert!(error.is_none(), "{name}: {error:?}");
                let picture = state.previews.texture(&moving).unwrap().id();
                uploads += painted
                    .uploads
                    .iter()
                    .filter(|(id, _)| *id == picture)
                    .count();
                uploads > FRAMES
                    && page.is_some_and(|page| image_rect(painted, page.id()).is_some())
            },
        );
    }
}
