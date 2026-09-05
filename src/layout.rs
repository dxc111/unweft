use crate::model::{Block, Line, Page, Picture, Rect};
use std::collections::{HashMap, HashSet};

enum Item {
    Text(Line),
    Image(Picture, Vec<Line>),
}
impl Item {
    fn rect(&self) -> Rect {
        match self {
            Self::Text(l) => l.rect,
            Self::Image(p, _) => p.rect,
        }
    }
}

fn furniture(line: &Line) -> Option<String> {
    if line.rect.top > line.page_height * 0.09 && line.rect.bottom < line.page_height * 0.93 {
        return None;
    }
    Some(line.text().to_lowercase())
}

fn gap(items: &[Item], vertical: bool) -> Option<f32> {
    let mut spans: Vec<_> = items
        .iter()
        .map(|i| {
            let r = i.rect();
            if vertical {
                (r.left, r.right)
            } else {
                (r.top, r.bottom)
            }
        })
        .collect();
    spans.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut end = spans.first()?.1;
    let mut best = (if vertical { 18.0 } else { 12.0 }, 0.0);
    for (start, finish) in spans.into_iter().skip(1) {
        if start - end > best.0 {
            best = (start - end, (start + end) / 2.0);
        }
        end = end.max(finish);
    }
    (best.1 != 0.0).then_some(best.1)
}

fn reading_order(mut items: Vec<Item>, depth: usize) -> Vec<Item> {
    if depth < 24 && items.len() > 1 {
        // A heading or illustration can bridge the gutter. Order the bands around it first.
        let center = items.iter().find_map(|item| match item {
            Item::Text(line) => Some(line.page_width / 2.0),
            _ => None,
        });
        if let Some(center) = center {
            let left = items.iter().filter(|i| matches!(i, Item::Text(_)) && i.rect().right < center).count();
            let right = items.iter().filter(|i| matches!(i, Item::Text(_)) && i.rect().left > center).count();
            let spanning = |item: &Item| item.rect().left < center - 12.0 && item.rect().right > center + 12.0;
            if left >= 2 && right >= 2 && items.iter().any(spanning) {
                let (mut bridges, mut remaining): (Vec<_>, Vec<_>) = items.into_iter().partition(spanning);
                bridges.sort_by(|a, b| a.rect().top.total_cmp(&b.rect().top));
                let mut output = Vec::new();
                for bridge in bridges {
                    let (before, after) = remaining.into_iter().partition(|item| item.rect().top < bridge.rect().top);
                    output.extend(reading_order(before, depth + 1));
                    output.push(bridge);
                    remaining = after;
                }
                output.extend(reading_order(remaining, depth + 1));
                return output;
            }
        }
        for vertical in [true, false] {
            if let Some(split) = gap(&items, vertical) {
                let left_count = items
                    .iter()
                    .filter(|i| if vertical { i.rect().right < split } else { i.rect().bottom < split })
                    .count();
                if vertical && (left_count < 2 || items.len() - left_count < 2) {
                    continue;
                }
                let (left, right) = items.into_iter().partition(|i| {
                    if vertical {
                        i.rect().right < split
                    } else {
                        i.rect().bottom < split
                    }
                });
                let mut sorted = reading_order(left, depth + 1);
                sorted.extend(reading_order(right, depth + 1));
                return sorted;
            }
        }
    }
    items.sort_by(|a, b| a.rect().top.total_cmp(&b.rect().top).then(a.rect().left.total_cmp(&b.rect().left)));
    items
}

fn caption_start(line: &Line) -> bool {
    let text = line.text().trim().to_lowercase();
    ["fig.", "fig ", "figure ", "图", "圖"].iter().any(|prefix| {
        text.strip_prefix(prefix)
            .and_then(|rest| rest.trim_start().chars().next())
            .is_some_and(|ch| ch.is_ascii_digit() || ('０'..='９').contains(&ch) || "一二三四五六七八九十".contains(ch))
    })
}

