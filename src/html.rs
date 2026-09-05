use crate::model::{Block, Conversion, Line, Run};

pub fn escape(text: &str) -> String {
    text.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;").replace('\'', "&#39;")
}

pub fn inline(lines: &[Line]) -> String {
    let mut runs: Vec<Run> = Vec::new();
    for line in lines {
        let mut next = line.runs.clone();
        if let Some(first) = next.first_mut() {
            first.text = first.text.trim_start().into();
        }
        if let Some(last) = next.last_mut() {
            last.text = last.text.trim_end().into();
        }
        next.retain(|r| !r.text.is_empty());
        if let (Some(last), Some(first)) = (runs.last_mut(), next.first()) {
            let left = last.text.chars().last().unwrap();
            let right = first.text.chars().next().unwrap();
            let word = last.text.split_whitespace().last().unwrap_or("");
            if left == '-'
                && right.is_ascii_lowercase()
                && word.len() > 2
                && word[..word.len() - 1].chars().all(|c| c.is_ascii_alphabetic())
            {
                last.text.pop();
            } else if crate::lines::needs_space(left, right) {
                last.text.push(' ');
            }
        }
        runs.extend(next);
    }
    runs.into_iter()
        .map(|run| {
            let mut text = escape(&run.text);
            if run.style.italic {
                text = format!("<em>{text}</em>");
            }
            if run.style.bold {
                text = format!("<strong>{text}</strong>");
            }
            format!("<span style=\"font-size:{:.2}pt;color:{}\">{text}</span>", run.style.size, run.style.color)
        })
        .collect()
}

pub fn render(blocks: Vec<Block>, pages: usize, mut warnings: Vec<String>) -> Conversion {
    let mut html = String::from("<!doctype html><html lang=\"und\"><head><meta charset=\"utf-8\"><meta name=\"viewport\" content=\"width=device-width,initial-scale=1\"><title>Converted PDF</title><style>body{margin:0;background:#fff;color:#222}.pdf-content{max-width:760px;margin:auto;padding:24px;font-family:system-ui,sans-serif;line-height:1.6;overflow-wrap:anywhere}.pdf-content p{margin:0 0 1em}.pdf-content figure{margin:1.5em 0}.pdf-content img{display:block;max-width:100%;height:auto}.pdf-content figcaption{margin-top:.5em}</style></head><body><article class=\"pdf-content\">");
    let mut paragraphs = 0;
    let mut images = 0;
    for block in blocks {
        match block {
            Block::Text { lines, heading } => {
                let tag = if heading {
                    "h2"
                } else {
                    paragraphs += 1;
                    "p"
                };
                html.push_str(&format!(
                    "<{tag} data-page-start=\"{}\" data-page-end=\"{}\">{}</{tag}>",
                    lines.first().unwrap().page + 1,
                    lines.last().unwrap().page + 1,
                    inline(&lines)
                ));
            }
            Block::Figure { picture, caption } => {
                images += 1;
                html.push_str(&format!(
                    "<figure data-extraction=\"rendered-region\" data-page=\"{}\"><img src=\"{}\" alt=\"\">",
                    picture.page + 1,
                    picture.data_url
                ));
                if !caption.is_empty() {
                    html.push_str(&format!("<figcaption>{}</figcaption>", inline(&caption)));
                }
                html.push_str("</figure>");
            }
            Block::Margins(lines) => {
                warnings.push(format!(
                    "{} small page-margin lines were retained separately from the reading flow.",
                    lines.len()
                ));
                html.push_str("<details class=\"pdf-margins\"><summary>Page margins</summary>");
                for line in lines {
                    html.push_str(&format!("<p data-page=\"{}\">{}</p>", line.page + 1, inline(&[line])));
                }
                html.push_str("</details>");
            }
        }
    }
    html.push_str("</article></body></html>");
    Conversion { html, pages, paragraphs, images, warnings }
}
