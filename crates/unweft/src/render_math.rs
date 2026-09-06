use crate::{math::MathSpan, model::Rect};
use hayro::{
    RenderCache, RenderSettings,
    hayro_interpret::{
        InterpreterSettings,
        font::{FontData, FontQuery},
    },
};
use lopdf::{Document, ObjectId};
use std::{collections::HashMap, sync::Arc};

pub fn images(
    document: &Document,
    page: ObjectId,
    math: &[&MathSpan],
    ratio: f32,
    max_pixels: usize,
) -> Result<HashMap<usize, Vec<u8>>, String> {
    let regions: Vec<_> = math
        .iter()
        .map(|m| Rect {
            left: m.rect.left - 2.0,
            top: m.rect.top - 2.0,
            right: m.rect.right + 2.0,
            bottom: m.rect.bottom + 2.0,
        })
        .collect();
    let pdf = crate::render_region::viewports(document, page, &regions)?;
    if pdf.pages().len() != math.len() {
        return Err("render-math: viewport count differs from formulas".into());
    }
    let mut settings = InterpreterSettings::default();
    let standard = settings.font_resolver.clone();
    let font: FontData = Arc::new(include_bytes!("../data/NotoSansCJKsc-Regular.otf").as_slice());
    {
        use skrifa::MetadataProvider;
        let fallback =
            skrifa::FontRef::new(font.as_ref().as_ref()).map_err(|e| format!("render-math: fallback font {e}"))?;
        for ch in math.iter().flat_map(|m| &m.labels).flat_map(|l| l.text.chars()).filter(|c| !c.is_whitespace()) {
            if fallback.charmap().map(ch).is_none() {
                return Err(format!("render-math: fallback font lacks U+{:04X}", ch as u32));
            }
        }
    }
    settings.font_resolver = Arc::new(move |query| match query {
        FontQuery::Fallback(_) => Some((font.clone(), 0)),
        _ => standard(query),
    });
    let cache = RenderCache::new();
    let mut output = HashMap::new();
    for ((math, rect), page) in math.iter().zip(regions).zip(pdf.pages().iter()) {
        let width = (rect.width() / math.size * 28.0 * ratio).ceil();
        let height = (rect.height() / math.size * 28.0 * ratio).ceil();
        if !width.is_finite()
            || !height.is_finite()
            || width < 1.0
            || height < 1.0
            || width > u16::MAX as f32
            || height > u16::MAX as f32
        {
            return Err("render-math: invalid formula dimensions".into());
        }
        crate::ResourceLimits::check("formula pixels", width as usize * height as usize, Some(max_pixels))?;
        let (pw, ph) = page.render_dimensions();
        let pixmap = hayro::render(
            page,
            &cache,
            &settings,
            &RenderSettings {
                x_scale: width / pw,
                y_scale: height / ph,
                width: Some(width as u16),
                height: Some(height as u16),
                bg_color: hayro::vello_cpu::color::palette::css::WHITE,
            },
        );
        let png = crate::png::encode(pixmap.data_as_u8_slice(), width as u32, height as u32)?;
        output.insert(math.image, png);
    }
    Ok(output)
}
