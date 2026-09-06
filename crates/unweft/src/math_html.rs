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
    if png.is_empty() {
        return Err("html: mathematical image was not rendered".into());
    }
    html.push_str(&format!("<img {attributes} alt=\"Original formula from page {page}\" src=\"data:image/png;base64,"));
    base64::engine::general_purpose::STANDARD.encode_string(png, html);
    html.push_str("\">");
    if !math.display {
        html.push_str("</span>");
    }
    Ok(())
}
