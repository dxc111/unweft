use crate::semantic::{self, Block};
use std::collections::{HashMap, HashSet};

/// Only short, non-rotated text near a physical page edge can be running matter.
pub fn edge(block: &Block, height: f32) -> Option<&'static str> {
    if block.lines.len() != 1
        || block.lines[0].spans.iter().any(|s| s.math.is_some())
        || block.lines[0].rotated
        || block.structure_id.is_some()
        || block.lines[0].text().chars().count() > 120
    {
        return None;
    }
    if block.rect.top < height * 0.10 {
        Some("header")
    } else if block.rect.top > height * 0.90 {
        Some("footer")
    } else {
        None
    }
}

pub fn finish(mut blocks: Vec<Block>, heights: &[f32]) -> Vec<Block> {
    crate::headings::front_matter(&mut blocks);
    let body_sizes = body_sizes(&blocks, heights.len());
    let mut groups: HashMap<(&str, String), Vec<usize>> = HashMap::new();
    for (i, block) in blocks.iter().enumerate() {
        if let Some(side) = edge(block, heights[block.page]) {
            let text = block.lines[0].text().split_whitespace().collect::<Vec<_>>().join(" ");
            // Code punctuation and prominent slide/section titles are content, even when repeated.
            if !text.chars().any(char::is_alphanumeric)
                || block.kind == "heading" && body_sizes[block.page].is_none_or(|size| block.lines[0].size > size * 1.3)
            {
                continue;
            }
            let key = page_number(&text)
                .map(|(kind, number)| format!("#page:{kind}:{}", number as i64 - block.page as i64))
                .unwrap_or(text);
            if !key.is_empty() {
                groups.entry((side, key)).or_default().push(i);
            }
        }
    }
    for ((side, _), ids) in groups {
        for &i in &ids {
            let b = &blocks[i];
            let y = b.rect.top / heights[b.page];
            let size = b.lines[0].size;
            let pages: HashSet<_> = ids
                .iter()
                .map(|&j| &blocks[j])
                .filter(|other| {
                    (other.rect.top / heights[other.page] - y).abs() < 0.025
                        && (other.lines[0].size - size).abs() < size * 0.15
                })
                .map(|b| b.page)
                .collect();
            let required = if heights.len() >= 6 { 3 } else { 2 };
            if pages.len() >= required {
                blocks[i].running = Some(side);
                blocks[i].kind = "margin";
                blocks[i].heading_level = None;
            }
        }
    }
    // Merge within each page first, so indentation on the next page is observable.
    let blocks = join(blocks, heights, false);
    let mut blocks = join(blocks, heights, true);
    crate::headings::assign(&mut blocks);
    blocks
}

fn body_sizes(blocks: &[Block], pages: usize) -> Vec<Option<f32>> {
    let mut sizes = vec![Vec::new(); pages];
    for block in blocks.iter().filter(|b| matches!(b.kind, "paragraph" | "list-item")) {
        for line in &block.lines {
            sizes[block.page].push((line.size, line.text().chars().count()));
        }
    }
    sizes
        .into_iter()
        .map(|mut sizes| {
            sizes.sort_by(|a, b| a.0.total_cmp(&b.0));
            let half = sizes.iter().map(|s| s.1).sum::<usize>() / 2;
            let mut sum = 0;
            sizes
                .into_iter()
                .find(|s| {
                    sum += s.1;
                    sum > half
                })
                .map(|s| s.0)
        })
        .collect()
}

fn join(blocks: Vec<Block>, heights: &[f32], cross_page: bool) -> Vec<Block> {
    let mut out: Vec<Block> = Vec::new();
    for block in blocks {
        let last = out.iter().rposition(|b| !matches!(b.kind, "margin" | "reference"));
        if let Some(i) = last {
            let a = &out[i];
            let adjacent = if cross_page {
                block.page == a.end_page + 1
                    && block.rect.top < heights[block.page] * 0.22
                    && a.lines.last().is_some_and(|l| l.baseline > heights[a.end_page] * 0.78)
            } else {
                block.page == a.end_page
            };
            if adjacent && semantic::can_join(a, &block, cross_page) {
                if !cross_page {
                    out[i].rect = out[i].rect.union(block.rect);
                }
                out[i].lines.extend(block.lines);
                out[i].end_page = block.end_page;
                continue;
            }
        }
        out.push(block);
    }
    out
}

fn page_number(text: &str) -> Option<(&'static str, u32)> {
    let number = text
        .trim()
        .trim_start_matches("Page ")
        .trim_start_matches('第')
        .trim_end_matches('页')
        .trim_matches([' ', '-', '—', '·', '(', ')', '[', ']']);
    if number.is_empty() || number.len() > 12 {
        return None;
    }
    if number.len() <= 6 && number.chars().all(|c| c.is_ascii_digit()) {
        return number.parse().ok().map(|n| ("arabic", n));
    }
    let roman = number.to_ascii_uppercase();
    let mut previous = 0;
    let mut total = 0i32;
    for ch in roman.chars().rev() {
        let value = match ch {
            'I' => 1,
            'V' => 5,
            'X' => 10,
            'L' => 50,
            'C' => 100,
            'D' => 500,
            'M' => 1000,
            _ => return None,
        };
        total += if value < previous { -value } else { value };
        previous = value;
    }
    if !(1..=3999).contains(&total) {
        return None;
    }
    let mut remaining = total;
    let mut canonical = String::new();
    for (value, token) in [
        (1000, "M"),
        (900, "CM"),
        (500, "D"),
        (400, "CD"),
        (100, "C"),
        (90, "XC"),
        (50, "L"),
        (40, "XL"),
        (10, "X"),
        (9, "IX"),
        (5, "V"),
        (4, "IV"),
        (1, "I"),
    ] {
        while remaining >= value {
            canonical.push_str(token);
            remaining -= value;
        }
    }
    (canonical == roman).then_some(("roman", total as u32))
}
