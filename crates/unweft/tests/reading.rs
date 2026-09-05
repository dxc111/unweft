use unweft::{ReadingOptions, convert, format_html};

#[test]
fn reformatting_preserves_content_and_is_reversible_and_idempotent() {
    let result = convert(include_bytes!("../../../web/sample.pdf"), None).unwrap();
    let options = ReadingOptions {
        font_size: 22.0,
        line_height: 2.0,
        caption_font_size: 16.0,
        heading_scale: 1.15,
        hide_running: false,
        ..Default::default()
    };
    let formatted = format_html(&result.html, &options).unwrap();
    assert_eq!(formatted.split_once("</head>").unwrap().1, result.html.split_once("</head>").unwrap().1);
    assert_eq!(format_html(&formatted, &options).unwrap(), formatted);
    assert_eq!(format_html(&formatted, &ReadingOptions::default()).unwrap(), result.html);
    assert!(formatted.contains("--reading-font:22.00px"));
    assert!(!formatted.contains("[data-running]{display:none"));
    assert!(result.html.contains("[data-running]{display:none"));
}

#[test]
fn original_span_sizes_can_be_restored_without_losing_scripts_or_figures() {
    let result = convert(include_bytes!("../../../web/sample.pdf"), None).unwrap();
    let options = ReadingOptions { normalize_body_font: false, ..Default::default() };
    let formatted = format_html(&result.html, &options).unwrap();
    assert_eq!(formatted.split_once("<body>").unwrap().1, result.html.split_once("<body>").unwrap().1);
    assert!(!formatted.contains("main :is(p,li,td) span{font-size:inherit!important}"));
    assert!(formatted.contains("<figcaption>"));
}

#[test]
fn formatting_rejects_unsupported_html_and_invalid_options() {
    assert!(format_html("<html><body>Unrelated HTML</body></html>", &ReadingOptions::default()).is_err());
    let html = convert(include_bytes!("../../../web/sample.pdf"), None).unwrap().html;
    for size in [0.0, -1.0, 500.0, f32::NAN, f32::INFINITY] {
        assert!(format_html(&html, &ReadingOptions { font_size: size, ..Default::default() }).is_err());
    }
    assert!(format_html(&html.replace("</style></head>", "</head>"), &ReadingOptions::default()).is_err());
}
