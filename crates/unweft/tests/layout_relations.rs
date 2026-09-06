use lopdf::{Document, Object, Stream, dictionary};
use unweft::{ResultDocument, convert};

fn fixture(contents: &[&str]) -> Document {
    let mut doc = Document::with_version("1.7");
    let pages = doc.new_object_id();
    let font = doc.add_object(dictionary! {"Type"=>"Font","Subtype"=>"Type1","BaseFont"=>"Helvetica"});
    let mut kids = Vec::new();
    for content in contents {
        let stream = doc.add_object(Stream::new(dictionary! {}, content.as_bytes().to_vec()));
        let page = doc.add_object(dictionary! {"Type"=>"Page","Parent"=>pages,"Contents"=>stream,
        "MediaBox"=>vec![0.into(),0.into(),600.into(),800.into()],
        "Resources"=>dictionary!{"Font"=>dictionary!{"F"=>font}}});
        kids.push(page.into());
    }
    doc.objects
        .insert(pages, Object::Dictionary(dictionary! {"Type"=>"Pages","Count"=>kids.len() as i64,"Kids"=>kids}));
    let root = doc.add_object(dictionary! {"Type"=>"Catalog","Pages"=>pages});
    doc.trailer.set("Root", root);
    doc
}

fn run(mut doc: Document) -> ResultDocument {
    let mut bytes = Vec::new();
    doc.save_to(&mut bytes).unwrap();
    convert(&bytes, None).unwrap()
}

fn paragraphs(result: &ResultDocument) -> Vec<String> {
    result
        .blocks
        .iter()
        .filter(|b| b.kind == "paragraph")
        .map(|b| b.content.iter().map(|s| s.text.as_str()).collect())
        .collect()
}

fn tag_reversed(doc: &mut Document) {
    let page = doc.get_pages()[&1];
    let first = doc.add_object(dictionary! {"Type"=>"StructElem","S"=>"P","Pg"=>page,"K"=>1});
    let second = doc.add_object(dictionary! {"Type"=>"StructElem","S"=>"P","Pg"=>page,"K"=>0});
    let tree = doc.add_object(dictionary! {"Type"=>"StructTreeRoot","K"=>vec![first.into(),second.into()]});
    for id in [first, second] {
        doc.get_dictionary_mut(id).unwrap().set("P", tree);
    }
    doc.catalog_mut().unwrap().set("StructTreeRoot", tree);
}

#[test]
fn unrelated_graphics_and_untagged_text_preserve_tagged_order_and_boundaries() {
    let text = "BT /F 12 Tf 50 700 Td /P << /MCID 0 >> BDC (Second paragraph.) Tj EMC 0 -15 Td /P << /MCID 1 >> BDC (First paragraph.) Tj EMC ET";
    for extra in [
        "",
        "0.5 g 50 400 180 80 re f",
        "/Artifact BMC 0.5 g 50 400 180 80 re f EMC",
        "BT /F 12 Tf 50 350 Td (Untagged note.) Tj ET",
    ] {
        let mut doc = fixture(&[&format!("{text} {extra}")]);
        tag_reversed(&mut doc);
        let result = run(doc);
        let text = paragraphs(&result);
        assert_eq!(&text[..2], &["First paragraph.", "Second paragraph."], "{extra}");
    }
}

#[test]
fn one_structure_paragraph_can_have_multiple_mcids_and_pages() {
    let mut doc = fixture(&[
        "BT /F 12 Tf 50 85 Td /P << /MCID 0 >> BDC (This paragraph has) Tj EMC 0 -15 Td /P << /MCID 1 >> BDC (several text fragments) Tj EMC ET",
        "BT /F 12 Tf 50 750 Td /P << /MCID 0 >> BDC (on the next physical page.) Tj EMC ET",
    ]);
    let pages = doc.get_pages();
    let parts: Vec<Object> = [(1, 0), (1, 1), (2, 0)]
        .iter()
        .map(|(p, mcid)| dictionary! {"Type"=>"MCR","Pg"=>pages[p],"MCID"=>*mcid}.into())
        .collect();
    let paragraph = doc.add_object(dictionary! {"Type"=>"StructElem","S"=>"P","K"=>parts});
    let tree = doc.add_object(dictionary! {"Type"=>"StructTreeRoot","K"=>paragraph});
    doc.get_dictionary_mut(paragraph).unwrap().set("P", tree);
    doc.catalog_mut().unwrap().set("StructTreeRoot", tree);
    let result = run(doc);
    assert_eq!(paragraphs(&result), ["This paragraph has several text fragments on the next physical page."]);
    assert_eq!((result.blocks[0].page, result.blocks[0].end_page), (0, 1));
    assert_eq!(result.blocks[0].source_regions.iter().map(|r| r.page).collect::<Vec<_>>(), [0, 1]);
}

