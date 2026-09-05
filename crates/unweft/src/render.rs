use crate::{figures::Figure, model::PageEvidence};
use hayro::{RenderCache, RenderSettings, hayro_interpret::InterpreterSettings, hayro_syntax::Pdf};
use image::ImageEncoder;

pub fn figures(pdf: &Pdf, evidence: &PageEvidence, figures: &[Figure]) -> Result<Vec<Vec<u8>>, String> {
    if figures.is_empty() {
        return Ok(Vec::new());
    }
    if figures.len() > 128 {
        return Err("render: more than 128 figure regions on one page".into());
    }
    let page = pdf.pages().get(evidence.page).ok_or("render: page count differs between parsers")?;
    // Math benefits from finer strokes at reading size; retain the existing canvas budget.
    let requested_scale: f32 = if figures.iter().any(|f| f.math) { 3.2 } else { 1.6 };
    let scale = requested_scale.min((4_000_000.0 / (evidence.width * evidence.height)).sqrt());
    let width = (evidence.width * scale).ceil();
    let height = (evidence.height * scale).ceil();
    if width < 1.0 || height < 1.0 || width > u16::MAX as f32 || height > u16::MAX as f32 {
        return Err("render: invalid canvas size".into());
    }
    let (pw, ph) = page.render_dimensions();
    let settings = RenderSettings {
        x_scale: width / pw,
        y_scale: height / ph,
        width: Some(width as u16),
        height: Some(height as u16),
        bg_color: hayro::vello_cpu::color::palette::css::WHITE,
    };
    // Page-local caches bound retained decoded-image memory between pages.
    let cache = RenderCache::new();
    let pixmap = hayro::render(page, &cache, &InterpreterSettings::default(), &settings);
    let pixels = pixmap.data_as_u8_slice();
    let mut output = Vec::new();
    for figure in figures {
        let r = figure.rect;
        // The rounded canvas has slightly different x/y scales. Include edge pixels
        // from antialiasing rather than clipping labels at an estimated PDF bound.
        let (sx, sy) = (width / evidence.width, height / evidence.height);
        let x0 = ((r.left - 2.0) * sx).floor().max(0.0) as usize;
        let y0 = ((r.top - 2.0) * sy).floor().max(0.0) as usize;
        let x1 = ((r.right + 2.0) * sx).ceil().min(width) as usize;
        let y1 = ((r.bottom + 2.0) * sy).ceil().min(height) as usize;
        if x1 <= x0 || y1 <= y0 {
            return Err("render: empty figure region".into());
        }
        let mut crop = Vec::with_capacity((x1 - x0) * (y1 - y0) * 4);
        for y in y0..y1 {
            let start = (y * width as usize + x0) * 4;
            crop.extend_from_slice(&pixels[start..start + (x1 - x0) * 4]);
        }
        let mut png = Vec::new();
        image::codecs::png::PngEncoder::new(&mut png)
            .write_image(&crop, (x1 - x0) as u32, (y1 - y0) as u32, image::ExtendedColorType::Rgba8)
            .map_err(|e| format!("render: PNG encoding: {e}"))?;
        output.push(png);
    }
    Ok(output)
}
