use crate::{
    extract::Extractor,
    model::{Glyph, Point, Source, Style},
};
use lopdf::ObjectId;

impl Extractor<'_> {
    pub fn show(&mut self, bytes: &[u8], source: ObjectId, operation: usize) -> Result<(), String> {
        let font = self.state.font.clone().ok_or("text: showing text without a font")?;
        let mut offset = 0;
        while offset < bytes.len() {
            if self.page.glyphs.len() >= 100_000 {
                return Err("text: page glyph budget exceeded".into());
            }
            let decoded = font.decode(&bytes[offset..]);
            let width = font.widths.get(decoded.cid) / 1000.0 * self.state.size;
            let spacing = self.state.char_space
                + if decoded.bytes == 1 && decoded.code == 32 { self.state.word_space } else { 0.0 };
            let (dx, dy, offset_x, offset_y) = if font.vertical {
                let [advance, x, y] = font.widths.vertical(decoded.cid);
                (
                    0.0,
                    advance / 1000.0 * self.state.size + spacing,
                    -x / 1000.0 * self.state.size * self.state.horizontal,
                    -y / 1000.0 * self.state.size,
                )
            } else {
                ((width + spacing) * self.state.horizontal, 0.0, 0.0, 0.0)
            };
            let transform = self.state.ctm.concat(self.text_matrix.translate(offset_x, offset_y));
            let origin = transform.point(0.0, self.state.rise);
            let end = transform.point(dx, dy + self.state.rise);
            if (end.y - origin.y).abs() > (end.x - origin.x).abs() * 0.2 || end.x < origin.x {
                self.warn(
                    "layout",
                    "text-direction",
                    "Rotated or reversed text is retained; its geometric reading order needs inspection.",
                );
            }
            let vertical = transform.point(0.0, self.state.rise + self.state.size);
            let size = (vertical.x - origin.x).hypot(vertical.y - origin.y);
            let rect = transform.rect(
                0.0,
                font.widths.descent / 1000.0 * self.state.size + self.state.rise,
                width * self.state.horizontal,
                font.widths.ascent / 1000.0 * self.state.size + self.state.rise,
            );
            if ![origin.x, origin.y, end.x, end.y, size, rect.left, rect.top, rect.right, rect.bottom]
                .iter()
                .all(|n| n.is_finite())
            {
                return Err("text: non-finite text geometry".into());
            }
            if decoded.source.starts_with("unmapped") {
                self.warn(
                    "text",
                    "unmapped-unicode",
                    "Some character codes have no verified Unicode mapping; replacement characters are retained.",
                );
            }
            if decoded.outline.is_some() {
                self.warn("text", "glyph-outline", "Some fonts contain no reliable Unicode mapping. Their original outlines are displayed; those glyphs are not searchable text.");
            }
            if size > 0.01 && rect.overlaps(self.state.clip, 0.0) {
                let color = self.state.fill;
                let ink = font.ink(&decoded).map(|r| {
                    let scale = self.state.size / 1000.0;
                    transform.rect(
                        r.left * scale * self.state.horizontal,
                        r.top * scale + self.state.rise,
                        r.right * scale * self.state.horizontal,
                        r.bottom * scale + self.state.rise,
                    )
                });
                self.page.glyphs.push(Glyph {
                    font_embedded: font.embedded,
                    text: decoded.text,
                    replacement: None,
                    suppressed: false,
                    code: decoded.code,
                    decoding: decoded.source.into(),
                    origin,
                    advance: Point { x: end.x - origin.x, y: end.y - origin.y },
                    rect,
                    ink,
                    style: Style {
                        size,
                        bold: font.bold,
                        italic: font.italic,
                        color: format!(
                            "#{:02x}{:02x}{:02x}",
                            (color[0].clamp(0.0, 1.0) * 255.0) as u8,
                            (color[1].clamp(0.0, 1.0) * 255.0) as u8,
                            (color[2].clamp(0.0, 1.0) * 255.0) as u8
                        ),
                        font: font.name.clone(),
                    },
                    source: Source {
                        page: self.page.page,
                        object: source,
                        operation,
                        character: self.page.glyphs.len(),
                    },
                    mcid: self.marks.iter().rev().find_map(|m| m.mcid),
                    invisible: self.state.render_mode == 3,
                    outline: decoded.outline,
                });
            }
            self.text_matrix = self.text_matrix.translate(dx, dy);
            offset += decoded.bytes;
        }
        Ok(())
    }
}
