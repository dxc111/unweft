use crate::model::Rect;
use pdfium_render::prelude::*;

/// Derive an affine map from PDFium so crop-box offsets and page rotation agree with rendering.
pub struct PageGeometry {
    origin: (f32, f32),
    x: (f32, f32),
    y: (f32, f32),
}

impl PageGeometry {
    pub fn new(page: &PdfPage) -> Result<Self, String> {
        let config = PdfRenderConfig::new()
            .set_target_size((page.width().value * 4.0).ceil() as i32, (page.height().value * 4.0).ceil() as i32);
        let point = |x, y| {
            page.points_to_pixels(PdfPoints::new(x), PdfPoints::new(y), &config)
                .map(|(x, y)| (x as f32 / 4.0, y as f32 / 4.0))
                .map_err(|e| e.to_string())
        };
        let origin = point(0.0, 0.0)?;
        let x = point(100.0, 0.0)?;
        let y = point(0.0, 100.0)?;
        Ok(Self {
            origin,
            x: ((x.0 - origin.0) / 100.0, (x.1 - origin.1) / 100.0),
            y: ((y.0 - origin.0) / 100.0, (y.1 - origin.1) / 100.0),
        })
    }

    pub fn rect(&self, rect: PdfRect, parent: PdfMatrix) -> Rect {
        let mut result =
            Rect { left: f32::INFINITY, top: f32::INFINITY, right: f32::NEG_INFINITY, bottom: f32::NEG_INFINITY };
        for (x, y) in [
            (rect.left().value, rect.top().value),
            (rect.right().value, rect.top().value),
            (rect.left().value, rect.bottom().value),
            (rect.right().value, rect.bottom().value),
        ] {
            let px = parent.a() * x + parent.c() * y + parent.e();
            let py = parent.b() * x + parent.d() * y + parent.f();
            let dx = self.origin.0 + self.x.0 * px + self.y.0 * py;
            let dy = self.origin.1 + self.x.1 * px + self.y.1 * py;
            result.left = result.left.min(dx);
            result.right = result.right.max(dx);
            result.top = result.top.min(dy);
            result.bottom = result.bottom.max(dy);
        }
        result
    }
}
