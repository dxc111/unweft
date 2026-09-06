use lopdf::{Document, Object, Stream, dictionary};
use unweft::extract_document;

fn pdf(content: &[u8], font: lopdf::Dictionary) -> Vec<u8> {
    let mut doc = Document::with_version("1.7");
    let pages = doc.new_object_id();
    let font = doc.add_object(font);
    let stream = doc.add_object(Stream::new(dictionary! {}, content.to_vec()));
    let page = doc.add_object(dictionary! {"Type"=>"Page","Parent"=>pages,"Contents"=>stream});
    doc.objects.insert(
        pages,
        Object::Dictionary(dictionary! {"Type"=>"Pages","Kids"=>vec![page.into()],"Count"=>1,
        "MediaBox"=>vec![10.into(),20.into(),610.into(),820.into()],
        "Resources"=>dictionary!{"Font"=>dictionary!{"F"=>font}}}),
    );
    let catalog = doc.add_object(dictionary! {"Type"=>"Catalog","Pages"=>pages});
    doc.trailer.set("Root", catalog);
    let mut bytes = Vec::new();
    doc.save_to(&mut bytes).unwrap();
    bytes
}

fn standard() -> lopdf::Dictionary {
    dictionary! {"Type"=>"Font","Subtype"=>"Type1","BaseFont"=>"Helvetica","Encoding"=>"WinAnsiEncoding"}
}

#[test]
fn standard_widths_inherited_resources_and_page_origin() {
    let output = extract_document(&pdf(b"BT /F 10 Tf 1 0 0 1 20 800 Tm (Hi) Tj ET", standard()), None).unwrap();
    let g = &output.pages[0].glyphs;
    assert_eq!(g.iter().map(|g| g.output_text()).collect::<String>(), "Hi");
    assert!((g[0].advance.x - 7.22).abs() < 0.01);
    assert_eq!((g[0].origin.x, g[0].origin.y), (10.0, 20.0));
    assert!(!output.diagnostics.iter().any(|d| d.code == "estimated-widths"));
}

#[test]
fn differences_without_optional_type_and_actual_text_preserve_evidence() {
    let mut font = standard();
    font.set("Encoding",dictionary!{"BaseEncoding"=>"WinAnsiEncoding","Differences"=>vec![65.into(),Object::Name(b"uni4E2D".to_vec())]});
    let output = extract_document(
        &pdf(b"BT /F 10 Tf 20 800 Td /Span << /MCID 7 /ActualText <FEFF4E2D6587> >> BDC (AA) Tj EMC ET", font),
        None,
    )
    .unwrap();
    let g = &output.pages[0].glyphs;
    assert_eq!(g.iter().map(|g| g.output_text()).collect::<String>(), "中文");
    assert_eq!(g[0].text, "中");
    assert_eq!(g[1].text, "中");
    assert_eq!(g[0].mcid, Some(7));
    assert!(g[1].suppressed);
}

#[test]
fn identity_cid_is_not_treated_as_unicode() {
    let font = dictionary! {"Type"=>"Font","Subtype"=>"Type0","BaseFont"=>"Unknown","Encoding"=>"Identity-H",
    "DescendantFonts"=>vec![Object::Dictionary(dictionary!{"Type"=>"Font","Subtype"=>"CIDFontType2","BaseFont"=>"Unknown",
        "CIDSystemInfo"=>dictionary!{"Registry"=>Object::string_literal("Adobe"),"Ordering"=>Object::string_literal("Identity"),"Supplement"=>0}})]};
    let result = extract_document(&pdf(b"BT /F 10 Tf 20 800 Td <0041> Tj ET", font), None).unwrap();
    assert_eq!(result.pages[0].glyphs[0].text, "\u{fffd}");
    assert!(result.diagnostics.iter().any(|d| d.code == "unmapped-unicode"));
}

