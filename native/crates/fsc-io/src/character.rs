use std::collections::BTreeMap;
use std::sync::Arc;

use fsc_core::character::Donor;
use fsc_core::Character;
use serde_json::{json, Value};

pub fn character_json(c: &Character) -> Value {
    let layers: Value = serde_json::from_str(&c.layers).unwrap_or(Value::Null);
    let blend: Vec<Value> = c.blend.iter().map(|d| json!({"name": d.name, "sliders": d.sliders, "weights": d.weights})).collect();
    let face: Value = serde_json::from_str(&c.face).unwrap_or(Value::Null);
    let eyes: Value = serde_json::from_str(&c.eyes).unwrap_or(Value::Null);
    let parts: Value = serde_json::from_str(&c.parts).unwrap_or(Value::Null);
    json!({"base": c.base, "sliders": c.sliders, "pins": c.pins, "fat": c.fat, "layers": layers, "blend": blend, "blend_self": c.blend_self, "face": face, "eyes": eyes, "parts": parts})
}

fn weights(v: &Value) -> [f32; 4] {
    let mut w = [1.0; 4];
    if let Some(a) = v.as_array().filter(|a| a.len() == 4) {
        for (o, x) in w.iter_mut().zip(a) {
            *o = x.as_f64().filter(|f| f.is_finite() && *f >= 0.0).unwrap_or(0.0) as f32;
        }
    }
    w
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
    let layers = if v["layers"].is_object() { v["layers"].to_string() } else { String::new() };
    let blend = v["blend"]
        .as_array()
        .map(|a| a.iter().take(8).map(|d| Donor { name: d["name"].as_str().unwrap_or("Donor").chars().take(120).collect(), sliders: numbers(&d["sliders"]), weights: weights(&d["weights"]) }).collect())
        .unwrap_or_default();
    let face = if v["face"].is_object() { v["face"].to_string() } else { String::new() };
    let eyes = if v["eyes"].is_object() { v["eyes"].to_string() } else { String::new() };
    let parts = if v["parts"].is_object() { v["parts"].to_string() } else { String::new() };
    Ok(Character { base: base.to_string(), sliders: numbers(&v["sliders"]), pins: numbers(&v["pins"]), fat, layers, blend, blend_self: weights(&v["blend_self"]), face, eyes, parts, body: Arc::new(body) })
}
