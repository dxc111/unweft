use crate::{extract::Extractor, font_cmap, model::Matrix, pdf_io, state::Mark};
use lopdf::{Dictionary, ObjectId, content::Operation};

impl Extractor<'_> {
    pub fn operation(
        &mut self,
        op: &Operation,
        resources: &Dictionary,
        source: ObjectId,
        index: usize,
        depth: usize,
    ) -> Result<(), String> {
        let values = &op.operands;
        let arg = |i: usize| values.get(i).ok_or_else(|| format!("content: missing operand for {}", op.operator));
        let n = |i| arg(i).and_then(pdf_io::number);
        match op.operator.as_str() {
            "q" => {
                if self.stack.len() >= 64 {
                    return Err("content: graphics stack limit exceeded".into());
                }
                self.stack.push(self.state.clone());
            }
            "Q" => {
                if self.stack.len() <= self.stack_floor {
                    return Err("content: graphics stack underflow".into());
                }
                self.state = self.stack.pop().ok_or("content: graphics stack underflow")?;
            }
            "cm" => self.state.ctm = self.state.ctm.concat(Matrix([n(0)?, n(1)?, n(2)?, n(3)?, n(4)?, n(5)?])),
            "BT" => {
                self.text_matrix = Matrix::default();
                self.line_matrix = Matrix::default();
            }
            "ET" => {}
            "Tf" => {
                self.font(resources, arg(0)?.as_name().map_err(|e| e.to_string())?)?;
                self.state.size = n(1)?;
            }
            "Tm" => {
                self.text_matrix = Matrix([n(0)?, n(1)?, n(2)?, n(3)?, n(4)?, n(5)?]);
                self.line_matrix = self.text_matrix;
            }
            "Td" | "TD" => {
                let (x, y) = (n(0)?, n(1)?);
                if op.operator == "TD" {
                    self.state.leading = -y;
                }
                self.line_matrix = self.line_matrix.translate(x, y);
                self.text_matrix = self.line_matrix;
            }
            "T*" => self.next_line(),
            "Tc" => self.state.char_space = n(0)?,
            "Tw" => self.state.word_space = n(0)?,
            "Tz" => self.state.horizontal = n(0)? / 100.0,
            "TL" => self.state.leading = n(0)?,
            "Ts" => self.state.rise = n(0)?,
            "Tr" => self.state.render_mode = arg(0)?.as_i64().map_err(|e| e.to_string())?,
            "Tj" => self.show(arg(0)?.as_str().map_err(|e| e.to_string())?, source, index)?,
            "TJ" => {
                for value in arg(0)?.as_array().map_err(|e| e.to_string())? {
                    if let Ok(bytes) = value.as_str() {
                        self.show(bytes, source, index)?;
                    } else {
                        let offset = -pdf_io::number(value)? / 1000.0 * self.state.size;
                        self.text_matrix = if self.state.font.as_ref().is_some_and(|f| f.vertical) {
                            self.text_matrix.translate(0.0, offset)
                        } else {
                            self.text_matrix.translate(offset * self.state.horizontal, 0.0)
                        };
                    }
                }
            }
            "'" => {
                self.next_line();
                self.show(arg(0)?.as_str().map_err(|e| e.to_string())?, source, index)?;
            }
            "\"" => {
                self.state.word_space = n(0)?;
                self.state.char_space = n(1)?;
                self.next_line();
                self.show(arg(2)?.as_str().map_err(|e| e.to_string())?, source, index)?;
            }
            "Do" => self.xobject(resources, arg(0)?.as_name().map_err(|e| e.to_string())?, depth)?,
            "BDC" | "BMC" => {
                if self.marks.len() >= 64 {
                    return Err("content: marked-content stack limit exceeded".into());
                }
                let properties = if op.operator == "BDC" {
                    let value = arg(1)?;
                    Some(if let Ok(name) = value.as_name() {
                        pdf_io::resource(self.doc, resources, b"Properties", name)?
                    } else {
                        value
                    })
                } else {
                    None
                };
                let properties =
                    properties.map(|o| pdf_io::resolve(self.doc, o)).transpose()?.and_then(|o| o.as_dict().ok());
                let mcid = properties.and_then(|p| p.get(b"MCID").ok()).and_then(|o| o.as_i64().ok());
                let actual_text = properties
                    .and_then(|p| p.get(b"ActualText").ok())
                    .map(|o| font_cmap::pdf_string(o.as_str().map_err(|e| e.to_string())?))
                    .transpose()?;
                self.marks.push(Mark { mcid, actual_text, start: self.page.glyphs.len() });
            }
            "EMC" => self.end_mark()?,
            "gs" => self.extended_state(resources, arg(0)?.as_name().map_err(|e| e.to_string())?)?,
            _ => self.graphics(op, source)?,
        }
        Ok(())
    }

    fn next_line(&mut self) {
        self.line_matrix = self.line_matrix.translate(0.0, -self.state.leading);
        self.text_matrix = self.line_matrix;
    }

    fn end_mark(&mut self) -> Result<(), String> {
        if self.marks.len() <= self.marks_floor {
            return Err("content: marked-content stack underflow".into());
        }
        let mark = self.marks.pop().ok_or("content: marked-content stack underflow")?;
        if let Some(text) = mark.actual_text {
            let glyphs = &mut self.page.glyphs[mark.start..];
            if let Some((first, rest)) = glyphs.split_first_mut() {
                first.replacement = Some(text);
                for glyph in rest {
                    first.rect = first.rect.union(glyph.rect);
                    glyph.suppressed = true;
                }
            } else if !text.is_empty() {
                return Err("text: ActualText without supported text geometry".into());
            }
        }
        Ok(())
    }
}
