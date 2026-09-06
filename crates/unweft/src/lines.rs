use crate::model::{Glyph, PageEvidence, Rect, Source, Style};
use serde::Serialize;

#[derive(Clone, Debug, Serialize)]
pub struct Span {
    pub text: String,
    pub style: Style,
    pub glyphs: Vec<usize>,
    pub sources: Vec<Source>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub outline: Option<crate::glyph_outline::Outline>,
    pub script: i8,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub math: Option<crate::math::MathSpan>,
}

#[derive(Clone, Debug, Serialize)]
pub struct Line {
    pub rect: Rect,
    pub baseline: f32,
    pub spans: Vec<Span>,
    pub size: f32,
    pub rotated: bool,
    pub ocr: bool,
}

impl Line {
    pub fn text(&self) -> String {
        self.spans.iter().map(|s| s.text.as_str()).collect()
    }
    pub fn bold(&self) -> bool {
        let total: usize = self.spans.iter().map(|s| s.text.chars().count()).sum();
        let bold: usize = self.spans.iter().filter(|s| s.style.bold).map(|s| s.text.chars().count()).sum();
        bold * 2 > total
    }
}

/// Keep rows split at wide gaps. Region ordering can still separate columns.
pub fn geometry(page: &PageEvidence) -> (Vec<Line>, Option<f32>) {
    form_geometry(page, None)
}

pub fn form_in_columns(page: &PageEvidence, gutter: Option<f32>) -> Vec<Line> {
    form_geometry(page, Some(gutter)).0
}

