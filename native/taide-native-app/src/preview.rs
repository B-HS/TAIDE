use std::collections::{HashMap, HashSet};
use std::io::Cursor;
use std::path::Path;
use std::sync::Arc;
use std::time::Duration;

use eframe::egui::{self, ColorImage, TextureHandle, Ui};
use image::metadata::Orientation;
use image::{DynamicImage, ImageDecoder, ImageFormat, ImageReader, Limits};
use taide_infra::root_guard;
use taide_model::error::{AppError, AppResult};
use taide_runtime::AppServices;

pub use crate::preview_animation::{Animation, Frame, Position};
use crate::preview_animation::{Meeting, Reel};

pub const MAX_RGBA_BYTES: usize = 64 * 1024 * 1024;
pub const MAX_TEXTURE_BYTES: usize = 128 * 1024 * 1024;
pub(crate) const MAX_DECODE_BYTES: usize = 256 * 1024 * 1024;
pub(crate) const MAX_ANIMATION_BYTES: usize = 384 * 1024 * 1024;
pub(crate) const CHANNELS: usize = 4;
const ALPHA: usize = 3;
const OPAQUE: f32 = u8::MAX as f32;
const PADDING: f32 = 16.0;
const IMAGE_SCROLL: &str = "native-image-scroll";
const OVERSIZE: f32 = 2.0;
const ROUNDING: usize = 1;
const SETTLE: Duration = Duration::from_millis(150);

pub use taide_native_ui::preview::{Failure, invalid};

/// How large a preview is shown: the physical pixels it may cover and the density of its screen.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Display {
    pub room: egui::Vec2,
    pub pixels_per_point: f32,
    pub max_side: usize,
}

impl Display {
    /// A picture at its natural size on a screen with one pixel per point.
    pub const fn natural(max_side: usize) -> Self {
        Self {
            room: egui::Vec2::INFINITY,
            pixels_per_point: 1.0,
            max_side,
        }
    }

    pub(crate) fn within(room: egui::Vec2, context: &egui::Context) -> Self {
        let pixels_per_point = context.pixels_per_point();
        Self {
            room: room.max(egui::Vec2::ZERO) * pixels_per_point,
            pixels_per_point,
            max_side: context.input(|input| input.max_texture_side),
        }
    }

    pub(crate) fn image(viewport: egui::Vec2, context: &egui::Context) -> Self {
        Self::within(viewport - egui::Vec2::splat(PADDING * 2.0), context)
    }

    pub(crate) fn page(width: f32, context: &egui::Context) -> Self {
        Self::within(egui::vec2(width, f32::INFINITY), context)
    }

    fn union(self, other: Self) -> Self {
        Self {
            room: self.room.max(other.room),
            pixels_per_point: self.pixels_per_point.max(other.pixels_per_point),
            max_side: self.max_side.min(other.max_side),
        }
    }

    fn scale(&self, natural: [usize; 2]) -> f32 {
        (self.room.x / natural[0] as f32)
            .min(self.room.y / natural[1] as f32)
            .min(self.pixels_per_point)
    }

    fn covered(&self, natural: [usize; 2]) -> [usize; 2] {
        let scale = self.scale(natural);
        natural.map(|side| ((side as f32 * scale).round() as usize).max(1))
    }

    pub(crate) fn drawn(&self, natural: [usize; 2]) -> egui::Vec2 {
        egui::vec2(natural[0] as f32, natural[1] as f32)
            * (self.scale(natural) / self.pixels_per_point)
    }

    pub(crate) fn texels(&self, natural: [usize; 2], is_vector: bool) -> [usize; 2] {
        let covered = self.covered(natural);
        let is_whole = !is_vector && covered[0] >= natural[0] && covered[1] >= natural[1];
        bounded(
            if is_whole { natural } else { covered },
            self.max_side,
            MAX_RGBA_BYTES,
        )
    }

    pub(crate) fn frame_texels(&self, natural: [usize; 2]) -> [usize; 2] {
        let texels = self.texels(natural, false);
        let is_close = long_side(natural) as f32 <= long_side(texels) as f32 * OVERSIZE;
        if is_close && bounded(natural, self.max_side, MAX_RGBA_BYTES) == natural {
            natural
        } else {
            texels
        }
    }
}

