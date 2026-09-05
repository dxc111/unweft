use crate::{
    extract, html,
    model::Diagnostic,
    open_document, render,
    semantic::{self, Block},
};
use hayro::hayro_syntax::Pdf;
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
    pdf: Option<Pdf>,
    pages: Vec<ObjectId>,
    next: usize,
    blocks: Vec<Block>,
    images: Vec<Vec<u8>>,
    diagnostics: Vec<Diagnostic>,
    image_bytes: usize,
    glyph_count: usize,
    page_heights: Vec<f32>,
}

impl Conversion {
    pub fn new(bytes: &[u8], password: Option<&str>) -> Result<Self, String> {
        let document = open_document(bytes, password)?;
        for object in document.objects.values() {
            if let Ok(stream) = object.as_stream()
                && stream.dict.get(b"Subtype").ok().and_then(|o| o.as_name().ok()) == Some(b"Image")
            {
                crate::budgets::image(&stream.dict)?;
            }
        }
        let pages = document.get_pages().into_values().collect();
        Ok(Self {
            document,
            pdf: None,
            pages,
            next: 0,
            blocks: Vec::new(),
            images: Vec::new(),
            diagnostics: Vec::new(),
            image_bytes: 0,
            glyph_count: 0,
            page_heights: Vec::new(),
        })
    }
    pub fn pages(&self) -> usize {
        self.pages.len()
    }
    pub fn step(&mut self) -> Result<usize, String> {
        let Some(&id) = self.pages.get(self.next) else {
            return Ok(self.next);
        };
        let (page, diagnostics) = extract::page(&self.document, id, self.next)?;
        self.glyph_count += page.glyphs.len();
        if self.glyph_count > 1_000_000 {
            return Err("text: document exceeds one million glyphs".into());
        }
        self.diagnostics.extend(diagnostics);
        let mut layout = semantic::page(&page);
        let base = self.images.len();
        if !layout.figures.is_empty() {
            if base + layout.figures.len() > 500 {
                return Err("render: document exceeds 500 figures".into());
            }
            if self.pdf.is_none() {
                // Render the same resolved, decrypted objects used for extraction.
                // Reopening the producer bytes can silently decode a different stream.
                let mut source = Vec::new();
                self.document.save_to(&mut source).map_err(|e| format!("render-source: {e}"))?;
                self.pdf = Some(Pdf::new(std::sync::Arc::new(source)).map_err(|e| format!("render-load: {e:?}"))?);
                self.diagnostics.push(Diagnostic{page:None,stage:"render",code:"experimental-renderer",
                    message:"Pure Rust figure rendering needs visual inspection for font substitution, masks, blending and knockout groups.".into()});
            }
            for png in render::figures(self.pdf.as_ref().unwrap(), &page, &layout.figures)? {
                self.image_bytes += png.len();
                if self.image_bytes > 24 * 1024 * 1024 {
                    return Err("render: PNG output exceeds 24 MiB".into());
                }
                self.images.push(png);
            }
        }
        for block in &mut layout.blocks {
            if let Some(index) = &mut block.image {
                *index += base;
            }
            for span in block.lines.iter_mut().chain(&mut block.caption).flat_map(|l| &mut l.spans) {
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
        self.blocks = crate::document_layout::finish(self.blocks, &self.page_heights);
        for block in &mut self.blocks {
            block.content = crate::normalize::lines(&block.lines);
            block.caption_content = crate::normalize::lines(&block.caption);
        }
        let html = html::document(&self.blocks, &self.images)?;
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
