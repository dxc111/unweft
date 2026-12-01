use image::ImageEncoder;
use std::borrow::Cow;

/// Drop only provably redundant channels; pixel colors and dimensions stay exact.
pub fn encode(rgba: &[u8], width: u32, height: u32) -> Result<Vec<u8>, String> {
    let expected = (width as usize).checked_mul(height as usize).and_then(|n| n.checked_mul(4));
    if expected != Some(rgba.len()) {
        return Err("render: invalid RGBA buffer size".into());
    }
    let pixels_rgba = rgba.as_chunks::<4>().0;
    let opaque = pixels_rgba.iter().all(|p| p[3] == 255);
    let gray = opaque && pixels_rgba.iter().all(|p| p[0] == p[1] && p[1] == p[2]);
    let (pixels, color) = if gray {
        (Cow::Owned(pixels_rgba.iter().map(|p| p[0]).collect::<Vec<_>>()), image::ExtendedColorType::L8)
    } else if opaque {
        (
            Cow::Owned(pixels_rgba.iter().flat_map(|p| [p[0], p[1], p[2]]).collect()),
            image::ExtendedColorType::Rgb8,
        )
    } else {
        (Cow::Borrowed(rgba), image::ExtendedColorType::Rgba8)
    };
    let mut png = Vec::new();
    image::codecs::png::PngEncoder::new(&mut png)
        .write_image(&pixels, width, height, color)
        .map_err(|e| format!("render: PNG encoding: {e}"))?;
    Ok(png)
}

#[cfg(test)]
mod tests {
    #[test]
    fn channel_reduction_preserves_every_decoded_pixel() {
        for rgba in [[7, 7, 7, 255, 240, 240, 240, 255], [7, 8, 9, 255, 20, 30, 40, 255], [7, 7, 7, 128, 0, 0, 0, 0]] {
            let png = super::encode(&rgba, 2, 1).unwrap();
            assert_eq!(image::load_from_memory(&png).unwrap().to_rgba8().as_raw(), &rgba);
        }
        assert!(super::encode(&[], 1, 1).is_err());
    }
}
