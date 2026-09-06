use lopdf::{Document, Object, Stream, dictionary};
use unweft::{ResultDocument, convert};

fn fixture(contents: &[&str]) -> Vec<u8> {
    let mut doc = Document::with_version("1.7");
    let pages = doc.new_object_id();
    let font = doc.add_object(dictionary! {"Type"=>"Font","Subtype"=>"Type1","BaseFont"=>"Helvetica"});
    let mut kids = Vec::new();
    for content in contents {
        let stream = doc.add_object(Stream::new(dictionary! {}, content.as_bytes().to_vec()));
        let page=doc.add_object(dictionary!{"Type"=>"Page","Parent"=>pages,"Contents"=>stream,
            "MediaBox"=>vec![0.into(),0.into(),600.into(),800.into()],"Resources"=>dictionary!{"Font"=>dictionary!{"F"=>font}}});
        kids.push(page.into());
    }
    doc.objects
        .insert(pages, Object::Dictionary(dictionary! {"Type"=>"Pages","Count"=>kids.len() as i64,"Kids"=>kids}));
    let root = doc.add_object(dictionary! {"Type"=>"Catalog","Pages"=>pages});
    doc.trailer.set("Root", root);
    let mut bytes = Vec::new();
    doc.save_to(&mut bytes).unwrap();
    bytes
}

fn text(result: &ResultDocument) -> String {
    result
        .blocks
        .iter()
        .flat_map(|b| b.lines.iter().chain(b.caption.iter()))
        .flat_map(|l| l.spans.iter())
        .map(|s| s.text.as_str())
        .collect()
}

#[test]
fn nearby_body_is_not_consumed_by_caption() {
    let bytes = fixture(&[
        "0.2 0.5 0.8 rg 50 600 180 100 re f 0 g BT /F 12 Tf 50 580 Td (Figure 1. Caption.) Tj 0 -17 Td (Ordinary body paragraph.) Tj ET",
    ]);
    let result = convert(&bytes, None).unwrap();
    let figure = result.blocks.iter().find(|b| b.kind == "figure").unwrap();
    assert_eq!(figure.caption.len(), 1);
    assert!(
        result.blocks.iter().any(|b| b.kind == "paragraph"
            && b.lines.iter().any(|l| l.spans.iter().any(|s| s.text.contains("Ordinary body"))))
    );
}

#[test]
fn long_text_inside_a_captioned_figure_is_not_repeated_as_body() {
    let bytes = fixture(&[
        "0.8 g 50 550 450 150 re f 0 g BT /F 10 Tf 60 670 Td (A long diagram label with enough words to resemble a body sentence.) Tj ET BT /F 10 Tf 50 530 Td (Figure 1. A diagram.) Tj ET BT /F 12 Tf 50 500 Td (This nearby body paragraph stays selectable.) Tj ET",
    ]);
    let result = convert(&bytes, None).unwrap();
    assert!(
        !result
            .blocks
            .iter()
            .filter(|b| b.kind == "paragraph")
            .flat_map(|b| &b.content)
            .any(|s| s.text.contains("long diagram label"))
    );
    let figure = result.blocks.iter().find(|b| b.kind == "figure").unwrap();
    assert!(figure.visual_text.iter().any(|l| l.text().contains("long diagram label")));
    assert!(
        result
            .blocks
            .iter()
            .filter(|b| b.kind == "paragraph")
            .flat_map(|b| &b.content)
            .any(|s| s.text.contains("stays selectable"))
    );
}

#[test]
fn sentence_period_does_not_forbid_adjacent_page_continuation() {
    let bytes = fixture(&[
        "BT /F 12 Tf 50 70 Td (This sentence ends.) Tj ET",
        "BT /F 12 Tf 50 750 Td (And this continues.) Tj ET",
    ]);
    let result = convert(&bytes, None).unwrap();
    assert_eq!(result.paragraphs, 1);
    assert_eq!((result.blocks[0].page, result.blocks[0].end_page), (0, 1));
}

