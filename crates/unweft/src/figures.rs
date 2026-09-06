use crate::{
    lines::{Line, caption},
    model::{PageEvidence, Rect},
};

#[derive(Clone, Debug)]
pub struct Figure {
    pub rect: Rect,
    pub caption: Option<usize>,
    pub caption_lines: Vec<usize>,
    pub labels: Vec<usize>,
    pub math: bool,
}

pub fn detect(page: &PageEvidence, lines: &[Line]) -> Vec<Figure> {
    detect_regions(page, lines, true)
}

pub fn painted(page: &PageEvidence, lines: &[Line]) -> Vec<Figure> {
    detect_regions(page, lines, false)
}

fn detect_regions(page: &PageEvidence, lines: &[Line], labels: bool) -> Vec<Figure> {
    let mut groups: Vec<Rect> = Vec::new();
    for visual in &page.visuals {
        let rect = visual.rect;
        // A page-filling painted background does not turn all body text into a figure.
        if visual.kind == "path" && rect.width() > page.width * 0.9 && rect.height() > page.height * 0.9 {
            continue;
        }
        let mut merged = rect;
        let mut index = 0;
        while index < groups.len() {
            if groups[index].overlaps(merged, 3.0) {
                merged = merged.union(groups.swap_remove(index));
                index = 0;
            } else {
                index += 1;
            }
        }
        groups.push(merged);
    }
    // Thin slices have already contributed to their enclosing groups.
    groups.retain(|r| r.width() > 4.0 && r.height() > 4.0);
    let mut figures = Vec::new();
    for (index, line) in lines.iter().enumerate().filter(|(_, l)| caption(&l.text())) {
        let mut candidates: Vec<usize> = groups
            .iter()
            .enumerate()
            .filter(|(_, r)| {
                r.bottom <= line.rect.top + 2.0
                    && line.rect.top - r.bottom < line.size * 5.0
                    && horizontal_overlap(**r, line.rect) > 0.45
            })
            .map(|(i, _)| i)
            .collect();
        if candidates.is_empty() {
            continue;
        }
        candidates.sort_by(|a, b| groups[*b].bottom.total_cmp(&groups[*a].bottom));
        let mut rect = groups.swap_remove(candidates[0]);
        // Multi-panel figures may have labels and whitespace between panels.
        loop {
            let candidate = groups.iter().position(|r| {
                let gap = rect.top - r.bottom;
                if gap < 0.0 || gap > line.size * 5.0 || horizontal_overlap(*r, rect) < 0.5 {
                    return false;
                }
                !lines.iter().any(|l| {
                    l.rect.top >= r.bottom
                        && l.rect.bottom <= rect.top
                        && horizontal_overlap(l.rect, rect) > 0.5
                        && l.text().chars().count() > 12
                })
            });
            if let Some(i) = candidate {
                rect = rect.union(groups.swap_remove(i));
            } else {
                break;
            }
        }
        // Include figure labels outside image pixels, but leave its caption separate.
        for label in lines.iter().filter(|l| labels && l.spans.iter().all(|s| s.math.is_none())) {
            if label.rect.bottom < line.rect.top && label.rect.overlaps(rect, 5.0) && label.text().chars().count() < 40
            {
                rect = rect.union(label.rect);
            }
        }
        // Connected components wholly inside the assembled panel rectangle belong to it.
        groups.retain(|r| {
            !(r.left >= rect.left - 5.0
                && r.right <= rect.right + 5.0
                && r.top >= rect.top - 5.0
                && r.bottom <= rect.bottom + 5.0)
        });
        figures.push(Figure { rect, caption: Some(index), caption_lines: vec![index], labels: Vec::new(), math: false });
    }
    figures.extend(groups.into_iter().map(|rect| Figure { rect, caption: None, caption_lines: Vec::new(), labels: Vec::new(), math: false }));
    figures
}

pub fn horizontal_overlap(a: Rect, b: Rect) -> f32 {
    ((a.right.min(b.right) - a.left.max(b.left)).max(0.0) / a.width().min(b.width()).max(0.1)).min(1.0)
}