fn form_geometry(page: &PageEvidence, known_gutter: Option<Option<f32>>) -> (Vec<Line>, Option<f32>) {
    let mut indices: Vec<usize> =
        page.glyphs.iter().enumerate().filter(|(_, g)| !g.output_text().is_empty()).map(|(i, _)| i).collect();
    let (rotated, mut indices): (Vec<usize>, Vec<usize>) = indices.drain(..).partition(|&i| {
        let a = page.glyphs[i].advance;
        a.y.abs() > a.x.abs() * 0.2 || a.x < 0.0
    });
    let ocr = indices.iter().filter(|&&i| page.glyphs[i].invisible).count() * 2 > indices.len();
    let mut sizes: Vec<f32> = indices
        .iter()
        .filter(|&&i| page.glyphs[i].output_text().chars().any(char::is_alphanumeric))
        .map(|&i| page.glyphs[i].style.size)
        .collect();
    sizes.sort_by(f32::total_cmp);
    let body = sizes.get(if ocr { sizes.len() * 85 / 100 } else { sizes.len() / 2 }).copied().unwrap_or(12.0);
    let broad_ocr = ocr && body > sizes.get(sizes.len() / 2).copied().unwrap_or(body) * 1.4;
    let mut rows = if broad_ocr { crate::ocr_rows::group(indices.clone(), &page.glyphs, body) } else { Vec::new() };
    if !broad_ocr {
        let mut small: Vec<usize> =
            indices.iter().copied().filter(|&i| page.glyphs[i].style.size < body * 0.72).collect();
        small.sort_by(|&a, &b| page.glyphs[b].style.size.total_cmp(&page.glyphs[a].style.size));
        indices.retain(|&i| page.glyphs[i].style.size >= body * 0.72);
        indices.sort_by(|a, b| page.glyphs[*a].origin.y.total_cmp(&page.glyphs[*b].origin.y));
        for index in indices {
            let glyph = &page.glyphs[index];
            let row = rows.iter_mut().rev().take(5).find(|row| {
                let first = row
                    .iter()
                    .map(|&i| &page.glyphs[i])
                    .filter(|g| (g.style.size - glyph.style.size).abs() < glyph.style.size * 0.2)
                    .min_by(|a, b| {
                        horizontal_distance(a.rect, glyph.rect).total_cmp(&horizontal_distance(b.rect, glyph.rect))
                    })
                    .unwrap_or(&page.glyphs[row[0]]);
                let similar_direction = first.advance.x * glyph.advance.x + first.advance.y * glyph.advance.y >= 0.0;
                // A large heading in another column must not widen a body line's baseline band.
                let (large, small) = if first.style.size > glyph.style.size { (first, glyph) } else { (glyph, first) };
                let drop_cap = large.style.size > small.style.size * 2.0
                    && large.origin.x < small.origin.x
                    && horizontal_distance(large.rect, small.rect) < small.style.size * 1.5
                    && large.rect.top < small.rect.bottom
                    && large.rect.bottom > small.rect.top;
                let tolerance = if ocr {
                    body * 0.8
                } else if drop_cap {
                    large.style.size * 0.6
                } else {
                    small.style.size * 0.6
                };
                (first.origin.y - glyph.origin.y).abs() < tolerance && similar_direction
            });
            if let Some(row) = row {
                row.push(index)
            } else {
                rows.push(vec![index]);
            }
        }
        for index in small {
            let glyph = &page.glyphs[index];
            let nearest = rows
                .iter()
                .enumerate()
                .filter_map(|(i, row)| {
                    let reference = &page.glyphs[row[0]];
                    let in_band = if ocr {
                        (glyph.origin.y - reference.origin.y).abs() < body * 0.8
                    } else {
                        glyph.rect.top < reference.rect.bottom + reference.style.size * 0.2
                            && glyph.rect.bottom > reference.rect.top - reference.style.size * 0.3
                    };
                    if !in_band {
                        return None;
                    }
                    let dx = row
                        .iter()
                        .map(|&g| (page.glyphs[g].origin.x - glyph.origin.x).abs())
                        .fold(f32::INFINITY, f32::min);
                    if dx > (if ocr { body } else { reference.style.size }) * 3.0 {
                        return None;
                    }
                    Some((i, (reference.origin.y - glyph.origin.y).abs() + dx * 0.1))
                })
                .min_by(|a, b| a.1.total_cmp(&b.1));
            if let Some((i, _)) = nearest {
                rows[i].push(index)
            } else {
                rows.push(vec![index]);
            }
        }
    }
    let mut result = Vec::new();
    let rules: Vec<_> = page.rulings().into_iter().filter(|r| r.width() < 1.5 && r.height() > 10.0).collect();
    let gutter = known_gutter.unwrap_or_else(|| crate::regions::gutter(&rows, page));
    for mut row in rows {
        row.sort_by(|a, b| page.glyphs[*a].rect.left.total_cmp(&page.glyphs[*b].rect.left));
        let mut fragment = Vec::new();
        for index in row {
            if let Some(last) = fragment.last().copied() {
                let left: &Glyph = &page.glyphs[last];
                let right = &page.glyphs[index];
                let crosses_gutter = gutter.is_some_and(|x| left.rect.right <= x && right.rect.left >= x);
                let crosses_rule = rules.iter().any(|v| {
                    v.left > left.rect.right
                        && v.right < right.rect.left
                        && left.origin.y > v.top
                        && left.origin.y < v.bottom
                });
                let size = if ocr { body } else { left.style.size.max(right.style.size) };
                let marker = fragment.len() == 1 && matches!(left.output_text().trim(), "*" | "∗" | "•" | "†" | "‡");
                if crosses_gutter
                    || crosses_rule
                    || right.rect.left - left.rect.right
                        > size
                            * if ocr {
                                4.0
                            } else if marker {
                                2.5
                            } else {
                                1.3
                            }
                {
                    result.push(make(&fragment, &page.glyphs));
                    fragment.clear();
                }
            }
            fragment.push(index);
        }
        if !fragment.is_empty() {
            result.push(make(&fragment, &page.glyphs));
        }
    }
    let mut sidebar = Vec::new();
    for i in rotated {
        if let Some(&last) = sidebar.last() {
            let a: &Glyph = &page.glyphs[last];
            let b = &page.glyphs[i];
            let distance = (b.origin.x - a.origin.x - a.advance.x).hypot(b.origin.y - a.origin.y - a.advance.y);
            if a.source.object != b.source.object || distance > a.style.size * 2.0 {
                result.push(make(&sidebar, &page.glyphs));
                sidebar.clear();
            }
        }
        sidebar.push(i);
    }
    if !sidebar.is_empty() {
        result.push(make(&sidebar, &page.glyphs));
    }
    result.retain(|line| !line.text().trim().is_empty());
    (result, gutter)
}

