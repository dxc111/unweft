use crate::{extract::Extractor, model::Rect, pdf_io};
use lopdf::{Dictionary, ObjectId, content::Operation};

impl Extractor<'_> {
    pub fn graphics(&mut self, op: &Operation, source: ObjectId) -> Result<(), String> {
        let n = |i| op.operands.get(i).ok_or("graphics: missing operand".into()).and_then(pdf_io::number);
        match op.operator.as_str() {
            "m" | "l" | "c" | "v" | "y" => {
                for pair in op.operands.chunks_exact(2) {
                    let point = self.state.ctm.point(pdf_io::number(&pair[0])?, pdf_io::number(&pair[1])?);
                    self.extend_path(Rect { left: point.x, top: point.y, right: point.x, bottom: point.y });
                }
            }
            "re" => {
                let (x, y, w, h) = (n(0)?, n(1)?, n(2)?, n(3)?);
                self.extend_path(self.state.ctm.rect(x, y, x + w, y + h));
            }
            "W" | "W*" => self.pending_clip = true,
            "S" | "s" | "f" | "F" | "f*" | "B" | "B*" | "b" | "b*" | "n" => {
                if let Some(rect) = self.path.take() {
                    if op.operator != "n" {
                        let padding = if matches!(op.operator.as_str(), "S" | "s" | "B" | "B*" | "b" | "b*") {
                            self.state.line_width.abs().max(0.2) / 2.0
                        } else {
                            0.0
                        };
                        self.visual(
                            Rect {
                                left: rect.left - padding,
                                top: rect.top - padding,
                                right: rect.right + padding,
                                bottom: rect.bottom + padding,
                            },
                            "path",
                            source,
                        );
                    }
                    if self.pending_clip {
                        self.state.clip = self.state.clip.intersection(rect).unwrap_or_default();
                    }
                }
                self.pending_clip = false;
            }
            "g" => {
                self.state.fill = [n(0)?, n(0)?, n(0)?, 1.0];
                self.state.fill_space = "DeviceGray".into();
            }
            "rg" => {
                self.state.fill = [n(0)?, n(1)?, n(2)?, 1.0];
                self.state.fill_space = "DeviceRGB".into();
            }
            "k" => {
                let k = n(3)?;
                self.state.fill =
                    [1.0 - (n(0)? + k).min(1.0), 1.0 - (n(1)? + k).min(1.0), 1.0 - (n(2)? + k).min(1.0), 1.0];
                self.state.fill_space = "DeviceCMYK".into();
            }
            "cs" => {
                self.state.fill_space = String::from_utf8_lossy(
                    op.operands.first().ok_or("color: missing space")?.as_name().map_err(|e| e.to_string())?,
                )
                .into_owned()
            }
            "sc" | "scn" => match self.state.fill_space.as_str() {
                "DeviceGray" => self.state.fill = [n(0)?, n(0)?, n(0)?, 1.0],
                "DeviceRGB" => self.state.fill = [n(0)?, n(1)?, n(2)?, 1.0],
                _ => self.warn(
                    "text",
                    "approximate-color",
                    "A non-RGB text color is approximated; figure rendering retains the original color space.",
                ),
            },
            "w" => self.state.line_width = n(0)?,
            "sh" => {
                self.visual(self.state.clip, "shading", source);
                self.warn("graphics", "shading-bounds", "Shading uses its clipping bounds for figure detection.");
            }
            "BI" => {
                self.check_image(
                    op.operands.first().ok_or("render: missing inline image")?.as_dict().map_err(|e| e.to_string())?,
                )?;
                self.visual(self.state.ctm.rect(0.0, 0.0, 1.0, 1.0), "image", source);
            }
            "h" | "G" | "RG" | "K" | "CS" | "SC" | "SCN" | "J" | "j" | "M" | "d" | "ri" | "i" | "MP" | "DP" | "BX"
            | "EX" | "d0" | "d1" => {}
            other => return Err(format!("content: unsupported operator {other}")),
        }
        Ok(())
    }

    fn extend_path(&mut self, rect: Rect) {
        self.path = Some(self.path.map_or(rect, |p| p.union(rect)));
    }

    pub fn extended_state(&mut self, resources: &Dictionary, name: &[u8]) -> Result<(), String> {
        let object = pdf_io::resource(self.doc, resources, b"ExtGState", name)?;
        let dict = pdf_io::resolve(self.doc, object)?.as_dict().map_err(|e| e.to_string())?;
        if let Ok(value) = dict.get(b"LW") {
            self.state.line_width = pdf_io::number(value)?;
        }
        if dict.has(b"Font") {
            return Err("text: ExtGState Font is not implemented".into());
        }
        if dict.has(b"SMask") || dict.has(b"BM") {
            self.warn("graphics", "compositing", "Soft masks and blend modes are rasterized in figure output.");
        }
        Ok(())
    }
}
