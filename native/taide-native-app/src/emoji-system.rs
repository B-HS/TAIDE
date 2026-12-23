use std::ffi::c_void;
use std::ptr::NonNull;

use objc2_core_foundation::{CFDictionary, CFIndex, CFRange, CFRetained, CFString, CFType};
use objc2_core_graphics::CGContext;
use objc2_core_text::CTFont;

use crate::preview::Raster;

const FONT_NAME: &str = "Apple Color Emoji";
const FONT_ID: &str = "AppleColorEmoji";
const TEXT_FONT_NAME: &str = "Helvetica";
const TEXT_FONT_SIZE: f64 = 12.0;
const PADDING: f64 = 1.0;
const MAX_SIDE: usize = 2048;

#[link(name = "CoreText", kind = "framework")]
unsafe extern "C-unwind" {
    static kCTFontAttributeName: &'static CFString;

    fn CTLineCreateWithAttributedString(string: NonNull<CFType>) -> Option<NonNull<CFType>>;
    fn CTLineDraw(line: NonNull<CFType>, context: &CGContext);
    fn CTLineGetTypographicBounds(
        line: NonNull<CFType>,
        ascent: *mut f64,
        descent: *mut f64,
        leading: *mut f64,
    ) -> f64;
}

#[link(name = "CoreFoundation", kind = "framework")]
unsafe extern "C-unwind" {
    fn CFAttributedStringCreate(
        allocator: *const c_void,
        string: &CFString,
        attributes: &CFDictionary,
    ) -> Option<NonNull<CFType>>;
}

/// The pixels of one emoji, with the start of its baseline measured from the top left and the
/// width a text line gives it.
pub(crate) struct Bitmap {
    pub raster: Raster,
    pub origin: [f64; 2],
    pub advance: f64,
}

struct Line(CFRetained<CFType>);

impl Line {
    fn new(text: &str, size: f64) -> Option<Self> {
        let font =
            unsafe { CTFont::with_name(&CFString::from_str(FONT_NAME), size, std::ptr::null()) };
        let attributes = CFDictionary::<CFString, CFType>::from_slices(
            &[unsafe { kCTFontAttributeName }],
            &[font.as_ref()],
        );
        let string = unsafe {
            CFRetained::from_raw(CFAttributedStringCreate(
                std::ptr::null(),
                &CFString::from_str(text),
                attributes.as_opaque(),
            )?)
        };
        let line = unsafe { CTLineCreateWithAttributedString(CFRetained::as_ptr(&string))? };
        Some(Self(unsafe { CFRetained::from_raw(line) }))
    }

    fn bounds(&self) -> [f64; 3] {
        let (mut ascent, mut descent) = (0.0, 0.0);
        let advance = unsafe {
            CTLineGetTypographicBounds(
                CFRetained::as_ptr(&self.0),
                &raw mut ascent,
                &raw mut descent,
                std::ptr::null_mut(),
            )
        };
        [advance, ascent, descent]
    }
}

/// Whether macOS shows `text` with its color emoji font when no other font of a page has it, which
/// also follows the emoji and text variation selectors.
pub(crate) fn is_emoji(text: &str) -> bool {
    let Ok(length) = CFIndex::try_from(text.encode_utf16().count()) else {
        return false;
    };
    let base = unsafe {
        CTFont::with_name(
            &CFString::from_str(TEXT_FONT_NAME),
            TEXT_FONT_SIZE,
            std::ptr::null(),
        )
    };
    let range = CFRange {
        location: 0,
        length,
    };
    let font = unsafe { base.for_string(&CFString::from_str(text), range) };
    unsafe { font.post_script_name() }
        .to_string()
        .contains(FONT_ID)
}

/// Draws `text` with the color emoji font of `size` on pixels that are `scale` times as dense. The
/// two are separate because the font is wider relative to its size below 24 points.
pub(crate) fn draw(text: &str, size: f64, scale: f64) -> Option<Bitmap> {
    let line = Line::new(text, size)?;
    let [advance, ascent, descent] = line.bounds().map(|length| length * scale);
    let above = ascent.ceil() + PADDING;
    let below = descent.ceil() + PADDING;
    let pixels = [
        (advance.ceil() + PADDING + PADDING) as usize,
        (above + below) as usize,
    ];
    let raster = crate::preview_macos::render(pixels, MAX_SIDE, |context| {
        CGContext::translate_ctm(Some(context), PADDING, below);
        CGContext::scale_ctm(Some(context), scale, scale);
        CGContext::set_text_position(Some(context), 0.0, 0.0);
        unsafe { CTLineDraw(CFRetained::as_ptr(&line.0), context) };
    })
    .ok()?;
    Some(Bitmap {
        raster,
        origin: [PADDING, above],
        advance,
    })
}
