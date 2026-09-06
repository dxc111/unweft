use crate::model::{PageEvidence, Rect};

/// Join collinear painted rule segments before looking for table boundaries.
pub fn horizontal(page: &PageEvidence) -> Vec<Rect> {
    let mut rules: Vec<Rect> = Vec::new();
    for r in page.rulings() {
        if r.height() > 1.5 {
            continue;
        }
        let mut rect = r;
        let mut i = 0;
        while i < rules.len() {
            let r = rules[i];
            if (r.top - rect.top).abs() < 1.0 && r.overlaps(rect, 2.0) {
                rect = rect.union(rules.swap_remove(i));
                i = 0;
            } else {
                i += 1;
            }
        }
        rules.push(rect);
    }
    rules.retain(|r| r.width() > 80.0);
    rules
}

pub fn regions(page: &PageEvidence) -> Vec<(Rect, Vec<f32>, bool)> {
    let rules = horizontal(page);
    let mut groups: Vec<Vec<Rect>> = Vec::new();
    for rule in &rules {
        if let Some(group) =
            groups.iter_mut().find(|g| (g[0].left - rule.left).abs() < 3.0 && (g[0].right - rule.right).abs() < 3.0)
        {
            group.push(*rule);
        } else {
            groups.push(vec![*rule]);
        }
    }
    // A closed border supplies the outside edges of fully ruled comparison tables.
    for v in &page.visuals {
        let r = v.rect;
        if v.kind != "path" || r.height() < 20.0 || r.height() > page.height * 0.7 {
            continue;
        }
        if let Some(g) = groups.iter_mut().find(|g| {
            g.len() >= 2
                && (g[0].left - r.left).abs() < 3.0
                && (g[0].right - r.right).abs() < 3.0
                && g.iter().all(|x| x.top >= r.top && x.bottom <= r.bottom)
        }) {
            g.push(Rect { bottom: r.top, ..r });
            g.push(Rect { top: r.bottom, ..r });
        }
    }
    let mut result = Vec::new();
    for mut group in groups {
        group.sort_by(|a, b| a.top.total_cmp(&b.top));
        group.dedup_by(|a, b| (a.top - b.top).abs() < 2.0);
        if group.len() < 3 {
            continue;
        }
        let last = *group.last().unwrap();
        if let Some(next) = rules
            .iter()
            .filter(|r| {
                r.top > last.bottom + 2.0
                    && r.top - last.bottom < 40.0
                    && r.left < last.left - 3.0
                    && r.right > last.right + 3.0
            })
            .min_by(|a, b| a.top.total_cmp(&b.top))
        {
            group.push(Rect { left: last.left, right: last.right, ..*next });
        }
        let rect = group.iter().copied().reduce(Rect::union).unwrap();
        if rect.height() < 20.0 || rect.height() > page.height * 0.7 {
            continue;
        }
        let grid = page.rulings().iter().any(|r| {
            r.width() < 1.5
                && r.height() > 10.0
                && r.left > rect.left + 3.0
                && r.right < rect.right - 3.0
                && r.overlaps(rect, 0.0)
        });
        result.push((rect, group.iter().map(|r| r.top).collect(), grid));
    }
    result
}
