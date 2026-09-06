use serde::{Deserialize, Serialize};

/// Resource quotas, not a measurement or guarantee of peak process memory.
#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(default, rename_all = "camelCase", deny_unknown_fields)]
pub struct ResourceLimits {
    pub max_input_bytes: usize,
    pub max_png_bytes: usize,
    pub max_html_bytes: usize,
    pub max_formula_pixels: usize,
    pub max_decoded_image_pixels: usize,
    pub max_page_image_pixels: usize,
    pub max_pages: Option<usize>,
    pub max_glyphs: Option<usize>,
    pub max_figures: Option<usize>,
}

impl Default for ResourceLimits {
    fn default() -> Self {
        Self {
            max_input_bytes: 128 * 1024 * 1024,
            max_png_bytes: 256 * 1024 * 1024,
            max_html_bytes: 512 * 1024 * 1024,
            max_formula_pixels: 16_000_000,
            max_decoded_image_pixels: 32_000_000,
            max_page_image_pixels: 64_000_000,
            max_pages: None,
            max_glyphs: None,
            max_figures: None,
        }
    }
}

impl ResourceLimits {
    pub fn validate(&self) -> Result<(), String> {
        for (name, value) in [
            ("maxInputBytes", self.max_input_bytes),
            ("maxPngBytes", self.max_png_bytes),
            ("maxHtmlBytes", self.max_html_bytes),
            ("maxFormulaPixels", self.max_formula_pixels),
            ("maxDecodedImagePixels", self.max_decoded_image_pixels),
            ("maxPageImagePixels", self.max_page_image_pixels),
        ] {
            if value == 0 || value > isize::MAX as usize {
                return Err(format!("budget: {name} must be a positive addressable byte count"));
            }
        }
        Ok(())
    }

    pub(crate) fn check(name: &str, used: usize, limit: Option<usize>) -> Result<(), String> {
        if let Some(limit) = limit
            && used > limit
        {
            return Err(format!("budget: {name} uses {used}, configured limit is {limit}"));
        }
        Ok(())
    }
}
