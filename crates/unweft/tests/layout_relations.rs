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
