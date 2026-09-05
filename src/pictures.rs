use crate::model::{Picture, Rect};
use base64::{engine::general_purpose::STANDARD, Engine};
use image::ImageFormat;
use pdfium_render::prelude::*;
use std::io::Cursor;

fn regions(
    object: &PdfPageObject,
    parent: PdfMatrix,
    geometry: &crate::geometry::PageGeometry,
    depth: usize,
    out: &mut Vec<(Rect, bool)>,
) -> Result<(), String> {
    if depth > 32 {
        return Err("PDF form nesting exceeds 32 levels".into());
    }
    if out.len() >= 10_000 {
        return Err("Page visual-object limit exceeded".into());
    }
    if let Some(form) = object.as_x_object_form_object() {
        let matrix = object.matrix().map_err(|e| e.to_string())?.multiply(parent);
        for child in form.iter() {
            regions(&child, matrix, geometry, depth + 1, out)?;
        }
    } else if matches!(
        object.object_type(),
        PdfPageObjectType::Image | PdfPageObjectType::Path | PdfPageObjectType::Shading
    ) {
        let bounds = object.bounds().map_err(|e| e.to_string())?.to_rect();
        let rect = geometry.rect(bounds, parent);
        out.push((rect, object.object_type() == PdfPageObjectType::Image));
    }
    Ok(())
}

pub fn extract(
    page: &PdfPage,
    index: usize,
    warnings: &mut Vec<String>,
    budget: &mut crate::limits::Budget,
    geometry: &crate::geometry::PageGeometry,
) -> Result<Vec<Picture>, String> {
    let width = page.width().value;
    let height = page.height().value;
    if !width.is_finite() || !height.is_finite() || width <= 0.0 || height <= 0.0 {
        return Err("Invalid PDF page dimensions.".into());
    }
    let mut boxes = Vec::new();
    for object in page.objects().iter() {
        regions(&object, PdfMatrix::IDENTITY, geometry, 0, &mut boxes)?;
    }
    let mut backgrounds = 0;
    boxes.retain(|(r, raster)| {
        if !raster && r.width() >= width * 0.95 && r.height() >= height * 0.95 {
            backgrounds += 1;
            return false;
        }
        r.width() > 2.0 && r.height() > 2.0
    });
    if backgrounds > 0 {
        warnings.push(format!(
            "Page {}: {backgrounds} page-sized vector backgrounds were omitted from figure extraction.",
            index + 1
        ));
    }
    let mut merged: Vec<Rect> = Vec::new();
    for (mut region, _) in boxes {
        let mut i = 0;
        while i < merged.len() {
            if region.overlaps(merged[i], 3.0) {
                region = region.union(merged.remove(i));
                i = 0;
            } else {
                i += 1;
            }
        }
        merged.push(region);
    }
    if merged.is_empty() {
        return Ok(Vec::new());
    }
    if merged.len() > 128 || merged.len() + budget.images > crate::limits::MAX_IMAGES {
        return Err("Too many visual regions; no partial HTML was returned.".into());
    }
    // Render once per page: crops retain clipping, alpha masks and transformed vector graphics.
    let scale = (1600.0 / width).min((4_000_000.0 / (width * height)).sqrt()).min(2.0);
    let bitmap = page
        .render_with_config(
            &PdfRenderConfig::new().set_target_width((width * scale).round().max(1.0) as i32).render_annotations(false),
        )
        .map_err(|e| e.to_string())?
        .as_image()
        .map_err(|e| e.to_string())?;
    let sx = bitmap.width() as f32 / width;
    let sy = bitmap.height() as f32 / height;
    let mut pictures = Vec::new();
    for rect in merged {
        let x = (rect.left * sx).floor().max(0.0).min(bitmap.width() as f32) as u32;
        let y = (rect.top * sy).floor().max(0.0).min(bitmap.height() as f32) as u32;
        let right = (rect.right * sx).ceil().max(0.0).min(bitmap.width() as f32) as u32;
        let bottom = (rect.bottom * sy).ceil().max(0.0).min(bitmap.height() as f32) as u32;
        if right <= x || bottom <= y {
            continue;
        }
        let mut bytes = Cursor::new(Vec::new());
        bitmap
            .crop_imm(x, y, right - x, bottom - y)
            .write_to(&mut bytes, ImageFormat::Png)
            .map_err(|e| e.to_string())?;
        budget.image(bytes.get_ref().len())?;
        pictures.push(Picture {
            rect,
            page: index,
            data_url: format!("data:image/png;base64,{}", STANDARD.encode(bytes.into_inner())),
        });
    }
    Ok(pictures)
}