fn make(indices: &[usize], glyphs: &[Glyph]) -> Line {
    let first = &glyphs[indices[0]];
    let mut line = Line {
        rect: first.rect,
        baseline: first.origin.y,
        spans: Vec::new(),
        size: first.style.size,
        rotated: first.advance.y.abs() > first.advance.x.abs() * 0.2 || first.advance.x < 0.0,
        ocr: indices.iter().all(|&i| glyphs[i].invisible),
    };
    let mut previous: Option<&Glyph> = None;
    let mut spacing_sizes: Vec<f32> = indices.iter().map(|&i| glyphs[i].style.size).collect();
    spacing_sizes.sort_by(f32::total_cmp);
    let ocr_spacing = spacing_sizes[spacing_sizes.len() * 85 / 100] * 0.45;
    for &index in indices {
        let glyph = &glyphs[index];
        let text = glyph.output_text();
        line.rect = line.rect.union(glyph.rect);
        line.size = line.size.max(glyph.style.size);
        if let Some(left) = previous {
            let gap = glyph.rect.left - left.rect.right;
            let a = left.output_text().chars().last();
            let b = text.chars().next();
            if gap > if line.ocr { ocr_spacing } else { left.style.size.min(glyph.style.size) * 0.18 }
                && a.is_some_and(|c| !c.is_whitespace())
                && b.is_some_and(|c| !c.is_whitespace() && !",.;:!?)]}".contains(c))
                && !cjk_pair(a, b)
                && let Some(span) = line.spans.last_mut()
            {
                span.text.push(' ');
            }
        }
        let style_matches = line.spans.last().is_some_and(|s| {
            s.style.font != "pdf-math"
                && glyph.style.font != "pdf-math"
                && s.outline.is_none()
                && glyph.outline.is_none()
                && s.style.bold == glyph.style.bold
                && s.style.italic == glyph.style.italic
                && s.style.color == glyph.style.color
                && (s.style.size - glyph.style.size).abs() < 0.2
                && previous.is_none_or(|g| (g.origin.y - glyph.origin.y).abs() < glyph.style.size * 0.15)
        });
        if style_matches {
            let span = line.spans.last_mut().unwrap();
            span.text.push_str(text);
            span.glyphs.push(index);
            span.sources.push(glyph.source.clone());
        } else {
            line.spans.push(Span {
                text: text.into(),
                style: glyph.style.clone(),
                glyphs: vec![index],
                sources: vec![glyph.source.clone()],
                outline: glyph.outline.clone(),
                script: 0,
                math: None,
            });
        }
        previous = Some(glyph);
    }
    let mut sizes: Vec<f32> = indices
        .iter()
        .filter(|&&i| !glyphs[i].output_text().trim().is_empty())
        .map(|&i| glyphs[i].style.size)
        .collect();
    sizes.sort_by(f32::total_cmp);
    if let Some(&size) = sizes.get(sizes.len() / 2) {
        line.size = size;
    }
    if line.ocr {
        line.size = sizes.get(sizes.len() * 85 / 100).copied().unwrap_or(line.size);
        for span in &mut line.spans {
            span.style.size = line.size;
        }
    }
    let mut baselines: Vec<f32> = indices
        .iter()
        .filter(|&&i| (glyphs[i].style.size - line.size).abs() < line.size * 0.1)
        .map(|&i| glyphs[i].origin.y)
        .collect();
    baselines.sort_by(f32::total_cmp);
    if let Some(&baseline) = baselines.get(baselines.len() / 2) {
        line.baseline = baseline;
    }
    if !line.ocr && !line.rotated {
        for span in &mut line.spans {
            let offset = glyphs[span.glyphs[0]].origin.y - line.baseline;
            if span.style.size < line.size * 0.92 && offset.abs() > line.size * 0.15 {
                span.script = if offset < 0.0 { 1 } else { -1 };
            }
        }
    }
    line
}

pub fn cjk(c: char) -> bool {
    matches!(c as u32,0x2e80..=0x9fff|0xf900..=0xfaff|0xff00..=0xffef|0x20000..=0x3134f)
}
pub fn cjk_pair(a: Option<char>, b: Option<char>) -> bool {
    a.is_some_and(cjk) || b.is_some_and(cjk)
}

pub fn caption(text: &str) -> bool {
    let text = text.trim_start();
    ["Fig.", "Figure", "FIG.", "FIGURE", "图", "圖"].iter().any(|p| {
        text.strip_prefix(p).is_some_and(|tail| tail.trim_start().chars().next().is_some_and(|c| c.is_ascii_digit()))
    })
}

fn horizontal_distance(a: Rect, b: Rect) -> f32 {
    (a.left - b.right).max(b.left - a.right).max(0.0)
}