#[test]
fn blank_page_breaks_continuation() {
    let bytes = fixture(&[
        "BT /F 12 Tf 50 70 Td (This sentence ends.) Tj ET",
        "",
        "BT /F 12 Tf 50 750 Td (And this continues.) Tj ET",
    ]);
    let result = convert(&bytes, None).unwrap();
    assert_eq!(result.paragraphs, 2);
}

#[test]
fn literal_hyphen_and_escaped_text_survive() {
    let bytes =
        fixture(&["BT /F 12 Tf 50 700 Td (A state-) Tj 0 -15 Td (of-the-art) Tj 0 -30 Td (<script> & text) Tj ET"]);
    let result = convert(&bytes, None).unwrap();
    assert!(text(&result).contains("state-of-the-art"));
    assert!(!result.html.contains("<script>"));
    assert!(result.html.contains("&lt;script&gt; &amp; text"));
}

#[test]
fn unclassified_image_does_not_hide_body_text() {
    let bytes = fixture(&[
        "0.8 g 30 300 530 450 re f 0 g BT /F 12 Tf 50 700 Td (Body text on top of a large image remains readable.) Tj ET",
    ]);
    let result = convert(&bytes, None).unwrap();
    assert!(text(&result).contains("remains readable"));
    assert!(result.diagnostics.iter().any(|d| d.code == "text-over-image"));
}

#[test]
fn complete_structure_tags_override_geometric_order_and_paragraph_merging() {
    let bytes = fixture(&[
        "BT /F 12 Tf 50 700 Td /P << /MCID 0 >> BDC (Second paragraph.) Tj EMC 0 -15 Td /P << /MCID 1 >> BDC (First paragraph.) Tj EMC ET",
    ]);
    let mut doc = Document::load_mem(&bytes).unwrap();
    let page = doc.get_pages()[&1];
    let first = doc.add_object(dictionary! {"Type"=>"StructElem","S"=>"P","Pg"=>page,"K"=>1});
    let second = doc.add_object(dictionary! {"Type"=>"StructElem","S"=>"P","Pg"=>page,"K"=>0});
    let tree = doc.add_object(dictionary! {"Type"=>"StructTreeRoot","K"=>vec![first.into(),second.into()]});
    doc.catalog_mut().unwrap().set("StructTreeRoot", tree);
    let mut bytes = Vec::new();
    doc.save_to(&mut bytes).unwrap();
    let result = convert(&bytes, None).unwrap();
    assert_eq!(result.paragraphs, 2);
    assert_eq!(result.blocks[0].content.iter().map(|s| s.text.as_str()).collect::<String>(), "First paragraph.");
}

#[test]
fn repeated_headers_and_page_numbers_do_not_block_continuation() {
    let result = convert(include_bytes!("../../../web/sample.pdf"), None).unwrap();
    let continued = result.blocks.iter().find(|b| b.page == 0 && b.end_page == 1).unwrap();
    assert_eq!(
        continued.content.iter().map(|s| s.text.as_str()).collect::<String>(),
        "This paragraph continues across the page boundary without becoming a new paragraph."
    );
    assert!(result.html.contains("<aside"));
}

#[test]
fn rotated_sidebar_does_not_interleave_body_lines() {
    let result = convert(&fixture(&["BT /F 12 Tf 50 700 Td (First body line.) Tj 0 -16 Td (Second body line.) Tj /F 20 Tf 0 1 -1 0 20 650 Tm (arXiv:1234) Tj ET"]), None).unwrap();
    assert_eq!(
        result
            .blocks
            .iter()
            .filter(|b| b.kind == "paragraph")
            .flat_map(|b| &b.content)
            .map(|s| s.text.as_str())
            .collect::<String>()
            .replace(". ", "."),
        "First body line.Second body line."
    );
    assert!(
        result.blocks.iter().any(
            |b| b.kind == "margin" && b.content.iter().map(|s| s.text.as_str()).collect::<String>() == "arXiv:1234"
        )
    );
}

