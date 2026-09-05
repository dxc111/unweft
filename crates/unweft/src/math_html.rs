use crate::lines::Span;
use base64::Engine;

pub fn write(html: &mut String, span: &Span, images: &[Vec<u8>]) -> Result<(), String> {
    let math = span.math.as_ref().ok_or("html: missing mathematical region")?;
    let png = images.get(math.image).ok_or("html: missing mathematical image")?;
    let page = span.sources.first().map_or(1, |s| s.page + 1);
    let width = (math.rect.width() + 4.0) / math.size;
    let height = (math.rect.height() + 4.0) / math.size;
    let offset = (math.baseline - math.rect.bottom - 2.0) / math.size;
    if !math.display {
        html.push_str(&format!("<span class=\"math-inline\" tabindex=\"0\" role=\"img\" aria-label=\"Original formula from page {page}\" style=\"vertical-align:{offset:.3}em\">"));
    }
    let rect = math.rect;
    let attributes = format!(
        "class=\"math-image\" data-math-page=\"{page}\" data-math-rect=\"{:.3},{:.3},{:.3},{:.3}\" style=\"width:{width:.3}em;height:{height:.3}em\"",
        rect.left, rect.top, rect.right, rect.bottom
    );
    let data = base64::engine::general_purpose::STANDARD.encode(png);
    if math.labels.is_empty() {
        html.push_str(&format!(
            "<img {attributes} alt=\"Original formula from page {page}\" src=\"data:image/png;base64,{data}\">"
        ));
    } else {
        // The embedded renderer has no CJK system fonts. Restore verified Unicode
        // from unembedded fonts as positioned browser text over the original math.
        let (w, h) = (rect.width() + 4.0, rect.height() + 4.0);
        html.push_str(&format!("<svg {attributes} xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 {w:.3} {h:.3}\" role=\"img\" aria-label=\"Original formula from page {page}\"><image width=\"{w:.3}\" height=\"{h:.3}\" href=\"data:image/png;base64,{data}\"/>"));
        for label in &math.labels {
            html.push_str(&format!(
                "<text x=\"{:.3}\" y=\"{:.3}\" style=\"font-size:{:.3}px;font-family:serif;fill:{}\">",
                label.x - rect.left + 2.0,
                label.y - rect.top + 2.0,
                label.size,
                label.color
            ));
            crate::html::escape_into(html, &label.text);
            html.push_str("</text>");
        }
        html.push_str("</svg>");
    }
    if !math.display {
        html.push_str("</span>");
    }
    Ok(())
}
