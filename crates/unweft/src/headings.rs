use crate::{figures, semantic::Block};

/// Front matter is bounded by the main title and the first prose/abstract block.
pub fn front_matter(blocks: &mut [Block]) {
    let title = blocks
        .iter()
        .filter(|b| b.page == 0 && b.kind == "heading")
        .filter_map(|b| b.lines.first().map(|l| (l.size, b.rect)))
        .max_by(|a, b| a.0.total_cmp(&b.0));
    let Some((title_size, title_rect)) = title else { return };
    let end = blocks
        .iter()
        .filter(|b| b.page == 0 && b.rect.top > title_rect.bottom)
        .filter(|b| {
            let text = b.lines.iter().map(|l| l.text()).collect::<Vec<_>>().join(" ");
            !affiliation(&text)
                && (text.chars().count() > 180
                    || b.lines.len() > 1 && text.trim_end().ends_with(['.', '。', '!', '！', '?', '？'])
                    || b.lines.first().is_some_and(|l| {
                        l.text().to_lowercase().starts_with("abstract")
                            || l.text().starts_with("摘要")
                            || l.text().starts_with("内容摘要")
                    }))
        })
        .map(|b| b.rect.top)
        .min_by(f32::total_cmp);
    let Some(end) = end else { return };
    for block in blocks.iter_mut().filter(|b| b.page == 0 && b.rect.top > title_rect.bottom && b.rect.bottom < end) {
        if !matches!(block.kind, "heading" | "paragraph") || block.structure_id.is_some() {
            continue;
        }
        let text = block.lines.iter().map(|l| l.text()).collect::<Vec<_>>().join(" ");
        let affiliation = affiliation(&text);
        let centered = ((block.rect.left + block.rect.right - title_rect.left - title_rect.right) / 2.0).abs()
            < title_rect.width() * 0.15;
        let author = block.lines.len() == 1
            && centered
            && text.chars().count() <= 160
            && block.lines[0].size < title_size * 0.9
            && !text.trim_start().starts_with(['—', '-', '·'])
            && !text.contains([':', '：', '。'])
            && numbered_level(&text).is_none()
            && (text.chars().filter(|c| crate::lines::cjk(*c)).count() <= 30);
        if affiliation || author {
            block.kind = if affiliation { "affiliation" } else { "author" };
            block.heading_level = None;
        }
    }
}

fn affiliation(text: &str) -> bool {
    let lower = text.to_lowercase();
    text.chars().count() <= 400
        && !text.trim_end().ends_with(['.', '。', '!', '！', '?', '？'])
        && ["university", "institute", "laboratory", "department", "大学", "学院", "研究院", "研究所", "中心", "实验室"]
            .iter()
            .any(|word| lower.contains(word))
}

pub fn continues(a: &Block, b: &Block) -> bool {
    let (Some(last), Some(first)) = (a.lines.last(), b.lines.first()) else {
        return false;
    };
    if a.page != b.page || a.heading_level != b.heading_level {
        return false;
    }
    if a.structure_id.is_some() || b.structure_id.is_some() {
        return a.structure_id == b.structure_id;
    }
    numbered_level(&first.text()).is_none()
        && first.baseline > last.baseline
        && first.baseline - last.baseline < last.size * 1.65
        && (first.size - last.size).abs() < last.size * 0.08
        && first.bold() == last.bold()
        && figures::horizontal_overlap(last.rect, first.rect) > 0.5
}

pub fn assign(blocks: &mut [Block]) {
    let mut sizes: Vec<f32> = blocks
        .iter()
        .filter(|b| b.kind == "heading" && b.heading_level.is_none())
        .filter_map(|b| b.lines.first().map(|l| l.size))
        .collect();
    sizes.sort_by(|a, b| b.total_cmp(a));
    sizes.dedup_by(|a, b| (*a - *b).abs() < *b * 0.10);
    for block in blocks.iter_mut().filter(|b| b.kind == "heading" && b.heading_level.is_none()) {
        let Some(first) = block.lines.first() else {
            continue;
        };
        let rank = sizes.iter().position(|s| (first.size - s).abs() < s * 0.10).unwrap_or(0);
        let title = block.page == 0 && rank == 0;
        block.heading_level =
            Some(numbered_level(&first.text()).unwrap_or(if title { 1 } else { (rank + 2).min(6) as u8 }));
    }
}

fn numbered_level(text: &str) -> Option<u8> {
    let token = text.split_whitespace().next()?.trim_end_matches('.');
    let parts: Vec<_> = token.split('.').collect();
    if parts.len() <= 5 && parts.iter().all(|s| !s.is_empty() && s.len() <= 3 && s.chars().all(|c| c.is_ascii_digit()))
    {
        return Some((parts.len() + 1) as u8);
    }
    if text.chars().take(8).take_while(|c| *c != '、').all(|c| "一二三四五六七八九十".contains(c))
        && text.contains('、')
    {
        return Some(2);
    }
    None
}
