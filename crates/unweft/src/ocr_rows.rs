use crate::model::Glyph;

/// OCR font sizes describe individual recognition boxes, not typographic runs.
pub fn group(mut ids: Vec<usize>, glyphs: &[Glyph], body: f32) -> Vec<Vec<usize>> {
    ids.sort_by(|&a, &b| glyphs[b].style.size.total_cmp(&glyphs[a].style.size));
    let mut rows: Vec<Vec<usize>> = Vec::new();
    for i in ids {
        let glyph = &glyphs[i];
        let tolerance = body * if glyph.style.size < body * 0.5 { 0.85 } else { 0.6 };
        let nearest = rows
            .iter()
            .enumerate()
            .filter_map(|(n, row)| {
                let distance = (glyphs[row[0]].origin.y - glyph.origin.y).abs();
                (distance < tolerance).then_some((n, distance))
            })
            .min_by(|a, b| a.1.total_cmp(&b.1));
        if let Some((n, _)) = nearest {
            rows[n].push(i);
        } else {
            rows.push(vec![i]);
        }
    }
    rows
}
