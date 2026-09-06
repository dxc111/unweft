use crate::{
    lines::Line,
    model::{PageEvidence, StructureTag},
    pdf_io,
};
use lopdf::{Document, Object, ObjectId};
use std::collections::{HashMap, HashSet};

/// Keep verified identities even when other content on the page is untagged.
pub fn roles(doc: &Document, page_id: ObjectId, _page: &PageEvidence) -> Result<HashMap<i64, StructureTag>, String> {
    let catalog = doc.catalog().map_err(|e| e.to_string())?;
    let Ok(root) = catalog.get(b"StructTreeRoot") else {
        return Ok(HashMap::new());
    };
    let mut reader = Reader { doc, target: page_id, tags: HashMap::new(), seen: HashSet::new(), order: 0 };
    reader.walk(root, None, None, "root", 0)?;
    Ok(reader.tags)
}

struct Reader<'a> {
    doc: &'a Document,
    target: ObjectId,
    tags: HashMap<i64, StructureTag>,
    seen: HashSet<ObjectId>,
    order: usize,
}

impl Reader<'_> {
    fn record(&mut self, mcid: i64, scope: Option<&StructureTag>) -> Result<(), String> {
        let mut tag = scope.cloned().unwrap_or_else(|| StructureTag {
            order: 0,
            element: format!("mcid:{}:{}:{mcid}", self.target.0, self.target.1),
            role: "Span".into(),
            page_object: self.target,
        });
        tag.order = self.order;
        self.order += 1;
        if self.tags.insert(mcid, tag).is_some() {
            return Err("Duplicate MCID in the structure tree; geometric order is used.".into());
        }
        Ok(())
    }

    fn walk(
        &mut self,
        value: &Object,
        parent_page: Option<ObjectId>,
        scope: Option<&StructureTag>,
        path: &str,
        depth: usize,
    ) -> Result<(), String> {
        if depth > 64 || self.seen.len() > 100_000 {
            return Err("Structure tree traversal limit exceeded.".into());
        }
        let reference = value.as_reference().ok();
        if reference.is_some_and(|id| !self.seen.insert(id)) {
            return Err("Repeated structure object; geometric order is used.".into());
        }
        match pdf_io::resolve(self.doc, value)? {
            Object::Array(values) => {
                for (i, value) in values.iter().enumerate() {
                    self.walk(value, parent_page, scope, &format!("{path}/{i}"), depth + 1)?;
                }
            }
            Object::Integer(mcid) if parent_page == Some(self.target) => self.record(*mcid, scope)?,
            Object::Dictionary(dict) => {
                let page = dict.get(b"Pg").ok().and_then(|o| o.as_reference().ok()).or(parent_page);
                let role = dict.get(b"S").ok().and_then(|o| o.as_name().ok()).and_then(|s| std::str::from_utf8(s).ok());
                // Inline Span/Link nodes inherit their paragraph's identity.
                let local = role.filter(|r| block_role(r)).map(|role| StructureTag {
                    order: 0,
                    element: reference.map_or_else(|| path.into(), |(id, g)| format!("{id}:{g}")),
                    role: role.into(),
                    page_object: self.target,
                });
                let scope = local.as_ref().or(scope);
                if let Ok(mcid) = dict.get(b"MCID") {
                    if page == Some(self.target) && !dict.has(b"Stm") {
                        self.record(mcid.as_i64().map_err(|e| e.to_string())?, scope)?;
                    }
                } else if let Ok(kids) = dict.get(b"K") {
                    self.walk(kids, page, scope, &format!("{path}/K"), depth + 1)?;
                }
            }
            _ => {}
        }
        Ok(())
    }
}

fn block_role(role: &str) -> bool {
    matches!(
        role,
        "P" | "H"
            | "H1"
            | "H2"
            | "H3"
            | "H4"
            | "H5"
            | "H6"
            | "LBody"
            | "LI"
            | "Caption"
            | "TD"
            | "TH"
            | "Note"
            | "Title"
    )
}

pub fn line_tag<'a>(page: &'a PageEvidence, line: &Line) -> Option<&'a StructureTag> {
    let mut tag: Option<&StructureTag> = None;
    for glyph in line
        .spans
        .iter()
        .flat_map(|s| &s.glyphs)
        .map(|&i| &page.glyphs[i])
        .filter(|g| !g.output_text().trim().is_empty())
    {
        let next = page.structure.get(&glyph.mcid?)?;
        // Stream-local MCIDs must not alias page-local ones.
        if glyph.source.object != next.page_object {
            return None;
        }
        if tag.is_some_and(|tag| tag.element != next.element) {
            return None;
        }
        tag = Some(tag.map_or(next, |tag| if tag.order < next.order { tag } else { next }));
    }
    tag
}
