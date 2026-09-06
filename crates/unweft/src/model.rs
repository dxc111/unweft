use serde::Serialize;

#[derive(Clone, Copy, Debug, Default, Serialize)]
pub struct Point {
    pub x: f32,
    pub y: f32,
}

#[derive(Clone, Copy, Debug, Default, Serialize)]
pub struct Rect {
    pub left: f32,
    pub top: f32,
    pub right: f32,
    pub bottom: f32,
}

impl Rect {
    pub fn width(self) -> f32 {
        (self.right - self.left).max(0.0)
    }
    pub fn height(self) -> f32 {
        (self.bottom - self.top).max(0.0)
    }
    pub fn union(self, other: Self) -> Self {
        Self {
            left: self.left.min(other.left),
            top: self.top.min(other.top),
            right: self.right.max(other.right),
            bottom: self.bottom.max(other.bottom),
        }
    }
    pub fn overlaps(self, other: Self, margin: f32) -> bool {
        self.left <= other.right + margin
            && self.right + margin >= other.left
            && self.top <= other.bottom + margin
            && self.bottom + margin >= other.top
    }
    pub fn intersection(self, other: Self) -> Option<Self> {
        let rect = Self {
            left: self.left.max(other.left),
            top: self.top.max(other.top),
            right: self.right.min(other.right),
            bottom: self.bottom.min(other.bottom),
        };
        (rect.right > rect.left && rect.bottom > rect.top).then_some(rect)
    }
}

#[derive(Clone, Copy, Debug, Serialize)]
pub struct Matrix(pub [f32; 6]);

impl Default for Matrix {
    fn default() -> Self {
        Self([1.0, 0.0, 0.0, 1.0, 0.0, 0.0])
    }
}

impl Matrix {
    pub fn point(self, x: f32, y: f32) -> Point {
        let [a, b, c, d, e, f] = self.0;
        Point { x: a * x + c * y + e, y: b * x + d * y + f }
    }
    /// Compose in PDF order: self is the outer transformation.
    pub fn concat(self, inner: Self) -> Self {
        let [a, b, c, d, e, f] = self.0;
        let [g, h, i, j, k, l] = inner.0;
        Self([a * g + c * h, b * g + d * h, a * i + c * j, b * i + d * j, a * k + c * l + e, b * k + d * l + f])
    }
    pub fn translate(self, x: f32, y: f32) -> Self {
        self.concat(Self([1.0, 0.0, 0.0, 1.0, x, y]))
    }
    pub fn rect(self, x0: f32, y0: f32, x1: f32, y1: f32) -> Rect {
        let points = [self.point(x0, y0), self.point(x0, y1), self.point(x1, y0), self.point(x1, y1)];
        Rect {
            left: points.iter().map(|p| p.x).fold(f32::INFINITY, f32::min),
            top: points.iter().map(|p| p.y).fold(f32::INFINITY, f32::min),
            right: points.iter().map(|p| p.x).fold(f32::NEG_INFINITY, f32::max),
            bottom: points.iter().map(|p| p.y).fold(f32::NEG_INFINITY, f32::max),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Style {
    pub size: f32,
    pub bold: bool,
    pub italic: bool,
    pub color: String,
    pub font: String,
}

#[derive(Clone, Debug, Serialize)]
pub struct Source {
    pub page: usize,
    pub object: (u32, u16),
    pub operation: usize,
    pub character: usize,
}

#[derive(Clone, Debug, Serialize)]
pub struct Glyph {
    pub font_embedded: bool,
    pub text: String,
    pub replacement: Option<String>,
    pub suppressed: bool,
    pub code: u32,
    pub decoding: String,
    pub origin: Point,
    pub advance: Point,
    pub rect: Rect,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ink: Option<Rect>,
    pub style: Style,
    pub source: Source,
    pub mcid: Option<i64>,
    pub invisible: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub outline: Option<crate::glyph_outline::Outline>,
}

impl Glyph {
    pub fn output_text(&self) -> &str {
        if self.suppressed { "" } else { self.replacement.as_deref().unwrap_or(&self.text) }
    }
}

#[derive(Clone, Debug, Serialize)]
pub struct Visual {
    pub rect: Rect,
    pub kind: String,
    pub object: (u32, u16),
    pub paint_order: usize,
    pub filled_rect: bool,
}

#[derive(Clone, Debug, Serialize)]
pub struct Segment {
    pub start: Point,
    pub end: Point,
    pub width: f32,
}

impl Segment {
    pub fn ruling(&self) -> Option<Rect> {
        let dx = (self.end.x - self.start.x).abs();
        let dy = (self.end.y - self.start.y).abs();
        if dx > 0.5 && dy > 0.5 {
            return None;
        }
        let padding = self.width.max(0.2) / 2.0;
        Some(Rect {
            left: self.start.x.min(self.end.x) - padding,
            right: self.start.x.max(self.end.x) + padding,
            top: self.start.y.min(self.end.y) - padding,
            bottom: self.start.y.max(self.end.y) + padding,
        })
    }
}

#[derive(Clone, Debug, Serialize)]
pub struct PageEvidence {
    pub page: usize,
    pub width: f32,
    pub height: f32,
    pub glyphs: Vec<Glyph>,
    pub visuals: Vec<Visual>,
    pub segments: Vec<Segment>,
    pub structure: std::collections::HashMap<i64, StructureTag>,
}

#[derive(Clone, Debug, Serialize)]
pub struct StructureTag {
    pub order: usize,
    pub element: String,
    pub role: String,
    pub page_object: (u32, u16),
}

#[derive(Clone, Debug, Serialize)]
pub struct SourceRegion {
    pub page: usize,
    pub rect: Rect,
}

impl PageEvidence {
    pub fn rulings(&self) -> Vec<Rect> {
        self.segments
            .iter()
            .filter_map(Segment::ruling)
            .chain(
                self.visuals
                    .iter()
                    .filter(|v| v.kind == "path" && (v.rect.width() <= 1.5 || v.rect.height() <= 1.5))
                    .map(|v| v.rect),
            )
            .collect()
    }
}

#[derive(Clone, Debug, Serialize)]
pub struct Diagnostic {
    pub page: Option<usize>,
    pub stage: &'static str,
    pub code: &'static str,
    pub message: String,
}

#[derive(Debug, Serialize)]
pub struct Evidence {
    pub pages: Vec<PageEvidence>,
    pub diagnostics: Vec<Diagnostic>,
}
