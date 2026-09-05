/// Normalize only the final startxref/EOF boundary. All object offsets stay intact.
pub fn normalized(bytes: &[u8]) -> Result<Vec<u8>, String> {
    let eof = bytes.windows(5).rposition(|w| w == b"%%EOF").ok_or("load: missing PDF EOF")?;
    let start = bytes[..eof].windows(9).rposition(|w| w == b"startxref").ok_or("load: missing startxref")?;
    let offset = std::str::from_utf8(&bytes[start + 9..eof]).map_err(|_| "load: invalid startxref")?.trim();
    let value = offset.parse::<usize>().map_err(|_| "load: invalid startxref offset")?;
    if value >= start {
        return Err("load: startxref points outside object data".into());
    }
    let mut result = bytes[..start].to_vec();
    // Some producers put the first subsection on the same line as `xref`.
    // Replace its separator in place, preserving every stored object offset.
    if result.get(value..value + 5) == Some(b"xref ") {
        result[value + 4] = b'\n';
    }
    result.extend_from_slice(format!("startxref\n{value}\n%%EOF\n").as_bytes());
    Ok(result)
}
