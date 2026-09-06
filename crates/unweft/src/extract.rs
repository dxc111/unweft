use crate::{
    fonts::Font,
    model::*,
    pdf_io,
    state::{Mark, State},
};
use lopdf::{Dictionary, Document, Object, ObjectId, content::Operation};
use std::{collections::HashMap, rc::Rc};

pub(crate) struct Extractor<'a> {
    pub doc: &'a Document,
    pub page: PageEvidence,
    pub state: State,
    pub stack: Vec<State>,
    pub stack_floor: usize,
    pub marks_floor: usize,
    pub text_matrix: Matrix,
    pub line_matrix: Matrix,
    pub marks: Vec<Mark>,
    pub fonts: HashMap<ObjectId, Rc<Font>>,
    pub path: crate::path::Path,
    pub pending_clip: bool,
    pub operations: usize,
    pub image_pixels: u64,
    pub limits: &'a crate::ResourceLimits,
    pub diagnostics: Vec<Diagnostic>,
}

impl<'a> Extractor<'a> {
    pub fn warn(&mut self, stage: &'static str, code: &'static str, message: impl Into<String>) {
        if self.diagnostics.iter().any(|d| d.code == code) {
            return;
        }
        self.diagnostics.push(Diagnostic { page: Some(self.page.page), stage, code, message: message.into() });
    }

    pub fn font(&mut self, resources: &Dictionary, name: &[u8]) -> Result<(), String> {
        let object = pdf_io::resource(self.doc, resources, b"Font", name)?;
        let id = object.as_reference().ok();
        if let Some(font) = id.and_then(|id| self.fonts.get(&id)).cloned() {
            self.state.font = Some(font);
            return Ok(());
        }
        let dict = pdf_io::resolve(self.doc, object)?.as_dict().map_err(|e| e.to_string())?;
        let font = Rc::new(Font::read(self.doc, dict)?);
        if font.widths.approximate {
            self.warn("text", "estimated-widths", "Font widths are estimated; inspect spacing and reading order.");
        }
        if let Some(id) = id {
            self.fonts.insert(id, font.clone());
        }
        self.state.font = Some(font);
        Ok(())
    }

    pub fn process(
        &mut self,
        ops: &[Operation],
        resources: &Dictionary,
        source: ObjectId,
        depth: usize,
    ) -> Result<(), String> {
        if depth > 32 {
            return Err("content: Form nesting exceeds 32".into());
        }
        for (index, op) in ops.iter().enumerate() {
            self.operations += 1;
            if self.operations > 500_000 {
                return Err("content: operation budget exceeded".into());
            }
            self.operation(op, resources, source, index, depth)?;
            if self.page.glyphs.len() > 100_000
                || self.page.visuals.len() > 20_000
                || self.page.segments.len() > 100_000
                || self.path.segments.len() > 100_000
            {
                return Err("content: page extraction budget exceeded".into());
            }
        }
        Ok(())
    }

    pub fn xobject(&mut self, resources: &Dictionary, name: &[u8], depth: usize) -> Result<(), String> {
        let object = pdf_io::resource(self.doc, resources, b"XObject", name)?;
        let id = object.as_reference().unwrap_or((0, 0));
        let stream = pdf_io::resolve(self.doc, object)?.as_stream().map_err(|e| e.to_string())?;
        match stream.dict.get(b"Subtype").ok().and_then(|o| o.as_name().ok()) {
            Some(b"Image") => {
                self.check_image(&stream.dict)?;
                self.visual(self.state.ctm.rect(0.0, 0.0, 1.0, 1.0), "image", id);
            }
            Some(b"Form") => {
                let saved = self.state.clone();
                let saved_text = (self.text_matrix, self.line_matrix);
                let saved_path = std::mem::take(&mut self.path);
                let saved_clip = self.pending_clip;
                self.pending_clip = false;
                let stack_depth = self.stack.len();
                let marks_depth = self.marks.len();
                let saved_floor = (self.stack_floor, self.marks_floor);
                self.stack_floor = stack_depth;
                self.marks_floor = marks_depth;
                if let Ok(matrix) = stream.dict.get(b"Matrix") {
                    self.state.ctm = self.state.ctm.concat(pdf_io::matrix(matrix)?);
                }
                if let Ok(bounds) = stream.dict.get(b"BBox") {
                    let b = pdf_io::numbers(bounds)?;
                    if b.len() != 4 {
                        return Err("content: invalid Form BBox".into());
                    }
                    self.state.clip =
                        self.state.clip.intersection(self.state.ctm.rect(b[0], b[1], b[2], b[3])).unwrap_or_default();
                }
                let local = stream.dict.get(b"Resources").ok().map(|o| pdf_io::resolve(self.doc, o)).transpose()?;
                let resources = local.and_then(|o| o.as_dict().ok()).unwrap_or(resources);
                let bytes =
                    stream.get_plain_content_with_limit(pdf_io::MAX_STREAM).map_err(|e| format!("form: {e}"))?;
                self.process(&pdf_io::operations(&bytes)?.operations, resources, id, depth + 1)?;
                if self.stack.len() != stack_depth || self.marks.len() != marks_depth {
                    return Err("content: unbalanced Form state".into());
                }
                self.state = saved;
                (self.text_matrix, self.line_matrix) = saved_text;
                (self.stack_floor, self.marks_floor) = saved_floor;
                self.path = saved_path;
                self.pending_clip = saved_clip;
            }
            _ => return Err("content: unsupported XObject subtype".into()),
        }
        Ok(())
    }

