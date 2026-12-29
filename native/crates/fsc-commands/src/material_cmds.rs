use fsc_core::scene::{to_display, to_linear};
use glam::Vec3;
use serde_json::{json, Value};

use crate::history::Edit;
use crate::scene_cmds::summary;
use crate::sculpt_cmds::target;
use crate::{CommandError, Session};

fn bad(msg: impl Into<String>) -> CommandError {
    CommandError::new("bad_arguments", msg)
}

pub(crate) fn schema() -> Value {
    json!({"type": "object", "properties": {
        "id": {"type": "integer", "minimum": 1, "description": "Object id; the active object when omitted."},
        "height": {"type": "string", "description": "A gray PNG file on the engine's machine, 8 or 16 bits: white is high. Goes into a new sculpt layer."},
        "color": {"type": "string", "description": "A colour PNG file on the engine's machine. With roughness and metalness it goes into a new paint layer."},
        "roughness": {"type": "string", "description": "A gray PNG file."},
        "metalness": {"type": "string", "description": "A gray PNG file."},
        "tile": {"type": "number", "exclusiveMinimum": 0, "maximum": 100000, "description": "How wide one picture is, in world units. When omitted it follows size_mm in a scene with a real size (set_real_size), else it is a third of the object's size."},
        "size_mm": {"type": "number", "exclusiveMinimum": 0, "maximum": 10000000, "description": "How wide the material is in reality, in millimetres."},
        "relief": {"type": "number", "minimum": -1, "maximum": 1, "default": 0.02, "description": "Height from black to white as a share of the tile's width; negative turns bumps into dents."},
        "name": {"type": "string", "minLength": 1, "maxLength": 80, "default": "Material", "description": "The name of the new layers."}
    }, "required": [], "additionalProperties": false})
}

/// A picture as floats, averaged down until one pixel is about as wide as the mesh is fine.
struct Tile<const N: usize> {
    w: usize,
    h: usize,
    px: Vec<[f32; N]>,
}

impl<const N: usize> Tile<N> {
    fn fit(mut self, wide: f32) -> Self {
        while self.w as f32 * 0.5 >= wide.max(8.0) && self.w.is_multiple_of(2) && self.h.is_multiple_of(2) {
            let (w, h) = (self.w / 2, self.h / 2);
            let mut px = Vec::with_capacity(w * h);
            for y in 0..h {
                for x in 0..w {
                    let at = |dx: usize, dy: usize| self.px[(2 * y + dy) * self.w + 2 * x + dx];
                    let (a, b, c, d) = (at(0, 0), at(1, 0), at(0, 1), at(1, 1));
                    px.push(std::array::from_fn(|k| (a[k] + b[k] + c[k] + d[k]) * 0.25));
                }
            }
            self = Tile { w, h, px };
        }
        self
    }

    fn at(&self, u: f32, v: f32) -> [f32; N] {
        let x = u.rem_euclid(1.0) * self.w as f32 - 0.5;
        let y = v.rem_euclid(1.0) * self.h as f32 - 0.5;
        let (fx, fy) = (x - x.floor(), y - y.floor());
        let wrap = |i: f32, n: usize| (i as i64).rem_euclid(n as i64) as usize;
        let (x0, x1) = (wrap(x.floor(), self.w), wrap(x.floor() + 1.0, self.w));
        let (y0, y1) = (wrap(y.floor(), self.h), wrap(y.floor() + 1.0, self.h));
        let (a, b, c, d) = (self.px[y0 * self.w + x0], self.px[y0 * self.w + x1], self.px[y1 * self.w + x0], self.px[y1 * self.w + x1]);
        std::array::from_fn(|k| (a[k] * (1.0 - fx) + b[k] * fx) * (1.0 - fy) + (c[k] * (1.0 - fx) + d[k] * fx) * fy)
    }

    /// The three axis planes blended by the normal, laid out as paint_project's triplanar mode lays them.
    fn around(&self, p: Vec3, n: Vec3) -> [f32; N] {
        let w = n.abs().powf(4.0);
        let w = w / (w.x + w.y + w.z).max(1e-6);
        let (a, b, c) = (self.at(p.z, -p.y), self.at(p.x, -p.z), self.at(p.x, -p.y));
        std::array::from_fn(|k| a[k] * w.x + b[k] * w.y + c[k] * w.z)
    }
}

fn read(args: &Value, key: &str) -> Result<Option<Vec<u8>>, CommandError> {
    match args.get(key).and_then(Value::as_str) {
        None => Ok(None),
        Some(path) => std::fs::read(path).map(Some).map_err(|e| CommandError::new("read_failed", format!("could not read {path}: {e}"))),
    }
}

fn gray(args: &Value, key: &str) -> Result<Option<Tile<1>>, CommandError> {
    let Some(bytes) = read(args, key)? else { return Ok(None) };
    let (w, h, px) = fsc_paint::png_gray_float(&bytes).map_err(|e| bad(format!("{key}: {e}")))?;
    Ok(Some(Tile { w, h, px: px.into_iter().map(|v| [v]).collect() }))
}

