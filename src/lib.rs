mod extract;
mod geometry;
mod html;
mod layout;
mod limits;
mod lines;
mod model;
mod pictures;
pub use model::Conversion;
use pdfium_render::prelude::Pdfium;

/// Shared native/WASM conversion. The caller owns the PDFium instance.
pub fn convert_document(
    engine: &Pdfium,
    bytes: &[u8],
    password: Option<&str>,
    mut progress: impl FnMut(usize, usize) -> Result<(), String>,
) -> Result<Conversion, String> {
    if bytes.len() > limits::MAX_INPUT {
        return Err("PDF exceeds the 64 MiB input limit.".into());
    }
    let document = engine.load_pdf_from_byte_slice(bytes, password).map_err(|e| e.to_string())?;
    let total = document.pages().len() as usize;
    if total > limits::MAX_PAGES {
        return Err("PDF exceeds the 200-page prototype limit.".into());
    }
    let mut pages = Vec::with_capacity(total);
    let mut warnings = Vec::new();
    let mut budget = limits::Budget::default();
    for (index, page) in document.pages().iter().enumerate() {
        pages.push(extract::page_content(&page, index, &mut warnings, &mut budget)?);
        progress(index + 1, total)?;
    }
    let result = html::render(layout::reconstruct(pages), total, warnings);
    if result.html.len() > 48 * 1024 * 1024 {
        return Err("HTML exceeds the 48 MiB output limit.".into());
    }
    Ok(result)
}

#[cfg(test)]
mod tests;

#[cfg(target_arch = "wasm32")]
use wasm_bindgen::prelude::*;

#[cfg(target_arch = "wasm32")]
#[wasm_bindgen]
pub fn engine_version() -> String {
    "unweft-pdfium 0.1.0 / pdfium-render 0.9.4 / PDFium 7902".into()
}

#[cfg(target_arch = "wasm32")]
thread_local! {
    static PDFIUM: std::cell::RefCell<Option<pdfium_render::prelude::Pdfium>> = const { std::cell::RefCell::new(None) };
}

#[cfg(target_arch = "wasm32")]
#[wasm_bindgen]
pub fn convert_pdf(bytes: &[u8], password: Option<String>, progress: &js_sys::Function) -> Result<JsValue, JsValue> {
    console_error_panic_hook::set_once();
    PDFIUM.with(|engine| {
        let mut engine = engine.borrow_mut();
        if engine.is_none() {
            let bindings = pdfium_render::prelude::Pdfium::bind_to_system_library()
                .map_err(|e| JsValue::from_str(&e.to_string()))?;
            *engine = Some(pdfium_render::prelude::Pdfium::new(bindings));
        }
        let result = convert_document(engine.as_ref().unwrap(), bytes, password.as_deref(), |page, total| {
            progress
                .call2(&JsValue::NULL, &JsValue::from_f64(page as f64), &JsValue::from_f64(total as f64))
                .map(|_| ())
                .map_err(|e| format!("Progress callback failed: {e:?}"))
        })
        .map_err(|e| JsValue::from_str(&e))?;
        serde_wasm_bindgen::to_value(&result).map_err(|e| JsValue::from_str(&e.to_string()))
    })
}