#[test]
fn vertical_cid_metrics_and_tj_spacing_follow_the_writing_axis() {
    let mut descendant = dictionary! {"Type"=>"Font", "Subtype"=>"CIDFontType2", "BaseFont"=>"Unknown",
    "CIDSystemInfo"=>dictionary! {"Registry"=>Object::string_literal("Adobe"), "Ordering"=>Object::string_literal("Identity"), "Supplement"=>0},
    "W2"=>vec![1.into(), Object::Array(vec![(-1200).into(),300.into(),900.into()]),3.into(),4.into(),(-900).into(),400.into(),850.into()]};
    let make_font = |d| dictionary! {"Type"=>"Font", "Subtype"=>"Type0", "BaseFont"=>"Unknown", "Encoding"=>"Identity-V", "DescendantFonts"=>vec![Object::Dictionary(d)]};
    let bytes = pdf(b"BT /F 10 Tf 200 Tz 20 800 Td [<0001> 100 <00020003>] TJ ET", make_font(descendant.clone()));
    let evidence = extract_document(&bytes, None).unwrap();
    let g = &evidence.pages[0].glyphs;
    assert_eq!(g.len(), 3);
    assert!((g[0].origin.x - 4.0).abs() < 0.01 && (g[0].origin.y - 29.0).abs() < 0.01);
    assert!((g[1].origin.y - 41.8).abs() < 0.01);
    assert_eq!((g[0].advance.y, g[2].advance.y), (12.0, 9.0));
    descendant.set("W2", vec![1.into(), Object::Array(vec![100.into()])]);
    assert!(extract_document(&pdf(b"BT /F 10 Tf <0001> Tj ET", make_font(descendant)), None).is_err());
}

#[test]
fn malformed_state_is_a_failure() {
    assert!(extract_document(&pdf(b"Q", standard()), None).is_err());
    let result = extract_document(&pdf(b"q", standard()), None).unwrap();
    assert!(result.diagnostics.iter().any(|d| d.code == "unclosed-page-state"));
}

#[test]
fn compressed_inline_image_is_retained_and_incomplete_content_fails() {
    let bytes = pdf(b"q 30 0 0 20 40 500 cm BI /W 1 /H 1 /BPC 8 /CS /RGB /F /AHx ID ff0000> EI Q", standard());
    let result = extract_document(&bytes, None).unwrap();
    assert_eq!(result.pages[0].visuals.len(), 1);
    assert!((result.pages[0].visuals[0].rect.width() - 30.0).abs() < 0.01);
    assert!(extract_document(&pdf(b"BT /F 10 Tf (unterminated", standard()), None).is_err());
}

#[test]
fn producer_tail_metadata_and_same_line_xref_are_normalized_in_memory() {
    let mut bytes = pdf(b"BT /F 10 Tf 20 800 Td (Readable) Tj ET", standard());
    let xref = bytes.windows(5).position(|w| w == b"xref\n").unwrap();
    bytes[xref + 4] = b' ';
    bytes.extend_from_slice(b"WebFastLoad<Metadata />");
    assert_eq!(extract_document(&bytes, None).unwrap().pages[0].glyphs.len(), 8);
}

#[test]
fn oversized_inline_image_is_rejected_before_rendering() {
    let bytes = pdf(b"BI /W 100000 /H 100000 /BPC 8 /CS /RGB ID x EI", standard());
    assert!(extract_document(&bytes, None).unwrap_err().contains("32 million pixels"));
}

#[test]
fn to_unicode_has_priority_over_font_encoding() {
    let mut doc = Document::load_mem(&pdf(b"BT /F 10 Tf 20 800 Td (A) Tj ET", standard())).unwrap();
    let cmap = doc.add_object(Stream::new(
        dictionary! {},
        b"begincmap 1 begincodespacerange <00> <FF> endcodespacerange 1 beginbfchar <41> <4E2D> endbfchar endcmap"
            .to_vec(),
    ));
    let font =
        doc.objects.iter().find(|(_, o)| o.as_dict().is_ok_and(|d| d.has_type(b"Font"))).map(|(id, _)| *id).unwrap();
    doc.get_object_mut(font).unwrap().as_dict_mut().unwrap().set("ToUnicode", cmap);
    let mut bytes = Vec::new();
    doc.save_to(&mut bytes).unwrap();
    let result = extract_document(&bytes, None).unwrap();
    assert_eq!(result.pages[0].glyphs[0].text, "中");
    assert_eq!(result.pages[0].glyphs[0].decoding, "ToUnicode");
}
