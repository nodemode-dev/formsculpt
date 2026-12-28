use std::io::{Cursor, Read, Write};

use fsc_core::paint_layers::{ChannelBlend, CHANNEL_NAMES};
use fsc_core::{Blend, Layer, LayerPaint, Layers, Level, Mesh, Multires, Object, Paint, PaintLayer, PaintLayers, Scene, SelectionSet, Stencil, COVER, PAINT_LEN};
use serde_json::{json, Value};

use crate::bin::{f32s, read_f32s, read_u32s, read_vec3s, u32s, vec3s};

const FORMAT: &str = "formsculpt-project";
pub(crate) const ENTRY_MAX: u64 = 4 << 30;

struct Writer {
    zip: zip::ZipWriter<Cursor<Vec<u8>>>,
}

impl Writer {
    fn put(&mut self, name: &str, data: &[u8]) -> Result<String, String> {
        let opts = zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated).large_file(data.len() > 0xFFFF_0000);
        self.zip.start_file(name, opts).map_err(|e| e.to_string())?;
        self.zip.write_all(data).map_err(|e| e.to_string())?;
        Ok(name.to_string())
    }
}

pub fn save(scene: &Scene) -> Result<Vec<u8>, String> {
    let mut w = Writer { zip: zip::ZipWriter::new(Cursor::new(Vec::new())) };
    let mut objects = Vec::new();
    for o in &scene.objects {
        let dir = format!("objects/{}", o.id);
        let mut entry = json!({
            "id": o.id,
            "name": o.name,
            "visible": o.visible,
            "folder": o.folder,
            "material": {"subsurface": o.material.subsurface, "subsurface_color": o.material.subsurface_color, "subsurface_radius": o.material.subsurface_radius, "transmission": o.material.transmission, "ior": o.material.ior, "blend": o.material.blend.name(), "opacity": o.material.opacity, "smooth_shading": o.material.smooth_name()},
            "positions": w.put(&format!("{dir}/positions.f32"), &vec3s(&o.mesh.positions))?,
            "indices": w.put(&format!("{dir}/indices.u32"), &u32s(&o.mesh.indices))?,
            "mask": w.put(&format!("{dir}/mask.f32"), &f32s(&o.mask))?,
        });
        // The hierarchy is an optional key, so projects without parents read as before in older versions.
        if let Some(p) = o.parent {
            entry["parent"] = json!(p);
        }
        if o.mesh.quads {
            entry["quads"] = json!(true);
        }
        // Only a link that still holds is kept: a copy changed directly has already left its original.
        if let Some(i) = o.instance.as_ref().filter(|i| i.own_revision == o.revision) {
            entry["instance"] = json!({"source": i.source, "matrix": i.matrix});
        }
        if o.material.linear {
            entry["material"]["linear"] = json!(true);
        }
        if o.material.strands > 0 {
            entry["material"]["strands"] = json!(o.material.strands);
        }
        if o.mesh.has_paint() {
            entry["paint"] = json!(w.put(&format!("{dir}/paint.f32"), &o.mesh.paint_bytes())?);
        }
        if !o.mesh.uvs.is_empty() {
            let flat: Vec<f32> = o.mesh.uvs.iter().flatten().copied().collect();
            entry["uvs"] = json!(w.put(&format!("{dir}/uvs.f32"), &f32s(&flat))?);
        }
        if o.mesh.has_groups() {
            entry["groups"] = json!(w.put(&format!("{dir}/groups.u32"), &o.mesh.groups_bytes())?);
        }
        if o.mesh.has_hidden() {
            entry["hidden"] = json!(w.put(&format!("{dir}/hidden.u8"), &o.mesh.hidden_bytes())?);
        }
        if o.mesh.has_creases() {
            let flat: Vec<u32> = o.mesh.creases.iter().flat_map(|&(a, b)| [a, b]).collect();
            entry["creases"] = json!(w.put(&format!("{dir}/creases.u32"), &u32s(&flat))?);
        }
        if let Some(m) = &o.maps {
            entry["maps"] = json!({
                "size": m.size,
                "source": m.source,
                "color": w.put(&format!("{dir}/maps/color.png"), &m.color_png)?,
                "roughness_metal": w.put(&format!("{dir}/maps/roughness_metal.png"), &m.mr_png)?,
                "normal": w.put(&format!("{dir}/maps/normal.png"), &m.normal_png)?,
                "displacement": w.put(&format!("{dir}/maps/displacement.exr"), &m.displacement_exr)?,
            });
            if !m.emissive_png.is_empty() {
                entry["maps"]["emissive"] = json!(w.put(&format!("{dir}/maps/emissive.png"), &m.emissive_png)?);
            }
        }
        if !o.tile_maps.is_empty() {
            let mut tiles = Vec::new();
            for (tile, m) in &o.tile_maps {
                let mut t = json!({
                    "tile": tile,
                    "size": m.size,
                    "source": m.source,
                    "color": w.put(&format!("{dir}/maps/{tile}/color.png"), &m.color_png)?,
                    "roughness_metal": w.put(&format!("{dir}/maps/{tile}/roughness_metal.png"), &m.mr_png)?,
                    "normal": w.put(&format!("{dir}/maps/{tile}/normal.png"), &m.normal_png)?,
                    "displacement": w.put(&format!("{dir}/maps/{tile}/displacement.exr"), &m.displacement_exr)?,
                });
                if !m.emissive_png.is_empty() {
                    t["emissive"] = json!(w.put(&format!("{dir}/maps/{tile}/emissive.png"), &m.emissive_png)?);
                }
                tiles.push(t);
            }
            entry["tile_maps"] = json!(tiles);
        }
        if let Some(t) = o.live_texture() {
            entry["texture"] = json!({"size": t.size, "data": w.put(&format!("{dir}/texture.u16"), &t.to_bytes())?});
        }
        if let Some(m) = &o.multires {
            let mut levels = Vec::new();
            for (k, l) in m.levels.iter().enumerate() {
                let ld = format!("{dir}/level{k}");
                let mut le = json!({"vertices": l.vertices, "triangles": l.triangles});
                if k != m.current {
                    le["positions"] = json!(w.put(&format!("{ld}/positions.f32"), &vec3s(&l.mesh.positions))?);
                    le["indices"] = json!(w.put(&format!("{ld}/indices.u32"), &u32s(&l.mesh.indices))?);
                    if l.mesh.has_paint() {
                        le["paint"] = json!(w.put(&format!("{ld}/paint.f32"), &l.mesh.paint_bytes())?);
                    }
                    if l.mesh.quads {
                        le["quads"] = json!(true);
                    }
                    if !l.mesh.uvs.is_empty() {
                        let flat: Vec<f32> = l.mesh.uvs.iter().flatten().copied().collect();
                        le["uvs"] = json!(w.put(&format!("{ld}/uvs.f32"), &f32s(&flat))?);
                    }
                    if l.mesh.has_groups() {
                        le["groups"] = json!(w.put(&format!("{ld}/groups.u32"), &l.mesh.groups_bytes())?);
                    }
                    if l.mesh.has_hidden() {
                        le["hidden"] = json!(w.put(&format!("{ld}/hidden.u8"), &l.mesh.hidden_bytes())?);
                    }
                    if l.mesh.has_creases() {
                        let flat: Vec<u32> = l.mesh.creases.iter().flat_map(|&(a, b)| [a, b]).collect();
                        le["creases"] = json!(w.put(&format!("{ld}/creases.u32"), &u32s(&flat))?);
                    }
                }
                if !l.evens.is_empty() {
                    le["evens"] = json!(w.put(&format!("{ld}/evens.u32"), &u32s(&l.evens))?);
                }
                if !l.stencil.is_empty() {
                    le["stencil"] = json!({
                        "offsets": w.put(&format!("{ld}/stencil_offsets.u32"), &u32s(&l.stencil.offsets))?,
                        "sources": w.put(&format!("{ld}/stencil_sources.u32"), &u32s(&l.stencil.sources))?,
                        "weights": w.put(&format!("{ld}/stencil_weights.f32"), &f32s(&l.stencil.weights))?,
                    });
                }
                if !l.detail.is_empty() {
                    le["detail"] = json!(w.put(&format!("{ld}/detail.f32"), &vec3s(&l.detail))?);
                }
                levels.push(le);
            }
            entry["multires"] = json!({"current": m.current, "levels": levels});
        }
        if !o.layers.list.is_empty() {
            let mut list = Vec::new();
            for (k, l) in o.layers.list.iter().enumerate() {
                let mut le = json!({"name": l.name, "strength": l.strength, "delta": w.put(&format!("{dir}/layer{k}.f32"), &vec3s(&l.delta))?});
                if let Some(p) = &l.paint {
                    let flat: Vec<f32> = p.iter().flatten().copied().collect();
                    le["paint"] = json!(w.put(&format!("{dir}/layer{k}_paint.f32"), &f32s(&flat))?);
                }
                if let Some(m) = &l.mask {
                    le["mask"] = json!(w.put(&format!("{dir}/layer{k}_mask.f32"), &f32s(m))?);
                }
                if (l.shape_factor, l.paint_factor, l.mask_factor) != (1.0, 1.0, 1.0) {
                    le["factors"] = json!([l.shape_factor, l.paint_factor, l.mask_factor]);
                }
                list.push(le);
            }
            entry["layers"] = json!({"active": o.layers.active, "list": list});
        }
        if o.paint_layers.valid(o.mesh.vertex_count()) {
            // Paint layers: the base as five floats per vertex, each layer as six (colour, roughness, metalness,
            // coverage); `paint` above already holds the composite, so older readers still see the right colours.
            let base: Vec<f32> = o.paint_layers.base.iter().flatten().copied().collect();
            let mut list = Vec::new();
            for (k, l) in o.paint_layers.list.iter().enumerate() {
                let data: Vec<f32> = l.data.iter().flatten().copied().collect();
                let mut item = json!({"name": l.name, "blend": l.blend.name(), "opacity": l.opacity, "visible": l.visible, "data": w.put(&format!("{dir}/paintlayer{k}.f32"), &f32s(&data))?});
                if l.channel_blend.iter().any(Option::is_some) {
                    let named: serde_json::Map<String, serde_json::Value> = l.channel_blend.iter().zip(CHANNEL_NAMES).filter_map(|(b, n)| b.map(|b| (n.to_string(), json!(b.name())))).collect();
                    item["channel_blend"] = serde_json::Value::Object(named);
                }
                list.push(item);
            }
            entry["paint_layers"] = json!({"active": o.paint_layers.active, "base": w.put(&format!("{dir}/paintbase.f32"), &f32s(&base))?, "list": list});
        }
        if !o.selection_sets.is_empty() {
            let mut sets = Vec::new();
            for (k, set) in o.selection_sets.iter().enumerate() {
                let sd = format!("{dir}/sets/{k}");
                let mut se = json!({"name": set.name, "vertices": set.vertices, "faces": set.faces});
                if let Some(g) = &set.groups {
                    se["groups"] = json!(w.put(&format!("{sd}/groups.u32"), &u32s(g))?);
                }
                if let Some(m) = &set.mask {
                    se["mask"] = json!(w.put(&format!("{sd}/mask.f32"), &f32s(m))?);
                }
                if let Some(p) = &set.paint {
                    let flat: Vec<f32> = p.iter().flatten().copied().collect();
                    se["paint"] = json!(w.put(&format!("{sd}/paint.f32"), &f32s(&flat))?);
                }
                if let Some(st) = &set.strengths {
                    se["strengths"] = json!(st);
                }
                if let Some(u) = &set.uvs {
                    let flat: Vec<f32> = u.iter().flatten().copied().collect();
                    se["uvs"] = json!(w.put(&format!("{sd}/uvs.f32"), &f32s(&flat))?);
                }
                sets.push(se);
            }
            entry["selection_sets"] = json!(sets);
        }
        if let Some(rig) = &o.rig {
            let rd = format!("{dir}/rig");
            let skeleton = serde_json::to_vec_pretty(&crate::rig::skeleton_json(rig)).map_err(|e| e.to_string())?;
            entry["rig"] = json!({
                "skeleton": w.put(&format!("{rd}/skeleton.json"), &skeleton)?,
                "skin_offsets": w.put(&format!("{rd}/skin_offsets.u32"), &u32s(&rig.skin.offsets))?,
                "skin_joints": w.put(&format!("{rd}/skin_joints.u16"), &crate::rig::u16s(&rig.skin.joints))?,
                "skin_weights": w.put(&format!("{rd}/skin_weights.f32"), &f32s(&rig.skin.weights))?,
                "rest": w.put(&format!("{rd}/rest.f32"), &vec3s(&rig.rest))?,
            });
            if !rig.corrective.is_empty() {
                entry["rig"]["corrective"] = json!(w.put(&format!("{rd}/corrective.f32"), &vec3s(&rig.corrective))?);
            }
        }
        if let Some(c) = &o.character {
            let state = serde_json::to_vec_pretty(&crate::character::character_json(c)).map_err(|e| e.to_string())?;
            entry["character"] = json!({
                "state": w.put(&format!("{dir}/character.json"), &state)?,
                "body": w.put(&format!("{dir}/character/body.f32"), &vec3s(&c.body))?,
            });
        }
        objects.push(entry);
    }
    let mut manifest = json!({"format": FORMAT, "version": 1, "engine": fsc_core::engine_version(), "active": scene.active, "objects": objects});
    // Saved camera views ride in the manifest as an optional key, so projects without them (and older readers) are unchanged.
    if !scene.views.is_empty() {
        manifest["views"] = json!(scene
            .views
            .iter()
            .map(|v| json!({"name": v.name, "target": v.target, "distance": v.distance, "yaw": v.yaw, "pitch": v.pitch, "ortho": v.ortho}))
            .collect::<Vec<_>>());
    }
    if let Some(mm) = scene.mm_per_unit {
        manifest["mm_per_unit"] = json!(mm);
    }
    if !scene.groups.is_empty() {
        manifest["groups"] = json!(scene.groups.iter().map(|g| json!({"id": g.id, "name": g.name, "parent": g.parent})).collect::<Vec<_>>());
    }
    w.put("manifest.json", &serde_json::to_vec_pretty(&manifest).map_err(|e| e.to_string())?)?;
    Ok(w.zip.finish().map_err(|e| e.to_string())?.into_inner())
}

