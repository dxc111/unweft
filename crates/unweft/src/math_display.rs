use crate::{
    lines::Line,
    math::Region,
    model::{PageEvidence, Rect},
};

pub fn math_text(text: &str) -> bool {
    let clean = text.replace("其他", "").replace("其它", "").replace("否则", "");
    if !text.trim().is_empty() && clean.trim().is_empty() {
        return true;
    }
    let text = clean.trim();
    if text.is_empty()
        || text.chars().count() > 180
        || text.chars().any(|c| matches!(c as u32, 0x3400..=0x9fff))
        || text.contains([';', '；', '`'])
    {
        return false;
    }
    text.split(|c: char| !c.is_ascii_alphabetic()).all(|word| {
        word.len() <= 3
            || matches!(word, "sign" | "global" | "otherwise" | "where" | "sqrt" | "frac" | "limsup" | "liminf")
    })
}

fn mathematical(line: &Line, body: f32) -> bool {
    math_text(&line.text())
        || math_text(
            &line.spans.iter().filter(|s| s.style.size >= body * 0.8).map(|s| s.text.as_str()).collect::<String>(),
        )
}

fn numbered(line: &Line, page: &PageEvidence, body: f32) -> bool {
    let text = line.text();
    let text = text.trim_end();
    let Some((prefix, number)) = text.rsplit_once(['(', '（']) else {
        return false;
    };
    let Some(number) = number.strip_suffix([')', '）']) else {
        return false;
    };
    let number: String = number.chars().filter(|c| !c.is_whitespace()).collect();
    if number.is_empty() || number.len() > 8 || !number.chars().all(|c| c.is_ascii_digit() || c == '.' || c == '-') {
        return false;
    }
    if prefix.trim().is_empty() {
        return true;
    }
    if !math_text(prefix) && !mathematical(line, body) {
        return false;
    }
    let glyphs: Vec<_> = line.spans.iter().flat_map(|s| &s.glyphs).map(|&i| &page.glyphs[i]).collect();
    glyphs
        .windows(2)
        .rev()
        .find(|pair| pair[1].output_text() == "(" || pair[1].output_text() == "（")
        .is_some_and(|pair| pair[1].rect.left - pair[0].rect.right > line.size * 0.4)
}

