use crate::pdf_io::{number, resolve};
use lopdf::{Dictionary, Document, Object};
use std::collections::HashMap;

pub struct Widths {
    entries: HashMap<u32, f32>,
    pub default: f32,
    pub ascent: f32,
    pub descent: f32,
    pub approximate: bool,
}

impl Widths {
    pub fn read(doc: &Document, dict: &Dictionary, composite: bool) -> Result<Self, String> {
        let descriptor =
            dict.get(b"FontDescriptor").ok().map(|o| resolve(doc, o)).transpose()?.and_then(|o| o.as_dict().ok());
        let metric = |key: &[u8], default: f32| {
            descriptor.and_then(|d| d.get(key).ok()).map(number).transpose().map(|n| n.unwrap_or(default))
        };
        let default = if composite {
            dict.get(b"DW").ok().map(number).transpose()?.unwrap_or(1000.0)
        } else {
            metric(b"MissingWidth", 500.0)?
        };
        let mut widths = Self {
            entries: HashMap::new(),
            default,
            ascent: metric(b"Ascent", 800.0)?,
            descent: metric(b"Descent", -200.0)?,
            approximate: !composite && !dict.has(b"Widths"),
        };
        if composite {
            if let Ok(value) = dict.get(b"W") {
                let items = resolve(doc, value)?.as_array().map_err(|e| e.to_string())?;
                let mut i = 0;
                while i < items.len() {
                    let start = code(&items[i])?;
                    i += 1;
                    match items.get(i).ok_or("font: truncated CID widths")? {
                        Object::Array(values) => {
                            for (offset, value) in values.iter().enumerate() {
                                widths.insert(
                                    start.checked_add(offset as u32).ok_or("font: width range overflow")?,
                                    number(value)?,
                                )?;
                            }
                            i += 1;
                        }
                        value => {
                            let end = code(value)?;
                            i += 1;
                            let width = number(items.get(i).ok_or("font: truncated CID width")?)?;
                            i += 1;
                            if end < start || end - start > 65536 {
                                return Err("font: invalid CID width range".into());
                            }
                            for c in start..=end {
                                widths.insert(c, width)?;
                            }
                        }
                    }
                }
            }
        } else if let Ok(value) = dict.get(b"Widths") {
            let start = dict.get(b"FirstChar").map_err(|e| e.to_string()).and_then(code)?;
            let values = resolve(doc, value)?.as_array().map_err(|e| e.to_string())?;
            for (offset, value) in values.iter().enumerate() {
                widths.insert(start + offset as u32, number(value)?)?;
            }
        }
        Ok(widths)
    }
    fn insert(&mut self, code: u32, width: f32) -> Result<(), String> {
        if self.entries.len() >= 100_000 {
            return Err("font: width table budget exceeded".into());
        }
        self.entries.insert(code, width);
        Ok(())
    }
    pub fn get(&self, code: u32) -> f32 {
        self.entries.get(&code).copied().unwrap_or(self.default)
    }
    pub fn standard(&mut self, name: &str, names: &[String]) {
        if let Some(metrics) = crate::font_data::standard_metrics(name) {
            for (code, name) in names.iter().enumerate() {
                if let Some(width) = metrics.get(name) {
                    self.entries.insert(code as u32, *width);
                }
            }
            self.approximate = false;
        }
    }
}

fn code(object: &Object) -> Result<u32, String> {
    object.as_i64().map_err(|e| e.to_string()).and_then(|n| u32::try_from(n).map_err(|e| e.to_string()))
}
