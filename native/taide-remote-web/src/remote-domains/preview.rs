use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::rc::Rc;

use egui::{ColorImage, Context, TextureHandle, TextureOptions, Ui};
use serde_json::{Value, json};
use taide_model::error::AppError;
use taide_model::locale::ResolvedLocale;
use taide_native_ui::intents::preview::Intent;
use taide_native_ui::presentation;
use taide_native_ui::snapshot::ShellSnapshot;

use crate::ResponsePayload;
use crate::remote_surfaces::{RemoteActions, Strings};

pub const MAX_RGBA_BYTES: usize = 64 * 1024 * 1024;
pub const MAX_TEXTURE_BYTES: usize = 128 * 1024 * 1024;
const CHANNELS: usize = 4;
const PADDING: f32 = 16.0;
const IMAGE_SCROLL: &str = "remote-image-scroll";
const DEFAULT_MIME: &str = "application/octet-stream";
const IMAGE_EXTENSIONS: [&str; 8] = ["png", "jpg", "jpeg", "gif", "webp", "bmp", "svg", "avif"];
const IMAGE_MIME_TYPES: [(&str, &str); 8] = [
    ("png", "image/png"),
    ("jpg", "image/jpeg"),
    ("jpeg", "image/jpeg"),
    ("gif", "image/gif"),
    ("webp", "image/webp"),
    ("bmp", "image/bmp"),
    ("svg", "image/svg+xml"),
    ("avif", "image/avif"),
];

#[derive(Debug)]
pub enum Failure {
    Read(AppError),
    Decode(String),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Decoded {
    pub size: [usize; 2],
    pub rgba: Vec<u8>,
}

enum Entry {
    Loading,
    Ready {
        texture: TextureHandle,
        bytes: usize,
    },
    Failed(Failure),
}

pub(crate) struct Pending {
    path: String,
    max_side: usize,
    context: Context,
}

impl Pending {
    pub(crate) fn path(&self) -> &str {
        &self.path
    }
}

pub struct DecodeJob {
    pending: Pending,
    bytes: Vec<u8>,
}

pub(crate) struct Reply {
    pub(crate) path: String,
    pub(crate) result: Result<Decoded, Failure>,
}

#[derive(Default)]
pub struct State {
    entries: HashMap<String, Entry>,
    pending: HashMap<u32, Pending>,
    replies: Rc<RefCell<Vec<Reply>>>,
    editor: HashSet<String>,
}

pub(crate) fn file_name(path: &str) -> &str {
    path.rsplit('/').next().unwrap_or(path)
}

fn extension(path: &str) -> Option<&str> {
    let name = file_name(path);
    let (stem, extension) = name.rsplit_once('.')?;
    (!stem.is_empty() && !extension.is_empty()).then_some(extension)
}

pub(crate) fn mime_type(path: &str) -> Option<&'static str> {
    let extension = extension(path)?.to_ascii_lowercase();
    IMAGE_EXTENSIONS
        .iter()
        .position(|candidate| *candidate == extension)
        .map(|index| IMAGE_MIME_TYPES[index].1)
}

pub(crate) fn can_preview(path: &str) -> bool {
    mime_type(path).is_some()
}

pub(crate) fn read_args(path: &str) -> Value {
    json!({ "path": path })
}

fn message(locale: Option<&ResolvedLocale>, key: &str) -> String {
    match locale {
        Some(locale) => presentation::message(locale, key, &[]),
        None => key.into(),
    }
}

fn rgba_bytes(size: [usize; 2], max_side: usize) -> Result<usize, String> {
    if size.contains(&0) {
        return Err("preview dimensions are empty".into());
    }
    if size.iter().any(|side| *side > max_side) {
        return Err("preview dimensions exceed the renderer limit".into());
    }
    size[0]
        .checked_mul(size[1])
        .and_then(|pixels| pixels.checked_mul(CHANNELS))
        .filter(|bytes| *bytes <= MAX_RGBA_BYTES)
        .ok_or_else(|| "decoded preview exceeds the pixel budget".into())
}

