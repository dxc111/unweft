use crate::{lines::Span, semantic::Block};
use base64::Engine;

pub fn document(blocks: &[Block], images: &[Vec<u8>], limits: &crate::ResourceLimits) -> Result<String, String> {
    let mut sizes: std::collections::HashMap<usize, Vec<f32>> = std::collections::HashMap::new();
    for block in blocks.iter().filter(|b| b.kind == "paragraph") {
        for line in &block.lines {
            sizes.entry(block.page).or_default().extend(std::iter::repeat_n(line.size, line.text().chars().count()));
        }
    }
    let scales: std::collections::HashMap<usize, f32> = sizes
        .into_iter()
        .map(|(page, mut sizes)| {
            sizes.sort_by(f32::total_cmp);
            (page, 12.0 / sizes.get(sizes.len() / 2).copied().unwrap_or(12.0).max(1.0))
        })
        .collect();
    let mut html = String::from(
        "<!doctype html><html lang=\"und\"><head><meta charset=\"utf-8\"><meta name=\"viewport\" content=\"width=device-width,initial-scale=1\"><meta http-equiv=\"Content-Security-Policy\" content=\"default-src 'none'; img-src data:; style-src 'unsafe-inline'\"><title>Converted PDF</title><style>body{max-width:52rem;margin:2rem auto;padding:0 1rem;line-height:1.65;overflow-wrap:anywhere;color:#202020}p{margin:.8em 0}h2{line-height:1.3}figure{margin:1.2em 0}img{max-width:100%;height:auto}figcaption{font-size:.9em;color:#444}</style></head><body><main>",
    );
    html.insert_str(html.find("</style>").unwrap(), ".table-scroll{overflow-x:auto;margin:1.2em 0}table{border-collapse:collapse;width:100%}td{border:1px solid #aaa;padding:.45em .65em;vertical-align:top}aside{color:#666;margin:1em 0}sup,sub{line-height:0}");
    html.insert_str(html.find("</head>").unwrap(), &crate::reading::slot());
    let mut list_open = false;
    for block in blocks {
        if list_open && block.kind != "list-item" {
            html.push_str("</ul>");
            list_open = false;
        }
        if !list_open && block.kind == "list-item" {
            html.push_str("<ul>");
            list_open = true;
        }
        let scale = scales.get(&block.page).copied().unwrap_or(1.0);
        match block.kind {
            "math" => {
                html.push_str(&format!("<div class=\"math-display\" data-page=\"{}\" role=\"region\" tabindex=\"0\" aria-label=\"Original formula from page {}\">", block.page+1, block.page+1));
                write_spans(&mut html, &block.content, scale, images)?;
                html.push_str("</div>\n");
            }
            "table" => {
                let table = block.table.as_ref().ok_or("html: missing table")?;
                html.push_str(&format!("<div class=\"table-scroll{}\" data-page=\"{}\" role=\"region\" tabindex=\"0\" aria-label=\"Table from page {}\"><table>",
                    if table.columns > 3 { " table-wide" } else { "" }, block.page + 1, block.page + 1));
                if !block.caption_content.is_empty() {
                    html.push_str("<caption>");
                    write_caption(&mut html, block, scale, images)?;
                    html.push_str("</caption>");
                }
                html.push_str("<tbody>");
                let mut occupied = vec![0; table.columns];
                for (row_index, row) in table.rows.iter().enumerate() {
                    html.push_str("<tr>");
                    let mut column = 0;
                    for cell in row {
                        while column < cell.column {
                            if occupied[column] <= row_index {
                                html.push_str("<td></td>");
                            }
                            column += 1;
                        }
                        html.push_str(&format!("<td colspan=\"{}\" rowspan=\"{}\">", cell.columns, cell.rows));
                        for end in &mut occupied[cell.column..cell.column + cell.columns] {
                            *end = row_index + cell.rows;
                        }
                        write_spans(&mut html, &crate::normalize::lines(&cell.lines), scale, images)?;
                        html.push_str("</td>");
                        column += cell.columns;
                    }
                    while column < table.columns {
                        if occupied[column] <= row_index {
                            html.push_str("<td></td>");
                        }
                        column += 1;
                    }
                    html.push_str("</tr>");
                }
                html.push_str("</tbody></table></div>\n");
            }
            "figure" | "reference" => {
                let index = block.image.ok_or("html: figure lacks a resource")?;
                let png = images.get(index).ok_or("html: missing figure resource")?;
                if block.kind == "reference" {
                    html.push_str(&format!("<details><summary>Page {} visual reference</summary>", block.page + 1));
                }
                html.push_str(&format!("<figure data-page=\"{}\"><img alt=\"", block.page + 1));
                let labels = block.visual_text.iter().map(|l| l.text()).collect::<Vec<_>>().join(" ");
                escape_into(
                    &mut html,
                    &if labels.is_empty() { format!("Figure from page {}", block.page + 1) } else { labels },
                );
                html.push_str("\" src=\"data:image/png;base64,");
                base64::engine::general_purpose::STANDARD.encode_string(png, &mut html);
                html.push_str("\">");
                if !block.caption_content.is_empty() {
                    html.push_str("<figcaption>");
                    write_caption(&mut html, block, scale, images)?;
                    html.push_str("</figcaption>");
                }
                html.push_str("</figure>\n");
                if block.kind == "reference" {
                    html.push_str("</details>\n");
                }
            }
            _ => {
                let tag = match block.kind {
                    "heading" => match block.heading_level.unwrap_or(2) {
                        1 => "h1",
                        2 => "h2",
                        3 => "h3",
                        4 => "h4",
                        5 => "h5",
                        _ => "h6",
                    },
                    "margin" => "aside",
                    "list-item" => "li",
                    _ => "p",
                };
                html.push_str(&format!(
                    "<{tag} data-page=\"{}\" data-end-page=\"{}\" data-role=\"{}\"{}>",
                    block.page + 1,
                    block.end_page + 1,
                    block.kind,
                    block.running.map(|side| format!(" data-running=\"{side}\"")).unwrap_or_default()
                ));
                let mut content = block.content.clone();
                if block.kind == "list-item"
                    && let Some(first) = content.first_mut()
                {
                    first.text = first.text.trim_start().trim_start_matches('•').trim_start().to_owned();
                }
                write_spans(&mut html, &content, scale, images)?;
                html.push_str(&format!("</{tag}>\n"));
            }
        }
        crate::ResourceLimits::check("HTML bytes", html.len(), Some(limits.max_html_bytes))?;
    }
    if list_open {
        html.push_str("</ul>");
    }
    html.push_str("</main></body></html>");
    crate::reading::format_owned(html, &crate::ReadingOptions::default(), limits)
}

