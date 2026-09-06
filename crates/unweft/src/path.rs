use crate::model::{Point, Rect, Segment};

#[derive(Default)]
pub struct Path {
    pub bounds: Option<Rect>,
    pub segments: Vec<Segment>,
    current: Option<Point>,
    start: Option<Point>,
}

impl Path {
    fn extend(&mut self, p: Point) {
        let r = Rect { left: p.x, right: p.x, top: p.y, bottom: p.y };
        self.bounds = Some(self.bounds.map_or(r, |b| b.union(r)));
    }
    pub fn move_to(&mut self, point: Point) {
        self.extend(point);
        self.current = Some(point);
        self.start = Some(point);
    }
    pub fn line_to(&mut self, point: Point) {
        if let Some(start) = self.current {
            self.segments.push(Segment { start, end: point, width: 0.0 });
        }
        self.extend(point);
        self.current = Some(point);
    }
    pub fn curve(&mut self, points: &[Point]) {
        for &point in points {
            self.extend(point);
        }
        self.current = points.last().copied();
    }
    pub fn close(&mut self) {
        if let Some(start) = self.start {
            self.line_to(start);
        }
    }
}
