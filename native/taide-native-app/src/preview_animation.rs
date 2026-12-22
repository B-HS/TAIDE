use std::collections::VecDeque;
use std::io::Cursor;
use std::sync::mpsc::{SyncSender, sync_channel};
use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use eframe::egui::{self, ColorImage};
use image::codecs::{gif::GifDecoder, png::PngDecoder, webp::WebPDecoder};
use image::metadata::{LoopCount, Orientation};
use image::{AnimationDecoder, DynamicImage, Frames, ImageDecoder, ImageFormat, Limits};
use taide_model::error::AppResult;

use crate::preview::{
    Display, MAX_RGBA_BYTES, Preview, Raster, decode_limits, dimensions, invalid, raster_limits,
    rgba_bytes, shrink, turned,
};

pub(crate) const MAX_FRAMES: usize = 4096;
const SHORT_DELAY: Duration = Duration::from_millis(11);
const DEFAULT_DELAY: Duration = Duration::from_millis(100);
const NANOS_PER_SECOND: u128 = 1_000_000_000;
const THREAD: &str = "native-preview-animation";
const FRAMES_AHEAD: usize = 3;
const AHEAD_BYTES: usize = MAX_RGBA_BYTES;
const DECODER_CANVASES: usize = 3;
const RESYNC_LAG: Duration = Duration::from_secs(5);

#[derive(Debug)]
pub struct Frame {
    pub rgba: Vec<u8>,
    pub delay: Duration,
}

#[derive(Debug)]
pub struct Animation {
    pub first_delay: Duration,
    pub frames: Vec<Frame>,
    pub plays: Option<u32>,
}

fn frames_ahead(frame_bytes: usize) -> usize {
    (AHEAD_BYTES / frame_bytes).clamp(1, FRAMES_AHEAD)
}

fn plays(loop_count: LoopCount) -> Option<u32> {
    match loop_count {
        LoopCount::Infinite => None,
        LoopCount::Finite(count) => Some(count.get()),
    }
}

fn gif_plays(bytes: &[u8]) -> AppResult<Option<u32>> {
    let mut options = gif::DecodeOptions::new();
    options.skip_frame_decoding(true);
    let mut decoder = options
        .read_info(Cursor::new(bytes))
        .map_err(|error| invalid(error.to_string()))?;
    while let Ok(Some(_)) = decoder.next_frame_info() {}
    Ok(match decoder.repeat() {
        gif::Repeat::Infinite => None,
        gif::Repeat::Finite(repeats) => Some(u32::from(repeats) + 1),
    })
}

struct Film<'a> {
    frames: Frames<'a>,
    orientation: Orientation,
    size: [usize; 2],
    plays: Option<u32>,
}

impl<'a> Film<'a> {
    fn open(bytes: &'a [u8], format: ImageFormat, limits: Limits) -> AppResult<Option<Self>> {
        match format {
            ImageFormat::Gif => {
                let decoder = GifDecoder::new(Cursor::new(bytes))
                    .map_err(|error| invalid(error.to_string()))?;
                let plays = gif_plays(bytes)?;
                Self::start(decoder, limits, |decoder| {
                    Ok((decoder.into_frames(), plays))
                })
                .map(Some)
            }
            ImageFormat::Png => {
                let decoder = PngDecoder::with_limits(Cursor::new(bytes), limits.clone())
                    .map_err(|error| invalid(error.to_string()))?;
                if !decoder
                    .is_apng()
                    .map_err(|error| invalid(error.to_string()))?
                {
                    return Ok(None);
                }
                Self::start(decoder, limits, |decoder| {
                    let decoder = decoder.apng().map_err(|error| invalid(error.to_string()))?;
                    let plays = plays(decoder.loop_count());
                    Ok((decoder.into_frames(), plays))
                })
                .map(Some)
            }
            ImageFormat::WebP => {
                let decoder = WebPDecoder::new(Cursor::new(bytes))
                    .map_err(|error| invalid(error.to_string()))?;
                if !decoder.has_animation() {
                    return Ok(None);
                }
                Self::start(decoder, limits, |decoder| {
                    let plays = plays(decoder.loop_count());
                    Ok((decoder.into_frames(), plays))
                })
                .map(Some)
            }
            _ => Ok(None),
        }
    }

    fn start<D: ImageDecoder>(
        mut decoder: D,
        limits: Limits,
        frames: impl FnOnce(D) -> AppResult<(Frames<'a>, Option<u32>)>,
    ) -> AppResult<Self> {
        decoder
            .set_limits(limits)
            .map_err(|error| invalid(error.to_string()))?;
        let orientation = decoder
            .orientation()
            .map_err(|error| invalid(error.to_string()))?;
        let size = turned(dimensions(&decoder), orientation);
        rgba_bytes(size, usize::MAX)?;
        let (frames, plays) = frames(decoder)?;
        Ok(Self {
            frames,
            orientation,
            size,
            plays,
        })
    }
}

impl Iterator for Film<'_> {
    type Item = AppResult<Frame>;