#[test]
fn hidden_ocr_sizes_do_not_split_a_line_or_create_headings() {
    let result = convert(&fixture(&["BT 3 Tr /F 12 Tf 50 700 Td (Energy) Tj /F 3 Tf 42 1 Td (,) Tj /F 10 Tf 5 -1 Td ( finance) Tj /F 12 Tf -47 -20 Td (is a research topic.) Tj ET"]), None).unwrap();
    assert!(result.blocks.iter().any(|b| b.kind == "paragraph"
        && b.content.iter().map(|s| s.text.as_str()).collect::<String>().contains("Energy, finance")));
    assert!(result.blocks.iter().all(|b| b.kind != "heading"));
}

#[test]
fn ruled_comparison_keeps_rows_and_multiline_cells() {
    let result = convert(&fixture(&["0.5 w 50 550 400 150 re S 250 550 m 250 700 l S 50 675 m 450 675 l S 50 625 m 450 625 l S 50 590 m 450 590 l S BT /F 12 Tf 60 682 Td (Models) Tj 200 0 Td (Agents) Tj -200 -25 Td (Limited knowledge) Tj 0 -15 Td (from training.) Tj 200 15 Td (Uses tools) Tj 0 -15 Td (for knowledge.) Tj -200 -35 Td (One turn) Tj 200 0 Td (Session history) Tj -200 -35 Td (No tools) Tj 200 0 Td (Tools available) Tj ET"]), None).unwrap();
    let block = result.blocks.iter().find(|b| b.kind == "table").expect("comparison table");
    let table = block.table.as_ref().unwrap();
    assert_eq!((table.columns, table.rows.len()), (2, 4));
    assert_eq!(table.rows[1][0].lines.len(), 2);
    assert_eq!(table.rows[1][1].lines.len(), 2);
    assert!(result.html.contains("<table>"));
}

#[test]
fn ordinary_columns_without_rules_remain_paragraphs() {
    let result=convert(&fixture(&["BT /F 12 Tf 50 700 Td (Left column.) Tj 0 -16 Td (Second line.) Tj 0 -16 Td (Third line.) Tj 250 32 Td (Right column.) Tj 0 -16 Td (Second line.) Tj 0 -16 Td (Third line.) Tj ET"]),None).unwrap();
    assert!(!result.blocks.iter().any(|b| b.kind == "table"));
}

#[test]
fn raised_and_lowered_small_glyphs_keep_script_semantics() {
    let result=convert(&fixture(&["BT /F 12 Tf 50 700 Td (Al) Tj /F 8 Tf -3 Ts (2) Tj 0 Ts /F 12 Tf (O) Tj /F 8 Tf -3 Ts (3) Tj 5 Ts (+) Tj ET"]),None).unwrap();
    assert!(result.html.contains("<sub style="));
    assert!(result.html.contains("<sup style="));
}

#[test]
fn drop_cap_continues_into_indented_second_line() {
    let result=convert(&fixture(&["BT /F 28 Tf 50 700 Td (T) Tj /F 12 Tf 18 0 Td (he first line of this paragraph.) Tj 0 -16 Td (continues on this indented line.) Tj ET"]),None).unwrap();
    assert_eq!(result.paragraphs, 1);
}

#[test]
fn footnote_marker_is_attached() {
    let result = convert(&fixture(&["BT /F 8 Tf 50 700 Td (*) Tj 18 0 Td (Footnote content.) Tj ET"]), None).unwrap();
    assert_eq!(result.paragraphs, 1);
    assert!(result.blocks[0].content[0].text.starts_with('*'));
}

