use std::{collections::HashMap, sync::LazyLock};

pub static GLYPHS: LazyLock<HashMap<String, String>> =
    LazyLock::new(|| serde_json::from_str(include_str!("../data/glyphs.json")).expect("generated glyph data"));
pub static ENCODINGS: LazyLock<HashMap<String, Vec<String>>> =
    LazyLock::new(|| serde_json::from_str(include_str!("../data/encodings.json")).expect("generated encoding data"));
pub static METRICS: LazyLock<HashMap<String, HashMap<String, f32>>> =
    LazyLock::new(|| serde_json::from_str(include_str!("../data/metrics.json")).expect("generated metric data"));
pub static DINGBATS: LazyLock<HashMap<&str, String>> = LazyLock::new(|| {
    include_str!("../data/zapfdingbats.txt")
        .lines()
        .filter_map(|line| {
            let (name, value) = line.split_once(';')?;
            Some((name, char::from_u32(u32::from_str_radix(value, 16).ok()?)?.to_string()))
        })
        .collect()
});

pub fn standard_metrics(name: &str) -> Option<&'static HashMap<String, f32>> {
    let key = name.replace('-', "_").to_uppercase();
    METRICS.get(&key)
}