pub(crate) fn bounded(size: [usize; 2], max_side: usize, max_bytes: usize) -> [usize; 2] {
    let bytes = size[0] as f64 * size[1] as f64 * CHANNELS as f64;
    let scale = (max_side as f64 / long_side(size) as f64)
        .min((max_bytes as f64 / bytes).sqrt())
        .min(1.0);
    size.map(|side| ((side as f64 * scale).floor() as usize).max(1))
}

pub(crate) fn long_side(size: [usize; 2]) -> usize {
    size[0].max(size[1])
}

#[derive(Clone, Debug, PartialEq)]
pub struct Request {
    pub path: String,
    pub token: u64,
    pub display: Display,
    pub resume: Option<Position>,
}

#[derive(Debug)]
pub struct Raster {
    pub size: [usize; 2],
    pub rgba: Vec<u8>,
    pub animation: Option<Animation>,
}

/// A decoded preview: the size it is laid out at and the pixels made for one [`Display`].
#[derive(Debug)]
pub struct Preview {
    pub natural: [usize; 2],
    pub is_vector: bool,
    pub raster: Raster,
    pub(crate) reel: Option<Reel>,
}

impl Preview {
    pub(crate) fn still(natural: [usize; 2], is_vector: bool, raster: Raster) -> Self {
        Self {
            natural,
            is_vector,
            raster,
            reel: None,
        }
    }

    pub fn is_animated(&self) -> bool {
        self.reel.is_some()
    }

    pub(crate) fn retained_bytes(&self) -> usize {
        self.raster.rgba.len()
    }
}

impl From<Raster> for Preview {
    fn from(raster: Raster) -> Self {
        Self::still(raster.size, false, raster)
    }
}

pub(crate) fn rgba_bytes(size: [usize; 2], max_side: usize) -> AppResult<usize> {
    if size.contains(&0) || size.iter().any(|side| *side > max_side) {
        return Err(invalid("preview dimensions exceed the renderer limit"));
    }
    let bytes = size[0]
        .checked_mul(size[1])
        .and_then(|pixels| pixels.checked_mul(CHANNELS))
        .filter(|bytes| *bytes <= MAX_RGBA_BYTES)
        .ok_or_else(|| invalid("decoded preview exceeds the pixel budget"))?;
    Ok(bytes)
}

pub(crate) fn raster_limits(max_side: usize) -> Limits {
    let side = u32::try_from(max_side).unwrap_or(u32::MAX);
    let mut limits = Limits::default();
    limits.max_image_width = Some(side);
    limits.max_image_height = Some(side);
    limits.max_alloc = Some(MAX_RGBA_BYTES as u64);
    limits
}

pub(crate) fn decode_limits() -> Limits {
    let mut limits = Limits::default();
    limits.max_alloc = Some(MAX_DECODE_BYTES as u64);
    limits
}

pub(crate) fn raster_decoder(bytes: &[u8], max_side: usize) -> AppResult<impl ImageDecoder + '_> {
    let decoder = still_decoder(bytes, raster_limits(max_side))?;
    rgba_bytes(dimensions(&decoder), max_side)?;
    Ok(decoder)
}

fn still_decoder(bytes: &[u8], limits: Limits) -> AppResult<impl ImageDecoder + '_> {
    if bytes.len() as u64 > taide_model::file::READ_ONLY_FILE_BYTES {
        return Err(invalid("encoded preview exceeds the file preview budget"));
    }
    let mut reader = ImageReader::new(Cursor::new(bytes)).with_guessed_format()?;
    if !matches!(
        reader.format(),
        Some(
            ImageFormat::Png
                | ImageFormat::Jpeg
                | ImageFormat::Gif
                | ImageFormat::WebP
                | ImageFormat::Bmp
        )
    ) {
        return Err(invalid(
            "native raster decoding does not support this format yet",
        ));
    }
    reader.limits(limits);
    reader
        .into_decoder()
        .map_err(|error| invalid(error.to_string()))
}