#[test]
fn body_above_image_remains_reflowable() {
    let result = run(fixture(&[
        "0.2 0.5 0.8 rg 50 600 180 100 re f 0 g BT /F 12 Tf 50 707 Td (Ordinary body paragraph.) Tj 0 -127 Td (Figure 1. Caption.) Tj ET",
    ]));
    assert!(paragraphs(&result).contains(&"Ordinary body paragraph.".into()));
    assert_eq!(result.blocks.iter().filter(|b| b.kind == "figure").count(), 1);
}

#[test]
fn caption_above_or_below_is_attached_once() {
    for y in [580, 720] {
        let result = run(fixture(&[&format!(
            "0.2 0.5 0.8 rg 50 600 180 100 re f 0 g BT /F 12 Tf 50 {y} Td (Figure 1. Caption.) Tj ET"
        )]));
        let figure = result.blocks.iter().find(|b| b.kind == "figure").unwrap();
        assert_eq!(figure.caption_content.iter().map(|s| s.text.as_str()).collect::<String>(), "Figure 1. Caption.");
        assert!(paragraphs(&result).is_empty());
    }
}

#[test]
fn equivalent_table_paths_have_identical_cells() {
    let text = "BT /F 12 Tf 60 682 Td (Models) Tj 200 0 Td (Agents) Tj -200 -25 Td (Limited knowledge) Tj 0 -15 Td (from training.) Tj 200 15 Td (Uses tools) Tj 0 -15 Td (for knowledge.) Tj -200 -35 Td (One turn) Tj 200 0 Td (Session history) Tj -200 -35 Td (No tools) Tj 200 0 Td (Tools available) Tj ET";
    let paths =
        "50 550 400 150 re S 250 550 m 250 700 l S 50 675 m 450 675 l S 50 625 m 450 625 l S 50 590 m 450 590 l S";
    let mut expected = None;
    for paths in [paths.to_string(), paths.replace(" S", "") + " S"] {
        let result = run(fixture(&[&format!("0.5 w {paths} {text}")]));
        let table = result.blocks.iter().find_map(|b| b.table.as_ref()).expect("table topology");
        assert_eq!((table.columns, table.rows.len()), (2, 4));
        let cells: Vec<Vec<String>> = table
            .rows
            .iter()
            .map(|r| r.iter().map(|c| c.lines.iter().map(|l| l.text()).collect::<Vec<_>>().join(" ")).collect())
            .collect();
        if let Some(expected) = &expected {
            assert_eq!(&cells, expected);
        } else {
            expected = Some(cells);
        }
        assert_eq!(result.blocks.len(), 1);
    }
}