#[test]
fn tiny_pdf_space_uses_its_line_size_in_reflow() {
    let result =
        convert(&fixture(&["BT /F 12 Tf 50 700 Td (Readable) Tj /F 1 Tf ( ) Tj /F 12 Tf (words) Tj ET"]), None)
            .unwrap();
    assert!(
        result
            .blocks
            .iter()
            .flat_map(|b| &b.content)
            .filter(|s| s.text.trim().is_empty())
            .all(|s| s.style.size >= 12.0)
    );
    assert!(text(&result).contains("Readable words"));
}

#[test]
fn bullets_are_separate_list_items_with_hanging_continuations() {
    let result=convert(&fixture(&["BT /F 12 Tf 50 700 Td (\\267 First item is a complete line) Tj 10 -16 Td (and continues on another.) Tj -10 -25 Td (\\267 Second item is separate.) Tj ET"]),None).unwrap();
    let items: Vec<_> = result.blocks.iter().filter(|b| b.kind == "list-item").collect();
    assert_eq!(items.len(), 2);
    assert_eq!(items[0].lines.len(), 2);
    assert!(result.html.contains("<ul><li"));
}

#[test]
fn same_size_running_headers_do_not_break_page_continuation() {
    let result = convert(
        &fixture(&[
            "BT /F 12 Tf 50 765 Td (Running journal) Tj 0 -695 Td (These sentences continue.) Tj 200 -45 Td (1) Tj ET",
            "BT /F 12 Tf 50 765 Td (Running journal) Tj 0 -65 Td (These sentences continue.) Tj 200 -675 Td (2) Tj ET",
        ]),
        None,
    )
    .unwrap();
    assert!(result.blocks.iter().any(|b| b.kind == "paragraph" && b.page == 0 && b.end_page == 1));
    assert_eq!(result.html.matches("data-running=\"header\"").count(), 2);
    assert_eq!(result.html.matches("data-running=\"footer\"").count(), 2);
    assert!(result.html.contains("Running journal"));
}

#[test]
fn body_repetition_and_unique_edge_notes_are_retained() {
    let result = convert(
        &fixture(&[
            "BT /F 12 Tf 50 770 Td (A unique note) Tj 0 -170 Td (Repeated body sentence.) Tj ET",
            "BT /F 12 Tf 50 600 Td (Repeated body sentence.) Tj ET",
        ]),
        None,
    )
    .unwrap();
    assert!(!result.html.contains("data-running="));
    assert_eq!(result.html.matches("Repeated body sentence.").count(), 2);
    assert!(result.html.contains("A unique note"));
}

#[test]
fn indented_new_paragraph_on_next_page_is_not_joined() {
    let result = convert(&fixture(&[
        "BT /F 12 Tf 50 70 Td (These sentences continue with more words.) Tj ET",
        "BT /F 12 Tf 70 750 Td (These sentences continue with more words.) Tj -20 -16 Td (A second line belongs to the new paragraph.) Tj ET",
    ]), None).unwrap();
    assert!(result.blocks.iter().all(|b| b.page == b.end_page));
}

#[test]
fn multiline_heading_is_one_block_with_a_level() {
    let result = convert(&fixture(&[
        "BT /F 24 Tf 50 730 Td (A long document title) Tj 0 -28 Td (continues on this line) Tj /F 12 Tf 0 -50 Td (Ordinary body text provides the font size baseline for this document.) Tj 0 -16 Td (Its second line provides more ordinary body text.) Tj /F 16 Tf 0 -40 Td (1 Introduction) Tj ET",
    ]), None).unwrap();
    let title = result.blocks.iter().find(|b| b.kind == "heading").unwrap();
    assert_eq!(title.lines.len(), 2);
    assert!(result.html.contains("<h1 "));
    assert!(result.html.contains("<h2 "));
}

