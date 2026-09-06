use crate::lines::{Line, Span, cjk_pair};

/// Preserve source lines; all output-only whitespace changes happen before HTML serialization.
pub fn lines(lines: &[Line]) -> Vec<Span> {
    with_words(lines, &Default::default())
}

pub fn with_words(lines: &[Line], words: &std::collections::HashSet<String>) -> Vec<Span> {
    let mut output: Vec<Span> = Vec::new();
    for line in lines {
        let mut spans = line.spans.clone();
        for span in &mut spans {
            span.text.retain(|c| !c.is_control() || c.is_whitespace());
            if span.text.chars().all(char::is_whitespace) && span.style.size < line.size * 0.72 {
                span.style.size = line.size;
            }
        }
        if let Some(last) = output.last_mut() {
            last.text = last.text.trim_end().to_string();
        }
        if let Some(first) = spans.first_mut() {
            first.text = first.text.trim_start().to_string();
        }
        let previous = output.iter().rev().find_map(|s| s.text.chars().last());
        let first = spans.iter().find_map(|s| s.text.chars().next());
        let verified_hyphen = previous == Some('-') && {
            let before = output.iter().map(|s| s.text.as_str()).collect::<String>();
            let after = spans.iter().map(|s| s.text.as_str()).collect::<String>();
            let left = before
                .trim_end_matches('-')
                .rsplit(|c: char| !c.is_ascii_alphabetic() && c != '-')
                .next()
                .unwrap_or("");
            let right = after.split(|c: char| !c.is_ascii_alphabetic() && c != '-').next().unwrap_or("");
            !left.is_empty()
                && !right.is_empty()
                && !left.contains('-')
                && !right.contains('-')
                && words.contains(&format!("{left}{right}").to_lowercase())
                && !words.contains(&format!("{left}-{right}").to_lowercase())
        };
        if previous == Some('\u{ad}') || verified_hyphen {
            if let Some(span) = output.iter_mut().rev().find(|s| !s.text.is_empty()) {
                span.text.pop();
            }
        } else if let (Some(a), Some(b)) = (previous, first)
            && a != '-'
            && !cjk_pair(Some(a), Some(b))
            && let Some(span) = output.last_mut()
        {
            span.text.push(' ');
        }
        output.extend(spans);
    }
    if let Some(last) = output.last_mut() {
        last.text = last.text.trim_end().to_string();
    }
    output
}
