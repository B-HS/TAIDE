use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::rc::Rc;

use egui::{Color32, ColorImage, Context, TextureHandle, TextureOptions, Ui};
use serde_json::{Value, json};
use taide_model::error::AppError;
use taide_model::locale::ResolvedLocale;
use taide_native_ui::intents::preview::Intent;
use taide_native_ui::presentation;
use taide_native_ui::preview_presentation::Outline;
use taide_native_ui::preview_spreadsheet::Workbook;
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
const VIDEO_EXTENSIONS: [&str; 4] = ["mp4", "webm", "mov", "m4v"];
const AUDIO_EXTENSIONS: [&str; 5] = ["mp3", "wav", "flac", "m4a", "ogg"];
const HTML_EXTENSIONS: [&str; 2] = ["html", "htm"];
const PDF_EXTENSION: &str = "pdf";
const SPREADSHEET_EXTENSIONS: [&str; 3] = ["xlsx", "xls", "csv"];
const PRESENTATION_EXTENSIONS: [&str; 2] = ["pptx", "odp"];
const FILE_ROUTE: &str = "/__taide/file";
const HTML_PREVIEW_POLICY: &str =
    "script-src 'none'; object-src 'none'; frame-src 'none'; form-action 'none'";
const HTML_PREVIEW_DOCTYPE: &str = "<!doctype html>";
const HTML_DOCTYPE_PREFIX: &str = "<!doctype";
const HEX_DIGITS: [u8; 16] = *b"0123456789ABCDEF";
const MEDIA_PADDING: f32 = 16.0;
const AUDIO_MAX_WIDTH: f32 = 448.0;
const AUDIO_ICON_SIZE: f32 = 40.0;
const GRID_VISIBLE_ROWS: usize = 100;
const GRID_VISIBLE_COLUMNS: usize = 30;
const VISIBLE_SLIDES: usize = 200;
const SLIDE_PLACEHOLDER_HEIGHT: f32 = 120.0;
const AUDIO_ICON: &str = "<path d='M9 18V5l12-2v13'></path><circle cx='6' cy='18' r='3'></circle><circle cx='18' cy='16' r='3'></circle>";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum PreviewKind {
    Image,
    Video,
    Audio,
    Html,
    Pdf,
    Spreadsheet,
    Presentation,
}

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
    Document(String),
    Sheet(Workbook),
    Presentation(Outline),
    Failed(Failure),
}

