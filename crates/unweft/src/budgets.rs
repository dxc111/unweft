use lopdf::Dictionary;

pub fn image(dict: &Dictionary, max_pixels: usize) -> Result<u64, String> {
    let dimension = |long: &[u8], short: &[u8]| {
        dict.get(long)
            .or_else(|_| dict.get(short))
            .map_err(|e| e.to_string())?
            .as_i64()
            .map_err(|e| e.to_string())
            .and_then(|n| u64::try_from(n).map_err(|_| "render: negative image dimension".into()))
    };
    let width = dimension(b"Width", b"W")?;
    let height = dimension(b"Height", b"H")?;
    if width == 0 || height == 0 || width.checked_mul(height).is_none_or(|n| n > max_pixels as u64) {
        return Err(format!(
            "render: decoded image {width}x{height} exceeds configured {max_pixels} pixels or has invalid dimensions"
        ));
    }
    Ok(width * height)
}