fn write_caption(html: &mut String, block: &Block, scale: f32, images: &[Vec<u8>]) -> Result<(), String> {
    let mut start = 0;
    for end in (1..block.caption.len())
        .filter(|&i| crate::lines::caption(&block.caption[i].text()))
        .chain(std::iter::once(block.caption.len()))
    {
        if start != 0 {
            html.push_str("<br>");
        }
        write_spans(html, &crate::normalize::lines(&block.caption[start..end]), scale, images)?;
        start = end;
    }
    Ok(())
}

fn write_spans(html: &mut String, spans: &[Span], scale: f32, images: &[Vec<u8>]) -> Result<(), String> {
    for span in spans {
        if span.math.is_some() {
            crate::math_html::write(html, span, images)?;
            continue;
        }
        let tag = match span.script {
            1 => "sup",
            -1 => "sub",
            _ => "span",
        };
        html.push_str(&format!(
            "<{tag} style=\"font-size:{:.2}pt;color:{}\">",
            span.style.size * scale,
            span.style.color
        ));
        if let Some(outline) = &span.outline {
            let height = (outline.ascent - outline.descent).max(1.0);
            html.push_str(&format!("<svg class=\"pdf-glyph\" role=\"img\" aria-label=\"Original glyph without Unicode\" xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 {} {} {}\" style=\"width:{}em;height:{}em;vertical-align:{}em;overflow:visible\"><path fill=\"currentColor\" d=\"{}\"/></svg>",
                -outline.ascent, outline.width.max(1.0), height, outline.width / 1000.0, height / 1000.0, outline.descent / 1000.0, outline.path));
            escape_into(html, &span.text.replace('\u{fffc}', ""));
            html.push_str(&format!("</{tag}>"));
            continue;
        }
        if span.style.bold {
            html.push_str("<strong>");
        }
        if span.style.italic {
            html.push_str("<em>");
        }
        escape_into(html, &span.text);
        if span.style.italic {
            html.push_str("</em>");
        }
        if span.style.bold {
            html.push_str("</strong>");
        }
        html.push_str(&format!("</{tag}>"));
    }
    Ok(())
}

pub fn escape_into(out: &mut String, text: &str) {
    for ch in text.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            _ => out.push(ch),
        }
    }
}
