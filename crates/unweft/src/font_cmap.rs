use crate::pdf_io::{MAX_STREAM, resolve};
use hayro_cmap::{BfString, CMap, CMapName, load_embedded};
use lopdf::{Document, Object};

pub fn predefined(name: &[u8]) -> Result<CMap, String> {
    match name {
        b"Identity-H" => Ok(CMap::identity_h()),
        b"Identity-V" => Ok(CMap::identity_v()),
        _ => load_embedded(CMapName::from_bytes(name))
            .and_then(|bytes| CMap::parse(bytes, load_embedded))
            .ok_or_else(|| format!("font: unsupported CMap {}", String::from_utf8_lossy(name))),
    }
}

pub fn parse(doc: &Document, object: &Object) -> Result<CMap, String> {
    match resolve(doc, object)? {
        Object::Name(name) => predefined(name),
        Object::Stream(stream) => {
            let bytes = stream.get_plain_content_with_limit(MAX_STREAM).map_err(|e| format!("font: {e}"))?;
            CMap::parse(&bytes, load_embedded).ok_or_else(|| "font: invalid CMap stream".into())
        }
        _ => Err("font: expected CMap name or stream".into()),
    }
}

pub fn unicode(map: &CMap, code: u32) -> Option<String> {
    map.lookup_bf_string(code).map(|value| match value {
        BfString::Char(ch) => ch.to_string(),
        BfString::String(text) => text,
    })
}

pub fn pdf_string(bytes: &[u8]) -> Result<String, String> {
    if bytes.starts_with(&[0xfe, 0xff]) {
        if !bytes.len().is_multiple_of(2) {
            return Err("text: odd UTF-16 ActualText length".into());
        }
        let units: Vec<u16> = bytes[2..].as_chunks::<2>().0.iter().copied().map(u16::from_be_bytes).collect();
        String::from_utf16(&units).map_err(|e| format!("text: {e}"))
    } else if bytes.starts_with(&[0xef, 0xbb, 0xbf]) {
        String::from_utf8(bytes[3..].to_vec()).map_err(|e| format!("text: {e}"))
    } else {
        lopdf::decode_text_string(&lopdf::Object::string_literal(bytes)).map_err(|e| format!("text: {e}"))
    }
}
