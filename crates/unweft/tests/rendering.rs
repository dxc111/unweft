use base64::Engine;
use lopdf::{Document, EncryptionState, EncryptionVersion, Object, Permissions};

fn pngs(html: &str) -> Vec<Vec<u8>> {
    html.split("data:image/png;base64,")
        .skip(1)
        .map(|s| base64::engine::general_purpose::STANDARD.decode(s.split('"').next().unwrap()).unwrap())
        .collect()
}

#[test]
fn encrypted_graphics_match_the_unencrypted_document() {
    let input = include_bytes!("../../../web/sample.pdf");
    let original = unweft::convert(input, None).unwrap();
    let mut doc = Document::load_mem(input).unwrap();
    doc.trailer.set(
        "ID",
        Object::Array(vec![Object::string_literal("fixture-id-00001"), Object::string_literal("fixture-id-00001")]),
    );
    let state = EncryptionState::try_from(EncryptionVersion::V2 {
        document: &doc,
        owner_password: "fixture-owner",
        user_password: "",
        key_length: 128,
        permissions: Permissions::all(),
    })
    .unwrap();
    doc.encrypt(&state).unwrap();
    let mut encrypted = Vec::new();
    doc.save_to(&mut encrypted).unwrap();
    let converted = unweft::convert(&encrypted, None).unwrap();
    assert_eq!(pngs(&converted.html), pngs(&original.html));
}
