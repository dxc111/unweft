use read_fonts::model::pen::OutlinePen;
use serde::Serialize;
use std::fmt::Write;

#[derive(Clone, Debug, Serialize)]
pub struct Outline {
    pub path: String,
    pub width: f32,
    pub ascent: f32,
    pub descent: f32,
}

#[derive(Default)]
pub struct Pen {
    pub path: String,
    pub too_large: bool,
    pub bounds: Option<crate::model::Rect>,
}
impl Pen {
    fn point(&mut self, x: f32, y: f32) {
        // Control points give a conservative ink bound, in font coordinates.
        let p = crate::model::Rect { left: x, top: y, right: x, bottom: y };
        self.bounds = Some(self.bounds.map_or(p, |r| r.union(p)));
    }
    fn append(&mut self, command: std::fmt::Arguments<'_>) {
        if self.path.len() > 64 * 1024 {
            self.too_large = true;
            return;
        }
        let _ = self.path.write_fmt(command);
    }
}
impl OutlinePen for Pen {
    fn move_to(&mut self, x: f32, y: f32) {
        self.point(x, y);
        self.append(format_args!("M{x:.2} {:.2}", -y));
    }
    fn line_to(&mut self, x: f32, y: f32) {
        self.point(x, y);
        self.append(format_args!("L{x:.2} {:.2}", -y));
    }
    fn quad_to(&mut self, x1: f32, y1: f32, x: f32, y: f32) {
        self.point(x1, y1);
        self.point(x, y);
        self.append(format_args!("Q{x1:.2} {:.2} {x:.2} {:.2}", -y1, -y));
    }
    fn curve_to(&mut self, x1: f32, y1: f32, x2: f32, y2: f32, x: f32, y: f32) {
        self.point(x1, y1);
        self.point(x2, y2);
        self.point(x, y);
        self.append(format_args!("C{x1:.2} {:.2} {x2:.2} {:.2} {x:.2} {:.2}", -y1, -y2, -y));
    }
    fn close(&mut self) {
        self.append(format_args!("Z"));
    }
}