    fn next(&mut self) -> Option<Self::Item> {
        let frame = match self.frames.next()? {
            Ok(frame) => frame,
            Err(error) => return Some(Err(invalid(error.to_string()))),
        };
        let mut delay = Duration::from(frame.delay());
        if delay < SHORT_DELAY {
            delay = DEFAULT_DELAY;
        }
        let mut image = DynamicImage::ImageRgba8(frame.into_buffer());
        image.apply_orientation(self.orientation);
        if [image.width() as usize, image.height() as usize] != self.size {
            return Some(Err(invalid("animation frame dimensions changed")));
        }
        Some(Ok(Frame {
            rgba: image.into_rgba8().into_raw(),
            delay,
        }))
    }
}

pub(crate) fn decode(
    bytes: &[u8],
    format: ImageFormat,
    max_side: usize,
) -> AppResult<Option<Raster>> {
    let Some(film) = Film::open(bytes, format, raster_limits(max_side))? else {
        return Ok(None);
    };
    let (size, plays) = (film.size, film.plays);
    let frame_bytes = rgba_bytes(size, max_side)?;
    let mut frames = Vec::new();
    for frame in film {
        if frames.len() >= MAX_FRAMES {
            return Err(invalid("animation exceeds the frame budget"));
        }
        if (frames.len() + 1) * frame_bytes > MAX_RGBA_BYTES {
            return Err(invalid("animation exceeds the decoded pixel budget"));
        }
        frames.push(frame?);
    }
    if frames.is_empty() {
        return Err(invalid("animation contains no frames"));
    }
    let first = frames.remove(0);
    Ok(Some(Raster {
        size,
        rgba: first.rgba,
        animation: (!frames.is_empty()).then_some(Animation {
            first_delay: first.delay,
            frames,
            plays,
        }),
    }))
}

pub(crate) fn is_playable(bytes: &[u8], format: ImageFormat) -> AppResult<bool> {
    let size = match format {
        ImageFormat::Gif => GifDecoder::new(Cursor::new(bytes)).map(|decoder| dimensions(&decoder)),
        ImageFormat::Png => match PngDecoder::with_limits(Cursor::new(bytes), decode_limits())
            .and_then(|decoder| Ok((decoder.is_apng()?, dimensions(&decoder))))
        {
            Ok((false, _)) => return Ok(false),
            Ok((true, size)) => Ok(size),
            Err(error) => Err(error),
        },
        ImageFormat::WebP => match WebPDecoder::new(Cursor::new(bytes)) {
            Ok(decoder) if !decoder.has_animation() => return Ok(false),
            decoder => decoder.map(|decoder| dimensions(&decoder)),
        },
        _ => return Ok(false),
    };
    let size = size.map_err(|error| invalid(error.to_string()))?;
    Ok(rgba_bytes(size, usize::MAX).is_ok())
}

/// Where an animation is: how often it has played through and the frame it shows.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub struct Position {
    pub play: u32,
    pub index: usize,
}

struct Shot {
    image: ColorImage,
    delay: Duration,
    position: Position,
}

impl Shot {
    fn new(raster: &Raster, delay: Duration, position: Position) -> Self {
        Self {
            image: ColorImage::from_rgba_unmultiplied(raster.size, &raster.rgba),
            delay,
            position,
        }
    }
}

#[derive(Default)]
struct Queue {
    shots: VecDeque<Shot>,
    target: Option<Position>,
    is_ended: bool,
    is_closed: bool,
    waiting: Option<egui::Context>,
}

struct Shared {
    queue: Mutex<Queue>,
    changed: Condvar,
}

impl Shared {
    fn lock(&self) -> MutexGuard<'_, Queue> {
        self.queue.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

enum Turn {
    Show,
    Skip,
    Stop,
}

struct Projector(Arc<Shared>);

impl Projector {
    fn turn(&self, position: &mut Position) -> Turn {
        let queue = self.0.lock();
        if queue.is_closed {
            return Turn::Stop;
        }
        let Some(target) = queue.target else {
            return Turn::Show;
        };
        if position.index >= target.index {
            position.play = position.play.max(target.play);
        }
        if *position < target {
            Turn::Skip
        } else {
            Turn::Show
        }
    }

    fn is_target_missing(&self, frames: usize) -> bool {
        let queue = self.0.lock();
        queue.target.is_some_and(|target| target.index >= frames)
    }

