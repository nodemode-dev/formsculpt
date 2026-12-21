use std::collections::BTreeMap;
use std::sync::Arc;

use fsc_core::Character;
use serde_json::{json, Value};

pub fn character_json(c: &Character) -> Value {
    json!({"base": c.base, "sliders": c.sliders})
}

pub fn character_from(v: &Value, body: Vec<[f32; 3]>) -> Result<Character, String> {
    let base = v["base"].as_str().filter(|b| fsc_core::character::BASES.iter().any(|(n, _)| n == b)).ok_or("a character names no base this version knows")?;
    let mut sliders = BTreeMap::new();
    if let Some(map) = v["sliders"].as_object() {
        for (k, x) in map {
            if let Some(f) = x.as_f64().filter(|f| f.is_finite()) {
                sliders.insert(k.chars().take(64).collect(), f as f32);
            }
        }
    }
    Ok(Character { base: base.to_string(), sliders, body: Arc::new(body) })
}
