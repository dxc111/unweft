use crate::Conversion;
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
pub fn format_reading_html(html: &str, options: JsValue, limits: JsValue) -> Result<String, JsValue> {
    let options = if options.is_null() || options.is_undefined() {
        crate::ReadingOptions::default()
    } else {
        serde_wasm_bindgen::from_value(options).map_err(|e| JsValue::from_str(&format!("format: {e}")))?
    };
    crate::format_html_with_limits(html, &options, &resource_limits(limits)?).map_err(|e| JsValue::from_str(&e))
}

fn resource_limits(value: JsValue) -> Result<crate::ResourceLimits, JsValue> {
    if value.is_null() || value.is_undefined() {
        Ok(crate::ResourceLimits::default())
    } else {
        serde_wasm_bindgen::from_value(value).map_err(|e| JsValue::from_str(&format!("budget: {e}")))
    }
}

#[wasm_bindgen]
pub struct RustConversion(Option<Conversion>);

#[wasm_bindgen]
impl RustConversion {
    #[wasm_bindgen(constructor)]
    pub fn new(
        bytes: &[u8],
        password: Option<String>,
        limits: JsValue,
        math_pixel_ratio: Option<f32>,
    ) -> Result<RustConversion, JsValue> {
        console_error_panic_hook::set_once();
        let mut conversion = Conversion::with_limits(bytes, password.as_deref(), resource_limits(limits)?)
            .map_err(|e| JsValue::from_str(&e))?;
        conversion.set_math_pixel_ratio(math_pixel_ratio.unwrap_or(3.0)).map_err(|e| JsValue::from_str(&e))?;
        Ok(Self(Some(conversion)))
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