pub fn decode(bytes: &[u8], max_side: usize) -> AppResult<Raster> {
    if bytes.len() as u64 > taide_model::file::READ_ONLY_FILE_BYTES {
        return Err(invalid("encoded preview exceeds the file preview budget"));
    }
    let Ok(format) = image::guess_format(bytes) else {
        return crate::preview_svg::decode(bytes, max_side);
    };
    #[cfg(target_os = "macos")]
    if format == ImageFormat::Avif {
        return crate::preview_macos::decode(bytes, max_side);
    }
    if let Some(raster) = crate::preview_animation::decode(bytes, format, max_side)? {
        return Ok(raster);
    }
    let mut decoder = raster_decoder(bytes, max_side)?;
    #[cfg(target_os = "macos")]
    if decoder
        .icc_profile()
        .map_err(|error| invalid(error.to_string()))?
        .is_some()
    {
        drop(decoder);
        return crate::preview_macos::decode(bytes, max_side);
    }
    let orientation = decoder
        .orientation()
        .map_err(|error| invalid(error.to_string()))?;
    let raster = upright(decoder, orientation)?;
    if raster.rgba.len() != rgba_bytes(raster.size, max_side)? {
        return Err(invalid("decoded preview has an invalid pixel length"));
    }
    Ok(raster)
}

fn upright(decoder: impl ImageDecoder, orientation: Orientation) -> AppResult<Raster> {
    let mut image =
        DynamicImage::from_decoder(decoder).map_err(|error| invalid(error.to_string()))?;
    image.apply_orientation(orientation);
    Ok(Raster {
        size: [image.width() as usize, image.height() as usize],
        rgba: image.into_rgba8().into_raw(),
        animation: None,
    })
}

pub(crate) fn dimensions(decoder: &impl ImageDecoder) -> [usize; 2] {
    let (width, height) = decoder.dimensions();
    [width as usize, height as usize]
}

pub(crate) fn turned(size: [usize; 2], orientation: Orientation) -> [usize; 2] {
    match orientation {
        Orientation::Rotate90
        | Orientation::Rotate270
        | Orientation::Rotate90FlipH
        | Orientation::Rotate270FlipH => [size[1], size[0]],
        Orientation::NoTransforms
        | Orientation::Rotate180
        | Orientation::FlipHorizontal
        | Orientation::FlipVertical => size,
    }
}

/// Decodes a preview at the size `display` shows it. The picture is the first one of an animation;
/// its frames follow from `resume` on, and one that cannot be played stays at that picture.
pub fn prepare(bytes: Vec<u8>, display: Display, resume: Option<Position>) -> AppResult<Preview> {
    if bytes.len() as u64 > taide_model::file::READ_ONLY_FILE_BYTES {
        return Err(invalid("encoded preview exceeds the file preview budget"));
    }
    let Ok(format) = image::guess_format(&bytes) else {
        return crate::preview_svg::prepare(&bytes, display);
    };
    #[cfg(target_os = "macos")]
    if format == ImageFormat::Avif {
        return crate::preview_macos::prepare(&bytes, display);
    }
    let bytes = Arc::new(bytes);
    if crate::preview_animation::is_playable(&bytes, format)?
        && let Ok(preview) = Reel::open(bytes.clone(), format, display, resume)
    {
        return Ok(preview);
    }
    prepare_still(&bytes, display)
}

fn prepare_still(bytes: &[u8], display: Display) -> AppResult<Preview> {
    let mut decoder = still_decoder(bytes, decode_limits())?;
    let orientation = decoder
        .orientation()
        .map_err(|error| invalid(error.to_string()))?;
    let natural = turned(dimensions(&decoder), orientation);
    let texels = display.texels(natural, false);
    #[cfg(target_os = "macos")]
    if texels != natural
        || decoder
            .icc_profile()
            .map_err(|error| invalid(error.to_string()))?
            .is_some()
    {
        drop(decoder);
        return crate::preview_macos::prepare(bytes, display);
    }
    if decoder.total_bytes() > MAX_DECODE_BYTES as u64 {
        return Err(invalid("preview decoding exceeds the memory budget"));
    }
    let raster = upright(decoder, orientation)?;
    Ok(Preview::still(natural, false, shrink(raster, texels)))
}