    pub fn visual(&mut self, rect: Rect, kind: &str, object: ObjectId) {
        if let Some(rect) = rect.intersection(self.state.clip) {
            self.page.visuals.push(Visual {
                rect,
                kind: kind.into(),
                object,
                paint_order: self.operations,
                filled_rect: false,
            });
        }
    }
    pub fn check_image(&mut self, dict: &Dictionary) -> Result<(), String> {
        self.image_pixels += crate::budgets::image(dict, self.limits.max_decoded_image_pixels)?;
        if self.image_pixels > self.limits.max_page_image_pixels as u64 {
            return Err(format!("render: page image pixels exceed configured {}", self.limits.max_page_image_pixels));
        }
        Ok(())
    }
}

pub fn page(doc: &Document, id: ObjectId, index: usize) -> Result<(PageEvidence, Vec<Diagnostic>), String> {
    page_with_limits(doc, id, index, &crate::ResourceLimits::default())
}

pub fn page_with_limits(
    doc: &Document,
    id: ObjectId,
    index: usize,
    limits: &crate::ResourceLimits,
) -> Result<(PageEvidence, Vec<Diagnostic>), String> {
    let (transform, width, height) = pdf_io::page_geometry(doc, id)?;
    let resources = pdf_io::inherited(doc, id, b"Resources")?.unwrap_or(Object::Dictionary(Dictionary::new()));
    let resources = resources.as_dict().map_err(|e| e.to_string())?;
    let mut extractor = Extractor {
        doc,
        page: PageEvidence {
            page: index,
            width,
            height,
            glyphs: Vec::new(),
            visuals: Vec::new(),
            segments: Vec::new(),
            structure: HashMap::new(),
        },
        state: State::new(transform, width, height),
        stack: Vec::new(),
        stack_floor: 0,
        marks_floor: 0,
        text_matrix: Matrix::default(),
        line_matrix: Matrix::default(),
        marks: Vec::new(),
        fonts: HashMap::new(),
        path: crate::path::Path::default(),
        pending_clip: false,
        operations: 0,
        image_pixels: 0,
        limits,
        diagnostics: Vec::new(),
    };
    let dictionary = doc.get_dictionary(id).map_err(|e| e.to_string())?;
    if let Ok(contents) = dictionary.get(b"Contents") {
        let bytes = pdf_io::content(doc, contents)?;
        extractor.process(&pdf_io::operations(&bytes)?.operations, resources, id, 0)?;
    }
    if !extractor.marks.is_empty() {
        return Err("content: unbalanced marked content".into());
    }
    if crate::ocr_text::normalize(&mut extractor.page) {
        extractor.warn("text","ocr-layout-markers","Repeated hidden OCR delimiters are converted to whitespace; original private-use codes remain in glyph evidence.");
    }
    if !extractor.stack.is_empty() {
        extractor.warn(
            "content",
            "unclosed-page-state",
            "An unclosed graphics save is discarded at the page boundary.",
        );
    }
    if dictionary.has(b"Annots") {
        extractor.warn("extract", "annotations", "Annotations are not exported independently.");
    }
    if extractor.page.glyphs.is_empty() {
        extractor.warn("text", "no-text", "No extractable text; OCR is not implemented.");
    }
    match crate::structure::roles(doc, id, &extractor.page) {
        Ok(roles) => extractor.page.structure = roles,
        Err(message) => extractor.warn("layout", "structure-fallback", message),
    }
    Ok((extractor.page, extractor.diagnostics))
}
