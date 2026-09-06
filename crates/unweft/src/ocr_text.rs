use crate::model::PageEvidence;

/// Recognize a repeated hidden-layer delimiter pair, not arbitrary private-use text.
pub fn normalize(page: &mut PageEvidence) -> bool {
    let paired = page
        .glyphs
        .windows(3)
        .filter(|g| {
            g.iter().all(|g| g.invisible)
                && g[1].text == "\u{e5d2}"
                && g[2].text == "\u{e5cf}"
                && g.windows(2)
                    .all(|g| (g[0].origin.x - g[1].origin.x).abs() < 0.1 && (g[0].origin.y - g[1].origin.y).abs() < 0.1)
        })
        .count()
        >= 3;
    for glyph in page.glyphs.iter_mut().filter(|g| g.invisible && !g.suppressed && g.replacement.is_none()) {
        let text = if paired {
            match glyph.text.as_str() {
                "\u{e5d2}" | "\u{e5cf}" => String::new(),
                "\u{e5e5}" | "\u{e5ce}" => " ".into(),
                _ => ascii_width(&glyph.text),
            }
        } else {
            ascii_width(&glyph.text)
        };
        if text != glyph.text {
            glyph.replacement = Some(text);
        }
    }
    paired
}

fn ascii_width(text: &str) -> String {
    text.chars()
        .map(|c| match c as u32 {
            0xff01..=0xff5e => char::from_u32(c as u32 - 0xfee0).unwrap(),
            _ => c,
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::*;
    fn glyph(text: &str, y: f32) -> Glyph {
        Glyph {
            font_embedded: false,
            ink: None,
            text: text.into(),
            replacement: None,
            suppressed: false,
            code: 0,
            decoding: "ToUnicode".into(),
            origin: Point { x: 10.0, y },
            advance: Point { x: 8.0, y: 0.0 },
            rect: Rect::default(),
            style: Style { size: 8.0, bold: false, italic: false, color: "#000000".into(), font: "Fixture".into() },
            source: Source { page: 0, object: (1, 0), operation: 0, character: 0 },
            mcid: None,
            invisible: true,
            outline: None,
        }
    }
    #[test]
    fn delimiter_signature_preserves_raw_codes_and_does_not_guess_other_pua() {
        let mut page = PageEvidence {
            page: 0,
            width: 600.0,
            height: 800.0,
            glyphs: Vec::new(),
            visuals: Vec::new(),
            segments: Vec::new(),
            structure: Default::default(),
        };
        for y in [10.0, 20.0, 30.0] {
            for t in ["Ａ", "\u{e5d2}", "\u{e5cf}"] {
                page.glyphs.push(glyph(t, y));
            }
        }
        page.glyphs.push(glyph("\u{e5e5}", 40.0));
        page.glyphs.push(glyph("\u{e100}", 40.0));
        assert!(normalize(&mut page));
        assert_eq!(page.glyphs.iter().map(Glyph::output_text).collect::<String>(), "AAA \u{e100}");
        assert_eq!(page.glyphs[1].text, "\u{e5d2}");
        let mut other = PageEvidence { glyphs: vec![glyph("\u{e5e5}", 0.0)], ..page };
        assert!(!normalize(&mut other));
        assert_eq!(other.glyphs[0].output_text(), "\u{e5e5}");
    }
}
