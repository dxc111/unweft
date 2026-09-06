//! Pure Rust PDF extraction and semantic HTML. No native engine or runtime fallback.
use lopdf::Document;
mod budgets;
mod captions;
mod content;
pub mod conversion;
mod document_layout;
mod extract;
mod figures;
mod file_boundary;
mod font_cmap;
mod font_data;
mod font_outlines;
mod font_program;
mod font_widths;
mod fonts;
mod glyph_outline;
mod graphics;
mod headings;
mod html;
mod limits;
mod lines;
mod math;
mod math_display;
mod math_html;
mod math_inline;
pub mod model;
mod normalize;
mod ocr_rows;
mod ocr_text;
mod operations;
mod paragraphs;
mod path;
mod pdf_io;
mod png;
mod reading;
mod reading_order;
mod regions;
mod render;
mod render_math;
mod render_region;
pub mod semantic;
mod state;
mod structure;
mod table_grid;
mod table_rules;
mod tables;
mod text;
pub use conversion::{Conversion, ResultDocument, convert};
pub use limits::ResourceLimits;
pub use reading::{ReadingOptions, format_html, format_html_with_limits};
#[cfg(target_arch = "wasm32")]
mod wasm;

pub fn extract_document(bytes: &[u8], password: Option<&str>) -> Result<model::Evidence, String> {
    let document = open_document(bytes, password)?;
    let mut evidence = model::Evidence { pages: Vec::new(), diagnostics: Vec::new() };
    for (index, (_, id)) in document.get_pages().into_iter().enumerate() {
        let (page, diagnostics) = extract::page(&document, id, index)?;
        evidence.pages.push(page);
        evidence.diagnostics.extend(diagnostics);
    }
    Ok(evidence)
}

pub fn open_document(bytes: &[u8], password: Option<&str>) -> Result<Document, String> {
    open_document_with_limits(bytes, password, &ResourceLimits::default())
}

pub fn open_document_with_limits(
    bytes: &[u8],
    password: Option<&str>,
    limits: &ResourceLimits,
) -> Result<Document, String> {
    limits.validate()?;
    ResourceLimits::check("PDF bytes", bytes.len(), Some(limits.max_input_bytes))?;
    let options = lopdf::LoadOptions {
        password: password.map(str::to_owned),
        max_decompressed_size: Some(16 * 1024 * 1024),
        ..Default::default()
    };
    let normalized = file_boundary::normalized(bytes)?;
    let mut document =
        Document::load_mem_with_options(&normalized, options).map_err(|error| format!("load: {error}"))?;
    if document.is_encrypted() {
        document.decrypt(password.unwrap_or("")).map_err(|error| format!("password: {error}"))?;
    }
    ResourceLimits::check("pages", document.get_pages().len(), limits.max_pages)?;
    Ok(document)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_existing_fixture_and_rejects_invalid_input() {
        let document = open_document(include_bytes!("../../../web/sample.pdf"), None).unwrap();
        assert_eq!(document.get_pages().len(), 2);
        assert!(open_document(b"not a PDF", None).is_err());
    }
}