pub(crate) fn shrink(raster: Raster, size: [usize; 2]) -> Raster {
    if raster.size == size {
        return raster;
    }
    let columns = shares(raster.size[0], size[0]);
    let mut rgba = Vec::with_capacity(size[0] * size[1] * CHANNELS);
    let mut current = vec![[0.0; CHANNELS]; size[0]];
    let mut next = current.clone();
    let mut line = current.clone();
    let mut filling = 0;
    for (source, share) in raster
        .rgba
        .chunks_exact(raster.size[0] * CHANNELS)
        .zip(shares(raster.size[1], size[1]))
    {
        if share.target != filling {
            flush(&current, &mut rgba);
            std::mem::swap(&mut current, &mut next);
            next.fill([0.0; CHANNELS]);
            filling = share.target;
        }
        line.fill([0.0; CHANNELS]);
        for (pixel, column) in source.as_chunks::<CHANNELS>().0.iter().zip(&columns) {
            let alpha = f32::from(pixel[ALPHA]);
            let coverage = alpha / OPAQUE;
            let weighted = [
                f32::from(pixel[0]) * coverage,
                f32::from(pixel[1]) * coverage,
                f32::from(pixel[2]) * coverage,
                alpha,
            ];
            add(&mut line[column.target], weighted, column.here);
            if column.beyond > 0.0 {
                add(&mut line[column.target + 1], weighted, column.beyond);
            }
        }
        for (index, value) in line.iter().enumerate() {
            add(&mut current[index], *value, share.here);
            add(&mut next[index], *value, share.beyond);
        }
    }
    flush(&current, &mut rgba);
    Raster {
        size,
        rgba,
        animation: None,
    }
}

struct Share {
    target: usize,
    here: f32,
    beyond: f32,
}

fn shares(from: usize, to: usize) -> Vec<Share> {
    let ratio = to as f64 / from as f64;
    (0..from)
        .map(|index| {
            let target = index * to / from;
            let here = ((target + 1) as f64 - index as f64 * ratio).min(ratio);
            let beyond = if target + 1 < to { ratio - here } else { 0.0 };
            Share {
                target,
                here: here as f32,
                beyond: beyond as f32,
            }
        })
        .collect()
}

fn add(sum: &mut [f32; CHANNELS], value: [f32; CHANNELS], weight: f32) {
    for (sum, value) in sum.iter_mut().zip(value) {
        *sum += value * weight;
    }
}

fn flush(line: &[[f32; CHANNELS]], rgba: &mut Vec<u8>) {
    for [red, green, blue, alpha] in line {
        let level = |color: &f32| {
            if *alpha > 0.0 {
                (color / alpha * OPAQUE).round() as u8
            } else {
                0
            }
        };
        rgba.extend([level(red), level(green), level(blue), alpha.round() as u8]);
    }
}

pub async fn read(services: &AppServices, request: &Request) -> Result<Preview, Failure> {
    let (display, resume) = (request.display, request.resume);
    let result = read_approved(
        services,
        request.path.clone(),
        "native-preview",
        move |source| {
            Ok(prepare(
                taide_file::service::read_raw(source)?,
                display,
                resume,
            ))
        },
    )
    .await;
    match result {
        Ok(result) => result.map_err(Failure::Decode),
        Err(error) => Err(Failure::Read(error)),
    }
}

pub(crate) async fn read_approved<T, F>(
    services: &AppServices,
    path: String,
    name: &'static str,
    decode: F,
) -> AppResult<T>
where
    T: Send + 'static,
    F: FnOnce(&Path) -> AppResult<T> + Send + 'static,
{
    let operation = services
        .tasks
        .begin_operation(name)
        .ok_or_else(|| AppError::Forbidden("native preview is shutting down".into()))?;
    let guard = services.state.begin_owned_mutation().await;
    let state = services.state.clone();
    services
        .tasks
        .run_blocking_result(name, move || {
            let _operation = operation;
            let _guard = guard;
            if state.is_shutting_down() || !Path::new(&path).is_absolute() {
                return Err(AppError::Forbidden(
                    "native preview requires a live approved absolute path".into(),
                ));
            }
            let projects = state.projects.read().clone();
            let (_, canonical) = root_guard::resolve_owning_project_or_cli_opened(
                &projects,
                &state.cli_opened_paths.read(),
                Path::new(&path),
            )?;
            let raster = decode(&canonical)?;
            let (_, current) = root_guard::resolve_owning_project_or_cli_opened(
                &state.projects.read(),
                &state.cli_opened_paths.read(),
                Path::new(&path),
            )?;
            if canonical != current || state.is_shutting_down() {
                return Err(AppError::Forbidden(
                    "native preview approval changed while decoding".into(),
                ));
            }
            Ok(raster)
        })
        .await
}

/// A decoded picture and the points it covers before it is fitted to a pane.
#[derive(Clone)]
pub struct Picture {
    pub texture: TextureHandle,
    pub natural: [usize; 2],
}

