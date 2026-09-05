use crate::model::{Line, Run};

pub fn is_cjk(ch: char) -> bool {
    matches!(ch as u32, 0x2e80..=0x9fff | 0xac00..=0xd7af | 0xf900..=0xfaff | 0xff00..=0xffef | 0x20000..=0x3134f)
}

pub fn needs_space(left: char, right: char) -> bool {
    !left.is_whitespace()
        && !right.is_whitespace()
        && !is_cjk(left)
        && !is_cjk(right)
        && !"([{‘“".contains(left)
        && !",.;:!?)]}’”".contains(right)
}

pub fn assemble(mut chars: Vec<Run>, page: usize, width: f32, height: f32) -> Vec<Line> {
    chars.sort_by(|a, b| a.rect.bottom.total_cmp(&b.rect.bottom).then(a.rect.left.total_cmp(&b.rect.left)));
    let mut rows: Vec<Vec<Run>> = Vec::new();
    for ch in chars {
        let row = rows.iter_mut().rev().take(8).find(|row| {
            let anchor = &row[0];
            (anchor.rect.bottom - ch.rect.bottom).abs() <= anchor.style.size.max(ch.style.size) * 0.28
        });
        if let Some(row) = row {
            row.push(ch);
        } else {
            rows.push(vec![ch]);
        }
    }
    let mut lines = Vec::new();
    for mut row in rows {
        row.sort_by(|a, b| a.rect.left.total_cmp(&b.rect.left));
        let mut chunks: Vec<Vec<Run>> = Vec::new();
        for ch in row {
            let new_chunk = chunks
                .last()
                .and_then(|c| c.last())
                .is_none_or(|last| ch.rect.left - last.rect.right > ch.style.size.max(last.style.size) * 2.5);
            if new_chunk {
                chunks.push(Vec::new());
            }
            chunks.last_mut().unwrap().push(ch);
        }
        for chunk in chunks {
            let mut runs: Vec<Run> = Vec::new();
            let mut rect = chunk[0].rect;
            for mut ch in chunk {
                if let Some(last) = runs.last_mut() {
                    let gap = ch.rect.left - last.rect.right;
                    if gap > ch.style.size * 0.18
                        && needs_space(last.text.chars().last().unwrap(), ch.text.chars().next().unwrap())
                    {
                        ch.text.insert(0, ' ');
                    }
                    if last.style == ch.style {
                        last.text.push_str(&ch.text);
                        last.rect = last.rect.union(ch.rect);
                        rect = rect.union(ch.rect);
                        continue;
                    }
                }
                rect = rect.union(ch.rect);
                runs.push(ch);
            }
            if runs.iter().all(|r| r.text.trim().is_empty()) {
                continue;
            }
            lines.push(Line { runs, rect, page, page_width: width, page_height: height });
        }
    }
    lines
}
