//! A rigged, textured, animated glTF character read whole: what the plain importer leaves out (pictures, shape targets
//! and clips) beside its meshes and rig. Made for the form3d-ellie pack.

use std::collections::HashMap;

use fsc_core::{Mesh, Rig, Xform};
use serde_json::Value;

use crate::gltf::{accessor_with_sparse, buffer_bytes, skin_rig, split_glb};

/// One primitive's surface: the corners it covers in its mesh, its flat colour (linear) with roughness and metalness,
/// and its base colour picture as PNG bytes.
#[derive(Debug, Clone)]
pub struct Surface {
    pub triangles: std::ops::Range<usize>,
    pub color: [f32; 4],
    pub roughness: f32,
    pub metallic: f32,
    pub image: Option<usize>,
    pub blend: bool,
}

/// One mesh of the character, its vertices split at texture seams joined again; a target holds only what it moves.
#[derive(Debug, Clone)]
pub struct ActorPart {
    pub name: String,
    pub mesh: Mesh,
    pub rig: Rig,
    pub targets: Vec<Vec<(u32, [f32; 3])>>,
    pub surfaces: Vec<Surface>,
}

/// What a clip sets on one joint, by its place in the rig: where it is, how it is turned and its scale.
pub type JointMove = (usize, Option<[f32; 3]>, Option<[f32; 4]>, Option<[f32; 3]>);

/// A vertex as the file has it: its position's bits, and its joints with their weights' bits.
type Corner = ([u32; 3], Vec<(u16, u32)>);

/// The pose a clip holds: the joints it moves, by their place in the rig, and the shape amounts it sets, by part.
#[derive(Debug, Clone, Default)]
pub struct ActorPose {
    pub name: String,
    pub joints: Vec<JointMove>,
    pub weights: HashMap<String, Vec<f32>>,
}

#[derive(Debug, Clone)]
pub struct Actor {
    pub parts: Vec<ActorPart>,
    pub poses: Vec<ActorPose>,
    /// The pictures the surfaces name, still encoded.
    pub images: HashMap<usize, Vec<u8>>,
}

fn number(v: &Value, or: f64) -> f32 {
    v.as_f64().unwrap_or(or) as f32
}