pub fn detect(page: &PageEvidence, lines: &[Line], excluded: &[Rect], body: f32, gutter: Option<f32>) -> Vec<Region> {
    let eligible = |l: &Line| !l.ocr && !l.rotated && !excluded.iter().any(|r| contained(l.rect, *r, 2.0));
    let numbers: Vec<_> = lines.iter().enumerate().filter(|(_, l)| eligible(l) && numbered(l, page, body)).collect();
    let mut result = Vec::new();
    let mut used = vec![false; lines.len()];
    let mut claimed = vec![false; page.glyphs.len()];
    for &(number_index, number) in &numbers {
        if used[number_index] {
            continue;
        }
        let right = number.rect.right + body;
        let same_column =
            |l: &Line| gutter.is_none_or(|x| if number.rect.left >= x { l.rect.left >= x } else { l.rect.right <= x });
        // Nearby prose ending at the same column edge establishes a local column.
        let context: Vec<_> = lines
            .iter()
            .filter(|l| {
                eligible(l)
                    && same_column(l)
                    && !mathematical(l, body)
                    && l.rect.width() > body * 8.0
                    && (l.rect.right - number.rect.right).abs() < body * 4.0
                    && (l.baseline - number.baseline).abs() < body * 12.0
            })
            .collect();
        let mut starts: Vec<_> = context.iter().map(|l| l.rect.left).collect();
        starts.sort_by(f32::total_cmp);
        let left = starts.get(starts.len() / 2).copied().unwrap_or_else(|| {
            lines
                .iter()
                .filter(|l| {
                    eligible(l)
                        && same_column(l)
                        && mathematical(l, body)
                        && (l.baseline - number.baseline).abs() < body
                        && l.rect.right < right
                })
                .map(|l| l.rect.left)
                .fold(number.rect.left, f32::min)
        }) - body * 0.5;
        let local = |l: &Line| same_column(l) && l.rect.left >= left && l.rect.right <= right;
        let mut top = number.baseline - body * 4.0;
        let mut bottom = number.baseline + body * 4.0;
        for l in lines.iter().filter(|l| local(l) && !mathematical(l, body)) {
            // The first glyph can be a small limit attached from the preceding formula.
            let mut ys: Vec<_> = l
                .spans
                .iter()
                .flat_map(|s| &s.glyphs)
                .map(|&i| &page.glyphs[i])
                .filter(|g| g.style.size >= body * 0.8)
                .map(|g| g.origin.y)
                .collect();
            ys.sort_by(f32::total_cmp);
            let y = ys.get(ys.len() / 2).copied().unwrap_or(l.baseline);
            if y < number.baseline {
                top = top.max(y + body * 0.3);
            } else {
                bottom = bottom.min(y - body * 0.5);
            }
        }
        // A tall cases brace gives stronger bounds than the midpoint between equation numbers.
        if let Some(brace) = page
            .glyphs
            .iter()
            .filter(|g| {
                g.output_text() == "{"
                    && g.style.size > body * 1.6
                    && g.rect.left >= left
                    && g.rect.right <= right
                    && number.baseline >= g.rect.top
                    && number.baseline <= g.rect.bottom
            })
            .min_by(|a, b| a.rect.height().total_cmp(&b.rect.height()))
        {
            top = top.max(brace.rect.top - body * 0.35);
            bottom = bottom.min(brace.rect.bottom + body * 0.25);
        } else {
            for &(_, other) in &numbers {
                if local(other) && (other.baseline - number.baseline).abs() > body * 0.8 {
                    let middle = (other.baseline + number.baseline) / 2.0;
                    if other.baseline < number.baseline {
                        top = top.max(middle);
                    } else {
                        bottom = bottom.min(middle);
                    }
                }
            }
        }
        let selected: Vec<_> = lines
            .iter()
            .enumerate()
            .filter(|(i, l)| {
                !used[*i]
                    && eligible(l)
                    && local(l)
                    && l.baseline >= top
                    && l.baseline <= bottom
                    && mathematical(l, body)
            })
            .collect();
        if !selected.iter().any(|(_, l)| l.text().contains(['=', '＝', '≈', '≡'])) {
            continue;
        }
        // A reference marker next to unrelated text is not an equation label.
        let seed_glyphs: Vec<_> = selected
            .iter()
            .flat_map(|(_, l)| l.spans.iter().flat_map(|s| &s.glyphs))
            .map(|&i| &page.glyphs[i])
            .filter(|g| g.origin.y >= top && g.origin.y <= bottom)
            .collect();
        let Some(rect) = seed_glyphs.iter().map(|g| g.ink.unwrap_or(g.rect)).reduce(Rect::union) else {
            continue;
        };
        if rect.width() < body * 3.0 || rect.height() > body * 10.0 {
            continue;
        }
        // Recover scripts that line assembly attached to a neighboring row, and remove
        // scripts from the preceding equation. Ownership follows original coordinates.
        let glyphs: Vec<_> = page
            .glyphs
            .iter()
            .enumerate()
            .filter(|(i, g)| {
                let ink = g.ink.unwrap_or(g.rect);
                let center_y = (ink.top + ink.bottom) / 2.0;
                !claimed[*i]
                    && !g.invisible
                    && !g.suppressed
                    && !g.output_text().trim().is_empty()
                    && g.origin.x >= left
                    && g.origin.x <= right
                    && g.origin.y >= top
                    && g.origin.y <= bottom
                    && ink.right >= rect.left - body * 0.5
                    && ink.left <= rect.right + body * 0.5
                    && center_y >= rect.top - body * 0.6
                    && center_y <= rect.bottom + body * 0.6
                    && !excluded.iter().any(|r| contained(g.rect, *r, 1.0))
            })
            .map(|(i, _)| i)
            .collect();
        if glyphs.is_empty() {
            continue;
        }
        let text: String = glyphs.iter().map(|&i| page.glyphs[i].output_text()).collect();
        let prose = text.replace("其他", "").replace("其它", "").replace("否则", "");
        if prose.chars().any(|c| matches!(c as u32, 0x3400..=0x9fff)) {
            continue;
        }
        for &i in &glyphs {
            claimed[i] = true;
        }
        result.push(Region { rect, glyphs, baseline: number.baseline, size: body, display: true });
        for (i, _) in selected {
            used[i] = true;
        }
    }
    result
}

pub fn contained(a: Rect, b: Rect, margin: f32) -> bool {
    a.left >= b.left - margin && a.right <= b.right + margin && a.top >= b.top - margin && a.bottom <= b.bottom + margin
}