struct Reader {
    zip: zip::ZipArchive<Cursor<Vec<u8>>>,
    len: usize,
}

impl Reader {
    fn raw(&mut self, v: &Value) -> Result<Vec<u8>, String> {
        let name = v.as_str().ok_or("the manifest names a missing buffer")?;
        let f = self.zip.by_name(name).map_err(|_| format!("the project is missing {name}"))?;
        let size = f.size();
        if size > ENTRY_MAX {
            return Err(format!("{name} is too large to read"));
        }
        let mut out = Vec::with_capacity((size as usize).min(self.len.saturating_mul(1032)));
        f.take(size).read_to_end(&mut out).map_err(|e| e.to_string())?;
        Ok(out)
    }
    fn vec3(&mut self, v: &Value) -> Result<Vec<[f32; 3]>, String> {
        read_vec3s(&self.raw(v)?)
    }
    fn u32(&mut self, v: &Value) -> Result<Vec<u32>, String> {
        read_u32s(&self.raw(v)?)
    }
    fn f32(&mut self, v: &Value) -> Result<Vec<f32>, String> {
        read_f32s(&self.raw(v)?)
    }
    fn paint(&mut self, v: &Value, n: usize) -> Result<Vec<Paint>, String> {
        if !v.is_string() {
            return Ok(Vec::new());
        }
        paint_floats(&self.f32(v)?, n).ok_or_else(|| "a paint buffer does not match its mesh".into())
    }
}

