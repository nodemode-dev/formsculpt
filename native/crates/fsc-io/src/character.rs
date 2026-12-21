use std::collections::BTreeMap;
use std::sync::Arc;

use fsc_core::Character;
use serde_json::{json, Value};

pub fn character_json(c: &Character) -> Value {
    json!({"base": c.base, "sliders": c.sliders, "pins": c.pins, "fat": c.fat})
}

fn numbers(v: &Value) -> BTreeMap<String, f32> {
    let mut out = BTreeMap::new();
    if let Some(map) = v.as_object() {
        for (k, x) in map {
            if let Some(f) = x.as_f64().filter(|f| f.is_finite()) {
                out.insert(k.chars().take(64).collect(), f as f32);
            }
        }
    }
    out
}

pub fn character_from(v: &Value, body: Vec<[f32; 3]>) -> Result<Character, String> {
    let base = v["base"].as_str().filter(|b| fsc_core::character::BASES.iter().any(|(n, _)| n == b)).ok_or("a character names no base this version knows")?;
    let fat = v["fat"].as_f64().filter(|f| f.is_finite()).unwrap_or(0.0) as f32;
    Ok(Character { base: base.to_string(), sliders: numbers(&v["sliders"]), pins: numbers(&v["pins"]), fat, body: Arc::new(body) })
}
