use crate::{
    model::{Matrix, Rect},
    pdf_io,
};
use hayro::hayro_syntax::Pdf;
use lopdf::{Document, Object, ObjectId, dictionary};
use std::sync::Arc;

/// Build page-local viewports sharing the original resolved resources and streams.
/// This uses the existing PDF reader/writer; no drawing operations are reimplemented.
pub fn viewports(source: &Document, page_id: ObjectId, regions: &[Rect]) -> Result<Pdf, String> {
    let mut document = Document::with_version("1.7");
    document.max_id = source.max_id;
    let parent = document.new_object_id();
    let mut template = dictionary! {"Type"=>"Page", "Parent"=>parent};
    for key in [b"Resources".as_slice(), b"Contents", b"MediaBox", b"CropBox", b"Rotate", b"Group", b"UserUnit"] {
        let value = if key == b"Contents" {
            // Streams must remain indirect; inherited() resolves references and
            // would place an invalid nested stream directly inside the page dict.
            source.get_dictionary(page_id).map_err(|e| e.to_string())?.get(key).ok().cloned()
        } else {
            pdf_io::inherited(source, page_id, key)?
        };
        if let Some(value) = value {
            copy_references(source, &mut document, &value, 0)?;
            template.set(key, value);
        }
    }
    let (matrix, _, _) = pdf_io::page_geometry(source, page_id)?;
    let inverse = inverse(matrix)?;
    let mut kids = Vec::<Object>::new();
    for rect in regions {
        let raw = inverse.rect(rect.left, rect.top, rect.right, rect.bottom);
        let mut page = template.clone();
        page.set("CropBox", vec![raw.left.into(), raw.top.into(), raw.right.into(), raw.bottom.into()]);
        kids.push(document.add_object(page).into());
    }
    document.objects.insert(parent, dictionary! {"Type"=>"Pages", "Count"=>kids.len() as i64, "Kids"=>kids}.into());
    let catalog = document.add_object(dictionary! {"Type"=>"Catalog", "Pages"=>parent});
    document.trailer.set("Root", catalog);
    let mut bytes = Vec::new();
    document.save_to(&mut bytes).map_err(|e| format!("render-region: {e}"))?;
    Pdf::new(Arc::new(bytes)).map_err(|e| format!("render-region: {e:?}"))
}

fn copy_references(source: &Document, target: &mut Document, object: &Object, depth: usize) -> Result<(), String> {
    if depth > 64 || target.objects.len() > 100_000 {
        return Err("render-region: resource traversal budget exceeded".into());
    }
    match object {
        Object::Reference(id) if !target.objects.contains_key(id) => {
            let value = source.objects.get(id).ok_or("render-region: missing resource")?;
            target.objects.insert(*id, value.clone());
            copy_references(source, target, value, depth + 1)?;
        }
        Object::Array(items) => {
            for item in items {
                copy_references(source, target, item, depth + 1)?;
            }
        }
        Object::Dictionary(dict) => {
            for (_, value) in dict {
                copy_references(source, target, value, depth + 1)?;
            }
        }
        Object::Stream(stream) => {
            for (_, value) in &stream.dict {
                copy_references(source, target, value, depth + 1)?;
            }
        }
        _ => {}
    }
    Ok(())
}

fn inverse(matrix: Matrix) -> Result<Matrix, String> {
    let [a, b, c, d, e, f] = matrix.0;
    let det = a * d - b * c;
    if !det.is_finite() || det.abs() < f32::EPSILON {
        return Err("render-region: singular page transform".into());
    }
    Ok(Matrix([d / det, -b / det, -c / det, a / det, (c * f - d * e) / det, (b * e - a * f) / det]))
}
