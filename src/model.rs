use serde::Serialize;

#[derive(Clone, Copy, Debug, Default)]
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
    pub fn union(self, b: Self) -> Self {
        Self {
            left: self.left.min(b.left),
            top: self.top.min(b.top),
            right: self.right.max(b.right),
            bottom: self.bottom.max(b.bottom),
        }
    }
    pub fn overlaps(self, b: Self, margin: f32) -> bool {
        self.left <= b.right + margin
            && self.right + margin >= b.left
            && self.top <= b.bottom + margin
            && self.bottom + margin >= b.top
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Style {
    pub size: f32,
    pub bold: bool,
    pub italic: bool,
    pub color: String,
}

#[derive(Clone, Debug)]
pub struct Run {
    pub text: String,
    pub style: Style,
    pub rect: Rect,
}

#[derive(Clone, Debug)]
pub struct Line {
    pub runs: Vec<Run>,
    pub rect: Rect,
    pub page: usize,
    pub page_width: f32,
    pub page_height: f32,
}

impl Line {
    pub fn text(&self) -> String {
        self.runs.iter().map(|r| r.text.as_str()).collect()
    }
    pub fn size(&self) -> f32 {
        self.runs.iter().map(|r| r.style.size).fold(1.0, f32::max)
    }
}

pub struct Picture {
    pub rect: Rect,
    pub page: usize,
    pub data_url: String,
}
pub struct Page {
    pub lines: Vec<Line>,
    pub pictures: Vec<Picture>,
}

pub enum Block {
    Text { lines: Vec<Line>, heading: bool },
    Figure { picture: Picture, caption: Vec<Line> },
    Margins(Vec<Line>),
}

#[derive(Serialize)]
pub struct Conversion {
    pub html: String,
    pub pages: usize,
    pub paragraphs: usize,
    pub images: usize,
    pub warnings: Vec<String>,
}
