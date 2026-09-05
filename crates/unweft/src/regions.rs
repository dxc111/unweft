use crate::model::{PageEvidence, Rect};

/// Recursive whitespace cuts preserve spanning headings before splitting columns.
pub fn order(rectangles: &[Rect]) -> Vec<usize> {
    let mut output = Vec::new();
    visit((0..rectangles.len()).collect(), rectangles, &mut output, 0);
    output
}

fn visit(mut ids: Vec<usize>, rects: &[Rect], out: &mut Vec<usize>, depth: usize) {
    if ids.len() < 2 {
        out.extend(ids);
        return;
    }
    if depth < 48 {
        // Prefer a column gutter; horizontal cuts apply when a spanning line blocks it.
        for vertical in [true, false] {
            ids.sort_by(|a, b| start(rects[*a], vertical).total_cmp(&start(rects[*b], vertical)));
            let mut end = finish(rects[ids[0]], vertical);
            let mut cut = None;
            for (index, &id) in ids.iter().enumerate().skip(1) {
                let gap = start(rects[id], vertical) - end;
                let threshold = if vertical { 6.0 } else { 2.0 };
                if gap > threshold && cut.is_none_or(|(_, best)| gap > best) {
                    cut = Some((index, gap));
                }
                end = end.max(finish(rects[id], vertical));
            }
            if let Some((index, _)) = cut {
                let second = ids.split_off(index);
                visit(ids, rects, out, depth + 1);
                visit(second, rects, out, depth + 1);
                return;
            }
        }
    }
    ids.sort_by(|a, b| rects[*a].top.total_cmp(&rects[*b].top).then(rects[*a].left.total_cmp(&rects[*b].left)));
    out.extend(ids);
}
fn start(r: Rect, x: bool) -> f32 {
    if x { r.left } else { r.top }
}
fn finish(r: Rect, x: bool) -> f32 {
    if x { r.right } else { r.bottom }
}

pub fn gutter(rows: &[Vec<usize>], page: &PageEvidence) -> Option<f32> {
    let tables = crate::table_rules::regions(page);
    let mut votes = vec![0usize; (page.width / 2.0).ceil() as usize];
    let mut eligible = 0;
    for row in rows {
        if row.len() < 30 {
            continue;
        }
        if tables.iter().any(|(rect, _, _)| {
            row.iter().all(|&i| page.glyphs[i].origin.y > rect.top && page.glyphs[i].origin.y < rect.bottom)
        }) {
            continue;
        }
        eligible += 1;
        let mut glyphs: Vec<_> = row.iter().map(|&i| &page.glyphs[i]).collect();
        glyphs.sort_by(|a, b| a.rect.left.total_cmp(&b.rect.left));
        for pair in glyphs.windows(2) {
            let (left, right) = (pair[0], pair[1]);
            if right.rect.left - left.rect.right < left.style.size.max(right.style.size) * 0.7 {
                continue;
            }
            for (bin, count) in votes.iter_mut().enumerate() {
                let x = bin as f32 * 2.0;
                if x > page.width * 0.3 && x < page.width * 0.7 && x > left.rect.right && x < right.rect.left {
                    *count += 1;
                }
            }
        }
    }
    votes
        .iter()
        .enumerate()
        .max_by_key(|(_, count)| **count)
        .filter(|(_, count)| **count >= 5 && **count * 5 >= eligible)
        .map(|(bin, _)| bin as f32 * 2.0)
}
