use std::{env, fs};

fn run() -> Result<(), String> {
    let args: Vec<String> = env::args().collect();
    if !(3..=4).contains(&args.len()) {
        return Err("Usage: unweft input.pdf output.html|evidence.json [limits.json]".into());
    }
    let bytes = fs::read(&args[1]).map_err(|e| e.to_string())?;
    if args[2].ends_with(".html") {
        let limits = args
            .get(3)
            .map(|path| {
                let data = fs::read(path).map_err(|e| e.to_string())?;
                serde_json::from_slice(&data).map_err(|e| e.to_string())
            })
            .transpose()?
            .unwrap_or_default();
        let mut conversion = unweft::Conversion::with_limits(&bytes, None, limits)?;
        drop(bytes);
        for _ in 0..conversion.pages() {
            conversion.step()?;
        }
        let result = conversion.finish()?;
        fs::write(&args[2], &result.html).map_err(|e| e.to_string())?;
        let file = fs::File::create(format!("{}.json", args[2])).map_err(|e| e.to_string())?;
        serde_json::to_writer(std::io::BufWriter::new(file), &result).map_err(|e| e.to_string())?;
        eprintln!(
            "{} pages, {} paragraphs, {} images, {} diagnostics",
            result.pages,
            result.paragraphs,
            result.images,
            result.diagnostics.len()
        );
        return Ok(());
    }
    if args.len() == 4 {
        return Err("limits.json is supported for HTML conversion only".into());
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
