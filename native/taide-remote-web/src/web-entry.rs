use std::cell::RefCell;
use std::rc::Rc;

use egui::{Context, RawInput, Ui};
use taide_model::file::REFUSED_FILE_BYTES;
use taide_native_editor::store::EditorLimits;
use taide_native_ui::shell::{NativeShell, WindowScope};
use wasm_bindgen::JsCast;
use wasm_bindgen::prelude::*;
use web_sys::HtmlCanvasElement;

use crate::canvas::{BrowserCanvas, CanvasAction, CanvasContents, WebOptions};
use crate::close::CloseState;
use crate::remote_surfaces::{RemoteState, RemoteSurfaces};
use crate::{ApplicationError, BrowserEditor, BrowserEvent, Delivery};

const CANVAS_ID: &str = "root";
const THEME_READY_ATTRIBUTE: &str = "data-theme-ready";
const LOCALE_READY_ATTRIBUTE: &str = "data-locale-ready";
const MAX_DOCUMENTS: usize = 256;
const MAX_VIEWS: usize = 512;
const MAX_UNDO_GROUPS: usize = 200;
const WINDOW_UNAVAILABLE: &str = "window unavailable";
const DOCUMENT_UNAVAILABLE: &str = "document unavailable";
const CANVAS_UNAVAILABLE: &str = "canvas unavailable";

thread_local! {
    static CANVAS: RefCell<Option<BrowserCanvas>> = const { RefCell::new(None) };
}

#[derive(Default)]
struct Contents {
    theme_ready: bool,
    locale_ready: bool,
    state: RemoteState,
}

impl Contents {
    fn release_splash(&mut self, editor: &BrowserEditor) {
        let presentation = editor.workbench().presentation();
        if !self.theme_ready && presentation.theme().is_some() {
            self.theme_ready = set_document_attribute(THEME_READY_ATTRIBUTE);
        }
        if !self.locale_ready && presentation.locale().is_some() {
            self.locale_ready = set_document_attribute(LOCALE_READY_ATTRIBUTE);
        }
    }
}

impl CanvasContents for Contents {
    fn consume(&mut self, editor: &mut BrowserEditor, events: Vec<BrowserEvent>) {
        for event in events {
            match event {
                BrowserEvent::Frame(Delivery::Event { event, payload }) => {
                    self.state.git.event(&event, &payload, editor);
                }
                BrowserEvent::Frame(Delivery::Response { seq, result }) => {
                    self.state.git.response_with(seq, &result, editor);
                }
                _ => {}
            }
        }
        self.release_splash(editor);
    }

    fn show(&mut self, ui: &mut Ui, editor: &mut BrowserEditor) -> Option<CanvasAction> {
        crate::web_fonts::install(ui.ctx());
        self.release_splash(editor);
        let presentation = editor.workbench().presentation();
        let Some(colors) = presentation.shell_colors().and_then(Result::ok) else {
            return None;
        };
        let Some(snapshot) = editor.workbench().snapshot().cloned() else {
            return None;
        };
        let locale = presentation.locale().cloned();
        let theme = presentation.theme().cloned();
        let shell = NativeShell {
            scope: WindowScope::Main,
            colors,
            has_title_bar: false,
        };
        let mut surfaces = RemoteSurfaces::new(editor, &snapshot, locale.clone(), &mut self.state);
        surfaces.prepare(ui.ctx(), theme.as_ref());
        let intents = shell.show(ui, &snapshot, &mut surfaces);
        surfaces.dispatch(ui.ctx(), intents);
        surfaces.show_dialogs(ui.ctx(), &colors);
        surfaces.show_palette(ui.ctx());
        drop(surfaces);
        if let Some(locale) = locale.as_ref() {
            editor.show_explorer_delete(ui.ctx(), locale);
        }
        None
    }

    fn show_close(&mut self, _: &mut Ui, _: &CloseState) -> Option<CanvasAction> {
        None
    }

    fn raw_input(&mut self, context: &Context, input: &mut RawInput, editor: &mut BrowserEditor) {
        let Some(snapshot) = editor.workbench().snapshot().cloned() else {
            return;
        };
        let locale = editor.workbench().presentation().locale().cloned();
        let mut surfaces = RemoteSurfaces::new(editor, &snapshot, locale, &mut self.state);
        surfaces.route_keymap(context, input);
    }
}

#[wasm_bindgen(start)]
pub async fn start() -> Result<(), JsValue> {
    let canvas = web_sys::window()
        .ok_or_else(|| JsValue::from_str(WINDOW_UNAVAILABLE))?
        .document()
        .ok_or_else(|| JsValue::from_str(DOCUMENT_UNAVAILABLE))?
        .get_element_by_id(CANVAS_ID)
        .ok_or_else(|| JsValue::from_str(CANVAS_UNAVAILABLE))?
        .dyn_into::<HtmlCanvasElement>()
        .map_err(|_| JsValue::from_str(CANVAS_UNAVAILABLE))?;
    let canvas = BrowserCanvas::start(
        canvas,
        WebOptions::default(),
        EditorLimits {
            max_documents: MAX_DOCUMENTS,
            max_views: MAX_VIEWS,
            max_undo_groups: MAX_UNDO_GROUPS,
            max_document_bytes: REFUSED_FILE_BYTES as usize,
        },
        Contents::default(),
        Rc::new(report_failure),
    )
    .await?;
    CANVAS.with(|slot| *slot.borrow_mut() = Some(canvas));
    Ok(())
}

fn set_document_attribute(name: &str) -> bool {
    web_sys::window()
        .and_then(|window| window.document())
        .and_then(|document| document.document_element())
        .is_some_and(|root| root.set_attribute(name, "").is_ok())
}

fn report_failure(error: ApplicationError) {
    let global = js_sys::global();
    let Ok(console) = js_sys::Reflect::get(&global, &JsValue::from_str("console")) else {
        return;
    };
    let Ok(log) = js_sys::Reflect::get(&console, &JsValue::from_str("error")) else {
        return;
    };
    let Some(log) = log.dyn_ref::<js_sys::Function>() else {
        return;
    };
    let _ = log.call1(&console, &JsValue::from_str(&format!("{error:?}")));
}