/// Paint from a flat buffer of `n` vertices: seven floats each, or five from projects before 0.26.0 (opaque, no glow).
fn paint_floats(flat: &[f32], n: usize) -> Option<Vec<Paint>> {
    if flat.len() == n * PAINT_LEN {
        Some(flat.as_chunks::<PAINT_LEN>().0.to_vec())
    } else if flat.len() == n * 5 {
        Some(flat.as_chunks::<5>().0.iter().map(|c| fsc_core::paint_from5(c)).collect())
    } else {
        None
    }
}

/// A paint layer's data: the paint floats and a coverage per vertex, in either layout `paint_floats` reads.
fn layer_floats(flat: &[f32], n: usize) -> Option<Vec<LayerPaint>> {
    let stride = if flat.len() == n * (PAINT_LEN + 1) { PAINT_LEN } else if flat.len() == n * 6 { 5 } else { return None };
    Some(
        flat.chunks_exact(stride + 1)
            .map(|c| {
                let mut out = [0.0; PAINT_LEN + 1];
                out[..PAINT_LEN].copy_from_slice(&if stride == PAINT_LEN { std::array::from_fn(|k| c[k]) } else { fsc_core::paint_from5(c) });
                out[COVER] = c[stride];
                out
            })
            .collect(),
    )
}

