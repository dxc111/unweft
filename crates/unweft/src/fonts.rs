use crate::font_data;
use crate::{
    font_cmap,
    font_widths::Widths,
    pdf_io::{number, resolve},
};
use hayro_cmap::{CMap, CidFamily};
use lopdf::{Dictionary, Document, Object};

pub struct Font {
    pub embedded: bool,
    pub name: String,
    pub vertical: bool,
    pub bold: bool,
    pub italic: bool,
    pub widths: Widths,
    encoding: Option<CMap>,
    unicode: Option<CMap>,
    cid_unicode: Option<CMap>,
    simple: Vec<String>,
    gid_unicode: std::collections::HashMap<u32, String>,
    cid_to_gid: Option<Vec<u16>>,
    names: Vec<String>,
    outlines: Option<crate::font_outlines::Outlines>,
    anonymous_symbolic: bool,
    ink_cache: std::cell::RefCell<std::collections::HashMap<u32, Option<crate::model::Rect>>>,
}

pub struct Decoded {
    pub code: u32,
    pub cid: u32,
    pub bytes: usize,
    pub text: String,
    pub source: &'static str,
    pub outline: Option<crate::glyph_outline::Outline>,
}

impl Font {
    pub fn read(doc: &Document, dict: &Dictionary) -> Result<Self, String> {
        let name =
            String::from_utf8_lossy(dict.get(b"BaseFont").ok().and_then(|o| o.as_name().ok()).unwrap_or(b"Unknown"))
                .into_owned();
        let composite = dict.get(b"Subtype").ok().and_then(|o| o.as_name().ok()) == Some(b"Type0");
        let descendant = if composite {
            let descendants = resolve(doc, dict.get(b"DescendantFonts").map_err(|e| e.to_string())?)?
                .as_array()
                .map_err(|e| e.to_string())?;
            resolve(doc, descendants.first().ok_or("font: missing descendant font")?)?
                .as_dict()
                .map_err(|e| e.to_string())?
        } else {
            dict
        };
        let encoding = if composite {
            Some(font_cmap::parse(doc, dict.get(b"Encoding").map_err(|e| e.to_string())?)?)
        } else {
            None
        };
        let vertical =
            encoding.as_ref().is_some_and(|c| c.metadata().writing_mode == Some(hayro_cmap::WritingMode::Vertical));
        let unicode = dict.get(b"ToUnicode").ok().map(|o| font_cmap::parse(doc, o)).transpose()?;
        let family = encoding.as_ref().and_then(|c| c.metadata().character_collection.as_ref()).map(|c| &c.family);
        let ordering = descendant
            .get(b"CIDSystemInfo")
            .ok()
            .and_then(|o| resolve(doc, o).ok())
            .and_then(|o| o.as_dict().ok())
            .and_then(|d| d.get(b"Ordering").ok())
            .and_then(|o| o.as_str().ok());
        let map_name: Option<&[u8]> = match (family, ordering) {
            (Some(CidFamily::AdobeGB1), _) | (_, Some(b"GB1")) => Some(b"Adobe-GB1-UCS2"),
            (Some(CidFamily::AdobeCNS1), _) | (_, Some(b"CNS1")) => Some(b"Adobe-CNS1-UCS2"),
            (Some(CidFamily::AdobeJapan1), _) | (_, Some(b"Japan1")) => Some(b"Adobe-Japan1-UCS2"),
            (Some(CidFamily::AdobeKorea1), _) | (_, Some(b"Korea1")) => Some(b"Adobe-Korea1-UCS2"),
            _ => None,
        };
        let cid_unicode = map_name.map(font_cmap::predefined).transpose()?;
        let descriptor =
            descendant.get(b"FontDescriptor").ok().and_then(|o| resolve(doc, o).ok()).and_then(|o| o.as_dict().ok());
        let flags = descriptor.and_then(|d| d.get(b"Flags").ok()).and_then(|o| o.as_i64().ok()).unwrap_or(0);
        let weight = descriptor.and_then(|d| d.get(b"FontWeight").ok()).map(number).transpose()?.unwrap_or(400.0);
        let lower = name.to_lowercase();
        let names = if composite { Vec::new() } else { simple_names(doc, dict)? };
        let mut widths = Widths::read(doc, descendant, composite)?;
        let outlines = crate::font_outlines::Outlines::read(doc, descendant, composite);
        let anonymous_symbolic =
            unicode.is_none() && flags & 4 != 0 && outlines.as_ref().is_some_and(|o| o.anonymous_symbolic());
        let gid_unicode = if composite {
            crate::font_program::unicode_by_gid(doc, descendant).unwrap_or_default()
        } else {
            Default::default()
        };
        let cid_to_gid = descendant
            .get(b"CIDToGIDMap")
            .ok()
            .map(|o| resolve(doc, o))
            .transpose()?
            .and_then(|o| o.as_stream().ok())
            .map(|s| {
                s.get_plain_content_with_limit(crate::pdf_io::MAX_STREAM)
                    .map(|bytes| bytes.as_chunks::<2>().0.iter().copied().map(u16::from_be_bytes).collect())
                    .map_err(|e| format!("font: CIDToGIDMap {e}"))
            })
            .transpose()?;
        if widths.approximate {
            widths.standard(&name, &names);
        }
        Ok(Self {
            embedded: descriptor
                .is_some_and(|d| [b"FontFile".as_slice(), b"FontFile2", b"FontFile3"].iter().any(|key| d.has(key))),
            bold: lower.contains("bold") || lower.contains("black") || weight >= 700.0 || flags & (1 << 18) != 0,
            italic: lower.contains("italic") || lower.contains("oblique") || flags & (1 << 6) != 0,
            name,
            vertical,
            widths,
            encoding,
            unicode,
            cid_unicode,
            simple: names.iter().map(|n| glyph_name(n.as_bytes())).collect(),
            gid_unicode,
            cid_to_gid,
            names,
            outlines,
            anonymous_symbolic,
            ink_cache: Default::default(),
        })
    }

