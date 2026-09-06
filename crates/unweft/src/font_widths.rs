use crate::pdf_io::{number, resolve};
use lopdf::{Dictionary, Document, Object};
use std::collections::HashMap;

pub struct Widths {
    entries: HashMap<u32, f32>,
    vertical: HashMap<u32, [f32; 3]>,
    vertical_default: [f32; 2],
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
            vertical: HashMap::new(),
            vertical_default: [880.0, -1000.0],
            default,
            ascent: metric(b"Ascent", 800.0)?,
            descent: metric(b"Descent", -200.0)?,
            approximate: !composite && !dict.has(b"Widths"),
        };
        if composite {
            if let Ok(value) = dict.get(b"DW2") {
                let values = resolve(doc, value)?.as_array().map_err(|e| e.to_string())?;
                if values.len() != 2 {
                    return Err("font: invalid DW2 metrics".into());
                }
                widths.vertical_default = [number(&values[0])?, number(&values[1])?];
            }
            if let Ok(value) = dict.get(b"W2") {
                let items = resolve(doc, value)?.as_array().map_err(|e| e.to_string())?;
                let mut i = 0;
                while i < items.len() {
                    let start = code(&items[i])?;
                    i += 1;
                    let value = items.get(i).ok_or("font: truncated W2 metrics")?;
                    let (end, triples, repeated) = if let Object::Array(values) = value {
                        if values.is_empty() || values.len() % 3 != 0 {
                            return Err("font: invalid W2 triples".into());
                        }
                        i += 1;
                        (
                            start.checked_add((values.len() / 3 - 1) as u32).ok_or("font: W2 range overflow")?,
                            values.as_slice(),
                            false,
                        )
                    } else {
                        let end = code(value)?;
                        let values = items.get(i + 1..i + 4).ok_or("font: truncated W2 range")?;
                        i += 4;
                        (end, values, true)
                    };
                    if end < start
                        || end - start > 65536
                        || widths.vertical.len() + (end - start + 1) as usize > 100_000
                    {
                        return Err("font: invalid or oversized W2 range".into());
                    }
                    for cid in start..=end {
                        let offset = if repeated { 0 } else { (cid - start) as usize * 3 };
                        widths.vertical.insert(
                            cid,
                            [number(&triples[offset])?, number(&triples[offset + 1])?, number(&triples[offset + 2])?],
                        );
                    }
                }
            }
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
    pub fn vertical(&self, code: u32) -> [f32; 3] {
        self.vertical.get(&code).copied().unwrap_or([
            self.vertical_default[1],
            self.get(code) / 2.0,
            self.vertical_default[0],
        ])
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