/// The mean edge length around a spread of triangles.
fn fineness(mesh: &fsc_core::Mesh) -> f32 {
    let count = mesh.triangle_count();
    let step = (count / 20_000).max(1);
    let (mut sum, mut n) = (0.0f64, 0u32);
    for t in (0..count).step_by(step) {
        let i = &mesh.indices[t * 3..t * 3 + 3];
        for (a, b) in [(i[0], i[1]), (i[1], i[2]), (i[2], i[0])] {
            sum += Vec3::from(mesh.positions[a as usize]).distance(Vec3::from(mesh.positions[b as usize])) as f64;
            n += 1;
        }
    }
    (sum / f64::from(n.max(1))) as f32
}

/// A material read from pictures, over the whole object: relief in a new sculpt layer, colour, roughness and metalness
/// in a new paint layer, held by the mask, as one undo step.
pub(crate) fn surface_material(s: &mut Session, args: &Value) -> Result<Value, CommandError> {
    let id = target(s, args)?;
    let (height, rough, metal) = (gray(args, "height")?, gray(args, "roughness")?, gray(args, "metalness")?);
    let color = match read(args, "color")? {
        None => None,
        Some(bytes) => {
            let (w, h, px) = fsc_paint::png_rgba_decode(&bytes).map_err(|e| bad(format!("color: {e}")))?;
            let light: Vec<f32> = (0..=255u8).map(|v| to_linear(f32::from(v) / 255.0)).collect();
            Some(Tile { w, h, px: px.iter().map(|p| [0, 1, 2].map(|k| light[p[k] as usize])).collect() })
        }
    };
    if height.is_none() && color.is_none() && rough.is_none() && metal.is_none() {
        return Err(bad("give at least one of height, color, roughness and metalness"));
    }
    let number = |key: &str| args.get(key).and_then(Value::as_f64).map(|v| v as f32);
    let mm = s.scene.mm_per_unit;
    let object = s.scene.get(id).expect("checked");
    let size = object.mesh.bounds().extent().length();
    let tile = number("tile").or_else(|| Some(number("size_mm")? / mm?)).unwrap_or(size / 3.0);
    let relief = number("relief").unwrap_or(0.02);
    if !(tile > 0.0 && tile.is_finite() && relief.is_finite()) {
        return Err(bad("tile must be above 0 and relief a number"));
    }
    let name = args.get("name").and_then(Value::as_str).map(str::trim).filter(|n| !n.is_empty()).unwrap_or("Material").to_string();
    let across = tile / fineness(&object.mesh).max(1e-9);
    let (height, rough, metal, color) = (height.map(|t| t.fit(across)), rough.map(|t| t.fit(across)), metal.map(|t| t.fit(across)), color.map(|t| t.fit(across)));
    let places: Vec<(Vec3, Vec3)> = object.mesh.positions.iter().zip(&object.mesh.normals).map(|(p, n)| (Vec3::from(*p) / tile, Vec3::from(*n))).collect();

    let object = s.scene.get_mut(id).expect("checked");
    let mut before = fsc_core::ChannelState::default();
    if color.is_some() || rough.is_some() || metal.is_some() {
        object.check_paint_layers();
        before.paint = Some((object.mesh.paint.clone(), object.paint_layers.clone()));
        object.mesh.ensure_paint();
        if object.paint_layers.is_empty() {
            object.paint_layers.base = object.mesh.paint.clone();
        }
        let at = object.paint_layers.active.map_or(object.paint_layers.list.len(), |a| a + 1);
        object.paint_layers.list.insert(at, fsc_core::PaintLayer {
            name: name.clone(), blend: fsc_core::Blend::Normal, channel_blend: Default::default(), opacity: 1.0, visible: true,
            data: vec![[0.0; fsc_core::PAINT_LEN + 1]; places.len()],
        });
        object.paint_layers.active = Some(at);
        let channels = [color.is_some(), rough.is_some(), metal.is_some(), false, false];
        for (v, &(p, n)) in places.iter().enumerate() {
            let hold = 1.0 - object.mask[v];
            if hold <= 1e-4 {
                continue;
            }
            let c = object.material.paint_color(color.as_ref().map_or([0.0; 3], |t| t.around(p, n).map(to_display)));
            let one = |t: &Option<Tile<1>>| t.as_ref().map_or(0.0, |t| t.around(p, n)[0]);
            object.paint_vertex(v as u32, fsc_core::paint_from5(&[c[0], c[1], c[2], one(&rough), one(&metal)]), channels, hold, false);
        }
        object.composite_paint(None);
        object.revision += 1;
    }
    if let Some(map) = &height {
        before.layers = Some((object.layers.clone(), object.mesh.positions.clone()));
        let middle = map.px.iter().map(|v| f64::from(v[0])).sum::<f64>() as f32 / map.px.len() as f32;
        let delta: Vec<[f32; 3]> = places.iter().enumerate().map(|(v, &(p, n))| (n * (map.around(p, n)[0] - middle) * relief * tile * (1.0 - object.mask[v])).to_array()).collect();
        let at = object.add_layer(name.clone());
        object.layers.list[at].delta = delta.clone();
        object.shift(&delta, 1.0);
    }
    let covered = object.texture.is_some();
    let after = summary(object);
    s.history.push(Edit::Channels { label: format!("Surface Material: {name}"), object: id, state: before });
    Ok(json!({"object": after, "name": name, "tile": tile, "vertices_across_tile": across.round(), "coarse": across < 96.0, "under_texture": covered}))
}
