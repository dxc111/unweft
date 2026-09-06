use crate::{
    figures::{self, Figure},
    lines::{self, Line},
    model::{Diagnostic, PageEvidence, Rect},
    regions,
};
use serde::Serialize;

#[derive(Clone, Debug, Serialize)]
pub struct Block {
    pub kind: &'static str,
    pub page: usize,
    pub end_page: usize,
    pub rect: Rect,
    pub lines: Vec<Line>,
    pub image: Option<usize>,
    pub caption: Vec<Line>,
    pub content: Vec<lines::Span>,
    pub caption_content: Vec<lines::Span>,
    pub structure_key: Option<usize>,
    pub structure_id: Option<String>,
    pub table: Option<crate::tables::Table>,
    pub heading_level: Option<u8>,
    pub running: Option<&'static str>,
}

pub struct PageLayout {
    pub blocks: Vec<Block>,
    pub figures: Vec<Figure>,
    pub diagnostics: Vec<Diagnostic>,
}

pub fn page(page: &PageEvidence) -> PageLayout {
    let (original, gutter) = lines::geometry(page);
    let (mut lines, math_regions) = crate::math::prepare(page, original, gutter);
    let mut tables = crate::tables::detect(page, &lines);
    let mut figures = figures::detect(page, &lines);
    figures.retain(|f| {
        !math_regions.iter().any(|m| crate::math_display::contained(f.rect, m.rect, 2.0))
            && (f.caption.is_some()
                || !tables.iter().any(|t| {
                    f.rect.left >= t.rect.left - 3.0
                        && f.rect.right <= t.rect.right + 3.0
                        && f.rect.top >= t.rect.top - 3.0
                        && f.rect.bottom <= t.rect.bottom + 3.0
                }))
    });
    for span in lines
        .iter_mut()
        .chain(tables.iter_mut().flat_map(|t| &mut t.rows).flatten().flat_map(|c| &mut c.lines))
        .flat_map(|l| &mut l.spans)
    {

        if let Some(math) = &mut span.math {
            math.image += figures.len();
        }
    }
    let mut claimed = vec![false; lines.len()];
    let mut blocks = Vec::new();
    let mut diagnostics = Vec::new();
    for table in tables {
        for &i in &table.claimed {
            claimed[i] = true;
        }
        blocks.push(Block {
            kind: "table",
            page: page.page,
            end_page: page.page,
            rect: table.rect,
            lines: Vec::new(),
            image: None,
            caption: Vec::new(),
            content: Vec::new(),
            caption_content: Vec::new(),
            structure_key: None,
            structure_id: None,
            table: Some(table),
            heading_level: None,
            running: None,
        });
    }
    let mut sizes: Vec<f32> = lines
        .iter()
        .filter(|l| !l.rotated)
        .flat_map(|l| std::iter::repeat_n(l.size, l.text().chars().count()))
        .collect();
    sizes.sort_by(f32::total_cmp);
    let ocr = lines.iter().filter(|l| l.ocr).count() * 2 > lines.len();
    let body = sizes.get(if ocr { sizes.len() * 80 / 100 } else { sizes.len() / 2 }).copied().unwrap_or(12.0);
    for line in lines.iter_mut().filter(|l| l.ocr) {
        line.size = line.size.max(body * 0.9);
        for span in &mut line.spans {
            span.style.size = line.size;
        }
    }
    if ocr {
        diagnostics.push(Diagnostic {page:Some(page.page),stage:"text",code:"ocr-text-layer",message:"Reflow uses the PDF's hidden OCR text. Recognition errors and private-use codes in that source layer require comparison with the page reference.".into()});
    }
    for (index, figure) in figures.iter().enumerate() {
        let mut captions = Vec::new();
        if let Some(caption) = figure.caption {
            claimed[caption] = true;
            captions.push(lines[caption].clone());
            if lines[caption].size < body * 0.95 {
                loop {
                    let last = captions.last().unwrap();
                    let next = lines
                        .iter()
                        .enumerate()
                        .filter(|(i, l)| {
                            !claimed[*i]
                                && l.baseline > last.baseline
                                && l.baseline - last.baseline < last.size * 1.5
                                && (l.rect.left - lines[caption].rect.left).abs() < last.size * 0.5
                                && (l.size - lines[caption].size).abs() < last.size * 0.06
                                && !lines::caption(&l.text())
                        })
                        .min_by(|(_, a), (_, b)| a.baseline.total_cmp(&b.baseline));
                    if let Some((i, line)) = next {
                        claimed[i] = true;
                        captions.push(line.clone());
                    } else {
                        break;
                    }
                    if captions.len() >= 12 {
                        break;
                    }
                }
            } else {
                diagnostics.push(Diagnostic{page:Some(page.page),stage:"layout",code:"caption-continuation",
                    message:"Only the numbered caption line is attached; ambiguous following lines remain readable in the body.".into()});
            }
        }
        for (i, line) in lines.iter().enumerate() {
            if figure.caption.is_some()
                && figure
                    .rect
                    .intersection(line.rect)
                    .is_some_and(|r| r.width() * r.height() > line.rect.width() * line.rect.height() * 0.95)
            {
                // Rasterization preserves these labels; retain their raw glyphs in evidence.
                claimed[i] = true;
            }
        }
        let rect = captions.iter().fold(figure.rect, |r, l| r.union(l.rect));
        let overlapped_characters: usize =
            lines.iter().filter(|l| l.rect.overlaps(figure.rect, 0.0)).map(|l| l.text().chars().count()).sum();
        let reference = figure.caption.is_none()
            && (overlapped_characters > 200
                || overlapped_characters > 12
                    && figure.rect.width() > figure.rect.height() * 5.0
                    && figure.rect.height() < 70.0);
        if figure.caption.is_none() && overlapped_characters > 40 {
            diagnostics.push(Diagnostic {
                page: Some(page.page),
                stage: "layout",
                code: "text-over-image",
                message:
                    "Text overlaps an unclassified image region; text is retained and may duplicate the rendered image."
                        .into(),
            });
        }
        blocks.push(Block {
            kind: if reference { "reference" } else { "figure" },
            page: page.page,
            end_page: page.page,
            rect,
            lines: Vec::new(),
            image: Some(index),
            caption: captions,
            content: Vec::new(),
            caption_content: Vec::new(),
            structure_key: None,
            structure_id: None,
            table: None,
            heading_level: None,
            running: None,
        });
    }
    for (index, line) in lines.into_iter().enumerate() {
        if claimed[index] {
            continue;
        }
        let text = line.text();
        let math_image = line.spans.iter().find_map(|s| s.math.as_ref().filter(|m| m.display).map(|m| m.image));
        let heading = line.spans.iter().all(|s| s.math.is_none())
            && (line.size > body * 1.2 || line.bold() && text.chars().count() < 80)
            && !lines::caption(&text);
        let tags: std::collections::HashSet<i64> =
            line.spans.iter().flat_map(|s| s.glyphs.iter()).filter_map(|&i| page.glyphs[i].mcid).collect();
        let tag = if tags.len() == 1 { tags.iter().next().and_then(|id| page.structure.get(id)) } else { None };
        let margin = line.rotated
            || line.size < body * 0.9
                && text.chars().count() < 160
                && (line.rect.bottom < page.height * 0.055 || line.rect.top > page.height * 0.94);
        let kind = if math_image.is_some() {
            "math"
        } else {
            tag.map_or(
                if margin {
                    "margin"
                } else if text.trim_start().starts_with('•') {
                    "list-item"
                } else if heading {
                    "heading"
                } else {
                    "paragraph"
                },
                |(_, role)| {
                    if matches!(role.as_str(), "H" | "H1" | "H2" | "H3" | "H4" | "H5" | "H6") {
                        "heading"
                    } else {
                        "paragraph"
                    }
                },
            )
        };
        blocks.push(Block {
            kind,
            page: page.page,
            end_page: page.page,
            rect: line.rect,
            lines: vec![line],
            image: math_image,
            caption: Vec::new(),
            content: Vec::new(),
            caption_content: Vec::new(),
            structure_key: tag.map(|(order, _)| *order),
            structure_id: None,
            table: None,
            heading_level: tag
                .and_then(|(_, role)| role.strip_prefix('H')?.parse::<u8>().ok())
                .filter(|n| (1..=6).contains(n)),
            running: None,
        });
    }
    // Text-bearing page backgrounds must not span the gutter used for body ordering.
    let references: Vec<Block> =
        blocks.iter().filter(|b| b.kind == "reference" || b.kind == "margin").cloned().collect();
    blocks.retain(|b| b.kind != "reference" && b.kind != "margin");
    let mut order = regions::order(&blocks.iter().map(|b| b.rect).collect::<Vec<_>>());
    if !page.structure.is_empty() {
        if references.is_empty() && blocks.iter().all(|b| b.structure_key.is_some()) {
            order.sort_by_key(|&i| blocks[i].structure_key);
        } else {
            for block in &mut blocks {
                block.structure_key = None;
            }
            diagnostics.push(Diagnostic {
                page: Some(page.page),
                stage: "layout",
                code: "structure-block-fallback",
                message:
                    "Mixed tags or figure regions prevent complete structural ordering; geometric order is retained."
                        .into(),
            });
        }
    }
    let mut merged: Vec<Block> = Vec::new();
    for index in order {
        let block = &blocks[index];
        if let Some(last) = merged.last_mut().filter(|last| {
            let interior = crate::document_layout::edge(last, page.height).is_none()
                && crate::document_layout::edge(block, page.height).is_none();
            (last.kind == "heading" || interior)
                && block.rect.top >= last.lines.last().map_or(last.rect.top, |l| l.rect.top)
                && can_join(last, block, false)
        }) {
            last.rect = last.rect.union(block.rect);
            last.lines.extend(block.lines.clone());
        } else {
            merged.push(block.clone());
        }
    }
    merged.extend(references);
    if !math_regions.is_empty() {
        diagnostics.push(Diagnostic {
            page: Some(page.page),
            stage: "layout",
            code: "math-visual",
            message: "Mathematical regions preserve their source appearance; no LaTeX recognition is performed.".into(),
        });
    }
    figures.extend(math_regions.into_iter().map(|m| Figure { rect: m.rect, caption: None, math: true }));
    PageLayout { blocks: merged, figures, diagnostics }
}

pub use crate::paragraphs::can_join;
