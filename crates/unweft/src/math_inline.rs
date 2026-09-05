use crate::{
    math::Region,
    math_display::contained,
    model::{Glyph, PageEvidence, Rect},
};

fn math_char(c: char) -> bool {
    c.is_ascii_alphanumeric()
        || "=+-−－×÷/\\()[]{}<>≤≥≠≈≡∈∉∪∩∑∏∫√∞∂∇∧∨|∣·.,!′'".contains(c)
        || matches!(c as u32, 0x370..=0x3ff | 0x2200..=0x22ff | 0x1d400..=0x1d7ff)
}

fn allowed(page: &PageEvidence, excluded: &[Rect], used: &[bool], body: f32) -> Vec<bool> {
    let mut mask: Vec<_> = page
        .glyphs
        .iter()
        .enumerate()
        .map(|(i, g)| {
            !used[i]
                && !g.invisible
                && !g.suppressed
                && !g.output_text().is_empty()
                && g.output_text().chars().all(math_char)
                && g.advance.y.abs() < g.advance.x.abs() * 0.2
                && !excluded.iter().any(|r| contained(g.rect, *r, 1.0))
        })
        .collect();
    // Exclude prose words before geometric expansion; operators such as sign remain usable.
    let mut letters: Vec<_> = (0..page.glyphs.len())
        .filter(|&i| {
            mask[i]
                && page.glyphs[i].style.size >= body * 0.8
                && page.glyphs[i].output_text().chars().all(|c| c.is_ascii_alphabetic())
        })
        .collect();
    letters.sort_by(|&a, &b| {
        page.glyphs[a]
            .origin
            .y
            .total_cmp(&page.glyphs[b].origin.y)
            .then(page.glyphs[a].rect.left.total_cmp(&page.glyphs[b].rect.left))
    });
    let mut groups: Vec<Vec<usize>> = Vec::new();
    for i in letters {
        let g = &page.glyphs[i];
        if let Some(group) = groups.iter_mut().rev().take(4).find(|ids| {
            let prev = &page.glyphs[*ids.last().unwrap()];
            (g.origin.y - prev.origin.y).abs() < body * 0.12
                && g.rect.left - prev.rect.right < body * 0.22
                && g.rect.left >= prev.rect.left
        }) {
            group.push(i);
        } else {
            groups.push(vec![i]);
        }
    }
    for ids in groups {
        let word: String = ids.iter().map(|&i| page.glyphs[i].output_text()).collect();
        if word.len() > 1
            && !matches!(
                word.as_str(),
                "sin" | "cos" | "tan" | "log" | "ln" | "exp" | "sign" | "min" | "max" | "lim" | "det" | "Pr"
            )
        {
            for i in ids {
                mask[i] = false;
            }
        }
    }
    mask
}

