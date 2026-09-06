use lopdf::{Document, Object, Stream, dictionary};
use unweft::{ReadingOptions, convert, format_html};

fn fixture(content: &str) -> Vec<u8> {
    let mut doc = Document::with_version("1.7");
    let pages = doc.new_object_id();
    let font = doc.add_object(dictionary! {"Type"=>"Font","Subtype"=>"Type1","BaseFont"=>"Helvetica"});
    let symbols = doc.add_object(dictionary! {"Type"=>"Font","Subtype"=>"Type1","BaseFont"=>"Symbol"});
    let cmap = doc.add_object(Stream::new(dictionary! {}, b"begincmap 1 begincodespacerange <0000> <ffff> endcodespacerange 2 beginbfchar <0001> <5176> <0002> <4ed6> endbfchar endcmap".to_vec()));
    let descendant = doc.add_object(dictionary! {"Type"=>"Font","Subtype"=>"CIDFontType2","BaseFont"=>"SimSun",
        "CIDSystemInfo"=>dictionary!{"Registry"=>Object::string_literal("Adobe"),"Ordering"=>Object::string_literal("Identity"),"Supplement"=>0},"DW"=>1000});
    let cjk = doc.add_object(dictionary! {"Type"=>"Font","Subtype"=>"Type0","BaseFont"=>"SimSun",
    "Encoding"=>"Identity-H","DescendantFonts"=>vec![descendant.into()],"ToUnicode"=>cmap});
    let stream = doc.add_object(Stream::new(dictionary! {}, content.as_bytes().to_vec()));
    let page = doc.add_object(dictionary! {"Type"=>"Page","Parent"=>pages,"Contents"=>stream,
    "MediaBox"=>vec![0.into(),0.into(),600.into(),800.into()],
    "Resources"=>dictionary!{"Font"=>dictionary!{"F"=>font,"S"=>symbols,"C"=>cjk}}});
    doc.objects.insert(pages, Object::Dictionary(dictionary! {"Type"=>"Pages","Count"=>1,"Kids"=>vec![page.into()]}));
    let root = doc.add_object(dictionary! {"Type"=>"Catalog","Pages"=>pages});
    doc.trailer.set("Root", root);
    let mut bytes = Vec::new();
    doc.save_to(&mut bytes).unwrap();
    bytes
}

const BODY: &str = "BT /F 12 Tf 50 740 Td (The following expression defines the result.) Tj ET ";

#[test]
fn numbered_piecewise_formula_is_one_region_and_keeps_neighboring_prose() {
    let pdf = fixture(&format!(
        r"{BODY}
        BT /F 12 Tf 100 693 Td (f\(x\) =) Tj /S 36 Tf 42 -7 Td ({{) Tj ET
        BT /F 12 Tf 157 705 Td (x) Tj 55 0 Td (x > 0) Tj ET
        BT /F 12 Tf 157 686 Td (0) Tj 55 0 Td (otherwise) Tj ET
        BT /F 12 Tf 300 693 Td (\(1\)) Tj ET
        BT /F 12 Tf 50 655 Td (The next paragraph remains selectable.) Tj ET"
    ));
    let result = convert(&pdf, None).unwrap();
    let math: Vec<_> = result.blocks.iter().filter(|b| b.kind == "math").collect();
    assert_eq!(math.len(), 1, "a piecewise expression must not become separate paragraphs");
    assert!(result.html.contains("class=\"math-display\""));
    assert_eq!(result.paragraphs, 2);
    let text: String = math[0].lines.iter().map(|l| l.text()).collect();
    assert!(text.contains("otherwise") && text.contains("(1)"));
    assert!(!text.contains("paragraph"));
}

#[test]
fn nested_fraction_keeps_both_rules_in_one_formula_resource() {
    let pdf = fixture(&format!(
        r"{BODY}
        BT /F 12 Tf 120 691 Td (d =) Tj 40 14 Td (H) Tj ET
        BT /F 12 Tf 161 684 Td (g) Tj 0 -16 Td (2p) Tj ET
        0.5 w 153 699 m 185 699 l S 154 680 m 178 680 l S
        BT /F 12 Tf 300 691 Td (\(2\)) Tj ET
        BT /F 12 Tf 50 640 Td (Explanation after the equation.) Tj ET"
    ));
    let result = convert(&pdf, None).unwrap();
    assert_eq!(result.blocks.iter().filter(|b| b.kind == "math").count(), 1);
    assert_eq!(result.images, 1, "fraction rules belong to the formula, not separate figures");
    assert_eq!(result.paragraphs, 2);
    let formatted = format_html(&result.html, &ReadingOptions { font_size: 24.0, ..Default::default() }).unwrap();
    assert_eq!(result.html.split_once("</head>").unwrap().1, formatted.split_once("</head>").unwrap().1);
}

#[test]
fn ordinary_code_numbered_items_and_units_are_not_formulas() {
    let pdf = fixture(
        r"BT /F 12 Tf 50 740 Td (function example\(1\) {{) Tj
        0 -18 Td (  value = compute\(1\);) Tj 0 -18 Td (}}) Tj
        0 -36 Td (\(1\) First item in the list.) Tj
        0 -18 Td (The length = 450 mm.) Tj ET",
    );
    let result = convert(&pdf, None).unwrap();
    assert!(result.blocks.iter().all(|b| b.kind != "math"));
    assert_eq!(result.images, 0);
}

