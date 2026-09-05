use crate::{model::PageEvidence, pdf_io};
use lopdf::{Document, Object, ObjectId};
use std::collections::{HashMap, HashSet};

/// Use tags only when they unambiguously cover all visible text on this page.
pub fn roles(doc: &Document, page_id: ObjectId, page: &PageEvidence) -> Result<HashMap<i64, (usize, String)>, String> {
    let catalog = doc.catalog().map_err(|e| e.to_string())?;
    let Ok(root) = catalog.get(b"StructTreeRoot") else {
        return Ok(HashMap::new());
    };
    let mut found = Vec::new();
    let mut seen = HashSet::new();
    walk(doc, root, None, "", page_id, &mut found, &mut seen, 0)?;
    let mut map = HashMap::new();
    for (index, (mcid, role)) in found.into_iter().enumerate() {
        if map.insert(mcid, (index, role)).is_some() {
            return Err("Duplicate MCID in the structure tree; geometric order is used.".into());
        }
    }
    if page
        .glyphs
        .iter()
        .filter(|g| !g.output_text().trim().is_empty())
        .any(|g| g.source.object != page_id || g.mcid.is_none_or(|id| !map.contains_key(&id)))
    {
        return Err("The structure tree does not cover all text unambiguously; geometric order is used.".into());
    }
    Ok(map)
}

#[allow(clippy::too_many_arguments)]
fn walk(
    doc: &Document,
    value: &Object,
    parent_page: Option<ObjectId>,
    role: &str,
    target: ObjectId,
    out: &mut Vec<(i64, String)>,
    seen: &mut HashSet<ObjectId>,
    depth: usize,
) -> Result<(), String> {
    if depth > 64 || seen.len() > 100_000 {
        return Err("Structure tree traversal limit exceeded.".into());
    }
    if let Object::Reference(id) = value
        && !seen.insert(*id)
    {
        return Err("Repeated structure object; geometric order is used.".into());
    }
    match pdf_io::resolve(doc, value)? {
        Object::Array(values) => {
            for value in values {
                walk(doc, value, parent_page, role, target, out, seen, depth + 1)?;
            }
        }
        Object::Integer(mcid) if parent_page == Some(target) => out.push((*mcid, role.into())),
        Object::Dictionary(dict) => {
            let page = dict.get(b"Pg").ok().and_then(|o| o.as_reference().ok()).or(parent_page);
            let role = dict
                .get(b"S")
                .ok()
                .and_then(|o| o.as_name().ok())
                .and_then(|s| std::str::from_utf8(s).ok())
                .unwrap_or(role);
            if let Ok(mcid) = dict.get(b"MCID") {
                if page == Some(target) {
                    if dict.has(b"Stm") {
                        return Err("Tagged Form content requires stream-scoped MCIDs; geometric order is used.".into());
                    }
                    out.push((mcid.as_i64().map_err(|e| e.to_string())?, role.into()));
                }
            } else if let Ok(kids) = dict.get(b"K") {
                walk(doc, kids, page, role, target, out, seen, depth + 1)?;
            }
        }
        _ => {}
    }
    Ok(())
}
