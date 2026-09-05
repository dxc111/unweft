use hayro::hayro_syntax::{
    content::UntypedIter,
    object::{MaybeRef, Object as H},
};
use lopdf::{
    Dictionary, Object,
    content::{Content, Operation},
};

pub fn decode(bytes: &[u8]) -> Result<Content, String> {
    // A sentinel distinguishes exhausted input from the iterator's parse-error stop.
    let mut sentinel = "PDF2HTML_END".to_string();
    while bytes.windows(sentinel.len()).any(|w| w == sentinel.as_bytes()) {
        sentinel.push('_');
    }
    let mut input = bytes.to_vec();
    input.extend_from_slice(format!("\n{sentinel}\n").as_bytes());
    let mut iter = UntypedIter::new(&input);
    let mut operations = Vec::new();
    while let Some(instruction) = iter.next() {
        let operator = std::str::from_utf8(instruction.operator).map_err(|e| format!("content: {e}"))?;
        if operator == sentinel && instruction.operands().next().is_none() {
            return Ok(Content { operations });
        }
        if operations.len() >= 500_000 {
            return Err("content: operation budget exceeded".into());
        }
        let operands = instruction.operands().map(|o| convert(o.clone(), 0)).collect::<Result<Vec<_>, _>>()?;
        if operator == "BI" && !matches!(operands.first(), Some(Object::Dictionary(_))) {
            return Err("content: incomplete inline image".into());
        }
        operations.push(Operation::new(operator, operands));
    }
    Err("content: incomplete or malformed content stream".into())
}

fn convert(object: H<'_>, depth: usize) -> Result<Object, String> {
    if depth > 32 {
        return Err("content: operand nesting limit exceeded".into());
    }
    Ok(match object {
        H::Null(_) => Object::Null,
        H::Boolean(b) => Object::Boolean(b),
        H::Number(n) => {
            if n.as_f64().fract() == 0.0 {
                Object::Integer(n.as_i64())
            } else {
                Object::Real(n.as_f32())
            }
        }
        H::String(s) => Object::string_literal(s.as_bytes()),
        H::Name(n) => Object::Name(n.as_ref().to_vec()),
        H::Array(a) => Object::Array(a.iter::<H>().map(|o| convert(o, depth + 1)).collect::<Result<_, _>>()?),
        H::Dict(d) => {
            let mut dict = Dictionary::new();
            for (name, value) in d.entries() {
                let value = match value {
                    MaybeRef::NotRef(o) => convert(o, depth + 1)?,
                    _ => return Err("content: references are not allowed in direct operands".into()),
                };
                dict.set(name.as_ref(), value);
            }
            Object::Dictionary(dict)
        }
        H::Stream(s) => convert(H::Dict(s.dict().clone()), depth + 1)?,
    })
}
