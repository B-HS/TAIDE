#[cfg(feature = "web-entry")]
mod implementation {
    use std::cell::Cell;
    use std::sync::Arc;

    use egui::{Context, FontData, FontDefinitions, FontFamily};
    use js_sys::{ArrayBuffer, Function, Promise, Reflect, Uint8Array};
    use wasm_bindgen::{JsCast, JsValue};
    use wasm_bindgen_futures::{JsFuture, spawn_local};

    const FONT_DIRECTORY: &str = "fonts";
    const NOTO_KR_FAMILY: &str = "Noto Sans KR";
    const NOTO_JP_FAMILY: &str = "Noto Sans JP";
    const NOTO_KR_FILE: &str = "NotoSansKR-Variable.ttf";
    const NOTO_JP_FILE: &str = "NotoSansJP-Variable.ttf";
    const CODICON_FILE: &str = "codicon.ttf";
    const FETCH_FAILED: &str = "remote-web font fetch failed";

    thread_local! {
        static STARTED: Cell<bool> = const { Cell::new(false) };
    }

    pub fn install(context: &Context) {
        if STARTED.with(Cell::get) {
            return;
        }
        STARTED.with(|started| started.set(true));
        let context = context.clone();
        spawn_local(async move {
            match load().await {
                Ok(fonts) => {
                    apply(&context, fonts);
                    context.request_repaint();
                }
                Err(error) => log_failure(&error),
            }
        });
    }

    struct Fonts {
        korean: Vec<u8>,
        japanese: Vec<u8>,
        codicon: Vec<u8>,
    }

    async fn load() -> Result<Fonts, JsValue> {
        Ok(Fonts {
            korean: fetch(NOTO_KR_FILE).await?,
            japanese: fetch(NOTO_JP_FILE).await?,
            codicon: fetch(CODICON_FILE).await?,
        })
    }

    async fn fetch(file: &str) -> Result<Vec<u8>, JsValue> {
        let window = web_sys::window().ok_or_else(|| JsValue::from_str(FETCH_FAILED))?;
        let url = format!("{FONT_DIRECTORY}/{file}");
        let response = JsFuture::from(window.fetch_with_str(&url)).await?;
        let ok = Reflect::get(&response, &JsValue::from_str("ok"))?
            .as_bool()
            .unwrap_or(false);
        if !ok {
            return Err(JsValue::from_str(FETCH_FAILED));
        }
        let array_buffer =
            Reflect::get(&response, &JsValue::from_str("arrayBuffer"))?.dyn_into::<Function>()?;
        let promise = array_buffer.call0(&response)?.dyn_into::<Promise>()?;
        let buffer = JsFuture::from(promise).await?.dyn_into::<ArrayBuffer>()?;
        Ok(Uint8Array::new(&buffer).to_vec())
    }

    fn apply(context: &Context, fonts: Fonts) {
        let mut definitions = FontDefinitions::default();
        definitions.font_data.insert(
            NOTO_KR_FAMILY.into(),
            Arc::new(FontData::from_owned(fonts.korean)),
        );
        definitions.font_data.insert(
            NOTO_JP_FAMILY.into(),
            Arc::new(FontData::from_owned(fonts.japanese)),
        );
        definitions.font_data.insert(
            taide_native_ui::font_families::CODICON_FAMILY.into(),
            Arc::new(FontData::from_owned(fonts.codicon)),
        );
        definitions.families.insert(
            FontFamily::Name(NOTO_KR_FAMILY.into()),
            vec![NOTO_KR_FAMILY.into()],
        );
        definitions.families.insert(
            FontFamily::Name(NOTO_JP_FAMILY.into()),
            vec![NOTO_JP_FAMILY.into()],
        );
        definitions.families.insert(
            FontFamily::Name(taide_native_ui::font_families::CODICON_FAMILY.into()),
            vec![taide_native_ui::font_families::CODICON_FAMILY.into()],
        );
        append_fallback(
            &mut definitions,
            FontFamily::Proportional,
            &[NOTO_KR_FAMILY, NOTO_JP_FAMILY],
        );
        append_fallback(
            &mut definitions,
            FontFamily::Monospace,
            &[NOTO_KR_FAMILY, NOTO_JP_FAMILY],
        );
        context.set_fonts(definitions);
    }

    fn append_fallback(definitions: &mut FontDefinitions, family: FontFamily, names: &[&str]) {
        let chain = definitions.families.entry(family).or_default();
        for name in names {
            if !chain.iter().any(|existing| existing == name) {
                chain.push((*name).into());
            }
        }
    }

    fn log_failure(error: &JsValue) {
        let global = js_sys::global();
        let Ok(console) = Reflect::get(&global, &JsValue::from_str("console")) else {
            return;
        };
        let Ok(log) = Reflect::get(&console, &JsValue::from_str("error")) else {
            return;
        };
        let Some(log) = log.dyn_ref::<Function>() else {
            return;
        };
        let _ = log.call1(&console, &JsValue::from_str(&format!("{error:?}")));
    }
}

#[cfg(feature = "web-entry")]
pub use implementation::install;
