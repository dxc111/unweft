use crate::model::{Page, Run, Style};
use pdfium_render::prelude::*;

pub fn page_content(
    page: &PdfPage,
    index: usize,
    warnings: &mut Vec<String>,
    budget: &mut crate::limits::Budget,
) -> Result<Page, String> {
    let height = page.height().value;
    let width = page.width().value;
    let geometry = crate::geometry::PageGeometry::new(page)?;
    let text = page.text().map_err(|e| e.to_string())?;
    budget.text(text.chars().len())?;
    if !page.annotations().is_empty() {
        warnings.push(format!("Page {}: annotations are not exported as HTML content.", index + 1));
    }
    let mut chars = Vec::new();
    let mut missing = 0;
    for ch in text.chars().iter() {
        let Some(value) = ch.unicode_char() else {
            missing += 1;
            continue;
        };
        if value.is_control() {
            continue;
        }
        let bounds = ch.loose_bounds().or_else(|_| ch.tight_bounds());
        let Ok(bounds) = bounds else {
            missing += 1;
            continue;
        };
        let font = ch.font_name().to_lowercase();
        let color = ch.fill_color().unwrap_or(PdfColor::BLACK);
        let size = ch.scaled_font_size().value;
        chars.push(Run {
            text: value.to_string(),
            style: Style {
                size: if size.is_finite() && size > 0.0 { size } else { 12.0 },
                bold: font.contains("bold") || font.contains("black") || ch.font_is_bold_reenforced(),
                italic: font.contains("italic") || font.contains("oblique") || ch.font_is_italic(),
                color: format!("#{:02x}{:02x}{:02x}{:02x}", color.red(), color.green(), color.blue(), color.alpha()),
            },
            rect: geometry.rect(bounds, PdfMatrix::IDENTITY),
        });
    }
    if missing > 0 {
        warnings.push(format!("Page {}: {missing} characters could not be decoded or positioned.", index + 1));
    }
    if chars.is_empty() {
        warnings.push(format!("Page {}: no extractable text; OCR is not implemented.", index + 1));
    }
    let pictures = crate::pictures::extract(page, index, warnings, budget, &geometry)?;
    Ok(Page { lines: crate::lines::assemble(chars, index, width, height), pictures })
}