impl State {
    pub(crate) fn editor_forced(&self, path: &str) -> bool {
        self.editor.contains(path)
    }

    pub(crate) fn force_editor(&mut self, path: &str, editor: bool) {
        if editor {
            self.editor.insert(path.into());
        } else {
            self.editor.remove(path);
        }
    }

    pub(crate) fn begin(&mut self, path: &str, context: &Context) -> Option<Pending> {
        if !can_preview(path) || self.entries.contains_key(path) {
            return None;
        }
        let max_side = context.input(|input| input.max_texture_side).max(1);
        self.entries.insert(path.into(), Entry::Loading);
        Some(Pending {
            path: path.into(),
            max_side,
            context: context.clone(),
        })
    }

    pub(crate) fn sent(&mut self, pending: Pending, seq: u32) {
        self.pending.insert(seq, pending);
    }

    pub(crate) fn invoke_failed(&mut self, path: &str, error: AppError) {
        self.entries
            .insert(path.into(), Entry::Failed(Failure::Read(error)));
    }

    pub(crate) fn response(
        &mut self,
        seq: u32,
        result: &Result<ResponsePayload, Value>,
    ) -> Option<DecodeJob> {
        let pending = self.pending.remove(&seq)?;
        match result {
            Ok(ResponsePayload::Binary(bytes)) => Some(DecodeJob {
                pending,
                bytes: bytes.clone(),
            }),
            Ok(ResponsePayload::Json(_)) => {
                self.entries.insert(
                    pending.path,
                    Entry::Failed(Failure::Decode(
                        "file_read_raw returned a JSON payload".into(),
                    )),
                );
                None
            }
            Err(value) => {
                let error = serde_json::from_value::<AppError>(value.clone())
                    .unwrap_or_else(|_| AppError::Internal("file_read_raw was rejected".into()));
                self.entries
                    .insert(pending.path, Entry::Failed(Failure::Read(error)));
                None
            }
        }
    }

    pub(crate) fn sink(&self) -> Rc<RefCell<Vec<Reply>>> {
        Rc::clone(&self.replies)
    }

    pub(crate) fn disconnected(&mut self) {
        self.pending.clear();
        self.entries
            .retain(|_, entry| !matches!(entry, Entry::Loading));
    }

    pub(crate) fn drain(&mut self, context: &Context) {
        let replies = std::mem::take(&mut *self.replies.borrow_mut());
        for reply in replies {
            self.accept_decoded(context, &reply.path, reply.result);
        }
    }

    pub(crate) fn accept_decoded(
        &mut self,
        context: &Context,
        path: &str,
        result: Result<Decoded, Failure>,
    ) {
        let decoded = match result {
            Ok(decoded) => decoded,
            Err(error) => {
                self.entries.insert(path.into(), Entry::Failed(error));
                return;
            }
        };
        let max_side = context.input(|input| input.max_texture_side).max(1);
        let bytes = match rgba_bytes(decoded.size, max_side) {
            Ok(bytes) => bytes,
            Err(message) => {
                self.entries
                    .insert(path.into(), Entry::Failed(Failure::Decode(message)));
                return;
            }
        };
        if decoded.rgba.len() != bytes {
            self.entries.insert(
                path.into(),
                Entry::Failed(Failure::Decode(
                    "decoded preview has an invalid pixel length".into(),
                )),
            );
            return;
        }
        if self
            .retained_bytes()
            .checked_add(bytes)
            .is_none_or(|total| total > MAX_TEXTURE_BYTES)
        {
            self.entries.insert(
                path.into(),
                Entry::Failed(Failure::Decode("preview texture cache is full".into())),
            );
            return;
        }
        let texture = context.load_texture(
            format!("remote-preview-{path}"),
            ColorImage::from_rgba_unmultiplied(decoded.size, &decoded.rgba),
            TextureOptions::LINEAR,
        );
        self.entries
            .insert(path.into(), Entry::Ready { texture, bytes });
    }