    pub fn ink(&self, decoded: &Decoded) -> Option<crate::model::Rect> {
        let outlines = self.outlines.as_ref()?;
        if let Some(rect) = self.ink_cache.borrow().get(&decoded.code) {
            return *rect;
        }
        let gid = self
            .cid_to_gid
            .as_ref()
            .map_or(decoded.cid, |map| map.get(decoded.cid as usize).copied().unwrap_or(0) as u32);
        let rect = outlines.bounds(gid, self.names.get(decoded.code as usize).map(String::as_str).unwrap_or(""));
        self.ink_cache.borrow_mut().insert(decoded.code, rect);
        rect
    }

    pub fn decode(&self, bytes: &[u8]) -> Decoded {
        let mut length = 1;
        let mut code = bytes[0] as u32;
        let mut cid = code;
        if let Some(map) = &self.encoding {
            let mut current = 0;
            let found = bytes.iter().take(4).enumerate().find_map(|(index, byte)| {
                current = (current << 8) | *byte as u32;
                map.lookup_cid_code(current, index as u8 + 1).map(|cid| (index + 1, current, cid))
            });
            if let Some((n, c, id)) = found {
                length = n;
                code = c;
                cid = id;
            } else {
                return Decoded {
                    code,
                    cid,
                    bytes: 1,
                    text: "\u{fffd}".into(),
                    source: "unmapped-code",
                    outline: None,
                };
            }
        }
        let (mut text, mut source) = if let Some(text) = self.unicode.as_ref().and_then(|m| font_cmap::unicode(m, code))
        {
            (text, "ToUnicode")
        } else if let Some(text) = self.cid_unicode.as_ref().and_then(|m| font_cmap::unicode(m, cid)) {
            (text, "Adobe-CID")
        } else if let Some(text) = self
            .gid_unicode
            .get(&self.cid_to_gid.as_ref().map_or(cid, |map| map.get(cid as usize).copied().unwrap_or(0) as u32))
        {
            (text.clone(), "embedded-cmap")
        } else if let Some(text) = self.simple.get(code as usize).filter(|s| !s.is_empty()) {
            (text.clone(), "font-encoding")
        } else {
            ("\u{fffd}".into(), "unmapped-unicode")
        };
        let outline = if self.anonymous_symbolic || source.starts_with("unmapped") {
            let gid = self.cid_to_gid.as_ref().map_or(cid, |map| map.get(cid as usize).copied().unwrap_or(0) as u32);
            self.outlines
                .as_ref()
                .and_then(|o| o.draw(gid, self.names.get(code as usize).map(String::as_str).unwrap_or("")))
                .map(|path| crate::glyph_outline::Outline {
                    path,
                    width: self.widths.get(cid),
                    ascent: self.widths.ascent,
                    descent: self.widths.descent,
                })
        } else {
            None
        };
        if outline.is_some() {
            text = "\u{fffc}".into();
            source = "glyph-outline";
        } else if self.anonymous_symbolic {
            text = "\u{fffd}".into();
            source = "unmapped-unicode";
        }
        Decoded { code, cid, bytes: length, text, source, outline }
    }
}

