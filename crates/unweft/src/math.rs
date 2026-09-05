use crate::{
    lines::{self, Line},
    model::{PageEvidence, Point, Rect},
};
use serde::Serialize;

#[derive(Clone, Debug, Serialize)]
pub struct MathSpan {
    pub rect: Rect,
    pub image: usize,
    pub baseline: f32,
    pub size: f32,
    pub display: bool,
    pub labels: Vec<Label>,
}

#[derive(Clone, Debug, Serialize)]
pub struct Label {
    pub text: String,
    pub x: f32,
    pub y: f32,
    pub size: f32,
    pub color: String,
}

pub struct Region {
    pub rect: Rect,
    pub glyphs: Vec<usize>,
    pub baseline: f32,
    pub size: f32,
    pub display: bool,
}

/// Use a single layout placeholder while retaining the original glyph evidence.
/// The placeholder is never exposed as a replacement for the mathematical text.
pub fn prepare(page: &PageEvidence, original: Vec<Line>, gutter: Option<f32>) -> (Vec<Line>, Vec<Region>) {
    let excluded: Vec<_> = crate::tables::detect(page, &original)
        .iter()
        .map(|t| t.rect)
        .chain(crate::figures::painted(page, &original).iter().filter(|f| f.caption.is_some()).map(|f| f.rect))
        .collect();
    let mut sizes: Vec<_> = page
        .glyphs
        .iter()
        .filter(|g| !g.invisible && g.output_text().chars().any(char::is_alphanumeric))
        .map(|g| g.style.size)
        .collect();
    sizes.sort_by(f32::total_cmp);
    let body = sizes.get(sizes.len() / 2).copied().unwrap_or(12.0).max(1.0);
    let mut regions = crate::math_display::detect(page, &original, &excluded, body, gutter);
    regions.extend(crate::math_inline::detect(page, &excluded, &regions, body));
    if regions.is_empty() {
        return (original, regions);
    }
    let mut working = page.clone();
    for region in &mut regions {
        region.glyphs.sort_unstable();
        region.glyphs.dedup();
        region.rect = region.rect.union(
            region
                .glyphs
                .iter()
                .map(|&i| page.glyphs[i].ink.unwrap_or(page.glyphs[i].rect))
                .reduce(Rect::union)
                .unwrap(),
        );
        // Include rule antialiasing and nearby operator paths, without absorbing a figure.
        let anchor = region.rect;
        for visual in &page.visuals {
            if visual.kind == "path" && crate::math_display::contained(visual.rect, anchor, body * 0.5) {
                region.rect = region.rect.union(visual.rect);
            }
        }
        for &i in &region.glyphs {
            working.glyphs[i].suppressed = true;
        }
        let mut proxy = page.glyphs[region.glyphs[0]].clone();
        proxy.text = "\u{fffc}".into();
        proxy.replacement = None;
        proxy.outline = None;
        proxy.rect = region.rect;
        proxy.origin = Point { x: region.rect.left, y: region.baseline };
        proxy.advance = Point { x: region.rect.width(), y: 0.0 };
        proxy.style.size = region.size;
        proxy.style.bold = false;
        proxy.style.italic = false;
        proxy.style.font = "pdf-math".into();
        working.glyphs.push(proxy);
    }
    let mut lines = lines::form_in_columns(&working, gutter);
    for line in &mut lines {
        for span in &mut line.spans {
            let Some(&index) = span.glyphs.first() else {
                continue;
            };
            let Some(i) = index.checked_sub(page.glyphs.len()) else {
                continue;
            };
            let region = &regions[i];
            span.glyphs = region.glyphs.clone();
            span.sources = region.glyphs.iter().map(|&g| page.glyphs[g].source.clone()).collect();
            span.text = region.glyphs.iter().map(|&g| page.glyphs[g].output_text()).collect();
            span.script = 0;
            span.math = Some(MathSpan {
                rect: region.rect,
                image: i,
                baseline: region.baseline,
                size: region.size,
                display: region.display,
                labels: region
                    .glyphs
                    .iter()
                    .map(|&i| &page.glyphs[i])
                    .filter(|g| {
                        !g.font_embedded && g.output_text().chars().any(|c| matches!(c as u32, 0x3400..=0x9fff))
                    })
                    .map(|g| Label {
                        text: g.output_text().into(),
                        x: g.origin.x,
                        y: g.origin.y,
                        size: g.style.size,
                        color: g.style.color.clone(),
                    })
                    .collect(),
            });
        }
    }
    join_inline(&mut lines, gutter, body);
    (lines, regions)
}

fn join_inline(lines: &mut Vec<Line>, gutter: Option<f32>, body: f32) {
    // Different column baselines can put adjacent parts of a sentence in separate
    // temporary rows. Rejoin only close neighbors anchored by an inline formula.
    loop {
        let pair = lines.iter().enumerate().find_map(|(i, left)| {
            lines.iter().enumerate().find_map(|(j, right)| {
                let gap = right.rect.left - left.rect.right;
                (i != j
                    && !left.ocr
                    && !right.ocr
                    && !left.rotated
                    && !right.rotated
                    && gap >= 0.0
                    && gap < body * 1.3
                    && (left.baseline - right.baseline).abs() < body * 0.2
                    && !gutter.is_some_and(|x| left.rect.right <= x && right.rect.left >= x)
                    && left.spans.iter().chain(&right.spans).any(|s| s.math.as_ref().is_some_and(|m| !m.display))
                    && left.spans.iter().chain(&right.spans).all(|s| s.math.as_ref().is_none_or(|m| !m.display)))
                .then_some((i, j))
            })
        });
        let Some((i, j)) = pair else {
            break;
        };
        let right = lines.remove(j);
        let left = &mut lines[if j < i { i - 1 } else { i }];
        left.rect = left.rect.union(right.rect);
        left.spans.extend(right.spans);
    }
}
