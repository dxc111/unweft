use crate::{figures, lines, semantic::Block};

pub fn can_join(a: &Block, b: &Block, cross_page: bool) -> bool {
    if a.kind == "heading" && b.kind == "heading" {
        return !cross_page && crate::headings::continues(a, b);
    }
    if !matches!(a.kind, "paragraph" | "list-item") || b.kind != "paragraph" || b.page > a.end_page + 1 {
        return false;
    }
    let (Some(last), Some(first)) = (a.lines.last(), b.lines.first()) else {
        return false;
    };
    if a.structure_id.is_some() || b.structure_id.is_some() {
        return a.structure_id == b.structure_id;
    }
    let first_text = first.text();
    if new_item(&first_text) && (cross_page || a.lines.first().is_some_and(|line| new_item(&line.text())))
        || cross_page && (only_number(&first_text) || only_number(&last.text()))
    {
        return false;
    }
    if lines::caption(&last.text()) || lines::caption(&first.text()) {
        return false;
    }
    if (first.size - last.size).abs() > last.size * 0.15 || first.bold() != last.bold() {
        return false;
    }
    let local: Vec<_> =
        a.lines.iter().rev().take_while(|l| figures::horizontal_overlap(l.rect, last.rect) > 0.7).collect();
    let local_width = local.iter().map(|l| l.rect.width()).fold(last.rect.width(), f32::max);
    let local_left = local.iter().map(|l| l.rect.left).fold(last.rect.left, f32::min);
    let width = local_width.max(first.rect.width());
    let full = last.rect.width() > width * 0.87;
    if cross_page {
        return b.page == a.end_page + 1 && full && !indented(b) && (local_width - b.rect.width()).abs() < width * 0.15;
    }
    let next_column = first.rect.top < last.rect.top && first.rect.left > last.rect.right + 8.0;
    if next_column {
        return last.rect.top - first.rect.top > last.size * 3.0
            && full
            && !indented(b)
            && (local_width - b.rect.width()).abs() < width * 0.15;
    }
    let gap = first.baseline - last.baseline;
    let aligned = (first.rect.left - local_left).abs() < first.size * 0.7
        || local.len() == 1 && local_left > first.rect.left && local_left - first.rect.left < first.size * 2.5
        || (a.kind == "list-item" || local.len() == 1 && last.spans.iter().any(|s| s.style.size > last.size * 2.0))
            && first.rect.left >= local_left
            && first.rect.left - local_left < first.size * 3.0;
    let leading = if first.ocr && last.ocr { 2.4 } else { 1.9 };
    let unfinished = last.text().trim_end().chars().last().is_some_and(|c| !".!?。！？:：;；".contains(c))
        && first.text().trim_start().chars().next().is_some_and(|c| {
            c.is_ascii_lowercase() || lines::cjk(c) && last.text().trim_end().chars().last().is_some_and(lines::cjk)
        })
        && last.rect.width() > width * 0.65;
    gap > 0.0 && gap < last.size * leading && aligned && (full || unfinished)
}

fn indented(block: &Block) -> bool {
    block.lines.first().is_some_and(|first| first.rect.left - block.rect.left > first.size * 0.7)
}

fn only_number(text: &str) -> bool {
    let text = text.trim();
    !text.is_empty() && text.len() <= 6 && text.chars().all(|c| c.is_ascii_digit())
}

fn new_item(text: &str) -> bool {
    let token = text.split_whitespace().next().unwrap_or("");
    let number = token
        .strip_prefix('[')
        .and_then(|s| s.strip_suffix(']'))
        .or_else(|| token.strip_prefix('(').and_then(|s| s.strip_suffix(')')))
        .or_else(|| token.strip_suffix(['.', ')', '、']));
    number.is_some_and(only_number)
}
