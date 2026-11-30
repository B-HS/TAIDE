use std::ffi::{CStr, c_char, c_void};
use std::ptr::{NonNull, null_mut};

type ContextRef = *mut c_void;
type StringRef = *mut c_void;
type ValueRef = *mut c_void;

#[link(name = "JavaScriptCore", kind = "framework")]
unsafe extern "C" {
    fn JSGlobalContextCreate(global_object_class: *mut c_void) -> ContextRef;
    fn JSGlobalContextRelease(context: ContextRef);
    fn JSStringCreateWithUTF8CString(text: *const c_char) -> StringRef;
    fn JSStringRelease(text: StringRef);
    fn JSEvaluateScript(
        context: ContextRef,
        script: StringRef,
        this_object: *mut c_void,
        source_url: StringRef,
        starting_line_number: i32,
        exception: *mut ValueRef,
    ) -> ValueRef;
    fn JSValueToStringCopy(
        context: ContextRef,
        value: ValueRef,
        exception: *mut ValueRef,
    ) -> StringRef;
    fn JSStringGetMaximumUTF8CStringSize(text: StringRef) -> usize;
    fn JSStringGetUTF8CString(text: StringRef, buffer: *mut c_char, buffer_size: usize) -> usize;
}

const FIRST_LINE: i32 = 1;

/// One JavaScriptCore global context of the system framework. It is neither `Send` nor `Sync`,
/// so it stays on the thread that created it, and it is released on drop.
pub(crate) struct Context(NonNull<c_void>);

impl Context {
    pub(crate) fn new() -> Option<Self> {
        NonNull::new(unsafe { JSGlobalContextCreate(null_mut()) }).map(Self)
    }

    /// Evaluates `script` as a classic script in the global scope and returns the completion
    /// value converted with `String(..)`, or the thrown exception converted the same way.
    pub(crate) fn evaluate(&self, script: &CStr) -> Result<String, String> {
        let context = self.0.as_ptr();
        let source = unsafe { JSStringCreateWithUTF8CString(script.as_ptr()) };
        if source.is_null() {
            return Err(String::from("JavaScriptCore refused the script text"));
        }
        let mut exception = null_mut();
        let value = unsafe {
            JSEvaluateScript(
                context,
                source,
                null_mut(),
                null_mut(),
                FIRST_LINE,
                &mut exception,
            )
        };
        unsafe { JSStringRelease(source) };
        if value.is_null() {
            return Err(self
                .text(exception)
                .unwrap_or_else(|| String::from("JavaScriptCore threw an unprintable exception")));
        }
        self.text(value)
            .ok_or_else(|| String::from("JavaScriptCore could not print the completion value"))
    }

    fn text(&self, value: ValueRef) -> Option<String> {
        if value.is_null() {
            return None;
        }
        let mut exception = null_mut();
        let copied = unsafe { JSValueToStringCopy(self.0.as_ptr(), value, &mut exception) };
        if copied.is_null() {
            return None;
        }
        let size = unsafe { JSStringGetMaximumUTF8CStringSize(copied) };
        let mut buffer = vec![0u8; size];
        let written =
            unsafe { JSStringGetUTF8CString(copied, buffer.as_mut_ptr().cast(), buffer.len()) };
        unsafe { JSStringRelease(copied) };
        buffer.truncate(written.saturating_sub(1));
        String::from_utf8(buffer).ok()
    }
}

impl Drop for Context {
    fn drop(&mut self) {
        unsafe { JSGlobalContextRelease(self.0.as_ptr()) };
    }
}

#[cfg(test)]
#[path = "javascript-core-tests.rs"]
mod tests;