#[test]
fn partial_grid_edges_define_rowspan_and_colspan() {
    let body = "BT /F 12 Tf 60 682 Td (Group) Tj 200 0 Td (Agents) Tj 0 -25 Td (Uses tools) Tj -200 -50 Td (One turn) Tj 200 0 Td (Session history) Tj -200 -35 Td (No tools) Tj 200 0 Td (Tools available) Tj ET";
    let result = run(fixture(&[&format!(
        "0.5 w 50 550 400 150 re S 250 550 m 250 700 l S 250 675 m 450 675 l S 50 625 m 450 625 l S 50 590 m 450 590 l S {body}"
    )]));
    assert!(result.html.contains("rowspan=\"2\""));
    assert_eq!(result.html.matches("Group").count(), 1);
    let body = "BT /F 12 Tf 60 682 Td (Comparison of models and agents) Tj 0 -25 Td (First model) Tj 200 0 Td (Uses tools) Tj -200 -50 Td (One turn) Tj 200 0 Td (Session history) Tj -200 -35 Td (No tools) Tj 200 0 Td (Tools available) Tj ET";
    let result = run(fixture(&[&format!(
        "0.5 w 50 550 400 150 re S 250 550 m 250 675 l S 50 675 m 450 675 l S 50 625 m 450 625 l S 50 590 m 450 590 l S {body}"
    )]));
    assert!(result.html.contains("colspan=\"2\""));
    assert_eq!(result.blocks.len(), 1);
}

#[test]
fn large_type_in_one_column_does_not_combine_neighboring_body_lines() {
    let result = run(fixture(&[
        "BT /F 28 Tf 50 700 Td (Large type) Tj /F 12 Tf 250 0 Td (First body line.) Tj 0 -15 Td (Second body line.) Tj 0 -15 Td (Third body line.) Tj ET",
    ]));
    let text = paragraphs(&result).join(" ");
    assert!(text.contains("First body line."), "{text}");
    assert!(text.contains("Second body line."), "{text}");
    assert!(text.contains("Third body line."), "{text}");
}

#[test]
fn cjk_continuation_uses_punctuation_without_latin_case_rules() {
    let hex = |s: &str| format!("FEFF{}", s.encode_utf16().map(|c| format!("{c:04X}")).collect::<String>());
    for (first, count) in [("这一段内容需要继续", 1), ("这一段内容已经结束。", 2)] {
        let content = format!(
            "BT /F 12 Tf 50 700 Td /Span << /ActualText <{}> >> BDC (AAAAAAAAAAAA) Tj EMC 0 -15 Td /Span << /ActualText <{}> >> BDC (AAAAAAAAAAAAAAAA) Tj EMC ET",
            hex(first),
            hex("在下一行保留完整的中文段落。")
        );
        let result = run(fixture(&[&content]));
        assert_eq!(paragraphs(&result).len(), count, "{first}");
    }
}

#[test]
fn caption_matching_preserves_a_neighbors_only_candidate() {
    let result = run(fixture(&[
        "0.5 g 50 600 130 100 re f 210 600 130 100 re f 0 g BT /F 12 Tf 50 720 Td (Figure 1. A caption spanning the two regions.) Tj 0 -140 Td (Figure 2. Left.) Tj ET",
    ]));
    let figures: Vec<_> = result.blocks.iter().filter(|b| b.kind == "figure").collect();
    assert_eq!(figures.len(), 2);
    let first = figures.iter().find(|b| b.caption_content.iter().any(|s| s.text.starts_with("Figure 1"))).unwrap();
    let second = figures.iter().find(|b| b.caption_content.iter().any(|s| s.text.starts_with("Figure 2"))).unwrap();
    assert!(first.rect.right > 330.0);
    assert!(second.rect.right < 200.0);
}

#[test]
fn lowered_drop_cap_attaches_to_the_first_line() {
    let result = run(fixture(&[
        "BT /F 28 Tf 50 690 Td (T) Tj /F 12 Tf 18 10 Td (he first line of this paragraph) Tj 0 -16 Td (continues on the second line.) Tj ET",
    ]));
    assert_eq!(paragraphs(&result), ["The first line of this paragraph continues on the second line."]);
}

#[test]
fn document_containers_are_not_paragraph_identities() {
    let mut doc = fixture(&[
        "BT /F 12 Tf 50 700 Td /Span << /MCID 0 >> BDC (First separate line.) Tj EMC 0 -200 Td /Span << /MCID 1 >> BDC (Second separate line.) Tj EMC ET",
    ]);
    let page = doc.get_pages()[&1];
    let container =
        doc.add_object(dictionary! {"Type"=>"StructElem","S"=>"Document","Pg"=>page,"K"=>vec![0.into(),1.into()]});
    let tree = doc.add_object(dictionary! {"Type"=>"StructTreeRoot","K"=>container});
    doc.catalog_mut().unwrap().set("StructTreeRoot", tree);
    assert_eq!(paragraphs(&run(doc)).len(), 2);
}

