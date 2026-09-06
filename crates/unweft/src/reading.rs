use serde::{Deserialize, Serialize};

// Keep this persisted format marker compatible with HTML saved before the Unweft rename.
const MARKER: &str = "<meta name=\"pdf2html\" content=\"rust-reading-v1\">";
const START: &str = "<style id=\"pdf-reading-style\">";

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(default, rename_all = "camelCase", deny_unknown_fields)]
pub struct ReadingOptions {
    pub font_size: f32,
    pub line_height: f32,
    pub caption_font_size: f32,
    pub heading_scale: f32,
    pub content_width: u16,
    pub normalize_body_font: bool,
    pub hide_running: bool,
}

impl Default for ReadingOptions {
    fn default() -> Self {
        Self {
            font_size: 18.0,
            line_height: 1.8,
            caption_font_size: 15.0,
            heading_scale: 1.0,
            content_width: 720,
            normalize_body_font: true,
            hide_running: true,
        }
    }
}

/// Reformat only HTML emitted by this converter. This is not an HTML sanitizer.
/// Replacing a dedicated style block preserves all text, images and provenance.
pub fn format_html(input: &str, options: &ReadingOptions) -> Result<String, String> {
    format_html_with_limits(input, options, &crate::ResourceLimits::default())
}

pub fn format_html_with_limits(
    input: &str,
    options: &ReadingOptions,
    limits: &crate::ResourceLimits,
) -> Result<String, String> {
    limits.validate()?;
    crate::ResourceLimits::check("HTML bytes", input.len(), Some(limits.max_html_bytes))?;
    format_owned(input.to_owned(), options, limits)
}

pub(crate) fn format_owned(
    mut input: String,
    options: &ReadingOptions,
    limits: &crate::ResourceLimits,
) -> Result<String, String> {
    limits.validate()?;
    crate::ResourceLimits::check("HTML bytes", input.len(), Some(limits.max_html_bytes))?;
    for (value, min, max, name) in [
        (options.font_size, 12.0, 28.0, "fontSize"),
        (options.line_height, 1.2, 2.4, "lineHeight"),
        (options.caption_font_size, 10.0, 24.0, "captionFontSize"),
        (options.heading_scale, 0.75, 1.5, "headingScale"),
        (options.content_width as f32, 320.0, 1200.0, "contentWidth"),
    ] {
        if !value.is_finite() || !(min..=max).contains(&value) {
            return Err(format!("format: {name} must be between {min} and {max}"));
        }
    }
    if input.matches(MARKER).count() != 1 || input.matches(START).count() != 1 {
        return Err("format: expected HTML from the Rust reading formatter (v1)".into());
    }
    let start = input.find(START).unwrap() + START.len();
    let end = start + input[start..].find("</style>").ok_or("format: missing style boundary")?;
    let mut css = format!(
        "body{{--reading-font:{:.2}px;--reading-leading:{:.2};--caption-font:{:.2}px;--heading-scale:{:.2};--reading-width:{}px}}\n{}",
        options.font_size,
        options.line_height,
        options.caption_font_size,
        options.heading_scale,
        options.content_width,
        include_str!("reading.css")
    );
    if options.normalize_body_font {
        css.push_str("main :is(p,li,td) span{font-size:inherit!important}main :is(p,li,td) :is(sup,sub){font-size:.75em!important}\n");
    }
    if options.hide_running {
        css.push_str("[data-running]{display:none!important}\n");
    }
    let size = input
        .len()
        .checked_sub(end - start)
        .and_then(|n| n.checked_add(css.len()))
        .ok_or("budget: HTML byte count overflow")?;
    crate::ResourceLimits::check("HTML bytes", size, Some(limits.max_html_bytes))?;
    input.replace_range(start..end, &css);
    Ok(input)
}

pub(crate) fn slot() -> String {
    format!("{MARKER}{START}</style>")
}
