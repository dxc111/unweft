use crate::model::Matrix;
use lopdf::{Dictionary, Document, Object, ObjectId, content::Content};
use std::collections::HashSet;

pub const MAX_STREAM: usize = 16 * 1024 * 1024;

pub fn resolve<'a>(doc: &'a Document, mut object: &'a Object) -> Result<&'a Object, String> {
    let mut visited = HashSet::new();
    while let Object::Reference(id) = object {
        if visited.len() >= 64 || !visited.insert(*id) {
            return Err("objects: cyclic or excessive indirect references".into());
        }
        object = doc.get_object(*id).map_err(|e| format!("objects: {e}"))?;
    }
    Ok(object)
}

pub fn inherited(doc: &Document, mut page: ObjectId, key: &[u8]) -> Result<Option<Object>, String> {
    let mut visited = HashSet::new();
    loop {
        if visited.len() >= 64 || !visited.insert(page) {
            return Err("pages: cyclic page parents".into());
        }
        let dict = doc.get_dictionary(page).map_err(|e| format!("pages: {e}"))?;
        if let Ok(object) = dict.get(key) {
            return Ok(Some(resolve(doc, object)?.clone()));
        }
        let Ok(parent) = dict.get(b"Parent") else {
            return Ok(None);
        };
        page = parent.as_reference().map_err(|e| format!("pages: {e}"))?;
    }
}

pub fn number(object: &Object) -> Result<f32, String> {
    let n = object.as_float().map_err(|e| format!("number: {e}"))?;
    if !n.is_finite() {
        return Err("number: non-finite PDF coordinate".into());
    }
    Ok(n)
}

pub fn numbers(object: &Object) -> Result<Vec<f32>, String> {
    object.as_array().map_err(|e| e.to_string())?.iter().map(number).collect()
}

pub fn matrix(object: &Object) -> Result<Matrix, String> {
    let values = numbers(object)?;
    Ok(Matrix(values.try_into().map_err(|_| "geometry: expected six matrix values")?))
}

pub fn resource<'a>(
    doc: &'a Document,
    resources: &'a Dictionary,
    kind: &[u8],
    name: &[u8],
) -> Result<&'a Object, String> {
    let kind = resolve(doc, resources.get(kind).map_err(|e| format!("resources: {e}"))?)?
        .as_dict()
        .map_err(|e| format!("resources: {e}"))?;
    kind.get(name).map_err(|e| format!("resources: {}: {e}", String::from_utf8_lossy(name)))
}

pub fn page_geometry(doc: &Document, page: ObjectId) -> Result<(Matrix, f32, f32), String> {
    let media = inherited(doc, page, b"MediaBox")?.ok_or("pages: missing MediaBox")?;
    let media = numbers(&media)?;
    if media.len() != 4 {
        return Err("pages: invalid MediaBox".into());
    }
    let mut bounds = media.clone();
    if let Some(crop) = inherited(doc, page, b"CropBox")? {
        let crop = numbers(&crop)?;
        if crop.len() != 4 {
            return Err("pages: invalid CropBox".into());
        }
        bounds = vec![media[0].max(crop[0]), media[1].max(crop[1]), media[2].min(crop[2]), media[3].min(crop[3])];
    }
    let (x, y, w, h) = (bounds[0], bounds[1], bounds[2] - bounds[0], bounds[3] - bounds[1]);
    if w <= 0.0 || h <= 0.0 || w > 100_000.0 || h > 100_000.0 {
        return Err("pages: invalid page dimensions".into());
    }
    let rotate = inherited(doc, page, b"Rotate")?
        .map(|o| o.as_i64().map_err(|e| e.to_string()))
        .transpose()?
        .unwrap_or(0)
        .rem_euclid(360);
    let (transform, width, height) = match rotate {
        0 => (Matrix([1.0, 0.0, 0.0, -1.0, -x, y + h]), w, h),
        90 => (Matrix([0.0, 1.0, 1.0, 0.0, -y, -x]), h, w),
        180 => (Matrix([-1.0, 0.0, 0.0, 1.0, x + w, -y]), w, h),
        270 => (Matrix([0.0, -1.0, -1.0, 0.0, y + h, x + w]), h, w),
        _ => return Err("pages: rotation must be a multiple of 90 degrees".into()),
    };
    let unit =
        doc.get_dictionary(page).ok().and_then(|d| d.get(b"UserUnit").ok()).map(number).transpose()?.unwrap_or(1.0);
    if unit <= 0.0 || unit > 75_000.0 {
        return Err("pages: invalid UserUnit".into());
    }
    Ok((Matrix([unit, 0.0, 0.0, unit, 0.0, 0.0]).concat(transform), width * unit, height * unit))
}

pub fn content(doc: &Document, object: &Object) -> Result<Vec<u8>, String> {
    fn append(doc: &Document, object: &Object, out: &mut Vec<u8>, depth: usize) -> Result<(), String> {
        if depth > 32 {
            return Err("content: excessive array nesting".into());
        }
        match resolve(doc, object)? {
            Object::Array(parts) => {
                for part in parts {
                    append(doc, part, out, depth + 1)?;
                }
            }
            Object::Stream(stream) => {
                let remaining = MAX_STREAM.saturating_sub(out.len());
                let data = stream.get_plain_content_with_limit(remaining).map_err(|e| format!("content: {e}"))?;
                if data.len() >= remaining {
                    return Err("content: page content exceeds 16 MiB".into());
                }
                out.extend(data);
                out.push(b'\n');
            }
            Object::Null => {}
            _ => return Err("content: expected stream or stream array".into()),
        }
        Ok(())
    }
    let mut out = Vec::new();
    append(doc, object, &mut out, 0)?;
    Ok(out)
}

pub fn operations(bytes: &[u8]) -> Result<Content, String> {
    let content = crate::content::decode(bytes)?;
    if content.operations.len() > 500_000 {
        return Err("content: operation limit exceeded".into());
    }
    Ok(content)
}