#[test]
fn tagged_heading_levels_are_preserved() {
    let bytes = fixture(&[
        "BT /F 18 Tf 50 730 Td /H1 << /MCID 0 >> BDC (Document title) Tj EMC 0 -60 Td /H3 << /MCID 1 >> BDC (Tagged subsection) Tj EMC ET",
    ]);
    let mut doc = Document::load_mem(&bytes).unwrap();
    let page = doc.get_pages()[&1];
    let first = doc.add_object(dictionary! {"Type"=>"StructElem","S"=>"H1","Pg"=>page,"K"=>0});
    let second = doc.add_object(dictionary! {"Type"=>"StructElem","S"=>"H3","Pg"=>page,"K"=>1});
    let tree = doc.add_object(dictionary! {"Type"=>"StructTreeRoot","K"=>vec![first.into(),second.into()]});
    doc.catalog_mut().unwrap().set("StructTreeRoot", tree);
    let mut bytes = Vec::new();
    doc.save_to(&mut bytes).unwrap();
    let result = convert(&bytes, None).unwrap();
    assert_eq!(result.blocks[0].heading_level, Some(1));
    assert_eq!(result.blocks[1].heading_level, Some(3));
    assert!(result.html.contains("<h3 "));
}

#[test]
fn page_continuation_does_not_skip_figures_or_headings() {
    for next in [
        "0.2 0.5 0.8 rg 50 720 180 50 re f 0 g BT /F 12 Tf 50 680 Td (These sentences continue.) Tj ET",
        "BT /F 24 Tf 50 750 Td (New section) Tj /F 12 Tf 0 -50 Td (These sentences continue.) Tj ET",
    ] {
        let result =
            convert(&fixture(&["BT /F 12 Tf 50 70 Td (These sentences continue.) Tj ET", next]), None).unwrap();
        assert!(result.blocks.iter().all(|b| b.page == b.end_page));
    }
}

#[test]
fn repeated_slide_titles_and_code_braces_are_not_running_headers() {
    let page = "BT /F 28 Tf 50 770 Td (Repeated slide title) Tj /F 12 Tf 0 -40 Td (}) Tj 0 -120 Td (Body content explains this slide in more detail.) Tj ET";
    let result = convert(&fixture(&[page, page, page]), None).unwrap();
    assert!(result.blocks.iter().all(|b| b.running.is_none()));
}

#[test]
fn two_occurrences_in_a_long_document_are_not_enough_to_hide_text() {
    let page = "BT /F 12 Tf 50 760 Td (Repeated table label) Tj 0 -150 Td (Body content below this label.) Tj ET";
    let result = convert(&fixture(&[page, "", "", page, "", ""]), None).unwrap();
    assert!(result.blocks.iter().all(|b| b.running.is_none()));
}

#[test]
fn short_parallel_columns_keep_their_own_wrapped_paragraphs() {
    let result = convert(include_bytes!("../../../web/sample.pdf"), None).unwrap();
    for expected in [
        "Left column starts here and finishes before the right.",
        "Right column starts here and keeps its own paragraph.",
    ] {
        assert!(result.blocks.iter().any(
            |b| b.kind == "paragraph" && b.content.iter().map(|s| s.text.as_str()).collect::<String>() == expected
        ));
    }
}

#[test]
fn new_reference_entries_and_isolated_numbers_do_not_join_across_pages() {
    for (tail, head) in
        [("[1] Study one with matching line widths.", "[2] Study two with matching line widths."), ("6", "7")]
    {
        let a = format!("BT /F 12 Tf 50 70 Td ({tail}) Tj ET");
        let b = format!("BT /F 12 Tf 50 750 Td ({head}) Tj ET");
        let result = convert(&fixture(&[&a, &b]), None).unwrap();
        assert!(result.blocks.iter().all(|b| b.page == b.end_page));
    }
}

#[test]
fn numbered_references_on_one_page_remain_separate_entries() {
    let result = convert(&fixture(&["BT /F 12 Tf 50 700 Td ([1] Study one with matching line widths.) Tj 0 -16 Td ([2] Study two with matching line widths.) Tj ET"]), None).unwrap();
    assert_eq!(result.paragraphs, 2);
}