#[test]
fn inline_fraction_preserves_the_sentence_and_is_not_a_separate_paragraph() {
    let pdf = fixture(
        r"BT /F 12 Tf 50 700 Td (The ratio) Tj ET
        BT /F 10 Tf 110 707 Td (a) Tj 0 -14 Td (b) Tj ET
        0.5 w 106 702 m 122 702 l S
        BT /F 12 Tf 128 700 Td (is useful.) Tj ET",
    );
    let result = convert(&pdf, None).unwrap();
    assert_eq!(result.paragraphs, 1);
    assert_eq!(result.html.matches("class=\"math-inline\"").count(), 1);
    assert!(result.html.contains("The ratio") && result.html.contains("is useful."));
    assert!(result.blocks.iter().all(|b| b.kind != "math" && b.kind != "figure"));
    let math = result.blocks.iter().flat_map(|b| &b.content).find_map(|s| s.math.as_ref()).unwrap();
    assert!(math.rect.left <= 106.0 && math.rect.right >= 122.0, "the fraction bar must not be clipped");
}

#[test]
fn inline_script_does_not_absorb_the_following_line() {
    let pdf = fixture(
        r"BT /F 12 Tf 50 700 Td (The result) Tj ET
        BT /F 12 Tf 120 700 Td (x) Tj /F 7 Tf 6 -3 Td (i) Tj ET
        BT /F 12 Tf 140 700 Td (is valid.) Tj ET
        BT /F 12 Tf 50 683 Td (The next value y stays selectable.) Tj ET",
    );
    let result = convert(&pdf, None).unwrap();
    let formulas: Vec<_> = result.blocks.iter().flat_map(|b| &b.content).filter(|s| s.math.is_some()).collect();
    assert_eq!(formulas.len(), 1);
    assert_eq!(formulas[0].text, "xi");
    assert!(result.html.contains("next value y stays selectable"));
}

#[test]
fn adjacent_equations_keep_their_own_subscripts() {
    let pdf = fixture(&format!(
        r"{BODY}
        BT /F 7 Tf 106 697 Td (i) Tj 0 -18 Td (j) Tj ET
        BT /F 12 Tf 100 700 Td (x) Tj 16 0 Td (= 1) Tj ET
        BT /F 12 Tf 300 700 Td (\(1\)) Tj ET
        BT /F 12 Tf 100 682 Td (y) Tj 16 0 Td (= 2) Tj ET
        BT /F 12 Tf 300 682 Td (\(2\)) Tj ET
        BT /F 12 Tf 50 653 Td (Normal prose follows both expressions.) Tj ET"
    ));
    let result = convert(&pdf, None).unwrap();
    let formulas: Vec<_> = result.blocks.iter().filter(|b| b.kind == "math").collect();
    assert_eq!(formulas.len(), 2);
    let first = formulas[0].content.iter().map(|s| s.text.as_str()).collect::<String>();
    let second = formulas[1].content.iter().map(|s| s.text.as_str()).collect::<String>();
    assert!(first.contains('i') && !first.contains('j'));
    assert!(second.contains('j') && !second.contains('i'));
    assert_eq!(result.paragraphs, 2);
}

