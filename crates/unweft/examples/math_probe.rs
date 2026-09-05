//! Local diagnosis: layout only, without rendering every figure on every iteration.
fn main() {
    let args: Vec<_> = std::env::args().collect();
    let bytes = std::fs::read(&args[1]).unwrap();
    let evidence = unweft::extract_document(&bytes, None).unwrap();
    if let Some(path) = args.get(3) {
        std::fs::write(path, serde_json::to_vec(&evidence).unwrap()).unwrap();
    }
    let layouts: Vec<_> = evidence.pages.iter().map(|p| unweft::semantic::page(p).blocks).collect();
    std::fs::write(&args[2], serde_json::to_vec(&layouts).unwrap()).unwrap();
}
