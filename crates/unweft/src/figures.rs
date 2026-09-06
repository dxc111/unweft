use crate::{
    lines::Line,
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
        if visual.filled_rect && text_background(rect, page, lines) {
            continue;
        }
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
    let captions = crate::captions::candidates(lines, false);
    let assignments = crate::captions::associate(&captions, &groups, lines);
    let reserved: Vec<_> = (0..groups.len()).map(|i| assignments.contains(&Some(i))).collect();
    let mut consumed = vec![false; groups.len()];
    let mut figures = Vec::new();
    for (caption, assigned) in captions.iter().zip(assignments) {
        let Some(i) = assigned else {
            continue;
        };
        consumed[i] = true;
        let mut rect = groups[i];
        loop {
            let next = groups.iter().enumerate().position(|(j, r)| {
                if consumed[j] || reserved[j] || horizontal_overlap(*r, rect) < 0.5 {
                    return false;
                }
                let (top, bottom) = if r.bottom <= rect.top {
                    (r.bottom, rect.top)
                } else if rect.bottom <= r.top {
                    (rect.bottom, r.top)
                } else {
                    return false;
                };
                if bottom - top > caption.size * 5.0 {
                    return false;
                }
                if captions.iter().any(|c| c.rect.top >= top && c.rect.bottom <= bottom) {
                    return false;
                }
                !lines.iter().any(|l| {
                    l.rect.top >= top
                        && l.rect.bottom <= bottom
                        && horizontal_overlap(l.rect, rect) > 0.5
                        && (l.text().chars().count() > 12
                            || crate::captions::body_line(l)
                            || l.spans.iter().any(|s| s.math.is_some())
                            || crate::structure::line_tag(page, l).is_some())
                })
            });
            let Some(j) = next else {
                break;
            };
            consumed[j] = true;
            rect = rect.union(groups[j]);
        }
        for (j, group) in groups.iter().enumerate() {
            if !reserved[j] && crate::math_display::contained(*group, rect, 1.0) {
                consumed[j] = true;
            }
        }
        let painted = rect;
        let mut figure_labels = Vec::new();
        // Only strong label evidence may extend a region outside its painted bounds.
        for (j, label) in lines
            .iter()
            .enumerate()
            .filter(|(j, l)| labels && !caption.lines.contains(j) && l.spans.iter().all(|s| s.math.is_none()))
        {
            if crate::lines::caption(&label.text()) {
                continue;
            }
            let text = label.text();
            let inside = label
                .rect
                .intersection(painted)
                .is_some_and(|r| r.width() * r.height() > label.rect.width() * label.rect.height() * 0.8);
            let structural_body = crate::structure::line_tag(page, label).is_some_and(|tag| tag.role != "Span");
            if structural_body || !inside && crate::captions::body_line(label) {
                continue;
            }
            let marker = text.trim().chars().count() <= 3 || label.rotated;
            if inside || marker && label.rect.overlaps(painted, 5.0) {
                rect = rect.union(label.rect);
                figure_labels.push(j);
            }
        }
        for (j, label) in lines.iter().enumerate() {
            if !labels
                || figure_labels.contains(&j)
                || caption.lines.contains(&j)
                || label.spans.iter().any(|s| s.math.is_some())
                || crate::lines::caption(&label.text())
                || crate::structure::line_tag(page, label).is_some_and(|tag| tag.role != "Span")
            {
                continue;
            }
            if crate::math_display::contained(label.rect, rect, 0.5) {
                figure_labels.push(j);
            }
        }
        figures.push(Figure {
            rect,
            caption: caption.lines.first().copied(),
            caption_lines: caption.lines.clone(),
            labels: figure_labels,
            math: false,
        });
    }
    figures.extend(groups.into_iter().enumerate().filter(|(i, _)| !consumed[*i]).map(|(_, rect)| Figure {
        rect,
        caption: None,
        caption_lines: Vec::new(),
        labels: Vec::new(),
        math: false,
    }));
    figures
}

fn text_background(rect: Rect, page: &PageEvidence, lines: &[Line]) -> bool {
    lines.iter().any(|line| {
        if rect.height() > line.size * 1.6
            || rect.width() < line.size * 2.0
            || line.rect.top < rect.top - line.size * 0.5
            || line.rect.bottom > rect.bottom + line.size * 0.5
            || !(line.rect.width() > rect.width() * 1.5
                || crate::structure::line_tag(page, line).is_some_and(|tag| tag.role == "P"))
        {
            return false;
        }
        let glyphs: Vec<_> = line
            .spans
            .iter()
            .flat_map(|s| &s.glyphs)
            .map(|&i| &page.glyphs[i])
            .filter(|g| {
                g.rect.left >= rect.left - 1.0 && g.rect.right <= rect.right + 1.0 && !g.output_text().trim().is_empty()
            })
            .collect();
        glyphs.len() >= 3
            && glyphs.iter().map(|g| g.rect).reduce(Rect::union).is_some_and(|r| r.width() > rect.width() * 0.85)
    })
}

pub fn horizontal_overlap(a: Rect, b: Rect) -> f32 {
    ((a.right.min(b.right) - a.left.max(b.left)).max(0.0) / a.width().min(b.width()).max(0.1)).min(1.0)
}