pub(crate) struct Fitted {
    pub(crate) picture: Picture,
    is_vector: bool,
    made_for: Display,
    wanted: Option<(Display, Duration)>,
}

impl Fitted {
    pub(crate) fn load(
        context: &egui::Context,
        name: String,
        preview: &Preview,
        display: Display,
    ) -> AppResult<Self> {
        let raster = &preview.raster;
        let renderer_side = context.input(|input| input.max_texture_side);
        let bytes = rgba_bytes(raster.size, renderer_side.min(display.max_side))?;
        if raster.rgba.len() != bytes || raster.animation.is_some() || preview.natural.contains(&0)
        {
            return Err(invalid("preview reply has invalid pixels"));
        }
        let texture = context.load_texture(
            name,
            ColorImage::from_rgba_unmultiplied(raster.size, &raster.rgba),
            egui::TextureOptions::LINEAR,
        );
        Ok(Self {
            picture: Picture {
                texture,
                natural: preview.natural,
            },
            is_vector: preview.is_vector,
            made_for: display,
            wanted: None,
        })
    }

    pub(crate) fn refuse(&mut self, display: Display) {
        self.made_for = display;
    }

    fn fits(&self, display: Display) -> bool {
        let texels = long_side(display.texels(self.picture.natural, self.is_vector));
        let texture = long_side(self.picture.texture.size());
        display == self.made_for
            || (texels <= texture + ROUNDING && texture as f32 <= texels as f32 * OVERSIZE)
    }

    pub(crate) fn is_due(&mut self, context: &egui::Context, display: Display) -> bool {
        if self.fits(display) {
            self.wanted = None;
            return false;
        }
        let now = clock(context);
        let since = match self.wanted {
            Some((wanted, since)) if wanted == display => since,
            _ => now,
        };
        self.wanted = Some((display, since));
        let rest = SETTLE.saturating_sub(now.saturating_sub(since));
        if !rest.is_zero() {
            context.request_repaint_after(rest);
        }
        rest.is_zero()
    }
}

fn clock(context: &egui::Context) -> Duration {
    Duration::try_from_secs_f64(context.input(|input| input.time)).unwrap_or_default()
}

enum Entry {
    Loading(u64),
    Ready(Box<Ready>),
    Failed(Failure),
}

struct Ready {
    fitted: Fitted,
    reel: Option<Reel>,
    incoming: Option<Incoming>,
    is_animated: bool,
    is_stopped: bool,
    refresh: Option<u64>,
    shown: u64,
}

struct Incoming {
    reel: Reel,
    texture: TextureHandle,
}

impl Ready {
    fn texture_bytes(&self) -> usize {
        let bytes = |texture: &TextureHandle| texture.size()[0] * texture.size()[1] * CHANNELS;
        bytes(&self.fitted.picture.texture)
            + self
                .incoming
                .as_ref()
                .map_or(0, |incoming| bytes(&incoming.texture))
    }

    fn animation_bytes(&self) -> usize {
        self.reel
            .iter()
            .chain(self.incoming.iter().map(|incoming| &incoming.reel))
            .map(Reel::retained_bytes)
            .sum()
    }

    fn step(&mut self, context: &egui::Context) {
        let Some(reel) = &mut self.reel else {
            return;
        };
        let delay = reel.step(clock(context), context);
        let meeting = self
            .incoming
            .as_mut()
            .map(|incoming| incoming.reel.meet(reel, context));
        if meeting.is_some_and(|meeting| meeting != Meeting::Apart)
            && let Some(incoming) = self.incoming.take()
            && meeting == Some(Meeting::Met)
        {
            *reel = incoming.reel;
            self.fitted.picture.texture = incoming.texture;
        }
        if let Some(image) = reel.take_image() {
            self.fitted
                .picture
                .texture
                .set(image, egui::TextureOptions::LINEAR);
        }
        if let Some(delay) = delay {
            context.request_repaint_after(delay);
        }
    }

    fn replace(&mut self, next: Self) {
        if self.reel.is_none() {
            *self = Self {
                shown: self.shown,
                ..next
            };
            return;
        }
        self.fitted.refuse(next.fitted.made_for);
        if let Some(reel) = next.reel {
            self.incoming = Some(Incoming {
                reel,
                texture: next.fitted.picture.texture,
            });
        }
    }
}

