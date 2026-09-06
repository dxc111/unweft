use crate::{
    figures::horizontal_overlap,
    lines::{self, Line},
    model::Rect,
};

pub struct Caption {
    pub lines: Vec<usize>,
    pub rect: Rect,
    pub size: f32,
}

pub fn key(text: &str) -> Option<(bool, bool, String)> {
    let text = text.trim_start();
    let (prefix, table) = [
        ("Figure", false),
        ("FIGURE", false),
        ("Fig.", false),
        ("FIG.", false),
        ("图", false),
        ("圖", false),
        ("Table", true),
        ("TABLE", true),
        ("表", true),
    ]
    .into_iter()
    .find(|(prefix, _)| text.starts_with(prefix))?;
    let number: String = text[prefix.len()..]
        .trim_start()
        .chars()
        .take_while(|c| c.is_ascii_digit() || matches!(c, '-' | '.'))
        .collect();
    let number = number.trim_end_matches('.');
    number.chars().next().is_some_and(|c| c.is_ascii_digit()).then(|| (table, !prefix.is_ascii(), number.into()))
}

pub fn candidates(lines: &[Line], table: bool) -> Vec<Caption> {
    let mut sizes: Vec<_> = lines.iter().filter(|l| !l.rotated).map(|l| l.size).collect();
    sizes.sort_by(f32::total_cmp);
    let body = sizes.get(sizes.len() / 2).copied().unwrap_or(12.0);
    let mut used = vec![false; lines.len()];
    let mut out = Vec::new();
    for (i, first) in lines.iter().enumerate().filter(|(_, l)| key(&l.text()).is_some_and(|k| k.0 == table)) {
        if used[i] {
            continue;
        }
        used[i] = true;
        let mut ids = vec![i];
        let mut rect = first.rect;
        while first.size < body * 0.95 && ids.len() < 12 {
            let last = &lines[*ids.last().unwrap()];
            let next = lines
                .iter()
                .enumerate()
                .filter(|(j, l)| {
                    !used[*j]
                        && l.baseline > last.baseline
                        && l.baseline - last.baseline < last.size * 1.5
                        && (l.size - first.size).abs() < first.size * 0.06
                        && (l.rect.left - first.rect.left).abs() < first.size * 0.5
                        && !lines::caption(&l.text())
                        && l.spans.iter().all(|s| s.math.is_none())
                })
                .min_by(|(_, a), (_, b)| a.baseline.total_cmp(&b.baseline));
            let Some((j, line)) = next else {
                break;
            };
            used[j] = true;
            ids.push(j);
            rect = rect.union(line.rect);
        }
        out.push(Caption { lines: ids, rect, size: first.size });
    }
    let mut i = 0;
    while i < out.len() {
        let a = key(&lines[out[i].lines[0]].text()).unwrap();
        if let Some(j) = (i + 1..out.len()).find(|&j| {
            let b = key(&lines[out[j].lines[0]].text()).unwrap();
            let gap = out[j].rect.top - out[i].rect.bottom;
            a.0 == b.0
                && a.1 != b.1
                && a.2 == b.2
                && gap >= 0.0
                && gap < out[i].size * 1.5
                && horizontal_overlap(out[i].rect, out[j].rect) > 0.5
                && !lines.iter().any(|l| {
                    l.rect.top > out[i].rect.bottom && l.rect.bottom < out[j].rect.top && !l.text().trim().is_empty()
                })
        }) {
            let next = out.remove(j);
            out[i].rect = out[i].rect.union(next.rect);
            out[i].lines.extend(next.lines);
        }
        i += 1;
    }
    out
}

/// Rank both directions, then resolve competition without consuming a shared candidate greedily.
pub fn associate(captions: &[Caption], regions: &[Rect], lines: &[Line]) -> Vec<Option<usize>> {
    let choices: Vec<Vec<usize>> = captions
        .iter()
        .map(|c| {
            let mut ranked: Vec<_> = regions
                .iter()
                .enumerate()
                .filter_map(|(i, r)| {
                    if horizontal_overlap(*r, c.rect) < 0.45 {
                        return None;
                    }
                    let (top, bottom) = if r.bottom <= c.rect.top + 2.0 {
                        (r.bottom, c.rect.top)
                    } else if c.rect.bottom <= r.top + 2.0 {
                        (c.rect.bottom, r.top)
                    } else {
                        return None;
                    };
                    let gap = bottom - top;
                    if gap > c.size * 5.0 {
                        return None;
                    }
                    if lines.iter().enumerate().any(|(j, l)| {
                        !c.lines.contains(&j)
                            && l.rect.top >= top
                            && l.rect.bottom <= bottom
                            && horizontal_overlap(l.rect, *r) > 0.45
                            && l.text().chars().count() > 12
                    }) {
                        return None;
                    }
                    Some((i, gap.max(0.0)))
                })
                .collect();
            ranked.sort_by(|a, b| a.1.total_cmp(&b.1).then(a.0.cmp(&b.0)));
            ranked.into_iter().map(|(i, _)| i).collect()
        })
        .collect();
    let mut owners = vec![None; regions.len()];
    for i in 0..captions.len() {
        assign(i, &choices, &mut owners, &mut vec![false; regions.len()], 0);
    }
    let mut result = vec![None; captions.len()];
    for (r, c) in owners.into_iter().enumerate() {
        if let Some(c) = c {
            result[c] = Some(r);
        }
    }
    result
}

fn assign(c: usize, choices: &[Vec<usize>], owners: &mut [Option<usize>], seen: &mut [bool], depth: usize) -> bool {
    if depth > 128 {
        return false;
    }
    // Keep existing best matches when an unowned candidate is available.
    for &r in &choices[c] {
        if owners[r].is_none() && !seen[r] {
            owners[r] = Some(c);
            return true;
        }
    }
    for &r in &choices[c] {
        if seen[r] {
            continue;
        }
        seen[r] = true;
        if owners[r].is_some_and(|other| assign(other, choices, owners, seen, depth + 1)) {
            owners[r] = Some(c);
            return true;
        }
    }
    false
}

pub fn body_line(line: &Line) -> bool {
    let text = line.text();
    text.chars().count() >= 40 || text.trim_end().ends_with(['.', '!', '?', '。', '！', '？'])
}
