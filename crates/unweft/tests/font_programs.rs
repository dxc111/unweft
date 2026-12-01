use lopdf::{Document, Object, Stream, dictionary};

fn program(anonymous: bool) -> Vec<u8> {
    let metadata = if anonymous { "" } else { "/FontInfo 1 dict dup begin /FamilyName (Fixture) def end def" };
    let header = format!(
        "%!FontType1-1.0: Fixture 1.0\n/FontType 1 def /FontName /Fixture def /FontMatrix [0.001 0 0 0.001 0 0] def /FontBBox [0 0 0 0] def {metadata} /Encoding 256 array 0 1 255 {{1 index exch /.notdef put}} for dup 33 /A put dup 34 /a19 put readonly def currentfile eexec\n"
    );
    let mut private =
        b"0000 /Private 8 dict dup begin /lenIV -1 def /Subrs 0 array def /CharStrings 3 dict dup begin ".to_vec();
    // 0 500 hsbw; 0 0 rmoveto; three edges; closepath; endchar.
    let glyph = [139, 248, 136, 13, 139, 139, 21, 239, 139, 5, 139, 239, 5, 39, 139, 5, 9, 14];
    for name in [".notdef", "A", "a19"] {
        private.extend_from_slice(format!("/{name} {} RD ", glyph.len()).as_bytes());
        private.extend_from_slice(&glyph);
        private.extend_from_slice(b" ND ");
    }
    private.extend_from_slice(b"end end");
    let mut seed = 55665u16;
    for byte in &mut private {
        let encrypted = *byte ^ (seed >> 8) as u8;
        seed = (encrypted as u16).wrapping_add(seed).wrapping_mul(52845).wrapping_add(22719);
        *byte = encrypted;
    }
    [header.as_bytes(), &private].concat()
}

fn fixture(anonymous: bool, differences: bool) -> Vec<u8> {
    let mut doc = Document::with_version("1.7");
    let pages = doc.new_object_id();
    let data = program(anonymous);
    let file = doc.add_object(Stream::new(dictionary! {}, data));
    let descriptor=doc.add_object(dictionary!{"Type"=>"FontDescriptor","FontName"=>"Fixture","Flags"=>4,"Ascent"=>800,"Descent"=>-200,"FontFile"=>file});
    let mut font = dictionary! {"Type"=>"Font","Subtype"=>"Type1","BaseFont"=>"Fixture","FontDescriptor"=>descriptor,"FirstChar"=>33,"LastChar"=>34,"Widths"=>vec![500.into(),500.into()]};
    if differences {
        font.set("Encoding", dictionary! {"Differences"=>vec![33.into(),Object::Name(b"uni4E2D".to_vec())]});
    }
    let font = doc.add_object(font);
    let stream = doc.add_object(Stream::new(dictionary! {}, b"BT /F 12 Tf 50 700 Td (!\") Tj ET".to_vec()));
    let page=doc.add_object(dictionary!{"Type"=>"Page","Parent"=>pages,"Contents"=>stream,"MediaBox"=>vec![0.into(),0.into(),600.into(),800.into()],"Resources"=>dictionary!{"Font"=>dictionary!{"F"=>font}}});
    doc.objects.insert(pages, Object::Dictionary(dictionary! {"Type"=>"Pages","Kids"=>vec![page.into()],"Count"=>1}));
    let root = doc.add_object(dictionary! {"Type"=>"Catalog","Pages"=>pages});
    doc.trailer.set("Root", root);
    let mut bytes = Vec::new();
    doc.save_to(&mut bytes).unwrap();
    bytes
}

#[test]
fn embedded_type1_encoding_and_dingbats_map_to_unicode() {
    let result = unweft::extract_document(&fixture(false, false), None).unwrap();
    assert_eq!(result.pages[0].glyphs.iter().map(|g| g.output_text()).collect::<String>(), "A✓");
}

#[test]
fn pdf_differences_override_embedded_encoding() {
    let result = unweft::extract_document(&fixture(false, true), None).unwrap();
    assert_eq!(result.pages[0].glyphs[0].text, "中");
}

#[test]
fn anonymous_symbolic_font_keeps_original_outline_instead_of_guessing_unicode() {
    let result = unweft::convert(&fixture(true, false), None).unwrap();
    assert_eq!(result.html.matches("class=\"pdf-glyph\"").count(), 2);
    assert!(result.html.contains("<path fill=\"currentColor\" d=\"M"));
    assert!(result.diagnostics.iter().any(|d| d.code == "glyph-outline"));
}

#[test]
fn embedded_cid_cff_preserves_an_unmapped_original_glyph() {
    use skrifa::MetadataProvider;
    let otf = include_bytes!("../data/NotoSansCJKsc-Regular.otf");
    let gid = skrifa::FontRef::new(otf).unwrap().charmap().map('A').unwrap().to_u32();
    let count = u16::from_be_bytes(otf[4..6].try_into().unwrap()) as usize;
    let record = otf[12..12 + count * 16].as_chunks::<16>().0.iter().find(|r| &r[..4] == b"CFF ").unwrap();
    let offset = u32::from_be_bytes(record[8..12].try_into().unwrap()) as usize;
    let length = u32::from_be_bytes(record[12..16].try_into().unwrap()) as usize;
    let mut doc = Document::load_mem(&fixture(false, false)).unwrap();
    let file =
        doc.add_object(Stream::new(dictionary! {"Subtype"=>"CIDFontType0C"}, otf[offset..offset + length].to_vec()));
    let descriptor = doc.add_object(
        dictionary! {"Type"=>"FontDescriptor", "FontName"=>"NotoSansCJKsc-Regular", "Flags"=>4, "FontFile3"=>file},
    );
    let descendant = doc.add_object(dictionary! {"Type"=>"Font", "Subtype"=>"CIDFontType0", "BaseFont"=>"NotoSansCJKsc-Regular", "FontDescriptor"=>descriptor,
        "CIDSystemInfo"=>dictionary! {"Registry"=>Object::string_literal("Adobe"), "Ordering"=>Object::string_literal("Identity"), "Supplement"=>0}, "DW"=>1000});
    let font = doc.add_object(dictionary! {"Type"=>"Font", "Subtype"=>"Type0", "BaseFont"=>"NotoSansCJKsc-Regular", "Encoding"=>"Identity-H", "DescendantFonts"=>vec![descendant.into()]});
    let stream =
        doc.add_object(Stream::new(dictionary! {}, format!("BT /F 12 Tf 50 700 Td <{gid:04x}> Tj ET").into_bytes()));
    let page = doc.get_pages()[&1];
    let page = doc.get_dictionary_mut(page).unwrap();
    page.set("Contents", stream);
    page.set("Resources", dictionary! {"Font"=>dictionary! {"F"=>font}});
    let mut bytes = Vec::new();
    doc.save_to(&mut bytes).unwrap();
    let result = unweft::extract_document(&bytes, None).unwrap();
    let glyph = &result.pages[0].glyphs[0];
    assert!(glyph.outline.as_ref().is_some_and(|o| !o.path.is_empty()));
    assert!(glyph.ink.is_some_and(|r| r.width() > 0.0 && r.height() > 0.0));
}