#[derive(Default)]
pub struct Cache {
    entries: HashMap<String, Entry>,
    active: Option<Request>,
    wanted: HashMap<String, Display>,
    token: u64,
    frame: u64,
}

impl Cache {
    pub(crate) fn begin_frame(&mut self) {
        self.frame += 1;
        self.wanted.clear();
        for entry in self.entries.values_mut() {
            if let Entry::Ready(ready) = entry
                && is_hidden(ready.shown, self.frame)
                && ready.is_animated
            {
                ready.reel = None;
                ready.incoming = None;
                ready.is_stopped = true;
            }
        }
    }

    pub fn retain(&mut self, paths: &HashSet<String>) {
        self.entries.retain(|path, _| paths.contains(path));
    }

    pub fn invalidate(&mut self, path: &str) {
        self.entries.remove(path);
    }

    pub fn invalidate_all(&mut self) {
        self.entries.clear();
    }

    pub fn invalidate_root(&mut self, root: &str) {
        self.entries
            .retain(|path, _| !Path::new(path).starts_with(root));
    }

    pub fn begin(&mut self, path: &str, display: Display) -> Option<Request> {
        if self.active.is_some() || self.entries.contains_key(path) {
            return None;
        }
        let request = self.request(path, display, None)?;
        self.entries
            .insert(path.into(), Entry::Loading(request.token));
        Some(request)
    }

    pub(crate) fn want(&mut self, path: String, display: Display) {
        self.wanted
            .entry(path)
            .and_modify(|known| *known = known.union(display))
            .or_insert(display);
    }

    pub(crate) fn request_wanted(&mut self, context: &egui::Context) -> Option<Request> {
        std::mem::take(&mut self.wanted)
            .into_iter()
            .fold(None, |request, (path, display)| {
                request
                    .or_else(|| self.begin(&path, display))
                    .or_else(|| self.refresh(context, &path, display))
            })
    }

    pub(crate) fn refresh(
        &mut self,
        context: &egui::Context,
        path: &str,
        display: Display,
    ) -> Option<Request> {
        if self.active.is_some() {
            return None;
        }
        let Some(Entry::Ready(ready)) = self.entries.get_mut(path) else {
            return None;
        };
        if !ready.is_stopped && !ready.fitted.is_due(context, display) {
            return None;
        }
        let resume = ready.reel.as_ref().map(Reel::position);
        let request = self.request(path, display, resume)?;
        if let Some(Entry::Ready(ready)) = self.entries.get_mut(path) {
            ready.refresh = Some(request.token);
        }
        Some(request)
    }

    fn request(
        &mut self,
        path: &str,
        display: Display,
        resume: Option<Position>,
    ) -> Option<Request> {
        self.token = self.token.checked_add(1)?;
        let request = Request {
            path: path.into(),
            token: self.token,
            display,
            resume,
        };
        self.active = Some(request.clone());
        Some(request)
    }

    pub fn cancelled(&mut self, request: &Request) {
        if self.active.as_ref() != Some(request) {
            return;
        }
        self.active = None;
        match self.entries.get_mut(&request.path) {
            Some(Entry::Loading(token)) if *token == request.token => {
                self.entries.remove(&request.path);
            }
            Some(Entry::Ready(ready)) => ready.refresh = None,
            _ => {}
        }
    }

    pub fn reset_pending(&mut self) {
        if let Some(request) = self.active.clone() {
            self.cancelled(&request);
        }
    }

    pub(crate) fn retained_bytes(&self) -> usize {
        self.entries
            .values()
            .filter_map(|entry| match entry {
                Entry::Ready(ready) => Some(ready.texture_bytes()),
                _ => None,
            })
            .fold(0, usize::saturating_add)
    }

    pub(crate) fn animation_bytes_beside(&self, path: &str) -> usize {
        self.entries
            .iter()
            .filter_map(|(other, entry)| match entry {
                Entry::Ready(ready) if other != path => Some(ready.animation_bytes()),
                _ => None,
            })
            .fold(0, usize::saturating_add)
    }

    pub(crate) fn growth(&self, path: &str, preview: &Preview) -> usize {
        let replaced = match self.entries.get(path) {
            Some(Entry::Ready(ready)) if ready.reel.is_none() => ready.texture_bytes(),
            _ => 0,
        };
        preview.retained_bytes().saturating_sub(replaced)
    }

