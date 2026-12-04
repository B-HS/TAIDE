use std::panic::AssertUnwindSafe;

use js_sys::{Function, Promise, Reflect};
use wasm_bindgen::closure::Closure;
use wasm_bindgen::{JsCast, JsValue};

use crate::remote_surfaces::ClipboardCapability;

const CLIPBOARD_OBJECT: &str = "clipboard";
const WRITE_TEXT: &str = "writeText";
const READ_TEXT: &str = "readText";

pub fn open_external_url(url: &str) -> Result<(), ()> {
    if !is_http_url(url) {
        return Err(());
    }
    let window = web_sys::window().ok_or(())?;
    let opened = window.open().map_err(|_| ())?.ok_or(())?;
    let _ = Reflect::set(
        opened.as_ref(),
        &JsValue::from_str("opener"),
        &JsValue::NULL,
    );
    opened.location().set_href(url).map_err(|_| ())
}

pub fn clipboard_capability() -> ClipboardCapability {
    let Some(window) = web_sys::window() else {
        return ClipboardCapability::default();
    };
    let navigator = window.navigator();
    ClipboardCapability {
        can_copy: has_method(navigator.as_ref(), CLIPBOARD_OBJECT, WRITE_TEXT),
        can_paste: has_method(navigator.as_ref(), CLIPBOARD_OBJECT, READ_TEXT),
    }
}

pub fn copy_text(text: &str, failed: impl Fn() + 'static) -> Result<(), ()> {
    let window = web_sys::window().ok_or(())?;
    let navigator = window.navigator();
    let clipboard =
        Reflect::get(navigator.as_ref(), &JsValue::from_str(CLIPBOARD_OBJECT)).map_err(|_| ())?;
    if clipboard.is_null() || clipboard.is_undefined() {
        return Err(());
    }
    let clipboard = clipboard.dyn_into::<web_sys::Clipboard>().map_err(|_| ())?;
    let write = Reflect::get(clipboard.as_ref(), &JsValue::from_str(WRITE_TEXT)).map_err(|_| ())?;
    let write = write.dyn_into::<Function>().map_err(|_| ())?;
    let promise = write
        .call1(clipboard.as_ref(), &JsValue::from_str(text))
        .map_err(|_| ())?;
    let promise = promise.dyn_into::<Promise>().map_err(|_| ())?;
    let catch = Reflect::get(promise.as_ref(), &JsValue::from_str("catch")).map_err(|_| ())?;
    let catch = catch.dyn_into::<Function>().map_err(|_| ())?;
    let failed = AssertUnwindSafe(failed);
    let handler = Closure::once_into_js(move |_: JsValue| (failed.0)());
    let _ = catch.call1(promise.as_ref(), &handler);
    Ok(())
}

fn has_method(target: &JsValue, object: &str, method: &str) -> bool {
    let Ok(object) = Reflect::get(target, &JsValue::from_str(object)) else {
        return false;
    };
    let Ok(method) = Reflect::get(&object, &JsValue::from_str(method)) else {
        return false;
    };
    method.is_function()
}

fn is_http_url(url: &str) -> bool {
    let lower = url.trim_start().to_ascii_lowercase();
    lower.starts_with("http://") || lower.starts_with("https://")
}