    fn retained_bytes(&self) -> usize {
        self.entries
            .values()
            .filter_map(|entry| match entry {
                Entry::Ready { bytes, .. } => Some(*bytes),
                _ => None,
            })
            .sum()
    }

    pub(crate) fn texture(&self, path: &str) -> Option<&TextureHandle> {
        match self.entries.get(path) {
            Some(Entry::Ready { texture, .. }) => Some(texture),
            _ => None,
        }
    }

    pub(crate) fn failure(&self, path: &str) -> Option<&Failure> {
        match self.entries.get(path) {
            Some(Entry::Failed(failure)) => Some(failure),
            _ => None,
        }
    }

    pub(crate) fn show(&mut self, ui: &mut Ui, path: &str, locale: Option<&ResolvedLocale>) {
        self.drain(ui.ctx());
        if !can_preview(path) {
            show_status(
                ui,
                &message(locale, "preview.notSupported"),
                file_name(path),
            );
            return;
        }
        match self.entries.get(path) {
            Some(Entry::Ready { texture, .. }) => {
                show_image(ui, texture, file_name(path));
            }
            Some(Entry::Failed(Failure::Decode(_))) => {
                ui.centered_and_justified(|ui| ui.label(file_name(path)));
            }
            Some(Entry::Failed(Failure::Read(_))) => {
                show_status(
                    ui,
                    &message(locale, "preview.notSupported"),
                    file_name(path),
                );
            }
            Some(Entry::Loading) | None => show_loading(ui, locale),
        }
    }
}

fn show_loading(ui: &mut Ui, locale: Option<&ResolvedLocale>) {
    ui.centered_and_justified(|ui| {
        ui.vertical_centered(|ui| {
            ui.add(egui::Spinner::new());
            ui.label(message(locale, "common.loading"));
        });
    });
}

fn show_status(ui: &mut Ui, label: &str, file_name: &str) {
    ui.centered_and_justified(|ui| {
        ui.vertical_centered(|ui| {
            ui.label(label);
            ui.label(egui::RichText::new(file_name).weak());
        });
    });
}