/// Reads a GLB whose meshes hang on one skin. A clip gives its last frame, since each holds one pose.
pub fn read_actor(bytes: &[u8]) -> Result<Actor, String> {
    let (doc, bin) = split_glb(bytes)?;
    let buffers = buffer_bytes(&doc, bin, &|uri: &str| Err(format!("the character refers to an outside file ({uri})")))?;
    let read = |i: &Value| -> Result<Vec<f64>, String> { accessor_with_sparse(&doc, &buffers, i.as_u64().ok_or("an accessor is missing")? as usize) };
    let empty = Vec::new();
    let nodes = doc["nodes"].as_array().unwrap_or(&empty);
    let mut parts: Vec<ActorPart> = Vec::new();
    let mut named: HashMap<usize, usize> = HashMap::new();
    let mut images = HashMap::new();
    for (n, node) in nodes.iter().enumerate() {
        let (Some(mi), Some(skin)) = (node["mesh"].as_u64(), node["skin"].as_u64()) else { continue };
        let source = &doc["meshes"][mi as usize];
        let mut positions: Vec<[f32; 3]> = Vec::new();
        let mut lists: Vec<Vec<(u16, f32)>> = Vec::new();
        let (mut indices, mut uvs) = (Vec::<u32>::new(), Vec::<[f32; 2]>::new());
        let mut targets: Vec<Vec<(u32, [f32; 3])>> = Vec::new();
        let mut surfaces = Vec::new();
        let mut welded: HashMap<Corner, u32> = HashMap::new();
        for prim in source["primitives"].as_array().unwrap_or(&empty) {
            let at = &prim["attributes"];
            let p = read(&at["POSITION"])?;
            let uv = if at["TEXCOORD_0"].is_null() { vec![0.0; p.len() / 3 * 2] } else { read(&at["TEXCOORD_0"])? };
            let (js, ws) = (read(&at["JOINTS_0"])?, read(&at["WEIGHTS_0"])?);
            let mut to = Vec::with_capacity(p.len() / 3);
            let mut fresh = Vec::with_capacity(p.len() / 3);
            for (v, q) in p.as_chunks::<3>().0.iter().enumerate() {
                let q = q.map(|x| x as f32);
                let list: Vec<(u16, f32)> = (0..4).filter_map(|k| Some((*js.get(v * 4 + k)? as u16, *ws.get(v * 4 + k)? as f32))).filter(|(_, w)| *w > 0.0).collect();
                let key = (q.map(f32::to_bits), list.iter().map(|(j, w)| (*j, w.to_bits())).collect::<Vec<_>>());
                let next = positions.len() as u32;
                let slot = *welded.entry(key).or_insert(next);
                fresh.push(slot == next);
                if slot == next {
                    positions.push(q);
                    lists.push(list);
                }
                to.push(slot);
            }
            let start = indices.len() / 3;
            let corners: Vec<u32> = if prim["indices"].is_null() { (0..to.len() as u32).collect() } else { read(&prim["indices"])?.into_iter().map(|i| i as u32).collect() };
            for t in corners.as_chunks::<3>().0 {
                let ids = t.map(|c| to.get(c as usize).copied().unwrap_or(0));
                if ids[0] == ids[1] || ids[1] == ids[2] || ids[2] == ids[0] {
                    continue;
                }
                indices.extend(ids);
                uvs.extend(t.map(|c| [uv.get(c as usize * 2).copied().unwrap_or(0.0) as f32, uv.get(c as usize * 2 + 1).copied().unwrap_or(0.0) as f32]));
            }
            for (k, target) in prim["targets"].as_array().unwrap_or(&empty).iter().enumerate() {
                if targets.len() <= k {
                    targets.push(Vec::new());
                }
                if target["POSITION"].is_null() {
                    continue;
                }
                for (v, d) in read(&target["POSITION"])?.as_chunks::<3>().0.iter().enumerate() {
                    if fresh[v] && d.iter().any(|x| x.abs() > 1e-7) {
                        targets[k].push((to[v], d.map(|x| x as f32)));
                    }
                }
            }
            let m = &doc["materials"][prim["material"].as_u64().unwrap_or(u64::MAX) as usize];
            let pbr = &m["pbrMetallicRoughness"];
            let image = pbr["baseColorTexture"]["index"].as_u64().and_then(|t| doc["textures"][t as usize]["source"].as_u64()).map(|i| i as usize);
            if let Some(i) = image {
                if let std::collections::hash_map::Entry::Vacant(slot) = images.entry(i) {
                    let view = &doc["bufferViews"][doc["images"][i]["bufferView"].as_u64().ok_or("a picture is outside the file")? as usize];
                    let (from, len) = (view["byteOffset"].as_u64().unwrap_or(0) as usize, view["byteLength"].as_u64().unwrap_or(0) as usize);
                    slot.insert(buffers.get(view["buffer"].as_u64().unwrap_or(0) as usize).and_then(|b| b.get(from..from.saturating_add(len))).ok_or("a picture reads past the file")?.to_vec());
                }
            }
            surfaces.push(Surface {
                triangles: start..indices.len() / 3,
                color: std::array::from_fn(|k| number(&pbr["baseColorFactor"][k], 1.0)),
                roughness: number(&pbr["roughnessFactor"], 1.0),
                metallic: if pbr["metallicRoughnessTexture"].is_null() { number(&pbr["metallicFactor"], 1.0) } else { 0.0 },
                image,
                blend: m["alphaMode"].as_str().is_some_and(|a| a != "OPAQUE"),
            });
        }
        let mut mesh = Mesh::new(positions.clone(), indices);
        mesh.uvs = uvs;
        named.insert(n, parts.len());
        parts.push(ActorPart { name: node["name"].as_str().or(source["name"].as_str()).unwrap_or("Part").to_string(), mesh, rig: skin_rig(&doc, &buffers, skin as usize, &lists, positions)?, targets, surfaces });
    }
    if parts.is_empty() {
        return Err("the file has no rigged meshes".into());
    }
    let joints: HashMap<usize, usize> = doc["skins"][0]["joints"].as_array().unwrap_or(&empty).iter().enumerate().filter_map(|(k, j)| Some((j.as_u64()? as usize, k))).collect();
    let mut poses = Vec::new();
    for clip in doc["animations"].as_array().unwrap_or(&empty) {
        let mut pose = ActorPose { name: clip["name"].as_str().unwrap_or_default().to_string(), ..Default::default() };
        let mut moved: HashMap<usize, usize> = HashMap::new();
        for channel in clip["channels"].as_array().unwrap_or(&empty) {
            let (Some(node), Some(sampler)) = (channel["target"]["node"].as_u64(), channel["sampler"].as_u64()) else { continue };
            let sampler = &clip["samplers"][sampler as usize];
            let values = read(&sampler["output"])?;
            let last = |n: usize| -> Vec<f32> { values[values.len().saturating_sub(n)..].iter().map(|x| *x as f32).collect() };
            let path = channel["target"]["path"].as_str().unwrap_or_default();
            if path == "weights" {
                if let Some(part) = named.get(&(node as usize)).map(|i| &parts[*i]) {
                    pose.weights.insert(part.name.clone(), last(part.targets.len()));
                }
                continue;
            }
            let Some(&j) = joints.get(&(node as usize)) else { continue };
            let row = *moved.entry(j).or_insert_with(|| {
                pose.joints.push((j, None, None, None));
                pose.joints.len() - 1
            });
            match path {
                "translation" => pose.joints[row].1 = last(3).try_into().ok(),
                "rotation" => pose.joints[row].2 = last(4).try_into().ok(),
                "scale" => pose.joints[row].3 = last(3).try_into().ok(),
                _ => {}
            }
        }
        poses.push(pose);
    }
    Ok(Actor { parts, poses, images })
}

impl ActorPose {
    /// The joint transforms this pose sets over `from`, which keeps every joint the clip does not move.
    pub fn over(&self, from: &[Xform]) -> Vec<Xform> {
        let mut out = from.to_vec();
        for (j, t, r, s) in &self.joints {
            let Some(x) = out.get_mut(*j) else { continue };
            *x = Xform { t: t.unwrap_or(x.t), r: r.unwrap_or(x.r), s: s.unwrap_or(x.s) };
        }
        out
    }
}
