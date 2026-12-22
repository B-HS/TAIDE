use image::ImageFormat;
use image::metadata::Orientation;
use objc2_core_foundation::{
    CFBoolean, CFData, CFDictionary, CFNumber, CFRetained, CFString, CFType, CGPoint, CGRect,
    CGSize,
};
use objc2_core_graphics::{
    CGBitmapContextCreate, CGColorSpace, CGContext, CGDataProvider, CGImage, CGImageAlphaInfo,
    CGImageByteOrderInfo, kCGColorSpaceSRGB,
};
use objc2_image_io::{
    CGImageSource, CGImageSourceStatus, kCGImagePropertyOrientation, kCGImagePropertyPixelHeight,
    kCGImagePropertyPixelWidth, kCGImageSourceCreateThumbnailFromImageAlways,
    kCGImageSourceCreateThumbnailWithTransform, kCGImageSourceShouldAllowFloat,
    kCGImageSourceShouldCache, kCGImageSourceThumbnailMaxPixelSize,
};
use taide_model::error::AppResult;

use crate::preview::{
    CHANNELS, Display, MAX_DECODE_BYTES, Preview, Raster, invalid, long_side, rgba_bytes, turned,
};

const MAX_STREAMED_BYTES: usize = 1024 * 1024 * 1024;
const PNG_INTERLACE_OFFSET: usize = 28;
const PNG_NOT_INTERLACED: u8 = 0;
const ALPHA_CHANNEL: usize = 3;
const BITS_PER_COMPONENT: usize = 8;
const MAX_COMPONENT: u16 = u8::MAX as u16;

fn dimension(properties: &CFDictionary, key: &CFString) -> AppResult<usize> {
    let properties = unsafe { properties.cast_unchecked::<CFString, CFType>() };
    properties
        .get(key)
        .and_then(|value| value.downcast_ref::<CFNumber>().and_then(CFNumber::as_i64))
        .and_then(|value| usize::try_from(value).ok())
        .filter(|value| *value > 0)
        .ok_or_else(|| invalid("ImageIO returned an invalid image dimension"))
}

fn rasterize(image: &CGImage, max_side: usize) -> AppResult<Raster> {
    let size = [CGImage::width(Some(image)), CGImage::height(Some(image))];
    rgba_bytes(size, max_side)?;
    let provider = CGImage::data_provider(Some(image))
        .ok_or_else(|| invalid("ImageIO could not materialize decoded pixels"))?;
    let decoded = CGDataProvider::data(Some(&provider))
        .ok_or_else(|| invalid("ImageIO could not materialize decoded pixels"))?;
    let minimum = CGImage::bytes_per_row(Some(image))
        .checked_mul(size[1])
        .filter(|bytes| *bytes > 0)
        .ok_or_else(|| invalid("ImageIO returned an invalid decoded pixel stride"))?;
    if decoded.len() < minimum {
        return Err(invalid("ImageIO returned incomplete decoded pixels"));
    }
    drop(decoded);
    render(size, max_side, |context| {
        CGContext::draw_image(
            Some(context),
            CGRect {
                origin: CGPoint { x: 0.0, y: 0.0 },
                size: CGSize {
                    width: size[0] as f64,
                    height: size[1] as f64,
                },
            },
            Some(image),
        );
    })
}

pub(crate) fn render(
    size: [usize; 2],
    max_side: usize,
    draw: impl FnOnce(&CGContext),
) -> AppResult<Raster> {
    let count = rgba_bytes(size, max_side)?;
    let color_space = CGColorSpace::with_name(Some(unsafe { kCGColorSpaceSRGB }))
        .ok_or_else(|| invalid("ImageIO could not create its sRGB output color space"))?;
    let mut rgba = vec![0; count];
    let context = unsafe {
        CGBitmapContextCreate(
            rgba.as_mut_ptr().cast(),
            size[0],
            size[1],
            BITS_PER_COMPONENT,
            size[0] * CHANNELS,
            Some(&color_space),
            CGImageByteOrderInfo::Order32Big.0 | CGImageAlphaInfo::PremultipliedLast.0,
        )
    }
    .ok_or_else(|| invalid("ImageIO could not allocate its output bitmap context"))?;
    draw(&context);
    drop(context);
    for pixel in rgba.as_chunks_mut::<CHANNELS>().0 {
        let alpha = u16::from(pixel[ALPHA_CHANNEL]);
        if alpha == 0 {
            pixel.fill(0);
            continue;
        }
        for channel in &mut pixel[..ALPHA_CHANNEL] {
            *channel = ((u16::from(*channel) * MAX_COMPONENT + alpha / 2) / alpha)
                .min(MAX_COMPONENT) as u8;
        }
    }
    Ok(Raster {
        size,
        rgba,
        animation: None,
    })
}

