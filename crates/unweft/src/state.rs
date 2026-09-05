use crate::{
    fonts::Font,
    model::{Matrix, Rect},
};
use std::rc::Rc;

#[derive(Clone)]
pub struct State {
    pub ctm: Matrix,
    pub font: Option<Rc<Font>>,
    pub size: f32,
    pub char_space: f32,
    pub word_space: f32,
    pub horizontal: f32,
    pub leading: f32,
    pub rise: f32,
    pub render_mode: i64,
    pub fill: [f32; 4],
    pub fill_space: String,
    pub line_width: f32,
    pub clip: Rect,
}

impl State {
    pub fn new(ctm: Matrix, width: f32, height: f32) -> Self {
        Self {
            ctm,
            font: None,
            size: 12.0,
            char_space: 0.0,
            word_space: 0.0,
            horizontal: 1.0,
            leading: 0.0,
            rise: 0.0,
            render_mode: 0,
            fill: [0.0, 0.0, 0.0, 1.0],
            fill_space: "DeviceGray".into(),
            line_width: 1.0,
            clip: Rect { left: 0.0, top: 0.0, right: width, bottom: height },
        }
    }
}

pub struct Mark {
    pub mcid: Option<i64>,
    pub actual_text: Option<String>,
    pub start: usize,
}
