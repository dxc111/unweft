use crate::{figures, semantic::Block};

pub fn continues(a: &Block, b: &Block) -> bool {
    let (Some(last), Some(first)) = (a.lines.last(), b.lines.first()) else {
        return false;
    };
    if a.page != b.page || a.heading_level != b.heading_level {
        return false;
    }
    if a.structure_key.is_some() || b.structure_key.is_some() {
        return a.structure_key == b.structure_key;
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
