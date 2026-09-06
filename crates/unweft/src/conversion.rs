use crate::{
    ResourceLimits, extract, html,
    model::Diagnostic,
    open_document_with_limits, render,
    semantic::{self, Block},
};
use lopdf::{Document, ObjectId};
use serde::Serialize;

#[derive(Serialize)]
pub struct ResultDocument {
    pub html: String,
    pub pages: usize,
    pub paragraphs: usize,
    pub images: usize,
    pub warnings: Vec<String>,
    pub diagnostics: Vec<Diagnostic>,
    pub blocks: Vec<Block>,
}

pub struct Conversion {
    document: Document,
    pages: Vec<ObjectId>,
    next: usize,
    blocks: Vec<Block>,
    images: Vec<Vec<u8>>,
    diagnostics: Vec<Diagnostic>,
    image_bytes: usize,
    glyph_count: usize,
    page_heights: Vec<f32>,
    limits: ResourceLimits,
    math_pixel_ratio: f32,
}

impl Conversion {
    pub fn new(bytes: &[u8], password: Option<&str>) -> Result<Self, String> {
        Self::with_limits(bytes, password, ResourceLimits::default())
    }
    pub fn with_limits(bytes: &[u8], password: Option<&str>, limits: ResourceLimits) -> Result<Self, String> {
        let document = open_document_with_limits(bytes, password, &limits)?;
        for object in document.objects.values() {
            if let Ok(stream) = object.as_stream()
                && stream.dict.get(b"Subtype").ok().and_then(|o| o.as_name().ok()) == Some(b"Image")
            {
                crate::budgets::image(&stream.dict, limits.max_decoded_image_pixels)?;
            }
        }
        let pages = document.get_pages().into_values().collect();
        Ok(Self {
            document,
            pages,
            next: 0,
            blocks: Vec::new(),
            images: Vec::new(),
            diagnostics: Vec::new(),
            image_bytes: 0,
            glyph_count: 0,
            page_heights: Vec::new(),
            limits,
            math_pixel_ratio: 3.0,
        })
    }
    pub fn pages(&self) -> usize {
        self.pages.len()
    }
    pub fn set_math_pixel_ratio(&mut self, ratio: f32) -> Result<(), String> {
        if self.next != 0 || !ratio.is_finite() || !(1.0..=6.0).contains(&ratio) {
            return Err("render-math: set a pixel ratio between 1 and 6 before processing pages".into());
        }
        self.math_pixel_ratio = ratio;
        Ok(())
    }
    pub fn step(&mut self) -> Result<usize, String> {
        let Some(&id) = self.pages.get(self.next) else {
            return Ok(self.next);
        };
        let (page, diagnostics) = extract::page_with_limits(&self.document, id, self.next, &self.limits)?;
        self.glyph_count += page.glyphs.len();
        ResourceLimits::check("glyphs", self.glyph_count, self.limits.max_glyphs)?;
        self.diagnostics.extend(diagnostics);
        let mut layout = semantic::page(&page);
        let base = self.images.len();
        if !layout.figures.is_empty() {
            ResourceLimits::check("figures", base + layout.figures.len(), self.limits.max_figures)?;
            let mut images = if layout.figures.iter().any(|f| !f.math) {
                // Keep parser/decoded-stream caches page-local. Use the same resolved,
                // decrypted objects as extraction, not the original producer bytes.
                let rect = crate::model::Rect { left: 0.0, top: 0.0, right: page.width, bottom: page.height };
                let pdf = crate::render_region::viewports(&self.document, id, &[rect])?;
                render::figures(&pdf, &page, &layout.figures)?
            } else {
                vec![Vec::new(); layout.figures.len()]
            };
            if base == 0 {
                self.diagnostics.push(Diagnostic{page:None,stage:"render",code:"experimental-renderer",
                    message:"Pure Rust figure rendering needs visual inspection for font substitution, masks, blending and knockout groups.".into()});
            }
            let math: std::collections::BTreeMap<_, _> = layout
                .blocks
                .iter()
                .flat_map(|b| {
                    b.lines
                        .iter()
                        .chain(&b.caption)
                        .chain(b.table.iter().flat_map(|t| &t.rows).flatten().flat_map(|c| &c.lines))
                })
                .flat_map(|l| &l.spans)
                .filter_map(|s| s.math.as_ref())
                .map(|m| (m.image, m))
                .collect();
            if !math.is_empty() {
                let math: Vec<_> = math.into_values().collect();
                for (index, png) in crate::render_math::images(
                    &self.document,
                    id,
                    &math,
                    self.math_pixel_ratio,
                    self.limits.max_formula_pixels,
                )? {
                    images[index] = png;
                }
                if math.iter().any(|m| !m.labels.is_empty()) {
                    self.diagnostics.push(Diagnostic { page: Some(page.page), stage: "render", code: "math-font-fallback",
                        message: "Unembedded formula text is rasterized with the bundled Noto Sans CJK fallback; typography may differ from the producer font.".into() });
                }
            }
            for png in images {
                self.image_bytes += png.len();
                ResourceLimits::check("PNG bytes", self.image_bytes, Some(self.limits.max_png_bytes))?;
                self.images.push(png);
            }
        }
        for block in &mut layout.blocks {
            if let Some(index) = &mut block.image {
                *index += base;
            }
            for span in block
                .lines
                .iter_mut()
                .chain(&mut block.caption)
                .chain(block.table.iter_mut().flat_map(|t| &mut t.rows).flatten().flat_map(|c| &mut c.lines))
                .flat_map(|l| &mut l.spans)
            {
                if let Some(math) = &mut span.math {
                    math.image += base;
                }
            }
        }
        self.blocks.extend(layout.blocks);
        self.diagnostics.extend(layout.diagnostics);
        self.page_heights.push(page.height);
        self.next += 1;
        Ok(self.next)
    }
    pub fn finish(mut self) -> Result<ResultDocument, String> {
        if self.next != self.pages.len() {
            return Err("convert: pages remain unprocessed".into());
        }
        // Release the PDF object graph before allocating the exported HTML.
        drop(self.document);
        self.blocks = crate::document_layout::finish(self.blocks, &self.page_heights);
        let words = self
            .blocks
            .iter()
            .flat_map(|b| &b.lines)
            .flat_map(|l| {
                l.text()
                    .split(|c: char| !c.is_ascii_alphabetic() && c != '-')
                    .filter(|w| w.len() > 2 && !w.ends_with('-'))
                    .map(str::to_lowercase)
                    .collect::<Vec<_>>()
            })
            .collect();
        for block in &mut self.blocks {
            block.source_regions = crate::reading_order::source_regions(block);
            block.content = crate::normalize::with_words(&block.lines, &words);
            block.caption_content = crate::normalize::lines(&block.caption);
        }
        let html = html::document(&self.blocks, &self.images, &self.limits)?;
        let mut warnings = Vec::new();
        for diagnostic in &self.diagnostics {
            if !warnings.contains(&diagnostic.message) {
                warnings.push(diagnostic.message.clone());
            }
        }
        Ok(ResultDocument {
            html,
            pages: self.pages.len(),
            paragraphs: self.blocks.iter().filter(|b| b.kind == "paragraph").count(),
            images: self.images.len(),
            warnings,
            diagnostics: self.diagnostics,
            blocks: self.blocks,
        })
    }
}

pub fn convert(bytes: &[u8], password: Option<&str>) -> Result<ResultDocument, String> {
    let mut conversion = Conversion::new(bytes, password)?;
    while conversion.next < conversion.pages() {
        conversion.step()?;
    }
    conversion.finish()
}