    pub(crate) fn make_room(&mut self, bytes: usize) {
        while self.retained_bytes() > bytes {
            let hidden = self
                .entries
                .iter()
                .filter_map(|(path, entry)| match entry {
                    Entry::Ready(ready) if is_hidden(ready.shown, self.frame) => {
                        Some((ready.shown, path))
                    }
                    _ => None,
                })
                .min()
                .map(|(_, path)| path.clone());
            let Some(path) = hidden else {
                return;
            };
            self.entries.remove(&path);
        }
    }

    pub fn accept(
        &mut self,
        context: &egui::Context,
        request: Request,
        result: Result<Preview, Failure>,
    ) {
        if self.active.as_ref() != Some(&request) {
            return;
        }
        self.active = None;
        let animated = self.animation_bytes_beside(&request.path);
        let Some(entry) = self.entries.get_mut(&request.path) else {
            return;
        };
        let ready = result.and_then(|mut preview| {
            let is_animated = preview.is_animated();
            let reel = preview.reel.take().filter(|reel| {
                animated.saturating_add(reel.retained_bytes()) <= MAX_ANIMATION_BYTES
            });
            let name = format!("native-preview-{}", request.token);
            Fitted::load(context, name, &preview, request.display)
                .map(|fitted| Ready {
                    fitted,
                    reel,
                    incoming: None,
                    is_animated,
                    is_stopped: false,
                    refresh: None,
                    shown: self.frame,
                })
                .map_err(Failure::Decode)
        });
        match entry {
            Entry::Loading(token) if *token == request.token => {
                *entry = match ready {
                    Ok(ready) => Entry::Ready(Box::new(ready)),
                    Err(error) => Entry::Failed(error),
                };
            }
            Entry::Ready(current) => {
                if current
                    .refresh
                    .take_if(|token| *token == request.token)
                    .is_none()
                {
                    return;
                }
                current.is_stopped = false;
                match ready {
                    Ok(ready) => current.replace(ready),
                    Err(_) => current.fitted.refuse(request.display),
                }
            }
            _ => {}
        }
    }

    pub fn texture(&self, path: &str) -> Option<&TextureHandle> {
        match self.entries.get(path) {
            Some(Entry::Ready(ready)) => Some(&ready.fitted.picture.texture),
            _ => None,
        }
    }

    pub fn advance(&mut self, path: &str, context: &egui::Context) -> Option<&Picture> {
        let Some(Entry::Ready(ready)) = self.entries.get_mut(path) else {
            return None;
        };
        ready.shown = self.frame;
        ready.step(context);
        Some(&ready.fitted.picture)
    }

    #[cfg(test)]
    pub(crate) fn position(&self, path: &str) -> Option<Position> {
        match self.entries.get(path) {
            Some(Entry::Ready(ready)) => ready.reel.as_ref().map(Reel::position),
            _ => None,
        }
    }

    #[cfg(test)]
    pub(crate) fn is_current(&self, path: &str, now: Duration) -> bool {
        matches!(self.entries.get(path), Some(Entry::Ready(ready))
            if ready.reel.as_ref().is_some_and(|reel| reel.is_current(now)))
    }

    pub fn error(&self, path: &str) -> Option<&Failure> {
        match self.entries.get(path) {
            Some(Entry::Failed(failure)) => Some(failure),
            _ => None,
        }
    }
}

pub(crate) fn is_hidden(shown: u64, frame: u64) -> bool {
    shown + 1 < frame
}

pub fn show_image(ui: &mut Ui, picture: &Picture, file_name: &str) -> egui::Response {
    let viewport = ui.available_size();
    let size = Display::image(viewport, ui.ctx()).drawn(picture.natural);
    taide_native_ui::ui_scroll::show(
        ui,
        IMAGE_SCROLL,
        taide_native_ui::ui_scroll::Orientation::Both,
        egui::ScrollArea::both(),
        |ui| {
            ui.allocate_ui_with_layout(
                viewport,
                egui::Layout::centered_and_justified(egui::Direction::TopDown),
                |ui| {
                    ui.add(
                        egui::Image::new(&picture.texture)
                            .maintain_aspect_ratio(false)
                            .fit_to_exact_size(size)
                            .alt_text(file_name)
                            .sense(egui::Sense::click()),
                    )
                },
            )
            .inner
        },
    )
    .inner
}

#[cfg(test)]
#[path = "preview-tests.rs"]
mod tests;