fn simple_names(doc: &Document, dict: &Dictionary) -> Result<Vec<String>, String> {
    let encoding = dict.get(b"Encoding").ok().map(|o| resolve(doc, o)).transpose()?;
    let encdict = encoding.and_then(|o| o.as_dict().ok());
    let name = encoding
        .and_then(|o| o.as_name().ok())
        .or_else(|| encdict.and_then(|d| d.get(b"BaseEncoding").ok()).and_then(|o| o.as_name().ok()));
    let font = dict.get(b"BaseFont").ok().and_then(|o| o.as_name().ok()).unwrap_or(b"");
    let base = match name {
        Some(b"WinAnsiEncoding") => Some("WIN_ANSI_ENCODING"),
        Some(b"MacRomanEncoding") => Some("MAC_ROMAN_ENCODING"),
        Some(b"MacExpertEncoding") => Some("MAC_EXPERT_ENCODING"),
        Some(b"StandardEncoding") => Some("STANDARD_ENCODING"),
        None if font.ends_with(b"Symbol") => Some("SYMBOL_ENCODING"),
        None if std::str::from_utf8(font).ok().is_some_and(|n| font_data::standard_metrics(n).is_some()) => {
            Some("STANDARD_ENCODING")
        }
        _ => None,
    };
    let mut values = base.map_or_else(
        || crate::font_program::names(doc, dict).unwrap_or_else(|| vec![String::new(); 256]),
        |base| font_data::ENCODINGS[base].clone(),
    );
    if let Some(diffs) = encdict.and_then(|d| d.get(b"Differences").ok()) {
        let mut code = 0usize;
        for object in resolve(doc, diffs)?.as_array().map_err(|e| e.to_string())? {
            match object {
                Object::Integer(n) if (0..256).contains(n) => code = *n as usize,
                Object::Name(name) if code < 256 => {
                    values[code] = String::from_utf8_lossy(name).into_owned();
                    code += 1;
                }
                _ => return Err("font: invalid encoding Differences".into()),
            }
        }
    }
    Ok(values)
}

fn glyph_name(name: &[u8]) -> String {
    // Adobe glyph naming: suffixes mark variants; underscores compose glyphs.
    let name = name.split(|b| *b == b'.').next().unwrap_or(name);
    if name.contains(&b'_') {
        return name.split(|b| *b == b'_').map(glyph_name).collect();
    }
    if let Some(value) = std::str::from_utf8(name).ok().and_then(|n| font_data::DINGBATS.get(n)) {
        return value.clone();
    }
    if let Some(value) = std::str::from_utf8(name).ok().and_then(|n| font_data::GLYPHS.get(n)) {
        return value.clone();
    }
    let text = String::from_utf8_lossy(name);
    if let Some(hex) = text.strip_prefix("uni").filter(|s| s.len() % 4 == 0) {
        let units: Option<Vec<u16>> =
            hex.as_bytes().chunks(4).map(|s| u16::from_str_radix(std::str::from_utf8(s).ok()?, 16).ok()).collect();
        return units.and_then(|u| String::from_utf16(&u).ok()).unwrap_or_default();
    }
    text.strip_prefix('u')
        .and_then(|s| u32::from_str_radix(s, 16).ok())
        .and_then(char::from_u32)
        .map(|c| c.to_string())
        .unwrap_or_default()
}
