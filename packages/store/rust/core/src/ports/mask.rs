//! The masker a store must be given before it can write: every string of every payload passes through it.
use serde_json::Value;

pub trait Masker {
    /// `text` with every declared secret replaced.
    fn mask(&self, text: &str) -> String;
}

impl<F: Fn(&str) -> String> Masker for F {
    fn mask(&self, text: &str) -> String {
        self(text)
    }
}

/// A copy of `value` with its string values and object keys masked. Two keys that mask to the same text both stay:
/// the later one takes a `#2`, `#3` ... suffix, so no value is lost.
pub fn mask_value(value: &Value, masker: &dyn Masker) -> Value {
    match value {
        Value::String(s) => Value::String(masker.mask(s)),
        Value::Array(items) => Value::Array(items.iter().map(|v| mask_value(v, masker)).collect()),
        Value::Object(map) => {
            let mut out = serde_json::Map::new();
            for (key, v) in map {
                let mut masked = masker.mask(key);
                let mut n = 2;
                while out.contains_key(&masked) {
                    masked = format!("{}#{n}", masker.mask(key));
                    n += 1;
                }
                out.insert(masked, mask_value(v, masker));
            }
            Value::Object(out)
        }
        other => other.clone(),
    }
}
