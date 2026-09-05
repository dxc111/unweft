pub const MAX_INPUT: usize = 64 * 1024 * 1024;
pub const MAX_PAGES: usize = 200;
pub const MAX_PAGE_CHARS: usize = 100_000;
pub const MAX_CHARS: usize = 1_000_000;
pub const MAX_IMAGES: usize = 500;
pub const MAX_IMAGE_BYTES: usize = 24 * 1024 * 1024;

#[derive(Default)]
pub struct Budget {
    pub chars: usize,
    pub images: usize,
    pub image_bytes: usize,
}

impl Budget {
    pub fn text(&mut self, count: usize) -> Result<(), String> {
        self.chars += count;
        if count > MAX_PAGE_CHARS || self.chars > MAX_CHARS {
            return Err("Text extraction budget exceeded; no partial HTML was returned.".into());
        }
        Ok(())
    }
    pub fn image(&mut self, bytes: usize) -> Result<(), String> {
        self.images += 1;
        self.image_bytes += bytes;
        if self.images > MAX_IMAGES || self.image_bytes > MAX_IMAGE_BYTES {
            return Err("Image output budget exceeded; no partial HTML was returned.".into());
        }
        Ok(())
    }
}