/// Whether a level stack read from a file can be stepped through: each level's recorded vertex count is its mesh's
/// (`live` for the current one), and above the lowest every stencil row, source and kept-vertex index is in range.
fn levels_fit(levels: &[Level], current: usize, live: usize) -> bool {
    let count = |k: usize| if k == current { live } else { levels[k].mesh.vertex_count() };
    (0..levels.len()).all(|k| {
        let (l, n) = (&levels[k], count(k));
        if l.vertices != n || k == 0 {
            return l.vertices == n;
        }
        let (below, s) = (count(k - 1), &l.stencil);
        below <= n
            && s.offsets.len() == n + 1
            && s.weights.len() == s.sources.len()
            && s.offsets.windows(2).all(|w| w[0] <= w[1])
            && s.offsets[n] as usize <= s.sources.len()
            && s.sources.iter().all(|&v| (v as usize) < below)
            && (l.evens.is_empty() || l.evens.len() == below)
            && l.evens.iter().all(|&v| (v as usize) < n)
    })
}

fn checked(positions: Vec<[f32; 3]>, indices: Vec<u32>) -> Result<Mesh, String> {
    if !indices.len().is_multiple_of(3) || indices.iter().any(|&i| i as usize >= positions.len()) {
        return Err("a mesh in the project has broken indices".into());
    }
    Ok(Mesh::new(positions, indices))
}