pub(crate) struct Pending {
    path: String,
    kind: PreviewKind,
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
    seen: HashMap<String, u64>,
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

pub(crate) fn preview_kind(path: &str) -> Option<PreviewKind> {
    let extension = extension(path)?.to_ascii_lowercase();
    if IMAGE_EXTENSIONS.contains(&extension.as_str()) {
        return Some(PreviewKind::Image);
    }
    if VIDEO_EXTENSIONS.contains(&extension.as_str()) {
        return Some(PreviewKind::Video);
    }
    if AUDIO_EXTENSIONS.contains(&extension.as_str()) {
        return Some(PreviewKind::Audio);
    }
    if HTML_EXTENSIONS.contains(&extension.as_str()) {
        return Some(PreviewKind::Html);
    }
    if extension == PDF_EXTENSION {
        return Some(PreviewKind::Pdf);
    }
    if SPREADSHEET_EXTENSIONS.contains(&extension.as_str()) {
        return Some(PreviewKind::Spreadsheet);
    }
    if PRESENTATION_EXTENSIONS.contains(&extension.as_str()) {
        return Some(PreviewKind::Presentation);
    }
    None
}

pub(crate) fn can_preview(path: &str) -> bool {
    preview_kind(path).is_some()
}

pub(crate) fn encode_uri_component(value: &str) -> String {
    let mut encoded = String::with_capacity(value.len());
    for byte in value.bytes() {
        if byte.is_ascii_alphanumeric()
            || matches!(
                byte,
                b'-' | b'_' | b'.' | b'!' | b'~' | b'*' | b'\'' | b'(' | b')'
            )
        {
            encoded.push(char::from(byte));
            continue;
        }
        encoded.push('%');
        encoded.push(char::from(HEX_DIGITS[usize::from(byte >> 4)]));
        encoded.push(char::from(HEX_DIGITS[usize::from(byte & 0x0f)]));
    }
    encoded
}

pub(crate) fn file_url(path: &str) -> String {
    format!("{FILE_ROUTE}?path={}", encode_uri_component(path))
}

pub(crate) fn hierarchical_file_url(path: &str) -> String {
    let segments = path
        .split('/')
        .map(encode_uri_component)
        .collect::<Vec<_>>()
        .join("/");
    format!("{FILE_ROUTE}/{segments}")
}

fn escape_attribute(value: &str) -> String {
    let mut escaped = String::with_capacity(value.len());
    for character in value.chars() {
        match character {
            '&' => escaped.push_str("&amp;"),
            '"' => escaped.push_str("&quot;"),
            '<' => escaped.push_str("&lt;"),
            '>' => escaped.push_str("&gt;"),
            _ => escaped.push(character),
        }
    }
    escaped
}

fn without_doctype(source: &str) -> String {
    let trimmed = source.trim_start();
    let offset = source.len() - trimmed.len();
    if !trimmed
        .as_bytes()
        .get(..HTML_DOCTYPE_PREFIX.len())
        .is_some_and(|prefix| prefix.eq_ignore_ascii_case(HTML_DOCTYPE_PREFIX.as_bytes()))
    {
        return source.into();
    }
    let Some(end) = trimmed.find('>') else {
        return source.into();
    };
    format!("{}{}", &source[..offset], &trimmed[end + 1..])
}

fn take_base_elements(source: &str) -> (String, Option<String>) {
    let lower = source.to_ascii_lowercase();
    let mut stripped = String::with_capacity(source.len());
    let mut base = None;
    let mut index = 0;
    while let Some(found) = lower[index..].find("<base") {
        let start = index + found;
        let after = start + "<base".len();
        let boundary = lower[after..].chars().next().is_none_or(|character| {
            character.is_ascii_whitespace() || matches!(character, '>' | '/')
        });
        if !boundary {
            stripped.push_str(&source[index..after]);
            index = after;
            continue;
        }
        stripped.push_str(&source[index..start]);
        let Some(end) = lower[after..].find('>') else {
            stripped.push_str(&source[start..]);
            return (stripped, base);
        };
        let tag_end = after + end + 1;
        if base.is_none() {
            base = attribute_value(&source[start..tag_end], "href");
        }
        index = tag_end;
    }
    stripped.push_str(&source[index..]);
    (stripped, base)
}

fn attribute_value(tag: &str, name: &str) -> Option<String> {
    let lower = tag.to_ascii_lowercase();
    let mut search = 0;
    while let Some(found) = lower[search..].find(name) {
        let start = search + found;
        let before = lower[..start].chars().last();
        let after = start + name.len();
        if before.is_some_and(|character| character.is_ascii_whitespace())
            && let Some(value) = &tag[after..].trim_start().strip_prefix('=')
        {
            let value = value.trim_start();
            if let Some(quote) = value
                .chars()
                .next()
                .filter(|character| matches!(character, '"' | '\''))
            {
                let value = &value[1..];
                if let Some(end) = value.find(quote) {
                    return Some(value[..end].into());
                }
            } else {
                let end = value
                    .find(|character: char| character.is_ascii_whitespace() || character == '>')
                    .unwrap_or(value.len());
                return Some(value[..end].into());
            }
        }
        search = after;
    }
    None
}

fn split_suffix(value: &str) -> (&str, &str) {
    let end = value.find(['?', '#']).unwrap_or(value.len());
    value.split_at(end)
}

fn normalize_path(path: &str) -> String {
    let leading = path.starts_with('/');
    let trailing = path.ends_with('/') || path.ends_with("/.") || path.ends_with("/..");
    let rest = path.trim_start_matches('/');
    let mut segments: Vec<&str> = Vec::new();
    for segment in rest.split('/') {
        match segment {
            "." => {}
            ".." => {
                if !segments.is_empty() {
                    segments.pop();
                }
            }
            _ => segments.push(segment),
        }
    }
    let mut normalized = String::new();
    if leading {
        normalized.push('/');
    }
    normalized.push_str(&segments.join("/"));
    if trailing && !normalized.ends_with('/') {
        normalized.push('/');
    }
    normalized
}

fn split_origin(url: &str) -> (&str, &str) {
    if let Some(scheme) = url.find("://") {
        let rest = &url[scheme + 3..];
        if let Some(path) = rest.find('/') {
            return url.split_at(scheme + 3 + path);
        }
        return (url, "/");
    }
    ("", url)
}

pub(crate) fn join_url(reference: &str, base: &str) -> String {
    if reference.is_empty() {
        return base.into();
    }
    if reference.starts_with('#') {
        let (base_without_fragment, _) = base.split_once('#').unwrap_or((base, ""));
        return format!("{base_without_fragment}{reference}");
    }
    if reference.starts_with('?') {
        let (base_without_suffix, _) = split_suffix(base);
        return format!("{base_without_suffix}{reference}");
    }
    let scheme_end = reference.find(':').filter(|end| {
        *end > 0
            && reference[..*end]
                .chars()
                .next()
                .is_some_and(|character| character.is_ascii_alphabetic())
            && reference[..*end].chars().all(|character| {
                character.is_ascii_alphanumeric() || matches!(character, '+' | '-' | '.')
            })
    });
    if scheme_end.is_some() {
        return reference.into();
    }
    let (origin, base_path) = split_origin(base);
    if reference.starts_with("//") {
        if let Some(scheme) = origin.find("://") {
            return format!("{}:{reference}", &origin[..scheme]);
        }
        return reference.into();
    }
    let (base_path, _) = split_suffix(base_path);
    let (reference_path, suffix) = split_suffix(reference);
    let merged = if reference_path.starts_with('/') {
        normalize_path(reference_path)
    } else {
        let directory = base_path
            .rsplit_once('/')
            .map_or("", |(directory, _)| directory);
        normalize_path(&format!("{directory}/{reference_path}"))
    };
    format!("{origin}{merged}{suffix}")
}

fn resolve_url(reference: &str, base: &str) -> String {
    #[cfg(target_arch = "wasm32")]
    if let Ok(url) = web_sys::Url::new_with_base(reference, base) {
        return url.href();
    }
    join_url(reference, base)
}

fn opening_tag_end(lower: &str, tag: &str) -> Option<usize> {
    let mut search = 0;
    while let Some(found) = lower[search..].find(tag) {
        let start = search + found;
        let after = start + tag.len();
        let boundary = lower[after..]
            .chars()
            .next()
            .is_none_or(|character| character.is_ascii_whitespace() || character == '>');
        if boundary && let Some(end) = lower[after..].find('>') {
            return Some(after + end + 1);
        }
        search = after;
    }
    None
}

fn insert_into_head(source: &str, head_content: &str) -> String {
    let lower = source.to_ascii_lowercase();
    if let Some(end) = opening_tag_end(&lower, "<head") {
        return format!("{}{}{}", &source[..end], head_content, &source[end..]);
    }
    if let Some(end) = opening_tag_end(&lower, "<html") {
        return format!(
            "{}<head>{head_content}</head>{}",
            &source[..end],
            &source[end..]
        );
    }
    format!("<head>{head_content}</head>{source}")
}

pub(crate) fn html_preview_document(source: &str, source_url: &str) -> String {
    let source = source.strip_prefix('\u{feff}').unwrap_or(source);
    let (source, existing_base) = take_base_elements(source);
    let source = without_doctype(&source);
    let base_href = match existing_base {
        Some(existing) => resolve_url(&existing, source_url),
        None => source_url.into(),
    };
    let head_content = format!(
        "<meta http-equiv=\"Content-Security-Policy\" content=\"{HTML_PREVIEW_POLICY}\"><base href=\"{}\">",
        escape_attribute(&base_href)
    );
    format!(
        "{HTML_PREVIEW_DOCTYPE}{}",
        insert_into_head(&source, &head_content)
    )
}

#[cfg(target_arch = "wasm32")]
fn preview_source_url(path: &str) -> String {
    let route = hierarchical_file_url(path);
    let Some(window) = web_sys::window() else {
        return route;
    };
    match window.location().origin() {
        Ok(origin) => format!("{origin}{route}"),
        Err(_) => route,
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn preview_source_url(path: &str) -> String {
    hierarchical_file_url(path)
}

#[cfg(any(target_arch = "wasm32", test))]
pub(crate) fn overlay_rect(rect: egui::Rect, zoom: f32) -> [f32; 4] {
    [
        rect.min.x * zoom,
        rect.min.y * zoom,
        rect.width() * zoom,
        rect.height() * zoom,
    ]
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
        self.begin_pass(path, context, context.cumulative_pass_nr())
    }

    pub(crate) fn begin_pass(
        &mut self,
        path: &str,
        context: &Context,
        pass: u64,
    ) -> Option<Pending> {
        let kind = preview_kind(path)?;
        if !matches!(
            kind,
            PreviewKind::Image
                | PreviewKind::Html
                | PreviewKind::Spreadsheet
                | PreviewKind::Presentation
        ) {
            return None;
        }
        let previous = self.seen.insert(path.into(), pass);
        if previous.is_none_or(|previous| pass > previous + 1)
            && matches!(self.entries.get(path), Some(Entry::Failed(_)))
        {
            self.entries.remove(path);
        }
        if self.entries.contains_key(path) {
            return None;
        }
        let max_side = context.input(|input| input.max_texture_side).max(1);
        self.entries.insert(path.into(), Entry::Loading);
        Some(Pending {
            path: path.into(),
            kind,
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
            Ok(ResponsePayload::Binary(bytes)) if pending.kind == PreviewKind::Html => {
                let source = String::from_utf8_lossy(bytes);
                let document = html_preview_document(&source, &preview_source_url(&pending.path));
                self.entries.insert(pending.path, Entry::Document(document));
                None
            }
            Ok(ResponsePayload::Binary(bytes)) if pending.kind == PreviewKind::Spreadsheet => {
                let entry = match taide_native_ui::preview_spreadsheet::decode(bytes) {
                    Ok(workbook) => Entry::Sheet(workbook),
                    Err(error) => Entry::Failed(Failure::Decode(error.to_string())),
                };
                self.entries.insert(pending.path, entry);
                None
            }
            Ok(ResponsePayload::Binary(bytes)) if pending.kind == PreviewKind::Presentation => {
                let entry = match taide_native_ui::preview_presentation::decode(bytes) {
                    Ok(outline) => Entry::Presentation(outline),
                    Err(error) => Entry::Failed(Failure::Decode(error.to_string())),
                };
                self.entries.insert(pending.path, entry);
                None
            }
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

    pub(crate) fn document(&self, path: &str) -> Option<&str> {
        match self.entries.get(path) {
            Some(Entry::Document(document)) => Some(document),
            _ => None,
        }
    }

    pub(crate) fn sheet(&self, path: &str) -> Option<&Workbook> {
        match self.entries.get(path) {
            Some(Entry::Sheet(workbook)) => Some(workbook),
            _ => None,
        }
    }

    pub(crate) fn presentation(&self, path: &str) -> Option<&Outline> {
        match self.entries.get(path) {
            Some(Entry::Presentation(outline)) => Some(outline),
            _ => None,
        }
    }

    pub(crate) fn show(
        &mut self,
        ui: &mut Ui,
        path: &str,
        locale: Option<&ResolvedLocale>,
        key: &str,
        background: Option<Color32>,
    ) {
        self.drain(ui.ctx());
        let Some(kind) = preview_kind(path) else {
            show_status(
                ui,
                &message(locale, "preview.notSupported"),
                file_name(path),
            );
            return;
        };
        let background = background.unwrap_or_else(|| ui.visuals().extreme_bg_color);
        match kind {
            PreviewKind::Image => match self.entries.get(path) {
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
                Some(Entry::Document(_))
                | Some(Entry::Sheet(_))
                | Some(Entry::Presentation(_))
                | Some(Entry::Loading)
                | None => {
                    show_loading(ui, locale);
                }
            },
            PreviewKind::Video => show_media(ui, path, key, kind, None, background),
            PreviewKind::Audio => show_media(ui, path, key, kind, None, background),
            PreviewKind::Pdf => show_media(ui, path, key, kind, None, background),
            PreviewKind::Spreadsheet => match self.entries.get(path) {
                Some(Entry::Sheet(workbook)) => {
                    show_sheet(ui, path, workbook, locale, background);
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
                Some(Entry::Document(_))
                | Some(Entry::Presentation(_))
                | Some(Entry::Ready { .. })
                | Some(Entry::Loading)
                | None => show_loading(ui, locale),
            },
            PreviewKind::Presentation => match self.entries.get(path) {
                Some(Entry::Presentation(outline)) => {
                    show_slides(ui, path, outline, locale, background);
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
                Some(Entry::Document(_))
                | Some(Entry::Sheet(_))
                | Some(Entry::Ready { .. })
                | Some(Entry::Loading)
                | None => show_loading(ui, locale),
            },
            PreviewKind::Html => match self.entries.get(path) {
                Some(Entry::Document(document)) => {
                    show_media(ui, path, key, kind, Some(document), background);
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
                Some(Entry::Ready { .. })
                | Some(Entry::Sheet(_))
                | Some(Entry::Presentation(_))
                | Some(Entry::Loading)
                | None => {
                    show_loading(ui, locale);
                }
            },
        }
    }
}

fn show_media(
    ui: &mut Ui,
    path: &str,
    key: &str,
    kind: PreviewKind,
    document: Option<&str>,
    background: Color32,
) {
    let rect = ui.available_rect_before_wrap().intersect(ui.clip_rect());
    ui.painter().rect_filled(rect, 0.0, background);
    ui.allocate_rect(rect, egui::Sense::hover());
    #[cfg(target_arch = "wasm32")]
    {
        let colors = media_overlay::Colors {
            background,
            foreground: ui.visuals().text_color(),
            muted: ui.visuals().weak_text_color(),
        };
        media_overlay::sync(ui.ctx(), key, path, kind, document, rect, colors);
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = (key, kind, document);
        ui.centered_and_justified(|ui| ui.label(file_name(path)));
    }
}

fn show_sheet(
    ui: &mut Ui,
    path: &str,
    workbook: &Workbook,
    locale: Option<&ResolvedLocale>,
    background: Color32,
) {
    let Some(sheet) = workbook.sheets.first() else {
        show_status(
            ui,
            &message(locale, "preview.notSupported"),
            file_name(path),
        );
        return;
    };
    let rect = ui.available_rect_before_wrap().intersect(ui.clip_rect());
    ui.painter().rect_filled(rect, 0.0, background);
    ui.push_id(("remote-spreadsheet", path), |ui| {
        ui.label(&sheet.name);
        egui::ScrollArea::both()
            .auto_shrink([false, false])
            .show(ui, |ui| {
                egui::Grid::new(("remote-spreadsheet-grid", path))
                    .striped(true)
                    .show(ui, |ui| {
                        for row in sheet.rows.iter().take(GRID_VISIBLE_ROWS) {
                            for cell in row.iter().take(GRID_VISIBLE_COLUMNS) {
                                ui.label(cell.display());
                            }
                            ui.end_row();
                        }
                    });
            });
    });
}

fn show_slides(
    ui: &mut Ui,
    path: &str,
    outline: &Outline,
    locale: Option<&ResolvedLocale>,
    background: Color32,
) {
    if outline.slides.is_empty() {
        show_status(
            ui,
            &message(locale, "preview.notSupported"),
            file_name(path),
        );
        return;
    }
    let rect = ui.available_rect_before_wrap().intersect(ui.clip_rect());
    ui.painter().rect_filled(rect, 0.0, background);
    egui::ScrollArea::vertical()
        .auto_shrink([false, false])
        .show(ui, |ui| {
            for slide in outline.slides.iter().take(VISIBLE_SLIDES) {
                ui.push_id(("remote-slide", path, slide.index), |ui| {
                    ui.label(slide.index.to_string());
                    let (placeholder, _) = ui.allocate_exact_size(
                        egui::vec2(ui.available_width().min(320.0), SLIDE_PLACEHOLDER_HEIGHT),
                        egui::Sense::hover(),
                    );
                    ui.painter()
                        .rect_filled(placeholder, 4.0, ui.visuals().faint_bg_color);
                    for paragraph in &slide.paragraphs {
                        ui.label(paragraph);
                    }
                });
                ui.add_space(8.0);
            }
        });
}

pub(crate) fn finish_frame(context: &Context) {
    #[cfg(target_arch = "wasm32")]
    media_overlay::finish_frame(context);
    #[cfg(not(target_arch = "wasm32"))]
    let _ = context;
}

#[cfg(target_arch = "wasm32")]
mod media_overlay {
    use std::cell::RefCell;
    use std::collections::HashMap;

    use egui::{Color32, Context, Rect};
    use web_sys::{Document, Element};

    use super::{
        AUDIO_ICON, AUDIO_ICON_SIZE, AUDIO_MAX_WIDTH, MEDIA_PADDING, PreviewKind, file_name,
        file_url, overlay_rect,
    };

    const CANVAS_ID: &str = "root";
    const OVERLAY_ATTRIBUTE: &str = "data-taide-preview-overlay";
    const LAYER_STYLE: &str = "position:fixed;pointer-events:none;overflow:hidden;z-index:1;";
    const AUDIO_FONT_FAMILY: &str = "-apple-system,BlinkMacSystemFont,'Segoe UI',Roboto,'Helvetica Neue',Arial,'Noto Sans KR',sans-serif";

    #[derive(Clone, Copy)]
    pub(super) struct Colors {
        pub(super) background: Color32,
        pub(super) foreground: Color32,
        pub(super) muted: Color32,
    }

    struct Placement<'a> {
        key: &'a str,
        path: &'a str,
        kind: PreviewKind,
        html: Option<&'a str>,
        rect: Rect,
        colors: Colors,
        bounds: &'a web_sys::DomRect,
    }

    struct Entry {
        node: Element,
        path: String,
        kind: PreviewKind,
        document: Option<String>,
        seen: u64,
    }

    struct Layer {
        root: Element,
        entries: HashMap<String, Entry>,
    }

    thread_local! {
        static LAYER: RefCell<Option<Layer>> = const { RefCell::new(None) };
    }

    fn set_style(element: &Element, style: &str) {
        let _ = element.set_attribute("style", style);
    }

    fn color_text(color: Color32) -> String {
        let [red, green, blue, alpha] = color.to_array();
        format!("rgba({red},{green},{blue},{alpha})")
    }

    fn frame_style(
        kind: PreviewKind,
        colors: Colors,
        left: f32,
        top: f32,
        width: f32,
        height: f32,
    ) -> String {
        let position = format!(
            "position:absolute;left:{left}px;top:{top}px;width:{width}px;height:{height}px;"
        );
        match kind {
            PreviewKind::Video => format!(
                "{position}pointer-events:none;box-sizing:border-box;display:flex;align-items:center;justify-content:center;padding:{MEDIA_PADDING}px;background-color:{};",
                color_text(colors.background)
            ),
            PreviewKind::Audio => format!(
                "{position}pointer-events:none;box-sizing:border-box;display:flex;flex-direction:column;align-items:center;justify-content:center;gap:{MEDIA_PADDING}px;padding:{MEDIA_PADDING}px;overflow:hidden;font-family:{AUDIO_FONT_FAMILY};font-size:13px;user-select:none;color:{};background-color:{};",
                color_text(colors.foreground),
                color_text(colors.background)
            ),
            PreviewKind::Html | PreviewKind::Pdf => format!(
                "{position}pointer-events:auto;border:0;background-color:{};",
                color_text(colors.background)
            ),
            PreviewKind::Image | PreviewKind::Spreadsheet | PreviewKind::Presentation => position,
        }
    }

    fn create_entry(
        document: &Document,
        path: &str,
        kind: PreviewKind,
        colors: Colors,
    ) -> Option<Element> {
        let tag = if matches!(kind, PreviewKind::Html | PreviewKind::Pdf) {
            "iframe"
        } else {
            "div"
        };
        let node = document.create_element(tag).ok()?;
        let _ = node.set_attribute(OVERLAY_ATTRIBUTE, "entry");
        match kind {
            PreviewKind::Spreadsheet => return None,
            PreviewKind::Video => {
                let video = document.create_element("video").ok()?;
                let _ = video.set_attribute("controls", "");
                let _ = video.set_attribute("preload", "metadata");
                let _ = video.set_attribute("src", &file_url(path));
                set_style(
                    &video,
                    "pointer-events:auto;max-width:100%;max-height:100%;",
                );
                let _ = node.append_child(&video);
            }
            PreviewKind::Audio => {
                let icon = document
                    .create_element_ns(Some("http://www.w3.org/2000/svg"), "svg")
                    .ok()?;
                let _ = icon.set_attribute("xmlns", "http://www.w3.org/2000/svg");
                let _ = icon.set_attribute("viewBox", "0 0 24 24");
                let _ = icon.set_attribute("fill", "none");
                let _ = icon.set_attribute("stroke", "currentColor");
                let _ = icon.set_attribute("stroke-width", "2");
                let _ = icon.set_attribute("stroke-linecap", "round");
                let _ = icon.set_attribute("stroke-linejoin", "round");
                let _ = icon.set_attribute("aria-hidden", "true");
                icon.set_inner_html(AUDIO_ICON);
                set_style(
                    &icon,
                    &format!(
                        "width:{AUDIO_ICON_SIZE}px;height:{AUDIO_ICON_SIZE}px;flex-shrink:0;color:{};",
                        color_text(colors.muted)
                    ),
                );
                let _ = node.append_child(&icon);
                let name = document.create_element("span").ok()?;
                name.set_text_content(Some(file_name(path)));
                set_style(
                    &name,
                    &format!(
                        "font-size:14px;line-height:20px;max-width:{AUDIO_MAX_WIDTH}px;overflow:hidden;text-overflow:ellipsis;white-space:nowrap;"
                    ),
                );
                let _ = node.append_child(&name);
                let audio = document.create_element("audio").ok()?;
                let _ = audio.set_attribute("controls", "");
                let _ = audio.set_attribute("preload", "metadata");
                let _ = audio.set_attribute("src", &file_url(path));
                set_style(
                    &audio,
                    &format!("pointer-events:auto;width:100%;max-width:{AUDIO_MAX_WIDTH}px;"),
                );
                let _ = node.append_child(&audio);
            }
            PreviewKind::Html => {
                let _ = node.set_attribute("sandbox", "allow-same-origin");
                let _ = node.set_attribute("title", file_name(path));
            }
            PreviewKind::Pdf => {
                let _ = node.set_attribute("src", &file_url(path));
                let _ = node.set_attribute("title", file_name(path));
            }
            PreviewKind::Image => return None,
            PreviewKind::Presentation => return None,
        }
        Some(node)
    }

    impl Layer {
        fn new(document: &Document) -> Option<Self> {
            let root = document.create_element("div").ok()?;
            let _ = root.set_attribute(OVERLAY_ATTRIBUTE, "layer");
            set_style(&root, LAYER_STYLE);
            document.document_element()?.append_child(&root).ok()?;
            Some(Self {
                root,
                entries: HashMap::new(),
            })
        }

        fn sync(&mut self, context: &Context, document: &Document, placement: Placement<'_>) {
            let Placement {
                key,
                path,
                kind,
                html,
                rect,
                colors,
                bounds,
            } = placement;
            set_style(
                &self.root,
                &format!(
                    "{LAYER_STYLE}left:{}px;top:{}px;width:{}px;height:{}px;",
                    bounds.x(),
                    bounds.y(),
                    bounds.width(),
                    bounds.height()
                ),
            );
            if kind == PreviewKind::Image {
                return;
            }
            let replace = self
                .entries
                .get(key)
                .is_none_or(|entry| entry.path != path || entry.kind != kind);
            if replace {
                if let Some(entry) = self.entries.remove(key) {
                    let _ = self.root.remove_child(&entry.node);
                }
                let Some(node) = create_entry(document, path, kind, colors) else {
                    return;
                };
                let _ = self.root.append_child(&node);
                self.entries.insert(
                    key.into(),
                    Entry {
                        node,
                        path: path.into(),
                        kind,
                        document: None,
                        seen: context.cumulative_pass_nr(),
                    },
                );
            }
            let Some(entry) = self.entries.get_mut(key) else {
                return;
            };
            if kind == PreviewKind::Html
                && entry.document.as_deref() != html
                && let Some(html) = html
            {
                let _ = entry.node.set_attribute("srcdoc", html);
                entry.document = Some(html.into());
            }
            let [left, top, width, height] = overlay_rect(rect, context.zoom_factor());
            set_style(
                &entry.node,
                &frame_style(kind, colors, left, top, width, height),
            );
            entry.seen = context.cumulative_pass_nr();
        }

        fn remove_unseen(&mut self, pass: u64) {
            let root = self.root.clone();
            self.entries.retain(|_, entry| {
                if entry.seen == pass {
                    return true;
                }
                let _ = root.remove_child(&entry.node);
                false
            });
        }
    }

    pub(super) fn sync(
        context: &Context,
        key: &str,
        path: &str,
        kind: PreviewKind,
        html: Option<&str>,
        rect: Rect,
        colors: Colors,
    ) {
        let Some(document) = web_sys::window().and_then(|window| window.document()) else {
            return;
        };
        let Some(canvas) = document.get_element_by_id(CANVAS_ID) else {
            return;
        };
        let bounds = canvas.get_bounding_client_rect();
        LAYER.with(|slot| {
            let mut slot = slot.borrow_mut();
            if slot.is_none() {
                *slot = Layer::new(&document);
            }
            if let Some(layer) = slot.as_mut() {
                layer.sync(
                    context,
                    &document,
                    Placement {
                        key,
                        path,
                        kind,
                        html,
                        rect,
                        colors,
                        bounds: &bounds,
                    },
                );
            }
        });
    }

    pub(super) fn finish_frame(context: &Context) {
        let pass = context.cumulative_pass_nr();
        LAYER.with(|slot| {
            if let Some(layer) = slot.borrow_mut().as_mut() {
                layer.remove_unseen(pass);
            }
        });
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