    fn push(&self, shot: Shot, ahead: usize) -> bool {
        let mut queue = self
            .0
            .changed
            .wait_while(self.0.lock(), |queue| {
                !queue.is_closed && queue.shots.len() >= ahead
            })
            .unwrap_or_else(PoisonError::into_inner);
        if queue.is_closed {
            return false;
        }
        queue.shots.push_back(shot);
        if let Some(context) = queue.waiting.take() {
            drop(queue);
            context.request_repaint();
        }
        true
    }

    fn run(
        &self,
        bytes: &[u8],
        format: ImageFormat,
        display: Display,
        resume: Option<Position>,
        opened: &SyncSender<AppResult<Opened>>,
    ) -> AppResult<()> {
        let open = || {
            Film::open(bytes, format, decode_limits())?
                .ok_or_else(|| invalid("animation contains no frames"))
        };
        let film = open()?;
        let (natural, plays) = (film.size, film.plays);
        let texels = display.frame_texels(natural);
        let ahead = frames_ahead(rgba_bytes(texels, usize::MAX)?);
        let sized = |rgba| {
            shrink(
                Raster {
                    size: natural,
                    rgba,
                    animation: None,
                },
                texels,
            )
        };
        let mut film = film.peekable();
        let first = film
            .next()
            .ok_or_else(|| invalid("animation contains no first frame"))??;
        let is_moving = matches!(film.peek(), Some(Ok(_)));
        let raster = sized(first.rgba);
        let mut position = Position {
            play: resume.unwrap_or_default().play,
            index: 0,
        };
        let mut shot = resume
            .filter(|_| matches!(self.turn(&mut position), Turn::Show))
            .map(|_| Shot::new(&raster, first.delay, position));
        let first = Opened {
            natural,
            raster,
            delay: first.delay,
            is_moving,
            ahead,
        };
        if opened.send(Ok(first)).is_err() || !is_moving {
            return Ok(());
        }
        loop {
            if let Some(shot) = shot.take()
                && !self.push(shot, ahead)
            {
                return Ok(());
            }
            position.index += 1;
            let frame = match film.next() {
                Some(Ok(frame)) => frame,
                _ => {
                    if self.is_target_missing(position.index) {
                        return Ok(());
                    }
                    position = Position {
                        play: position.play + 1,
                        index: 0,
                    };
                    if plays.is_some_and(|plays| position.play >= plays) {
                        return Ok(());
                    }
                    film = open()?.peekable();
                    film.next()
                        .ok_or_else(|| invalid("animation contains no first frame"))??
                }
            };
            shot = match self.turn(&mut position) {
                Turn::Show => Some(Shot::new(&sized(frame.rgba), frame.delay, position)),
                Turn::Skip => None,
                Turn::Stop => return Ok(()),
            };
        }
    }
}

impl Drop for Projector {
    fn drop(&mut self) {
        let mut queue = self.0.lock();
        queue.is_ended = true;
        if let Some(context) = queue.waiting.take() {
            drop(queue);
            context.request_repaint();
        }
    }
}

struct Opened {
    natural: [usize; 2],
    raster: Raster,
    delay: Duration,
    is_moving: bool,
    ahead: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Meeting {
    Met,
    Apart,
    Lost,
}

pub(crate) struct Reel {
    shared: Arc<Shared>,
    position: Position,
    delay: Duration,
    ends: Option<Duration>,
    image: Option<ColorImage>,
    bytes: usize,
}

impl std::fmt::Debug for Reel {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("Reel")
            .field("position", &self.position)
            .field("bytes", &self.bytes)
            .finish_non_exhaustive()
    }
}

impl Drop for Reel {
    fn drop(&mut self) {
        let mut queue = self.shared.lock();
        queue.is_closed = true;
        queue.shots.clear();
        self.shared.changed.notify_all();
    }
}

impl Reel {
    pub(crate) fn open(
        bytes: Arc<Vec<u8>>,
        format: ImageFormat,
        display: Display,
        resume: Option<Position>,
    ) -> AppResult<Preview> {
        let shared = Arc::new(Shared {
            queue: Mutex::new(Queue {
                target: resume,
                ..Default::default()
            }),
            changed: Condvar::new(),
        });
        let projector = Projector(shared.clone());
        let encoded = bytes.len();
        let (sender, receiver) = sync_channel(1);
        std::thread::Builder::new()
            .name(THREAD.into())
            .spawn(move || {
                if let Err(error) = projector.run(&bytes, format, display, resume, &sender) {
                    let _ = sender.try_send(Err(error));
                }
            })?;
        let opened = receiver
            .recv()
            .map_err(|_| invalid("animation decoder stopped before its first frame"))??;
        let canvas = rgba_bytes(opened.natural, usize::MAX)?;
        let reel = opened.is_moving.then(|| Self {
            shared,
            position: Position::default(),
            delay: opened.delay,
            ends: None,
            image: None,
            bytes: encoded
                + canvas * DECODER_CANVASES
                + opened.raster.rgba.len() * (opened.ahead + 1),
        });
        let mut preview = Preview::still(opened.natural, false, opened.raster);
        preview.reel = reel;
        Ok(preview)
    }