fn take_caption(lines: &mut Vec<Line>, picture: &Picture) -> Vec<Line> {
    let candidate = lines
        .iter()
        .enumerate()
        .filter_map(|(index, line)| {
            if !caption_start(line) {
                return None;
            }
            let overlap = line.rect.right.min(picture.rect.right) - line.rect.left.max(picture.rect.left);
            let distance = (line.rect.top - picture.rect.bottom).max(picture.rect.top - line.rect.bottom);
            (overlap > line.rect.width().min(picture.rect.width()) * 0.4 && (0.0..=28.0).contains(&distance))
                .then_some((index, distance))
        })
        .min_by(|a, b| a.1.total_cmp(&b.1));
    let Some((index, _)) = candidate else {
        return Vec::new();
    };
    let first = lines.remove(index);
    let size = first.size();
    let mut caption = vec![first];
    while caption.len() < 4 {
        let previous = caption.last().unwrap();
        let next = lines
            .iter()
            .enumerate()
            .filter(|(_, line)| {
                let distance = line.rect.top - previous.rect.bottom;
                (0.0..=size * 0.6).contains(&distance)
                    && line.size() <= size * 1.05
                    && (line.rect.left - previous.rect.left).abs() < size
                    && !caption_start(line)
            })
            .min_by(|a, b| a.1.rect.top.total_cmp(&b.1.rect.top))
            .map(|(i, _)| i);
        if let Some(i) = next {
            caption.push(lines.remove(i));
        } else {
            break;
        }
    }
    caption
}

pub fn continues(previous: &Line, next: &Line) -> bool {
    let size = previous.size().max(next.size());
    if (previous.size() - next.size()).abs() > size * 0.18 {
        return false;
    }
    let new_flow = previous.page != next.page || next.rect.top < previous.rect.top - size;
    if new_flow {
        let terminal = previous.text().trim_end().chars().last().unwrap_or('.');
        return (previous.page_width - next.page_width).abs() < previous.page_width * 0.15
            && previous.rect.bottom > previous.page_height * 0.72
            && next.rect.top < next.page_height * 0.28
            && !".!?。！？:：".contains(terminal)
            && (previous.page != next.page || next.rect.left > previous.rect.right);
    }
    let distance = next.rect.top - previous.rect.bottom;
    distance >= -size * 0.2 && distance <= size * 0.9 && (next.rect.left - previous.rect.left).abs() < size * 1.2
}

pub fn reconstruct(mut pages: Vec<Page>) -> Vec<Block> {
    let mut repeated: HashMap<String, HashSet<usize>> = HashMap::new();
    let mut sizes = Vec::new();
    for page in &pages {
        for line in &page.lines {
            if let Some(key) = furniture(line) {
                repeated.entry(key).or_default().insert(line.page);
            }
            sizes.push(line.size());
        }
    }
    sizes.sort_by(f32::total_cmp);
    let body_size = sizes.get(sizes.len() / 2).copied().unwrap_or(12.0);
    let mut blocks = Vec::new();
    let mut margins = Vec::new();
    for page in &mut pages {
        page.lines.retain(|line| {
            let margin = furniture(line).is_some_and(|key| {
                line.size() < body_size * 0.85
                    && (repeated[&key].len() >= 2 || key.trim().parse::<usize>().ok() == Some(line.page + 1))
            });
            if margin {
                margins.push(line.clone());
            }
            !margin
        });
        let mut items = Vec::new();
        for picture in page.pictures.drain(..) {
            let caption = take_caption(&mut page.lines, &picture);
            // Geometric containment cannot distinguish chart labels from body text on a background.
            // Keep all other text in the reading flow until semantic evidence is available.
            items.push(Item::Image(picture, caption));
        }
        items.extend(page.lines.drain(..).map(Item::Text));
        for item in reading_order(items, 0) {
            match item {
                Item::Image(picture, caption) => blocks.push(Block::Figure { picture, caption }),
                Item::Text(line) => {
                    let heading = line.size() >= body_size * 1.35;
                    if !heading {
                        if let Some(Block::Text { lines, heading: false }) = blocks.last_mut() {
                            if continues(lines.last().unwrap(), &line) {
                                lines.push(line);
                                continue;
                            }
                        }
                    }
                    blocks.push(Block::Text { lines: vec![line], heading });
                }
            }
        }
    }
    if !margins.is_empty() {
        blocks.push(Block::Margins(margins));
    }
    blocks
}
