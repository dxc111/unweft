use lopdf::{Document, Object, dictionary};

#[test]
fn converts_more_than_two_hundred_pages_without_a_product_page_cap() {
    let mut doc = Document::with_version("1.7");
    let pages = doc.new_object_id();
    let kids: Vec<Object> = (0..201)
        .map(|_| {
            doc.add_object(dictionary! {"Type"=>"Page", "Parent"=>pages,
            "MediaBox"=>vec![0.into(), 0.into(), 100.into(), 100.into()]})
                .into()
        })
        .collect();
    doc.objects.insert(pages, dictionary! {"Type"=>"Pages", "Kids"=>kids, "Count"=>201}.into());
    let root = doc.add_object(dictionary! {"Type"=>"Catalog", "Pages"=>pages});
    doc.trailer.set("Root", root);
    let mut bytes = Vec::new();
    doc.save_to(&mut bytes).unwrap();
    let result = unweft::convert(&bytes, None).unwrap();
    assert_eq!(result.pages, 201);
}

#[test]
fn explicit_resource_quotas_apply_to_conversion_and_reformatting() {
    use unweft::{Conversion, ReadingOptions, ResourceLimits, format_html_with_limits};
    let bytes = include_bytes!("../../../web/sample.pdf");
    let small = ResourceLimits { max_input_bytes: 1, ..Default::default() };
    assert!(Conversion::with_limits(bytes, None, small).err().unwrap().contains("PDF bytes"));
    let small = ResourceLimits { max_pages: Some(1), ..Default::default() };
    assert!(Conversion::with_limits(bytes, None, small).err().unwrap().contains("pages"));
    let small = ResourceLimits { max_png_bytes: 1, ..Default::default() };
    let mut conversion = Conversion::with_limits(bytes, None, small).unwrap();
    assert!(conversion.step().unwrap_err().contains("PNG bytes"));
    let html = unweft::convert(bytes, None).unwrap().html;
    let small = ResourceLimits { max_html_bytes: html.len() - 1, ..Default::default() };
    assert!(format_html_with_limits(&html, &ReadingOptions::default(), &small).unwrap_err().contains("HTML bytes"));
    let invalid = ResourceLimits { max_html_bytes: 0, ..Default::default() };
    assert!(Conversion::with_limits(bytes, None, invalid).is_err());
}

#[test]
fn decoded_image_guard_can_be_configured_without_disabling_it() {
    let mut doc = Document::load_mem(include_bytes!("../../../web/sample.pdf")).unwrap();
    doc.add_object(lopdf::Stream::new(
        dictionary! {"Type"=>"XObject", "Subtype"=>"Image",
        "Width"=>7005, "Height"=>9900, "BitsPerComponent"=>8, "ColorSpace"=>"DeviceRGB"},
        vec![],
    ));
    let mut bytes = Vec::new();
    doc.save_to(&mut bytes).unwrap();
    assert!(unweft::Conversion::new(&bytes, None).is_err());
    let limits = unweft::ResourceLimits { max_decoded_image_pixels: 80_000_000, ..Default::default() };
    assert!(unweft::Conversion::with_limits(&bytes, None, limits).is_ok());
}