#[test]
fn inline_structure_spans_do_not_split_a_paragraph() {
    let mut doc = fixture(&[
        "BT /F 12 Tf 50 700 Td /Span << /MCID 0 >> BDC (The restaurant) Tj EMC 0 -15 Td /Span << /MCID 1 >> BDC (patrons arrive.) Tj EMC ET",
    ]);
    let page = doc.get_pages()[&1];
    let children: Vec<lopdf::Object> = (0..2)
        .map(|mcid| {
            doc.add_object(dictionary! {
                "Type"=>"StructElem", "S"=>"Span", "Pg"=>page, "K"=>mcid
            })
            .into()
        })
        .collect();
    let tree = doc.add_object(dictionary! {"Type"=>"StructTreeRoot", "K"=>children});
    doc.catalog_mut().unwrap().set("StructTreeRoot", tree);
    assert_eq!(paragraphs(&run(doc)), ["The restaurant patrons arrive."]);
}

#[test]
fn authors_and_affiliations_are_not_section_headings() {
    let result = run(fixture(&[
        "BT /F 24 Tf 150 700 Td (Paper title) Tj /F 16 Tf 10 -35 Td (Alice Smith) Tj /F 12 Tf -15 -25 Td (Example University) Tj 0 -40 Td (Abstract: This paper describes a method.) Tj 0 -70 Td /F 16 Tf (1 Introduction) Tj ET",
    ]));
    assert!(result.blocks.iter().any(|b| b.kind == "author" && b.content.iter().any(|s| s.text.contains("Alice"))));
    assert!(result.blocks.iter().any(|b| b.kind == "affiliation"));
    assert!(
        result.blocks.iter().any(|b| b.kind == "heading" && b.content.iter().any(|s| s.text.contains("Introduction")))
    );
}

#[test]
fn prose_with_an_institution_name_ends_front_matter() {
    let result = run(fixture(&[
        "BT /F 24 Tf 150 700 Td (Paper title) Tj /F 16 Tf 10 -35 Td (Alice Smith) Tj /F 12 Tf -15 -25 Td (Example University) Tj 0 -40 Td (The University studies the historical) Tj 0 -15 Td (documents and presents its analysis.) Tj 0 -45 Td (Further paragraph.) Tj ET",
    ]));
    assert_eq!(result.blocks.iter().filter(|b| b.kind == "affiliation").count(), 1);
    assert!(paragraphs(&result).iter().any(|s| s.starts_with("The University studies")));
}

#[test]
fn line_end_hyphens_require_an_unhyphenated_word_elsewhere() {
    let result = run(fixture(&[
        "BT /F 12 Tf 50 700 Td (This analysis is complete.) Tj 0 -80 Td (Physics Anal-) Tj 0 -15 Td (ysis) Tj 0 -80 Td (A state-of-the-) Tj 0 -15 Td (art method) Tj ET",
    ]));
    let text = result.blocks.iter().flat_map(|b| &b.content).map(|s| s.text.as_str()).collect::<String>();
    assert!(text.contains("Physics Analysis"));
    assert!(text.contains("state-of-the-art"));
}

#[test]
fn partial_rule_separates_a_shared_open_table_header() {
    let result = run(fixture(&[
        "50 700 m 500 700 l S 50 630 m 500 630 l S 50 500 m 500 500 l S 240 670 m 500 670 l S BT /F 12 Tf 330 680 Td (Dimensions) Tj -270 -30 Td (Name) Tj 190 0 Td (a) Tj 100 0 Td (b) Tj 100 0 Td (c) Tj -390 -40 Td (First) Tj 190 0 Td (10) Tj 100 0 Td (20) Tj 100 0 Td (30) Tj -390 -40 Td (Second) Tj 190 0 Td (11) Tj 100 0 Td (21) Tj 100 0 Td (31) Tj ET",
    ]));
    let table = result.blocks.iter().find_map(|b| b.table.as_ref()).unwrap();
    let header = table.rows[0].iter().find(|c| c.lines.iter().any(|l| l.text().contains("Dimensions"))).unwrap();
    assert_eq!((header.column, header.columns), (1, 3));
    assert_eq!(table.rows[0][0].rows, 2);
    assert_eq!(table.rows[1].len(), 3);
}

