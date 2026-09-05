use crate::{html, layout, lines, model::*};

fn line(text: &str, page: usize, x: f32, y: f32) -> Line {
    let rect = Rect { left: x, top: y, right: x + 180.0, bottom: y + 12.0 };
    Line {
        runs: vec![Run {
            text: text.into(),
            rect,
            style: Style { size: 12.0, bold: false, italic: false, color: "#000000ff".into() },
        }],
        rect,
        page,
        page_width: 600.0,
        page_height: 800.0,
    }
}

fn page(lines: Vec<Line>) -> Page {
    Page { lines, pictures: Vec::new() }
}
fn render(pages: Vec<Page>) -> Conversion {
    let count = pages.len();
    html::render(layout::reconstruct(pages), count, Vec::new())
}

#[test]
fn joins_wrapped_text_without_losing_emphasis() {
    let first = line("Wrapped text", 0, 50.0, 80.0);
    let mut next = line("stays bold", 0, 50.0, 96.0);
    next.runs[0].style.bold = true;
    let result = render(vec![page(vec![first, next])]);
    assert_eq!(result.paragraphs, 1);
    assert!(result.html.contains("Wrapped text "));
    assert!(result.html.contains("<strong>stays bold</strong>"));
}

#[test]
fn chinese_line_join_does_not_insert_spaces() {
    let output = html::inline(&[line("中文段落", 0, 50.0, 80.0), line("跨行继续。", 0, 50.0, 96.0)]);
    assert!(!output.contains("中文段落 "));
    assert!(output.contains("中文段落</span><span"));
    assert!(!lines::needs_space('落', '跨'));
}

#[test]
fn joins_page_continuation_but_not_completed_sentence() {
    let first = line("This continues", 0, 50.0, 735.0);
    let next = line("on another page", 1, 50.0, 55.0);
    let result = render(vec![page(vec![first.clone()]), page(vec![next.clone()])]);
    assert_eq!(result.paragraphs, 1);
    assert!(result.html.contains("data-page-start=\"1\" data-page-end=\"2\""));
    let mut completed = first;
    completed.runs[0].text.push('.');
    assert_eq!(render(vec![page(vec![completed]), page(vec![next])]).paragraphs, 2);
}

#[test]
fn never_deletes_repeated_body_near_page_edges() {
    let result = render(vec![
        page(vec![line("Repeated header", 0, 50.0, 10.0), line("Body one.", 0, 50.0, 100.0)]),
        page(vec![line("Repeated header", 1, 50.0, 10.0), line("Body two.", 1, 50.0, 100.0)]),
    ]);
    assert_eq!(result.html.matches("Repeated header").count(), 2);
    assert!(result.html.contains("Body one."));
    assert!(result.html.contains("Body two."));
}

#[test]
fn columns_read_down_before_across() {
    let result = render(vec![page(vec![
        line("Left one", 0, 40.0, 100.0),
        line("Right one", 0, 340.0, 100.0),
        line("Left two", 0, 40.0, 116.0),
        line("Right two", 0, 340.0, 116.0),
    ])]);
    assert!(result.html.find("Left two").unwrap() < result.html.find("Right one").unwrap());
    assert_eq!(result.paragraphs, 2);
}

#[test]
fn preserves_image_caption_and_separate_body() {
    let image = Picture {
        rect: Rect { left: 50.0, top: 100.0, right: 210.0, bottom: 200.0 },
        page: 0,
        data_url: "data:image/png;base64,AA==".into(),
    };
    let result = render(vec![Page {
        pictures: vec![image],
        lines: vec![line("Figure 1. Caption", 0, 50.0, 210.0), line("Separate body.", 0, 50.0, 250.0)],
    }]);
    assert_eq!(result.images, 1);
    assert_eq!(result.paragraphs, 1);
    assert!(result.html.contains("<figcaption>"));
    assert_eq!(result.html.matches("Figure 1. Caption").count(), 1);
}

#[test]
fn escapes_pdf_text_and_preserves_inline_color() {
    let mut text = line("<script>alert('x') & text</script>", 0, 50.0, 100.0);
    text.runs[0].style.color = "#cc1122ff".into();
    let output = html::inline(&[text]);
    assert!(!output.contains("<script>"));
    assert!(output.contains("&lt;script&gt;"));
    assert!(output.contains("color:#cc1122ff"));
}

#[test]
fn joins_hyphenated_wraps_but_retains_numeric_hyphen() {
    let joined = html::inline(&[line("inter-", 0, 50.0, 80.0), line("national", 0, 50.0, 96.0)]);
    assert!(joined.contains("inter</span>"));
    let numeric = html::inline(&[line("ISO-", 0, 50.0, 80.0), line("9001", 0, 50.0, 96.0)]);
    assert!(numeric.contains("ISO-"));
}

#[test]
fn spanning_heading_splits_column_bands() {
    let mut heading = line("Spanning heading", 0, 40.0, 138.0);
    heading.rect.right = 550.0;
    heading.runs[0].style.size = 20.0;
    let result = render(vec![page(vec![
        line("L1", 0, 40.0, 100.0),
        line("R1", 0, 340.0, 100.0),
        line("L2", 0, 40.0, 116.0),
        line("R2", 0, 340.0, 116.0),
        heading,
        line("L3", 0, 40.0, 175.0),
        line("R3", 0, 340.0, 175.0),
        line("L4", 0, 40.0, 191.0),
        line("R4", 0, 340.0, 191.0),
    ])]);
    let positions: Vec<_> = ["L1", "L2", "R1", "R2", "Spanning heading", "L3", "L4", "R3", "R4"]
        .map(|text| result.html.find(text).unwrap())
        .into();
    assert!(positions.windows(2).all(|p| p[0] < p[1]));
}

#[test]
fn text_on_panels_and_full_page_backgrounds_stays_in_reading_flow() {
    for rect in [
        Rect { left: 40.0, top: 80.0, right: 250.0, bottom: 140.0 },
        Rect { left: 0.0, top: 0.0, right: 600.0, bottom: 800.0 },
    ] {
        let image = Picture { rect, page: 0, data_url: "data:image/png;base64,AA==".into() };
        let result = render(vec![Page {
            pictures: vec![image],
            lines: vec![line("Body on a background", 0, 50.0, 100.0), line("continues visibly.", 0, 50.0, 116.0)],
        }]);
        assert_eq!(result.paragraphs, 1);
        assert!(!result.html.contains("<details"));
        assert_eq!(result.html.matches("Body on a background").count(), 1);
        assert!(result.html.contains("continues visibly."));
    }
}

#[test]
fn image_and_text_budgets_reject_incomplete_conversion() {
    assert!(crate::limits::Budget::default().image(crate::limits::MAX_IMAGE_BYTES + 1).is_err());
    assert!(crate::limits::Budget::default().text(crate::limits::MAX_PAGE_CHARS + 1).is_err());
}

#[test]
fn ordinary_chinese_body_is_not_treated_as_a_caption() {
    let image = Picture {
        rect: Rect { left: 50.0, top: 100.0, right: 210.0, bottom: 200.0 },
        page: 0,
        data_url: "data:image/png;base64,AA==".into(),
    };
    let result =
        render(vec![Page { pictures: vec![image], lines: vec![line("图片处理是正文", 0, 50.0, 210.0)] }]);
    assert!(!result.html.contains("<figcaption>"));
    assert_eq!(result.paragraphs, 1);
}