#[test]
fn numbered_matrix_keeps_its_rows_and_brackets_together() {
    let pdf = fixture(&format!(
        r"{BODY}
        BT /F 12 Tf 90 693 Td (A =) Tj ET
        BT /S 32 Tf 120 687 Td ([) Tj 53 0 Td (]) Tj ET
        BT /F 12 Tf 135 705 Td (1) Tj 22 0 Td (0) Tj ET
        BT /F 12 Tf 135 687 Td (0) Tj 22 0 Td (1) Tj ET
        BT /F 12 Tf 300 693 Td (\(1\)) Tj ET
        BT /F 12 Tf 50 655 Td (Matrix explanation remains separate.) Tj ET"
    ));
    let result = convert(&pdf, None).unwrap();
    assert_eq!(result.blocks.iter().filter(|b| b.kind == "math").count(), 1);
    assert_eq!(result.images, 1);
    assert_eq!(result.paragraphs, 2);
}

#[test]
fn unembedded_cjk_conditions_are_rasterized_inside_the_formula_image() {
    let pdf = fixture(&format!(
        r"{BODY}
        BT /F 12 Tf 100 693 Td (f =) Tj /S 36 Tf 30 -7 Td ({{) Tj ET
        BT /F 12 Tf 145 705 Td (x) Tj 40 0 Td (x > 0) Tj ET
        BT /F 12 Tf 145 686 Td (0) Tj ET
        BT /C 12 Tf 185 686 Td <00010002> Tj ET
        BT /F 12 Tf 300 693 Td (\(1\)) Tj ET
        BT /F 12 Tf 50 655 Td (Explanation after the expression.) Tj ET"
    ));
    let result = convert(&pdf, None).unwrap();
    let math = result.blocks.iter().flat_map(|b| &b.content).find_map(|s| s.math.as_ref()).unwrap();
    assert_eq!(math.labels.iter().map(|l| l.text.as_str()).collect::<String>(), "其他");
    assert!(result.html.contains("<img class=\"math-image\""));
    assert!(!result.html.contains("<svg class=\"math-image\""));
    assert!(!result.html.contains("</text>"));
    use base64::Engine;
    let data = result.html.split_once("src=\"data:image/png;base64,").unwrap().1.split('"').next().unwrap();
    let png = base64::engine::general_purpose::STANDARD.decode(data).unwrap();
    let image = image::load_from_memory(&png).unwrap().to_rgb8();
    let scale = image.width() as f32 / (math.rect.width() + 4.0);
    for label in &math.labels {
        let x = ((label.x - math.rect.left + 2.0) * scale) as u32;
        let y = ((label.y - label.size - math.rect.top + 2.0) * scale).max(0.0) as u32;
        let width = (label.size * scale) as u32;
        let dark = (y..(y + width).min(image.height()))
            .flat_map(|y| (x..(x + width).min(image.width())).map(move |x| (x, y)))
            .filter(|&(x, y)| image.get_pixel(x, y).0.iter().any(|c| *c < 180))
            .count();
        assert!(dark > 30, "Chinese condition must contain rasterized ink, not an empty image");
    }
}

#[test]
fn formula_pixels_cover_three_times_the_largest_reading_size() {
    use base64::Engine;
    let pdf = fixture(&format!(r"{BODY} BT /F 12 Tf 100 693 Td (x = 1) Tj 200 0 Td (\(1\)) Tj ET"));
    let result = convert(&pdf, None).unwrap();
    let math = result.blocks.iter().flat_map(|b| &b.content).find_map(|s| s.math.as_ref()).unwrap();
    let data = result.html.split_once("src=\"data:image/png;base64,").unwrap().1.split('"').next().unwrap();
    let png = base64::engine::general_purpose::STANDARD.decode(data).unwrap();
    let image = image::load_from_memory(&png).unwrap();
    assert!(image.width() as f32 >= (math.rect.width() + 4.0) / math.size * 28.0 * 3.0);
    assert!(image.height() as f32 >= (math.rect.height() + 4.0) / math.size * 28.0 * 3.0);
}