    pub(crate) fn meet(&mut self, shown: &Self, context: &egui::Context) -> Meeting {
        let mut queue = self.shared.lock();
        queue.target = Some(shown.position);
        while queue
            .shots
            .front()
            .is_some_and(|shot| shot.position < shown.position)
        {
            queue.shots.pop_front();
        }
        self.shared.changed.notify_all();
        let Some(shot) = queue
            .shots
            .pop_front_if(|shot| shot.position == shown.position)
        else {
            if queue.shots.is_empty() {
                if queue.is_ended {
                    return Meeting::Lost;
                }
                queue.waiting = Some(context.clone());
            }
            return Meeting::Apart;
        };
        queue.target = None;
        self.position = shot.position;
        self.delay = shown.delay;
        self.ends = shown.ends;
        self.image = Some(shot.image);
        Meeting::Met
    }

    pub(crate) fn position(&self) -> Position {
        self.position
    }

    pub(crate) fn retained_bytes(&self) -> usize {
        self.bytes
    }

    #[cfg(test)]
    pub(crate) fn is_current(&self, now: Duration) -> bool {
        let queue = self.shared.lock();
        self.ends.is_some_and(|ends| now < ends) || (queue.is_ended && queue.shots.is_empty())
    }

    pub(crate) fn take_image(&mut self) -> Option<ColorImage> {
        self.image.take()
    }

    pub(crate) fn step(&mut self, now: Duration, context: &egui::Context) -> Option<Duration> {
        let mut ends = self.ends.unwrap_or_else(|| now.saturating_add(self.delay));
        let mut queue = self.shared.lock();
        while ends <= now {
            let Some(shot) = queue.shots.pop_front() else {
                if !queue.is_ended {
                    queue.waiting = Some(context.clone());
                }
                break;
            };
            self.shared.changed.notify_all();
            let late = now - ends;
            let starts = if late > RESYNC_LAG { now } else { ends };
            ends = starts.saturating_add(shot.delay);
            self.position = shot.position;
            self.delay = shot.delay;
            self.image = Some(shot.image);
        }
        self.ends = Some(ends);
        let is_last = queue.is_ended && queue.shots.is_empty();
        (now < ends && !is_last).then(|| ends - now)
    }
}

pub(crate) struct Playback {
    pub frames: Vec<Frame>,
    ends: Vec<Duration>,
    plays: Option<u32>,
    started: Option<Duration>,
    pub current: usize,
}

impl Playback {
    pub fn new(first: Vec<u8>, animation: Animation) -> AppResult<Self> {
        if animation.plays == Some(0) || animation.frames.len() >= MAX_FRAMES {
            return Err(invalid("invalid animation playback metadata"));
        }
        let mut frames = vec![Frame {
            rgba: first,
            delay: animation.first_delay,
        }];
        frames.extend(animation.frames);
        let mut total = Duration::ZERO;
        let mut ends = Vec::with_capacity(frames.len());
        for frame in &frames {
            if frame.delay.is_zero() {
                return Err(invalid("animation has a zero playback delay"));
            }
            total = total
                .checked_add(frame.delay)
                .ok_or_else(|| invalid("animation duration overflow"))?;
            ends.push(total);
        }
        Ok(Self {
            frames,
            ends,
            plays: animation.plays,
            started: None,
            current: 0,
        })
    }

    pub fn step(&mut self, now: Duration) -> (usize, Option<Duration>) {
        let started = *self.started.get_or_insert(now);
        let elapsed = now.saturating_sub(started).as_nanos();
        let total = self.ends.last().unwrap().as_nanos();
        if self
            .plays
            .is_some_and(|plays| elapsed / total >= u128::from(plays))
        {
            return (self.frames.len() - 1, None);
        }
        let cycle = elapsed % total;
        let index = self.ends.partition_point(|end| end.as_nanos() <= cycle);
        let delay = self.ends[index].as_nanos() - cycle;
        let remaining = Duration::new(
            (delay / NANOS_PER_SECOND) as u64,
            (delay % NANOS_PER_SECOND) as u32,
        );
        (index, Some(remaining))
    }
}

#[cfg(test)]
#[path = "preview-animation-tests.rs"]
mod tests;