pub fn open(bytes: Vec<u8>) -> Result<Scene, String> {
    let len = bytes.len();
    let zip = zip::ZipArchive::new(Cursor::new(bytes)).map_err(|e| format!("not a formsculpt project (not a zip): {e}"))?;
    let mut r = Reader { zip, len };
    let manifest: Value = serde_json::from_slice(&r.raw(&json!("manifest.json"))?).map_err(|e| format!("the manifest is broken: {e}"))?;
    if manifest["format"] != FORMAT {
        return Err("not a formsculpt project (wrong manifest format)".into());
    }
    if manifest["version"].as_u64() != Some(1) {
        return Err("this project was saved by a newer formsculpt".into());
    }
    let mut scene = Scene::default();
    for e in manifest["objects"].as_array().cloned().unwrap_or_default() {
        let id = e["id"].as_u64().ok_or("an object has no id")? as u32;
        let mut mesh = checked(r.vec3(&e["positions"])?, r.u32(&e["indices"])?)?;
        mesh.paint = r.paint(&e["paint"], mesh.vertex_count())?;
        if e["uvs"].is_string() {
            let flat = r.f32(&e["uvs"])?;
            if flat.len() != mesh.indices.len() * 2 {
                return Err("a UV buffer does not match its mesh".into());
            }
            mesh.uvs = flat.as_chunks::<2>().0.to_vec();
        }
        if e["groups"].is_string() {
            let groups = r.u32(&e["groups"])?;
            if groups.len() != mesh.triangle_count() {
                return Err("a face group buffer does not match its mesh".into());
            }
            mesh.groups = groups;
        }
        if e["hidden"].is_string() {
            let hidden = r.raw(&e["hidden"])?;
            if hidden.len() != mesh.triangle_count() {
                return Err("a hidden-face buffer does not match its mesh".into());
            }
            mesh.hidden = hidden.into_iter().map(|b| b != 0).collect();
        }
        if e["creases"].is_string() {
            let flat = r.u32(&e["creases"])?;
            let n = mesh.vertex_count() as u32;
            if flat.len() % 2 != 0 || flat.iter().any(|&v| v >= n) {
                return Err("a crease buffer does not match its mesh".into());
            }
            mesh.creases = flat.as_chunks::<2>().0.iter().map(|c| (c[0].min(c[1]), c[0].max(c[1]))).collect();
        }
        mesh.quads = e["quads"].as_bool().unwrap_or(false) && mesh.indices.len().is_multiple_of(6);
        let maps = match e.get("maps").filter(|m| m.is_object()) {
            Some(m) => Some(fsc_core::Maps {
                size: m["size"].as_u64().unwrap_or(0) as usize,
                source: m["source"].as_str().unwrap_or("").to_string(),
                color_png: r.raw(&m["color"])?,
                mr_png: r.raw(&m["roughness_metal"])?,
                normal_png: r.raw(&m["normal"])?,
                displacement_exr: r.raw(&m["displacement"])?,
                emissive_png: if m["emissive"].is_string() { r.raw(&m["emissive"])? } else { Vec::new() },
                translucent: false,
            }),
            None => None,
        };
        let mut o = Object::new(id, e["name"].as_str().unwrap_or("Object").to_string(), mesh);
        o.visible = e["visible"].as_bool().unwrap_or(true);
        o.folder = e["folder"].as_str().unwrap_or("").chars().take(80).collect();
        o.parent = e["parent"].as_u64().map(|p| p as u32);
        // Projects from before 0.24.0 have no material; they open opaque.
        let m = &e["material"];
        let f = |k: &str, d: f32, lo: f32, hi: f32| m[k].as_f64().map(|v| (v as f32).clamp(lo, hi)).unwrap_or(d);
        let base = fsc_core::Material::default();
        let color: Vec<f32> = m["subsurface_color"].as_array().map(|a| a.iter().filter_map(|x| x.as_f64()).map(|x| (x as f32).clamp(0.0, 1.0)).collect()).unwrap_or_default();
        o.material = fsc_core::Material {
            subsurface: f("subsurface", base.subsurface, 0.0, 1.0),
            subsurface_color: if color.len() == 3 { [color[0], color[1], color[2]] } else { base.subsurface_color },
            subsurface_radius: f("subsurface_radius", base.subsurface_radius, 1e-4, 1000.0),
            transmission: f("transmission", base.transmission, 0.0, 1.0),
            ior: f("ior", base.ior, 1.0, 2.5),
            // Projects from before 0.80.0 have no blend or opacity; they open opaque.
            blend: m["blend"].as_str().and_then(fsc_core::MaterialBlend::parse).unwrap_or_default(),
            opacity: f("opacity", base.opacity, 0.0, 1.0),
            // Projects from before 1.4.0 have no smooth shading; they follow the view (auto).
            smooth: m["smooth_shading"].as_str().and_then(fsc_core::Material::parse_smooth).unwrap_or(None),
            // Projects from before 1.57.0 carry neither: their colours show as they did.
            linear: m["linear"].as_bool().unwrap_or(false),
            strands: m["strands"].as_u64().unwrap_or(0).min(256) as u16,
        };
        o.maps = maps;
        for t in e.get("tile_maps").and_then(|t| t.as_array()).into_iter().flatten() {
            let Some(tile) = t["tile"].as_u64() else { continue };
            o.tile_maps.push((
                tile as u32,
                fsc_core::Maps {
                    size: t["size"].as_u64().unwrap_or(0) as usize,
                    source: t["source"].as_str().unwrap_or("").to_string(),
                    color_png: r.raw(&t["color"])?,
                    mr_png: r.raw(&t["roughness_metal"])?,
                    normal_png: r.raw(&t["normal"])?,
                    displacement_exr: r.raw(&t["displacement"])?,
                    emissive_png: if t["emissive"].is_string() { r.raw(&t["emissive"])? } else { Vec::new() },
                    translucent: false,
                },
            ));
        }
        if let Some(t) = e.get("texture").filter(|t| t.is_object()) {
            let mut tex = fsc_core::Texture::from_bytes(t["size"].as_u64().unwrap_or(0) as usize, &r.raw(&t["data"])?)?;
            if o.has_uvs() {
                tex.mark_interior(&o.mesh);
                o.texture = Some(tex);
            }
        }
        let mask = r.f32(&e["mask"])?;
        if mask.len() == o.mesh.vertex_count() {
            o.mask = mask;
        }
        if let Some(m) = e.get("multires").filter(|m| m.is_object()) {
            let current = m["current"].as_u64().ok_or("levels have no current level")? as usize;
            let mut levels = Vec::new();
            for (k, le) in m["levels"].as_array().cloned().unwrap_or_default().iter().enumerate() {
                let mut level = Level { vertices: le["vertices"].as_u64().unwrap_or(0) as usize, triangles: le["triangles"].as_u64().unwrap_or(0) as usize, ..Level::default() };
                if k != current {
                    level.mesh = checked(r.vec3(&le["positions"])?, r.u32(&le["indices"])?)?;
                    level.mesh.paint = r.paint(&le["paint"], level.mesh.vertex_count())?;
                    level.mesh.quads = le["quads"].as_bool().unwrap_or(false) && level.mesh.indices.len().is_multiple_of(6);
                    // A level's extras that do not fit its mesh are left out; they never stop the project opening.
                    let (vertices, triangles) = (level.mesh.vertex_count() as u32, level.mesh.triangle_count());
                    if le["uvs"].is_string() {
                        let flat = r.f32(&le["uvs"])?;
                        if flat.len() == level.mesh.indices.len() * 2 {
                            level.mesh.uvs = flat.as_chunks::<2>().0.to_vec();
                        }
                    }
                    if le["groups"].is_string() {
                        level.mesh.groups = Some(r.u32(&le["groups"])?).filter(|g| g.len() == triangles).unwrap_or_default();
                    }
                    if le["hidden"].is_string() {
                        let hidden = r.raw(&le["hidden"])?;
                        if hidden.len() == triangles {
                            level.mesh.hidden = hidden.into_iter().map(|b| b != 0).collect();
                        }
                    }
                    if le["creases"].is_string() {
                        let flat = r.u32(&le["creases"])?;
                        if flat.len() % 2 == 0 && flat.iter().all(|&v| v < vertices) {
                            level.mesh.creases = flat.as_chunks::<2>().0.iter().map(|c| (c[0].min(c[1]), c[0].max(c[1]))).collect();
                        }
                    }
                }
                if le["evens"].is_string() {
                    level.evens = r.u32(&le["evens"])?;
                }
                if le["stencil"].is_object() {
                    level.stencil = Stencil { offsets: r.u32(&le["stencil"]["offsets"])?, sources: r.u32(&le["stencil"]["sources"])?, weights: r.f32(&le["stencil"]["weights"])? };
                }
                if le["detail"].is_string() {
                    level.detail = r.vec3(&le["detail"])?;
                }
                levels.push(level);
            }
            if current >= levels.len() || !levels_fit(&levels, current, o.mesh.vertex_count()) {
                return Err("the level stack does not match its object".into());
            }
            o.multires = Some(Multires { levels, current });
        }
        if let Some(l) = e.get("layers").filter(|l| l.is_object()) {
            let mut list = Vec::new();
            for le in l["list"].as_array().cloned().unwrap_or_default() {
                let delta = r.vec3(&le["delta"])?;
                if delta.len() != o.mesh.vertex_count() {
                    return Err("a layer does not match its object".into());
                }
                let vc = o.mesh.vertex_count();
                let paint = if le["paint"].is_string() { Some(paint_floats(&r.f32(&le["paint"])?, vc).ok_or("a layer's paint does not match its object")?) } else { None };
                let mask = if le["mask"].is_string() { Some(r.f32(&le["mask"])?).filter(|m| m.len() == vc) } else { None };
                if le["mask"].is_string() && mask.is_none() {
                    return Err("a layer's mask does not match its object".into());
                }
                let f = |k: usize| le["factors"].get(k).and_then(Value::as_f64).unwrap_or(1.0) as f32;
                list.push(Layer { name: le["name"].as_str().unwrap_or("Layer").to_string(), strength: le["strength"].as_f64().unwrap_or(1.0) as f32, delta, paint, mask, shape_factor: f(0), paint_factor: f(1), mask_factor: f(2) });
            }
            let active = l["active"].as_u64().map(|a| a as usize).filter(|&a| a < list.len());
            o.layers = Layers { list, active };
        }
        if let Some(pl) = e.get("paint_layers").filter(|l| l.is_object()) {
            let vc = o.mesh.vertex_count();
            let base = paint_floats(&r.f32(&pl["base"])?, vc).ok_or("the paint base does not match its object")?;
            let mut list = Vec::new();
            for le in pl["list"].as_array().cloned().unwrap_or_default() {
                let data = layer_floats(&r.f32(&le["data"])?, vc).ok_or("a paint layer does not match its object")?;
                list.push(PaintLayer {
                    name: le["name"].as_str().unwrap_or("Paint").chars().take(64).collect(),
                    blend: le["blend"].as_str().and_then(Blend::parse).unwrap_or(Blend::Normal),
                    channel_blend: {
                        let mut cb = ChannelBlend::default();
                        for (c, name) in CHANNEL_NAMES.iter().enumerate() {
                            cb[c] = le["channel_blend"][*name].as_str().and_then(Blend::parse);
                        }
                        cb
                    },
                    opacity: le["opacity"].as_f64().unwrap_or(1.0).clamp(0.0, 1.0) as f32,
                    visible: le["visible"].as_bool().unwrap_or(true),
                    data,
                });
            }
            if !list.is_empty() {
                let active = pl["active"].as_u64().map(|a| a as usize).filter(|&a| a < list.len());
                o.paint_layers = PaintLayers { list, active, base };
                o.composite_paint(None);
            }
        }
        for se in e["selection_sets"].as_array().cloned().unwrap_or_default() {
            let broken = "a selection set does not match its recorded counts";
            let (vertices, faces) = (se["vertices"].as_u64().unwrap_or(0) as usize, se["faces"].as_u64().unwrap_or(0) as usize);
            let mut set = SelectionSet { name: se["name"].as_str().unwrap_or("Set").chars().take(64).collect(), vertices, faces, ..SelectionSet::default() };
            if se["groups"].is_string() {
                set.groups = Some(r.u32(&se["groups"])?).filter(|g| g.len() == faces);
                set.groups.as_ref().ok_or(broken)?;
            }
            if se["mask"].is_string() {
                set.mask = Some(r.f32(&se["mask"])?).filter(|m| m.len() == vertices);
                set.mask.as_ref().ok_or(broken)?;
            }
            if se["paint"].is_string() {
                set.paint = Some(r.paint(&se["paint"], vertices)?);
            }
            if let Some(st) = se["strengths"].as_array() {
                set.strengths = Some(st.iter().map(|x| x.as_f64().unwrap_or(1.0) as f32).collect());
            }
            if se["uvs"].is_string() {
                let flat = r.f32(&se["uvs"])?;
                if flat.len() != faces * 6 {
                    return Err(broken.into());
                }
                set.uvs = Some(flat.as_chunks::<2>().0.to_vec());
            }
            o.selection_sets.push(set);
        }
        if let Some(rg) = e.get("rig").filter(|r| r.is_object()) {
            let skeleton: Value = serde_json::from_slice(&r.raw(&rg["skeleton"])?).map_err(|e| format!("a rig's skeleton is broken: {e}"))?;
            let skin = fsc_core::Skin { offsets: r.u32(&rg["skin_offsets"])?, joints: crate::rig::read_u16s(&r.raw(&rg["skin_joints"])?)?, weights: r.f32(&rg["skin_weights"])? };
            let rest = r.vec3(&rg["rest"])?;
            let mut rig = crate::rig::assemble(&skeleton, skin, rest)?;
            // A rest saved at another level than the one shown (or before the vertex count changed) is the mesh as
            // it opens, at rest; weights on another count than the lowest level's open stale, as they were saved.
            if rig.rest.len() != o.mesh.vertex_count() {
                rig.rest = std::sync::Arc::new(o.mesh.positions.clone());
                rig.pose = rig.joints.iter().map(|j| j.rest).collect();
            } else if rg["corrective"].is_string() {
                rig.corrective = std::sync::Arc::new(r.vec3(&rg["corrective"])?);
            }
            o.rig = Some(Box::new(rig));
        }
        // A character opens as it was saved; one whose body no longer fits the mesh opens as a plain mesh.
        if let Some(ch) = e.get("character").filter(|c| c.is_object()) {
            let state: Value = serde_json::from_slice(&r.raw(&ch["state"])?).map_err(|e| format!("a character is broken: {e}"))?;
            let body = r.vec3(&ch["body"])?;
            if body.len() == o.base_vertex_count() {
                o.character = Some(Box::new(crate::character::character_from(&state, body)?));
            }
        }
        let at = scene.objects.len();
        scene.insert(at, o);
    }
    // Links are read once every object is in, since a copy may come before its original.
    for e in manifest["objects"].as_array().into_iter().flatten() {
        let link = &e["instance"];
        let (Some(id), Some(source)) = (e["id"].as_u64(), link["source"].as_u64()) else { continue };
        let (id, source) = (id as u32, source as u32);
        let matrix: Vec<f32> = link["matrix"].as_array().into_iter().flatten().filter_map(|x| x.as_f64().map(|x| x as f32)).filter(|x| x.is_finite()).collect();
        let Ok(matrix) = <[f32; 16]>::try_from(matrix) else { continue };
        let Some(source_revision) = scene.get(source).filter(|_| source != id).map(|s| s.revision) else { continue };
        if let Some(o) = scene.get_mut(id) {
            o.instance = Some(fsc_core::Instance { source, matrix, source_revision, own_revision: o.revision });
        }
    }
    scene.active = manifest["active"].as_u64().map(|a| a as u32).filter(|a| scene.get(*a).is_some());
    scene.mm_per_unit = manifest["mm_per_unit"].as_f64().filter(|m| m.is_finite() && *m > 0.0).map(|m| m as f32);
    // Groups: each read whole or skipped. An id already used by an object is skipped, so ids stay unique.
    for g in manifest["groups"].as_array().cloned().unwrap_or_default() {
        if let Some(id) = g["id"].as_u64().map(|i| i as u32).filter(|i| *i > 0 && !scene.exists(*i)) {
            scene.reserve(id);
            scene.groups.push(fsc_core::Group { id, name: g["name"].as_str().unwrap_or("Group").chars().take(120).collect(), parent: g["parent"].as_u64().map(|p| p as u32) });
        }
    }
    // A hand-edited file could hang a node under itself; such parents are dropped.
    for id in scene.objects.iter().map(|o| o.id).chain(scene.groups.iter().map(|g| g.id)).collect::<Vec<_>>() {
        if let Some(p) = scene.parent_of(id) {
            if scene.is_ancestor(id, p) {
                let _ = scene.set_parent(id, None);
            }
        }
    }
    // Saved views: each one read whole or skipped, so a damaged entry never stops the project opening.
    for v in manifest["views"].as_array().cloned().unwrap_or_default() {
        let num = |k: &str| v[k].as_f64().filter(|x| x.is_finite()).map(|x| x as f32);
        let target = v["target"].as_array().filter(|a| a.len() == 3).and_then(|a| {
            let t: Vec<f32> = a.iter().filter_map(|x| x.as_f64().map(|x| x as f32)).collect();
            (t.len() == 3).then(|| [t[0], t[1], t[2]])
        });
        if let (Some(name), Some(target), Some(distance), Some(yaw), Some(pitch)) = (v["name"].as_str(), target, num("distance"), num("yaw"), num("pitch")) {
            if distance > 0.0 && !name.is_empty() {
                scene.views.push(fsc_core::SavedView { name: name.to_string(), target, distance, yaw, pitch, ortho: v["ortho"].as_bool().unwrap_or(false) });
            }
        }
    }
    Ok(scene)
}