pub(crate) fn show_image(ui: &mut Ui, texture: &TextureHandle, file_name: &str) -> egui::Response {
    let viewport = ui.available_size();
    let natural = texture.size_vec2();
    let room = (viewport - egui::Vec2::splat(PADDING * 2.0)).max(egui::Vec2::ZERO);
    let scale = (room.x / natural.x).min(room.y / natural.y).min(1.0);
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
                        egui::Image::new(texture)
                            .fit_to_exact_size(natural * scale)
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

pub(crate) fn apply_intent(
    _state: &mut State,
    actions: &mut dyn RemoteActions,
    _strings: &Strings,
    _snapshot: &ShellSnapshot,
    _context: &Context,
    intent: Intent,
) {
    match intent {
        Intent::ReopenWith { path, preview } => actions.preview_reopen_with(&path, preview),
    }
}

#[cfg(target_arch = "wasm32")]
pub(crate) fn decode(job: DecodeJob, sink: Rc<RefCell<Vec<Reply>>>) {
    let DecodeJob { pending, bytes } = job;
    if let Err(error) = start_browser_decode(&pending, bytes, Rc::clone(&sink)) {
        sink.borrow_mut().push(Reply {
            path: pending.path,
            result: Err(Failure::Decode(error)),
        });
        pending.context.request_repaint();
    }
}

#[cfg(target_arch = "wasm32")]
fn start_browser_decode(
    pending: &Pending,
    bytes: Vec<u8>,
    sink: Rc<RefCell<Vec<Reply>>>,
) -> Result<(), String> {
    use wasm_bindgen::JsCast;

    let parts = js_sys::Array::new();
    parts.push(&js_sys::Uint8Array::from(bytes.as_slice()));
    let mut options = web_sys::BlobPropertyBag::new();
    options.type_(mime_type(&pending.path).unwrap_or(DEFAULT_MIME));
    let blob = web_sys::Blob::new_with_u8_array_sequence_and_options(parts.as_ref(), &options)
        .map_err(|_| "preview blob could not be created".to_string())?;
    let url = web_sys::Url::create_object_url_with_blob(&blob)
        .map_err(|_| "preview object url could not be created".to_string())?;
    let image = web_sys::HtmlImageElement::new()
        .map_err(|_| "preview image could not be created".to_string())?;

    let loaded_sink = Rc::clone(&sink);
    let loaded_path = pending.path.clone();
    let loaded_url = url.clone();
    let loaded_context = pending.context.clone();
    let loaded_image = image.clone();
    let max_side = pending.max_side;
    let onload = wasm_bindgen::closure::Closure::once_into_js(move |_: web_sys::Event| {
        let result = canvas_pixels(&loaded_image, max_side).map_err(Failure::Decode);
        let _ = web_sys::Url::revoke_object_url(&loaded_url);
        loaded_sink.borrow_mut().push(Reply {
            path: loaded_path,
            result,
        });
        loaded_context.request_repaint();
    })
    .dyn_into::<js_sys::Function>()
    .map_err(|_| "preview load handler has an invalid type".to_string())?;
    image.set_onload(Some(&onload));

    let failed_sink = Rc::clone(&sink);
    let failed_path = pending.path.clone();
    let failed_url = url.clone();
    let failed_context = pending.context.clone();
    let onerror = wasm_bindgen::closure::Closure::once_into_js(move |_: web_sys::Event| {
        let _ = web_sys::Url::revoke_object_url(&failed_url);
        failed_sink.borrow_mut().push(Reply {
            path: failed_path,
            result: Err(Failure::Decode("preview image could not be decoded".into())),
        });
        failed_context.request_repaint();
    })
    .dyn_into::<js_sys::Function>()
    .map_err(|_| "preview error handler has an invalid type".to_string())?;
    image.set_onerror(Some(&onerror));

    image.set_src(&url);
    Ok(())
}

#[cfg(target_arch = "wasm32")]
fn canvas_pixels(image: &web_sys::HtmlImageElement, max_side: usize) -> Result<Decoded, String> {
    use wasm_bindgen::JsCast;

    let width = image.natural_width();
    let height = image.natural_height();
    let size = [width as usize, height as usize];
    rgba_bytes(size, max_side)?;
    let document = web_sys::window()
        .and_then(|window| window.document())
        .ok_or_else(|| "preview document is unavailable".to_string())?;
    let canvas = document
        .create_element("canvas")
        .map_err(|_| "preview canvas could not be created".to_string())?
        .dyn_into::<web_sys::HtmlCanvasElement>()
        .map_err(|_| "preview canvas has an invalid type".to_string())?;
    canvas.set_width(width);
    canvas.set_height(height);
    let context = canvas
        .get_context("2d")
        .map_err(|_| "preview canvas context could not be created".to_string())?
        .ok_or_else(|| "preview canvas context is unavailable".to_string())?
        .dyn_into::<web_sys::CanvasRenderingContext2d>()
        .map_err(|_| "preview canvas context has an invalid type".to_string())?;
    context
        .draw_image_with_html_image_element(image, 0.0, 0.0)
        .map_err(|_| "preview image could not be drawn".to_string())?;
    let data = context
        .get_image_data(0.0, 0.0, f64::from(width), f64::from(height))
        .map_err(|_| "preview pixels could not be read".to_string())?;
    let rgba = data.data().0;
    if rgba.len() != size[0] * size[1] * CHANNELS {
        return Err("preview pixels have an invalid length".into());
    }
    Ok(Decoded { size, rgba })
}