#[test]
fn centered_open_table_category_spans_its_ruled_band() {
    let result = run(fixture(&[
        "50 700 m 450 700 l S 50 660 m 450 660 l S 50 540 m 450 540 l S BT /F 12 Tf 60 680 Td (Group) Tj 170 0 Td (Name) Tj 120 0 Td (Value) Tj -120 -40 Td (First) Tj 120 0 Td (10) Tj -290 -40 Td (Type A) Tj 170 0 Td (Second) Tj 120 0 Td (20) Tj -120 -40 Td (Third) Tj 120 0 Td (30) Tj ET",
    ]));
    let table = result.blocks.iter().find_map(|b| b.table.as_ref()).unwrap();
    assert_eq!(table.rows[1][0].rows, 3);
    assert!(table.rows[1][0].lines[0].text().contains("Type A"));
}

#[test]
fn small_but_lowered_chemical_digits_remain_subscripts() {
    let result = run(fixture(&[
        "BT /F 12 Tf 50 700 Td (Al) Tj /F 8 Tf 0 -1.5 Td (2) Tj /F 12 Tf 4 1.5 Td (O) Tj /F 8 Tf 9 -1.5 Td (3) Tj ET",
    ]));
    assert_eq!(result.blocks.iter().flat_map(|b| &b.content).filter(|s| s.script == -1).count(), 2);
}

#[test]
fn bilingual_captions_share_a_figure_but_different_numbers_do_not() {
    for (number, expected) in [("2-2", 2), ("2-3", 1)] {
        let content = format!(
            "0.5 g 50 600 300 100 re f 0 g BT /F 10 Tf 100 580 Td /Span << /ActualText <FEFF56FE0032002D00320020556D> >> BDC (Figure 2-2 chart) Tj EMC 0 -18 Td (Fig. {number} Chart) Tj ET"
        );
        let result = run(fixture(&[&content]));
        let figure = result.blocks.iter().find(|b| b.kind == "figure").unwrap();
        assert_eq!(figure.caption.len(), expected);
        if expected == 2 {
            assert!(result.html.contains("<br>"));
        }
    }
}

#[test]
fn running_folios_require_a_sequence_and_preserve_body_and_notes() {
    let roman = ["I", "II", "III", "IV", "V", "VI"];
    let pages: Vec<_> = roman.iter().enumerate().map(|(i,r)| format!(
        "BT /F 10 Tf 50 750 Td ({}) Tj 0 -100 Td (Body IV remains visible.) Tj 0 -610 Td ({r}) Tj 0 -20 Td (Unique note {i}.) Tj ET", i+26
    )).collect();
    let result = run(fixture(&pages.iter().map(String::as_str).collect::<Vec<_>>()));
    assert_eq!(result.blocks.iter().filter(|b| b.running.is_some()).count(), 12);
    assert_eq!(
        result
            .blocks
            .iter()
            .filter(|b| b.running.is_none())
            .flat_map(|b| &b.content)
            .filter(|s| s.text.contains("Unique note"))
            .count(),
        6
    );
    assert!(
        result
            .blocks
            .iter()
            .filter(|b| b.running.is_none())
            .flat_map(|b| &b.content)
            .any(|s| s.text.contains("Body IV"))
    );
}

#[test]
fn separated_panels_share_one_caption_without_consuming_prose() {
    let result = run(fixture(&[
        "0.5 g 50 600 180 38 re f 50 650 180 50 re f 0 g BT /F 12 Tf 50 580 Td (Figure 1. Two panels.) Tj ET",
    ]));
    assert_eq!(result.blocks.iter().filter(|b| b.kind == "figure").count(), 1);
}
