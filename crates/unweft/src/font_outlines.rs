use crate::{
    font_program,
    glyph_outline::Pen,
    pdf_io::{MAX_STREAM, resolve},
};
use lopdf::{Dictionary, Document};
use read_fonts::ps::type1::Type1Font;
use skrifa::{
    FontRef, GlyphId, MetadataProvider,
    instance::{LocationRef, Size},
    outline::DrawSettings,
};
use std::{collections::HashMap, sync::Arc};

pub enum Outlines {
    Type1(Box<Type1Font>, HashMap<String, GlyphId>),
    TrueType(Arc<Vec<u8>>),
    Cff(Arc<Vec<u8>>),
}

impl Outlines {
    pub fn read(doc: &Document, font: &Dictionary, composite: bool) -> Option<Self> {
        if let Some(data) = font_program::cff(doc, font) {
            return Some(Self::Cff(Arc::new(data)));
        }
        if composite {
            let descriptor = resolve(doc, font.get(b"FontDescriptor").ok()?).ok()?.as_dict().ok()?;
            let stream = resolve(doc, descriptor.get(b"FontFile2").ok()?).ok()?.as_stream().ok()?;
            let data = stream.get_plain_content_with_limit(MAX_STREAM).ok()?;
            FontRef::new(&data).ok()?;
            Some(Self::TrueType(Arc::new(data)))
        } else {
            let font = font_program::type1(doc, font)?;
            let names = font.glyph_names().map(|(gid, name)| (name.into(), gid)).collect();
            Some(Self::Type1(Box::new(font), names))
        }
    }

    /// Anonymous symbolic subsets sometimes number arbitrary outlines with ASCII
    /// glyph names. Empty font metadata cannot verify those names as Unicode.
    pub fn anonymous_symbolic(&self) -> bool {
        let Self::Type1(font, _) = self else { return false };
        let bbox = font.bbox();
        font.family_name().is_none()
            && font.full_name().is_none()
            && bbox.x_min == bbox.x_max
            && bbox.y_min == bbox.y_max
    }

    pub fn draw(&self, gid: u32, name: &str) -> Option<String> {
        Some(self.geometry(gid, name)?.path)
    }

    pub fn bounds(&self, gid: u32, name: &str) -> Option<crate::model::Rect> {
        self.geometry(gid, name)?.bounds
    }

    fn geometry(&self, gid: u32, name: &str) -> Option<Pen> {
        let mut pen = Pen::default();
        match self {
            Self::Type1(font, names) => {
                font.draw(*names.get(name)?, Some(1000.0), &mut pen).ok()?;
            }
            Self::TrueType(data) => {
                let font = FontRef::new(data).ok()?;
                font.outline_glyphs()
                    .get(GlyphId::new(gid))?
                    .draw(DrawSettings::unhinted(Size::new(1000.0), LocationRef::default()), &mut pen)
                    .ok()?;
            }
            Self::Cff(data) => {
                use read_fonts::ps::{cff::CffFontRef, string::Sid};
                let font = CffFontRef::new(data, 0, None).ok()?;
                let charset = font.charset()?;
                let glyph = if font.is_cid() {
                    charset.glyph_id(Sid::new(u16::try_from(gid).ok()?)).ok()?
                } else {
                    charset
                        .iter()
                        .find_map(|(g, s)| (font.string(s)? == name.as_bytes()).then_some(g))
                        .or_else(|| font.encoding()?.map(u8::try_from(gid).ok()?))?
                };
                let subfont = font.subfont(font.subfont_index(glyph)?, &[]).ok()?;
                font.draw(&subfont, glyph, &[], Some(1000.0), &mut pen).ok()?;
            }
        }
        (!pen.too_large).then_some(pen)
    }
}