pub fn detect(page: &PageEvidence, excluded: &[Rect], prior: &[Region], body: f32) -> Vec<Region> {
    let mut used = vec![false; page.glyphs.len()];
    for &i in prior.iter().flat_map(|r| &r.glyphs) {
        used[i] = true;
    }
    let mask = allowed(page, excluded, &used, body);
    let glyphs = &page.glyphs;
    let mut seeds: Vec<(Rect, f32, f32)> = glyphs
        .iter()
        .enumerate()
        .filter(|(i, g)| {
            mask[*i]
                && (g.output_text().chars().any(|c| "∑∏∫√".contains(c))
                    || g.output_text() == "{" && g.style.size > body * 1.6)
        })
        .map(|(_, g)| (g.ink.unwrap_or(g.rect), g.origin.y, body * 1.15))
        .collect();
    for (i, g) in glyphs
        .iter()
        .enumerate()
        .filter(|(i, g)| mask[*i] && g.style.size >= body * 0.8 && g.output_text().chars().all(char::is_alphabetic))
    {
        if glyphs.iter().enumerate().any(|(j, script)| {
            i != j
                && mask[j]
                && script.output_text().chars().any(char::is_alphabetic)
                && script.style.size < g.style.size * 0.8
                && script.origin.x >= g.rect.left
                && script.origin.x <= g.rect.right + body * 0.65
                && (script.origin.y - g.origin.y).abs() > body * 0.15
                && (script.origin.y - g.origin.y).abs() < body * 0.85
        }) {
            seeds.push((g.ink.unwrap_or(g.rect), g.origin.y, body * 0.85));
        }
    }
    // Fraction bars require mathematical glyphs on both sides, unlike an underline.
    for v in &page.visuals {
        let r = v.rect;
        if v.kind != "path"
            || r.height() > body * 0.16
            || r.width() < body * 0.4
            || r.width() > body * 8.0
            || excluded.iter().any(|e| contained(r, *e, 1.0))
        {
            continue;
        }
        let near: Vec<_> = glyphs
            .iter()
            .enumerate()
            .filter(|(i, g)| {
                mask[*i] && g.origin.x >= r.left && g.origin.x <= r.right && (g.origin.y - r.top).abs() < body * 1.6
            })
            .map(|(_, g)| g)
            .collect();
        if near.iter().any(|g| g.origin.y < r.top) && near.iter().any(|g| g.origin.y > r.bottom + body * 0.4) {
            seeds.push((r, r.top + body * 0.25, body * 1.5));
        }
    }
    let mut output = Vec::new();
    for (seed, anchor, band) in seeds {
        let mut rect = seed;
        let mut ids = Vec::new();
        loop {
            let previous = ids.len();
            for (i, g) in glyphs.iter().enumerate() {
                if !mask[i] || used[i] || ids.contains(&i) || (g.origin.y - anchor).abs() > band {
                    continue;
                }
                let ink = g.ink.unwrap_or(g.rect);
                if ink.overlaps(rect, body * 0.45) {
                    let grown = rect.union(ink);
                    // A region must not jump through prose to a variable on the other side.
                    if glyphs.iter().enumerate().any(|(j, other)| {
                        !mask[j]
                            && !used[j]
                            && !other.invisible
                            && !other.suppressed
                            && !other.output_text().trim().is_empty()
                            && other
                                .ink
                                .unwrap_or(other.rect)
                                .intersection(grown)
                                .is_some_and(|r| r.width() > body * 0.2 && r.height() > body * 0.2)
                    }) {
                        continue;
                    }
                    rect = grown;
                    ids.push(i);
                }
            }
            if ids.len() == previous {
                break;
            }
        }
        if ids.len() < 2 || ids.len() > 180 || rect.width() > page.width * 0.65 {
            continue;
        }
        let center = anchor;
        let baseline = glyphs
            .iter()
            .enumerate()
            .filter(|(i, g)| {
                !mask[*i]
                    && !used[*i]
                    && !g.invisible
                    && (g.style.size - body).abs() < body * 0.2
                    && (g.origin.y - center).abs() < body
                    && g.rect.left < rect.right + body * 3.0
                    && g.rect.right > rect.left - body * 3.0
            })
            .min_by(|(_, a), (_, b)| (a.origin.y - center).abs().total_cmp(&(b.origin.y - center).abs()))
            .map_or_else(|| baseline(&ids, glyphs, body, center), |(_, g)| g.origin.y);
        for &i in &ids {
            used[i] = true;
        }
        output.push(Region { rect, glyphs: ids, baseline, size: body, display: false });
    }
    output
}

fn baseline(ids: &[usize], glyphs: &[Glyph], body: f32, fallback: f32) -> f32 {
    let mut y: Vec<_> = ids
        .iter()
        .map(|&i| &glyphs[i])
        .filter(|g| (g.style.size - body).abs() < body * 0.15)
        .map(|g| g.origin.y)
        .collect();
    y.sort_by(f32::total_cmp);
    y.get(y.len() / 2).copied().unwrap_or(fallback)
}
