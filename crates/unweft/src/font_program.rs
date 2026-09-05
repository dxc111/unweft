use crate::pdf_io::{MAX_STREAM, resolve};
use lopdf::{Dictionary, Document};
use read_fonts::ps::type1::Type1Font;
use read_fonts::{FontRef, TableProvider};
use std::collections::HashMap;

pub fn type1(doc: &Document, font: &Dictionary) -> Option<Type1Font> {
    let descriptor = resolve(doc, font.get(b"FontDescriptor").ok()?).ok()?.as_dict().ok()?;
    let stream = resolve(doc, descriptor.get(b"FontFile").ok()?).ok()?.as_stream().ok()?;
    let data = stream.get_plain_content_with_limit(MAX_STREAM).ok()?;
    Type1Font::new(&data).ok()
}

pub fn names(doc: &Document, font: &Dictionary) -> Option<Vec<String>> {
    let font = type1(doc, font)?;
    let encoding = font.encoding()?;
    Some((0..=255).map(|code| encoding.glyph_name(code).unwrap_or("").into()).collect())
}

/// Recover Unicode from a verified embedded TrueType cmap, never from CID values.
pub fn unicode_by_gid(doc: &Document, font: &Dictionary) -> Option<HashMap<u32, String>> {
    let descriptor = resolve(doc, font.get(b"FontDescriptor").ok()?).ok()?.as_dict().ok()?;
    let stream = resolve(doc, descriptor.get(b"FontFile2").ok()?).ok()?.as_stream().ok()?;
    let bytes = stream.get_plain_content_with_limit(MAX_STREAM).ok()?;
    let font = FontRef::new(&bytes).ok()?;
    let cmap = font.cmap().ok()?;
    let (_, record, table) = cmap.best_subtable()?;
    if record.is_symbol() || record.is_mac_roman() {
        return None;
    }
    let mut result = HashMap::new();
    let mut ambiguous = std::collections::HashSet::new();
    let limits = read_fonts::tables::cmap::CmapIterLimits::default_for_font(&font);
    for (code, gid) in table.iter_with_limits(limits).take(1_000_000) {
        let Some(ch) = char::from_u32(code).filter(|c| !c.is_control()) else { continue };
        if gid.to_u32() != 0 {
            let id = gid.to_u32();
            let value = ch.to_string();
            if result.get(&id).is_some_and(|previous| previous != &value) {
                ambiguous.insert(id);
            }
            result.entry(id).or_insert(value);
        }
    }
    result.retain(|id, _| !ambiguous.contains(id));
    Some(result)
}
