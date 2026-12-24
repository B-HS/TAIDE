use std::ffi::c_void;
use std::ptr::NonNull;

use objc2::rc::Retained;
use objc2::{ClassType, msg_send};
use objc2_app_kit::NSFont;
use objc2_core_foundation::{CFIndex, CFRange, CFRetained, CFString};
use objc2_core_text::CTFont;

#[link(name = "CoreText", kind = "framework")]
unsafe extern "C-unwind" {
    fn CTFontCreateWithName(
        name: &CFString,
        size: f64,
        matrix: *const c_void,
    ) -> Option<NonNull<CTFont>>;
    fn CTFontCreateForString(
        font: &CTFont,
        text: &CFString,
        range: CFRange,
    ) -> Option<NonNull<CTFont>>;
    fn CTFontCreateForStringWithLanguage(
        font: &CTFont,
        text: &CFString,
        range: CFRange,
        language: Option<&CFString>,
    ) -> Option<NonNull<CTFont>>;
    fn CTFontCopyPostScriptName(font: &CTFont) -> Option<NonNull<CFString>>;
}

/// The system font of `size` and `weight`. AppKit declares the result as never null, but it returns
/// null once in a while when the machine is under load, and the generated bindings panic on it.
pub(crate) fn system_font(size: f64, weight: f64, is_monospace: bool) -> Option<Retained<NSFont>> {
    if is_monospace {
        unsafe { msg_send![NSFont::class(), monospacedSystemFontOfSize: size, weight: weight] }
    } else {
        unsafe { msg_send![NSFont::class(), systemFontOfSize: size, weight: weight] }
    }
}

/// The font called `name`, or `None` when CoreText cannot make one.
pub(crate) fn named_font(name: &str, size: f64) -> Option<CFRetained<CTFont>> {
    let font = unsafe { CTFontCreateWithName(&CFString::from_str(name), size, std::ptr::null()) }?;
    Some(unsafe { CFRetained::from_raw(font) })
}

/// The font that macOS shows `text` with when it starts from `base`, for one language if given.
pub(crate) fn font_for_text(
    base: &CTFont,
    text: &str,
    language: Option<&str>,
) -> Option<CFRetained<CTFont>> {
    let range = CFRange {
        location: 0,
        length: CFIndex::try_from(text.encode_utf16().count()).ok()?,
    };
    let text = CFString::from_str(text);
    let font = match language.map(CFString::from_str) {
        Some(language) => unsafe {
            CTFontCreateForStringWithLanguage(base, &text, range, Some(&language))
        },
        None => unsafe { CTFontCreateForString(base, &text, range) },
    }?;
    Some(unsafe { CFRetained::from_raw(font) })
}

/// The PostScript name of `font`, or `None` when CoreText has none for it.
pub(crate) fn post_script_name(font: &CTFont) -> Option<String> {
    let name = unsafe { CTFontCopyPostScriptName(font) }?;
    Some(unsafe { CFRetained::from_raw(name) }.to_string())
}

#[cfg(test)]
#[path = "nullable-fonts-tests.rs"]
mod tests;