struct Source {
    image: CFRetained<CGImageSource>,
    index: usize,
    count: usize,
    size: [usize; 2],
    orientation: Orientation,
}

impl Source {
    fn is_streamed(&self, bytes: &[u8]) -> bool {
        let is_row_ordered = match image::guess_format(bytes) {
            Ok(ImageFormat::Jpeg) => true,
            Ok(ImageFormat::Png) => bytes.get(PNG_INTERLACE_OFFSET) == Some(&PNG_NOT_INTERLACED),
            _ => false,
        };
        self.count == 1 && is_row_ordered
    }
}

fn open(bytes: &[u8]) -> AppResult<Source> {
    let data = CFData::from_bytes(bytes);
    let disabled = CFBoolean::new(false);
    let source_options = CFDictionary::<CFString, CFType>::from_slices(
        &[unsafe { kCGImageSourceShouldCache }],
        &[disabled.as_ref()],
    );
    let image = unsafe { CGImageSource::with_data(&data, Some(source_options.as_opaque())) }
        .ok_or_else(|| invalid("ImageIO could not read this image format"))?;
    if unsafe { image.status() } != CGImageSourceStatus::StatusComplete {
        return Err(invalid("ImageIO rejected an incomplete image"));
    }
    let index = unsafe { image.primary_image_index() };
    let properties = unsafe { image.properties_at_index(index, Some(source_options.as_opaque())) }
        .ok_or_else(|| invalid("ImageIO could not read image dimensions"))?;
    Ok(Source {
        index,
        count: unsafe { image.count() },
        size: [
            dimension(&properties, unsafe { kCGImagePropertyPixelWidth })?,
            dimension(&properties, unsafe { kCGImagePropertyPixelHeight })?,
        ],
        orientation: dimension(&properties, unsafe { kCGImagePropertyOrientation })
            .ok()
            .and_then(|value| u8::try_from(value).ok())
            .and_then(Orientation::from_exif)
            .unwrap_or(Orientation::NoTransforms),
        image,
    })
}

fn read(source: &Source, side: usize, max_side: usize) -> AppResult<Raster> {
    let max_size = CFNumber::new_isize(
        isize::try_from(side).map_err(|_| invalid("ImageIO image dimension overflow"))?,
    );
    let enabled = CFBoolean::new(true);
    let disabled = CFBoolean::new(false);
    let options = CFDictionary::<CFString, CFType>::from_slices(
        &[
            unsafe { kCGImageSourceCreateThumbnailFromImageAlways },
            unsafe { kCGImageSourceCreateThumbnailWithTransform },
            unsafe { kCGImageSourceThumbnailMaxPixelSize },
            unsafe { kCGImageSourceShouldCache },
            unsafe { kCGImageSourceShouldAllowFloat },
        ],
        &[
            enabled.as_ref(),
            enabled.as_ref(),
            max_size.as_ref(),
            disabled.as_ref(),
            disabled.as_ref(),
        ],
    );
    let image = unsafe {
        source
            .image
            .thumbnail_at_index(source.index, Some(options.as_opaque()))
    }
    .ok_or_else(|| invalid("ImageIO could not decode the image"))?;
    rasterize(&image, max_side)
}

pub(crate) fn decode(bytes: &[u8], max_side: usize) -> AppResult<Raster> {
    let source = open(bytes)?;
    if source.count != 1 {
        return Err(invalid(
            "ImageIO animated or multi-image preview is not connected yet",
        ));
    }
    rgba_bytes(source.size, max_side)?;
    read(&source, long_side(source.size), max_side)
}

pub(crate) fn prepare(bytes: &[u8], display: Display) -> AppResult<Preview> {
    let source = open(bytes)?;
    let decoded = source.size[0]
        .checked_mul(source.size[1])
        .and_then(|pixels| pixels.checked_mul(CHANNELS));
    let budget = if source.is_streamed(bytes) {
        MAX_STREAMED_BYTES
    } else {
        MAX_DECODE_BYTES
    };
    if decoded.is_none_or(|decoded| decoded > budget) {
        return Err(invalid("preview decoding exceeds the memory budget"));
    }
    let natural = turned(source.size, source.orientation);
    let texels = display.texels(natural, false);
    let raster = read(&source, long_side(texels), display.max_side)?;
    Ok(Preview::still(natural, false, raster))
}
