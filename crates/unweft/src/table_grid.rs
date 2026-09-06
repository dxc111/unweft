//! Vector-edge topology; text assignment is independent of how paths were painted.
use crate::{
    lines::Line,
    model::{PageEvidence, Rect},
    tables::{Cell, Table},
};
use std::collections::BTreeMap;

const TOLERANCE: f32 = 2.0;

pub fn detect(page: &PageEvidence, rect: Rect, lines: &[Line]) -> Option<Table> {
    let edges: Vec<_> = page.rulings().into_iter().filter(|r| r.overlaps(rect, 0.0)).collect();
    if edges.len() > 2048 {
        return None;
    }
    let horizontal: Vec<_> = edges.iter().copied().filter(|r| r.height() <= 1.5 && r.width() > 4.0).collect();
    let vertical: Vec<_> = edges.iter().copied().filter(|r| r.width() <= 1.5 && r.height() > 4.0).collect();
    let xs = coordinates(vertical.iter().map(|r| (r.left + r.right) / 2.0), rect.left, rect.right);
    let ys = coordinates(horizontal.iter().map(|r| (r.top + r.bottom) / 2.0), rect.top, rect.bottom);
    if xs.len() < 3 || ys.len() < 3 || xs.len() > 65 || ys.len() > 129 {
        return None;
    }
    let (cols, rows) = (xs.len() - 1, ys.len() - 1);
    if cols * rows > 4096 {
        return None;
    }
    if !covered(&horizontal, false, ys[0], xs[0], xs[cols])
        || !covered(&horizontal, false, ys[rows], xs[0], xs[cols])
        || !covered(&vertical, true, xs[0], ys[0], ys[rows])
        || !covered(&vertical, true, xs[cols], ys[0], ys[rows])
    {
        return None;
    }
    let mut parents: Vec<_> = (0..rows * cols).collect();
    for y in 0..rows {
        for x in 0..cols {
            let i = y * cols + x;
            if x + 1 < cols && !covered(&vertical, true, xs[x + 1], ys[y], ys[y + 1]) {
                union(&mut parents, i, i + 1);
            }
            if y + 1 < rows && !covered(&horizontal, false, ys[y + 1], xs[x], xs[x + 1]) {
                union(&mut parents, i, i + cols);
            }
        }
    }
    let mut components: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
    for i in 0..parents.len() {
        components.entry(root(&parents, i)).or_default().push(i);
    }
    if components.len() < 3 {
        return None;
    }
    let mut cells = Vec::new();
    for members in components.values() {
        let x0 = members.iter().map(|i| i % cols).min()?;
        let x1 = members.iter().map(|i| i % cols).max()? + 1;
        let y0 = members.iter().map(|i| i / cols).min()?;
        let y1 = members.iter().map(|i| i / cols).max()? + 1;
        // A missing/broken edge must not silently create an L-shaped HTML cell.
        if (x1 - x0) * (y1 - y0) != members.len() {
            return None;
        }
        cells.push((
            y0,
            Rect { left: xs[x0], right: xs[x1], top: ys[y0], bottom: ys[y1] },
            Cell { column: x0, columns: x1 - x0, rows: y1 - y0, lines: Vec::new() },
        ));
    }
    let mut claimed = Vec::new();
    for (i, line) in lines.iter().enumerate().filter(|(_, l)| {
        !l.rotated
            && l.rect.left >= rect.left - TOLERANCE
            && l.rect.right <= rect.right + TOLERANCE
            && l.baseline >= ys[0]
            && l.baseline < ys[rows]
    }) {
        let x = (line.rect.left + line.rect.right) / 2.0;
        let (_, r, cell) = cells
            .iter_mut()
            .find(|(_, r, _)| x >= r.left && x < r.right && line.baseline >= r.top && line.baseline < r.bottom)?;
        if line.rect.left < r.left - TOLERANCE || line.rect.right > r.right + TOLERANCE {
            return None;
        }
        cell.lines.push(line.clone());
        claimed.push(i);
    }
    if claimed.len() < 4 {
        return None;
    }
    let mut output = vec![Vec::new(); rows];
    for (row, _, mut cell) in cells {
        cell.lines.sort_by(|a, b| a.baseline.total_cmp(&b.baseline).then(a.rect.left.total_cmp(&b.rect.left)));
        output[row].push(cell);
    }
    for row in &mut output {
        row.sort_by_key(|c| c.column);
    }
    Some(Table { rect, columns: cols, rows: output, claimed })
}

fn coordinates(values: impl Iterator<Item = f32>, low: f32, high: f32) -> Vec<f32> {
    let mut out: Vec<_> = values.filter(|p| *p >= low - TOLERANCE && *p <= high + TOLERANCE).collect();
    out.sort_by(f32::total_cmp);
    out.dedup_by(|a, b| (*a - *b).abs() < TOLERANCE);
    out
}

fn covered(edges: &[Rect], vertical: bool, pos: f32, a: f32, b: f32) -> bool {
    let mut spans: Vec<_> = edges
        .iter()
        .filter_map(|r| {
            let (p, start, end) = if vertical {
                ((r.left + r.right) / 2.0, r.top, r.bottom)
            } else {
                ((r.top + r.bottom) / 2.0, r.left, r.right)
            };
            ((p - pos).abs() < TOLERANCE).then_some((start, end))
        })
        .collect();
    spans.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut end = a;
    for (start, stop) in spans {
        if start > end + TOLERANCE {
            break;
        }
        end = end.max(stop);
        if end >= b - TOLERANCE {
            return true;
        }
    }
    false
}

fn root(parents: &[usize], mut i: usize) -> usize {
    while parents[i] != i {
        i = parents[i];
    }
    i
}
fn union(parents: &mut [usize], a: usize, b: usize) {
    let a = root(parents, a);
    let b = root(parents, b);
    parents[b] = a;
}
