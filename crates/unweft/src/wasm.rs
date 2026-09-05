use crate::Conversion;
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
pub fn format_reading_html(html: &str, options: JsValue) -> Result<String, JsValue> {
    let options = if options.is_null() || options.is_undefined() {
        crate::ReadingOptions::default()
    } else {
        serde_wasm_bindgen::from_value(options).map_err(|e| JsValue::from_str(&format!("format: {e}")))?
    };
    crate::format_html(html, &options).map_err(|e| JsValue::from_str(&e))
}

#[wasm_bindgen]
pub struct RustConversion(Option<Conversion>);

#[wasm_bindgen]
impl RustConversion {
    #[wasm_bindgen(constructor)]
    pub fn new(bytes: &[u8], password: Option<String>) -> Result<RustConversion, JsValue> {
        console_error_panic_hook::set_once();
        Conversion::new(bytes, password.as_deref()).map(|c| Self(Some(c))).map_err(|e| JsValue::from_str(&e))
    }
    pub fn pages(&self) -> Result<usize, JsValue> {
        Ok(self.0.as_ref().ok_or("conversion already finished")?.pages())
    }
    pub fn step(&mut self) -> Result<usize, JsValue> {
        self.0.as_mut().ok_or("conversion already finished")?.step().map_err(|e| JsValue::from_str(&e))
    }
    pub fn finish(&mut self) -> Result<JsValue, JsValue> {
        let result = self.0.take().ok_or("conversion already finished")?.finish().map_err(|e| JsValue::from_str(&e))?;
        // The transport returns the public result only; debug evidence stays in the native API.
        #[derive(serde::Serialize)]
        struct PublicResult<'a> {
            html: &'a str,
            pages: usize,
            paragraphs: usize,
            images: usize,
            warnings: &'a [String],
            diagnostics: &'a [crate::model::Diagnostic],
        }
        let public = PublicResult {
            html: &result.html,
            pages: result.pages,
            paragraphs: result.paragraphs,
            images: result.images,
            warnings: &result.warnings,
            diagnostics: &result.diagnostics,
        };
        serde_wasm_bindgen::to_value(&public).map_err(|e| JsValue::from_str(&e.to_string()))
    }
}
