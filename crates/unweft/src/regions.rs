use crate::model::{PageEvidence, Rect};

/// Recursive whitespace cuts preserve spanning headings before splitting columns.
pub fn order(rectangles: &[Rect]) -> Vec<usize> {
    let mut output = Vec::new();
    visit((0..rectangles.len()).collect(), rectangles, &mut output, 0);
    output
}

/// Small glyph/label overhangs must not erase a gutter established by body text.
pub fn order_columns(rects: &[Rect], gutter: Option<f32>) -> Vec<usize> {
    let Some(gutter) = gutter else { return order(rects) };
    let mut spanning: Vec<_> =
        (0..rects.len()).filter(|&i| rects[i].left < gutter - 20.0 && rects[i].right > gutter + 20.0).collect();
    spanning.sort_by(|&a, &b| rects[a].top.total_cmp(&rects[b].top));
    let mut pending: Vec<_> = (0..rects.len()).filter(|i| !spanning.contains(i)).collect();
    let mut out = Vec::new();
    for barrier in spanning.into_iter().map(Some).chain(std::iter::once(None)) {
        let mut band = Vec::new();
        pending.retain(|&i| {
            if barrier.is_none_or(|b| (rects[i].top + rects[i].bottom) / 2.0 < (rects[b].top + rects[b].bottom) / 2.0) {
                band.push(i);
                false
            } else {
                true
            }
        });
        for left in [true, false] {
            visit(
                band.iter().copied().filter(|&i| ((rects[i].left + rects[i].right) / 2.0 < gutter) == left).collect(),
                rects,
                &mut out,
                0,
            );
        }
        if let Some(i) = barrier {
            out.push(i);
        }
    }
    out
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

#[cfg(test)]
mod tests {
    #[test]
    fn small_overhang_does_not_interleave_columns_around_a_spanning_figure() {
        let rect = |left, top, right, bottom| super::Rect { left, top, right, bottom };
        let boxes = [
            rect(50.0, 10.0, 550.0, 30.0),
            rect(50.0, 50.0, 292.0, 65.0),
            rect(308.0, 50.0, 550.0, 65.0),
            rect(50.0, 70.0, 292.0, 85.0),
            rect(289.0, 70.0, 550.0, 85.0),
            rect(50.0, 100.0, 550.0, 180.0),
        ];
        assert_eq!(super::order_columns(&boxes, Some(300.0)), [0, 1, 3, 2, 4, 5]);
    }
}
