use std::{env, fs};

fn run() -> Result<(), String> {
    let args: Vec<String> = env::args().collect();
    if args.len() != 3 {
        return Err("Usage: unweft input.pdf output.html|evidence.json".into());
    }
    let bytes = fs::read(&args[1]).map_err(|e| e.to_string())?;
    if args[2].ends_with(".html") {
        let result = unweft::convert(&bytes, None)?;
        fs::write(&args[2], &result.html).map_err(|e| e.to_string())?;
        fs::write(format!("{}.json", args[2]), serde_json::to_vec(&result).map_err(|e| e.to_string())?)
            .map_err(|e| e.to_string())?;
        eprintln!(
            "{} pages, {} paragraphs, {} images, {} diagnostics",
            result.pages,
            result.paragraphs,
            result.images,
            result.diagnostics.len()
        );
        return Ok(());
    }
    let result = unweft::extract_document(&bytes, None)?;
    fs::write(&args[2], serde_json::to_vec(&result).map_err(|e| e.to_string())?).map_err(|e| e.to_string())?;
    eprintln!(
        "{} pages, {} glyphs, {} diagnostics",
        result.pages.len(),
        result.pages.iter().map(|p| p.glyphs.len()).sum::<usize>(),
        result.diagnostics.len()
    );
    Ok(())
}

fn main() {
    if let Err(error) = run() {
        eprintln!("{error}");
        std::process::exit(1);
    }
}
