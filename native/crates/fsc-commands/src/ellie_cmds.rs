//! Ellie, the character of Blender Studio's Sprite Fright (CC-BY), read from the form3d-ellie pack: her body in its
//! bodysuit is the Character, and her head, hair, eyes and every garment are objects under it that can be hidden,
//! deleted, sculpted or replaced like any other. She has no sliders; her poses are her own clips, by amount and
//! mirrored, with her corrective shapes.

use std::collections::{BTreeMap, HashMap};
use std::sync::Arc;

use fsc_core::character::ELLIE;
use fsc_core::scene::to_linear;
use fsc_core::{Character, Material, Mesh, ObjectId, Rig, Texture, Xform, DEFAULT_PAINT};
use fsc_io::actor::{read_actor, Actor, ActorPart, ActorPose, Surface};
use glam::{Mat4, Quat, Vec3};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

use crate::character_cmds::{character_of, read_pack, units};
use crate::history::Edit;
use crate::parts_cmds::id_schema;
use crate::pose_cmds::{mark_of, Taken};
use crate::scene_cmds::summary;
use crate::sculpt_cmds::target;
use crate::{CommandError, Session};

fn bad(msg: impl Into<String>) -> CommandError {
    CommandError::new("bad_arguments", msg)
}

fn failed(msg: impl Into<String>) -> CommandError {
    CommandError::new("ellie_failed", msg)
}

const BODY: &str = "Ellie_body";
/// Parts whose picture is kept at its larger size; the others take the smaller, and a tiny picture goes on the vertices.
const LARGE: [&str; 2] = ["Ellie_head", BODY];
const LARGE_SIZE: usize = 1024;
const SIZE: usize = 512;
const TINY_BYTES: usize = 16 * 1024;
/// Her body's skin leaves the right of its picture free, where the bodysuit's plain colour goes.
const SUIT_FROM: f32 = 0.785;

pub struct Ellie {
    actor: Actor,
    index: Value,
}

/// How far a part is into its corrective shapes: its own amounts, and those of its mirror partner for a mirrored pose.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(default)]
struct Shapes {
    own: Vec<f32>,
    mirrored: Vec<f32>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(default)]
struct State {
    file: String,
    parts: BTreeMap<String, ObjectId>,
    shapes: BTreeMap<String, Shapes>,
}

/// The pose before her last library pose, the pose that left (`mark`), and which it was.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(default)]
struct Kept {
    /// Joints away from their rest: place in the rig, then move, turn and size.
    joints: Vec<(u16, [f32; 10])>,
    shapes: BTreeMap<String, Shapes>,
    mark: String,
    last: Option<Taken>,
}

fn state_of(c: &Character) -> State {
    serde_json::from_str(&c.data).unwrap_or_default()
}

/// Ellie's head object; none on another base.
pub(crate) fn head_of(c: &Character) -> Option<ObjectId> {
    state_of(c).parts.get("Ellie_head").copied().filter(|_| c.base == ELLIE)
}

fn kept(c: &Character) -> Kept {
    serde_json::from_str(&c.pose).unwrap_or_default()
}

fn load(s: &mut Session, file: &str) -> Result<Arc<Ellie>, CommandError> {
    if let Some(e) = s.bodies.ellie.get(file) {
        return Ok(e.clone());
    }
    let index: Value = serde_json::from_slice(&read_pack("ellie", "index.json")?).map_err(|e| failed(format!("index.json: {e}")))?;
    let path = entry(&index, file)["file"].as_str().ok_or_else(|| bad(format!("there is no version of her named {file}")))?.to_string();
    let actor = read_actor(&read_pack("ellie", &path)?).map_err(failed)?;
    let e = Arc::new(Ellie { actor, index });
    s.bodies.ellie.insert(file.to_string(), e.clone());
    Ok(e)
}

fn entry<'a>(index: &'a Value, file: &str) -> &'a Value {
    index["characters"].as_array().and_then(|a| a.iter().find(|c| c["id"] == file)).unwrap_or(&Value::Null)
}

fn scaled(rig: &Rig, k: f32) -> Rig {
    let joints: Vec<_> = rig.joints.iter().map(|j| fsc_core::RigJoint { rest: Xform { t: j.rest.t.map(|x| x * k), ..j.rest }, ..j.clone() }).collect();
    let mut out = Rig::new(joints, rig.rest.iter().map(|p| p.map(|x| x * k)).collect());
    let world = out.rest_world();
    out.joints.iter_mut().zip(world).for_each(|(j, w)| j.inverse_bind = w.inverse().to_cols_array());
    out.skin = rig.skin.clone();
    out
}

type Picture = (usize, usize, Vec<[u8; 4]>);

/// A picture's colour over the box of texels a smaller one's texel covers, averaged in linear light.
fn box_of(p: &Picture, size: usize, i: usize, j: usize) -> [f32; 4] {
    let (w, h, px) = p;
    let span = |i: usize, n: usize| (i * n / size, ((i + 1) * n / size).max(i * n / size + 1).min(n));
    let ((x0, x1), (y0, y1)) = (span(i, *w), span(j, *h));
    let mut sum = [0.0f32; 4];
    for y in y0..y1 {
        for q in &px[y * w + x0..y * w + x1] {
            for k in 0..3 {
                sum[k] += to_linear(q[k] as f32 / 255.0);
            }
            sum[3] += q[3] as f32 / 255.0;
        }
    }
    sum.map(|x| x / ((y1 - y0) * (x1 - x0)).max(1) as f32)
}

fn roughness(part: &str, f: &Surface) -> f32 {
    if part.contains("_eye.") {
        0.12
    } else if part.contains("teeth") || part.contains("tongue") {
        0.3
    } else if f.image.is_none() {
        f.roughness
    } else {
        0.6
    }
}

/// A part as a mesh in scene units with its colours (linear): on a texture, or on its vertices when its picture is
/// plain or tiny.
fn dressed(e: &Ellie, p: &ActorPart, k: f32) -> Result<(Mesh, Option<Texture>), CommandError> {
    let mut mesh = p.mesh.clone();
    mesh.positions.iter_mut().for_each(|q| *q = q.map(|x| x * k));
    let mut pictures: HashMap<usize, Picture> = HashMap::new();
    for i in p.surfaces.iter().filter_map(|f| f.image) {
        if let std::collections::hash_map::Entry::Vacant(slot) = pictures.entry(i) {
            slot.insert(fsc_paint::png_rgba_decode(&e.actor.images[&i]).map_err(failed)?);
        }
    }
    let plain = |f: &Surface, c: [f32; 4]| [c[0], c[1], c[2], roughness(&p.name, f), f.metallic, c[3], 0.0];
    let large = p.surfaces.iter().filter_map(|f| f.image).any(|i| e.actor.images[&i].len() > TINY_BYTES);
    if !large {
        let mut sums = vec![([0.0f32; 7], 0.0f32); mesh.vertex_count()];
        for f in &p.surfaces {
            for corner in 3 * f.triangles.start..3 * f.triangles.end {
                let c = match f.image.and_then(|i| pictures.get(&i)) {
                    Some((w, h, px)) => {
                        let at = |u: f32, n: usize| ((u.rem_euclid(1.0) * n as f32) as usize).min(n - 1);
                        let [u, v] = mesh.uvs[corner];
                        let q = px[at(v, *h) * w + at(u, *w)];
                        [to_linear(q[0] as f32 / 255.0), to_linear(q[1] as f32 / 255.0), to_linear(q[2] as f32 / 255.0), if f.blend { q[3] as f32 / 255.0 } else { 1.0 }]
                    }
                    None => f.color,
                };
                let slot = &mut sums[mesh.indices[corner] as usize];
                slot.0.iter_mut().zip(plain(f, c)).for_each(|(a, b)| *a += b);
                slot.1 += 1.0;
            }
        }
        mesh.paint = sums.into_iter().map(|(s, n)| if n > 0.0 { s.map(|x| x / n) } else { DEFAULT_PAINT }).collect();
        return Ok((mesh, None));
    }
    let size = if LARGE.contains(&p.name.as_str()) { LARGE_SIZE } else { SIZE };
    let mut t = Texture::blank(size);
    // Her surfaces share one picture a part; the bodysuit alone has only a colour.
    if let Some((f, q)) = p.surfaces.iter().find_map(|f| Some((f, pictures.get(&f.image?)?))) {
        for j in 0..size {
            for i in 0..size {
                let c = box_of(q, size, i, j);
                t.texels[j * size + i] = plain(f, [c[0], c[1], c[2], 1.0]);
            }
        }
    }
    for f in p.surfaces.iter().filter(|f| f.image.is_none()) {
        for q in &mut mesh.uvs[3 * f.triangles.start..3 * f.triangles.end] {
            *q = [SUIT_FROM + 0.02 + (0.98 - SUIT_FROM - 0.02) * q[0].clamp(0.0, 1.0), q[1]];
        }
        let from = (SUIT_FROM * size as f32) as usize;
        for j in 0..size {
            t.texels[j * size + from..(j + 1) * size].fill(plain(f, [f.color[0], f.color[1], f.color[2], 1.0]));
        }
    }
    t.mark_interior(&mesh);
    Ok((mesh, Some(t)))
}

fn title(part: &str) -> String {
    let words = part.trim_start_matches("Ellie_").replace('_', " ").replace(".L", " left").replace(".R", " right");
    words[..1].to_ascii_uppercase() + &words[1..]
}

/// Adds Ellie, dressed. One undo step.
pub(crate) fn add(s: &mut Session, args: &Value) -> Result<ObjectId, CommandError> {
    let file = args.get("hair").and_then(Value::as_str).map_or("ellie", |h| if h == "short" { "ellie_short_hair" } else { "ellie" });
    let e = load(s, file)?;
    let k = units(s);
    let first = s.history.pushed();
    let mut built = Vec::new();
    for p in &e.actor.parts {
        built.push((p.name.clone(), dressed(&e, p, k)?, scaled(&p.rig, k)));
    }
    let at = built.iter().position(|b| b.0 == BODY).ok_or_else(|| failed("the pack has no body for her"))?;
    let (_, (mesh, texture), rig) = built.remove(at);
    let body = Arc::new(mesh.positions.clone());
    let reply = crate::build_cmds::add(s, args, "Ellie", mesh, fsc_core::time::Instant::now());
    let id = reply["active"].as_u64().map(|i| i as ObjectId).ok_or_else(|| failed("she was not added"))?;
    let look = |name: &str| Material { linear: true, smooth: Some(true), subsurface: if name == BODY || name == "Ellie_head" { 0.35 } else { 0.0 }, subsurface_radius: 0.004 * k, ..Material::default() };
    let mut state = State { file: file.into(), ..Default::default() };
    let mut edits = Vec::new();
    for (name, (mesh, texture), rig) in built {
        let title = s.scene.unique_name(&title(&name));
        let pid = s.scene.add(title, mesh);
        let index = s.scene.index_of(pid).expect("just added");
        let _ = s.scene.set_parent(pid, Some(id));
        let o = s.scene.get_mut(pid).expect("just added");
        o.rig = Some(Box::new(rig));
        o.texture = texture;
        o.material = look(&name);
        state.parts.insert(name, pid);
        edits.push(Edit::Add { id: pid, index, parked: None });
    }
    let o = s.scene.get_mut(id).expect("just added");
    o.rig = Some(Box::new(rig));
    o.texture = texture;
    o.material = look(BODY);
    o.character = Some(Box::new(Character { base: ELLIE.into(), body, blend_self: [1.0; 4], data: serde_json::to_string(&state).unwrap_or_default(), ..Default::default() }));
    s.history.push(Edit::Many { label: String::new(), edits });
    crate::pose_cmds::join(s, first, "Add Ellie");
    s.scene.active = Some(id);
    Ok(id)
}

/// What get_character gives for her: the version, the garments with whether each is worn, and the credit.
pub(crate) fn info(s: &mut Session, c: &Character) -> Value {
    if c.base != ELLIE {
        return Value::Null;
    }
    let st = state_of(c);
    let Ok(e) = load(s, &st.file) else { return json!({"file": st.file, "garments": []}) };
    let garments: Vec<Value> = garments(&e)
        .into_iter()
        .map(|(id, name, parts)| {
            let there: Vec<bool> = parts.iter().filter_map(|p| s.scene.get(*st.parts.get(p)?).map(|o| o.visible)).collect();
            json!({"id": id, "name": name, "present": !there.is_empty(), "worn": there.iter().any(|v| *v)})
        })
        .collect();
    json!({"file": st.file, "garments": garments, "credit": e.index["credit"]["line"]})
}

fn garments(e: &Ellie) -> Vec<(String, String, Vec<String>)> {
    let text = |v: &Value| v.as_str().unwrap_or_default().to_string();
    e.index["garments"].as_array().map(|a| a.iter().map(|g| (text(&g["id"]), text(&g["name"]), g["parts"].as_array().map(|p| p.iter().map(text).collect()).unwrap_or_default())).collect()).unwrap_or_default()
}

pub(crate) fn garment_schema() -> Value {
    id_schema(json!({
        "garment": {"type": "string", "description": "A garment id from get_character: jacket, shorts, boots, handkerchief, fannypack, watch or earrings."},
        "worn": {"type": "boolean", "default": true, "description": "Show it, or hide it over her bodysuit."}
    }))
}

/// Shows or hides one of Ellie's garments (all its parts). Like set_visibility, not an undo step.
pub(crate) fn garment(s: &mut Session, args: &Value) -> Result<Value, CommandError> {
    let id = target(s, args)?;
    let c = character_of(s.scene.get(id).expect("checked"))?.clone();
    if c.base != ELLIE {
        return Err(CommandError::new("not_on_this_base", format!("Character {id} is not Ellie; hide its garments with set_visibility")));
    }
    let st = state_of(&c);
    let e = load(s, &st.file)?;
    let wanted = args.get("garment").and_then(Value::as_str).ok_or_else(|| bad("garment is required"))?;
    let worn = args.get("worn").and_then(Value::as_bool).unwrap_or(true);
    let (_, _, parts) = garments(&e).into_iter().find(|g| g.0 == wanted).ok_or_else(|| bad(format!("she has no garment {wanted}")))?;
    let ids: Vec<ObjectId> = parts.iter().filter_map(|p| st.parts.get(p).copied()).collect();
    for pid in &ids {
        if let Some(o) = s.scene.get_mut(*pid) {
            o.visible = worn;
        }
    }
    Ok(json!({"id": id, "garment": wanted, "worn": worn, "objects": ids}))
}

/// The category of a clip, from her index.
fn category<'a>(e: &'a Ellie, file: &str, clip: &str) -> &'a str {
    entry(&e.index, file)["clips"].as_array().and_then(|a| a.iter().find(|c| c["name"] == clip)).and_then(|c| c["category"].as_str()).unwrap_or_default()
}

const CATEGORIES: [&str; 6] = ["full", "hands", "face", "eyes", "mouth", "hair"];

fn slug(clip: &str) -> String {
    clip.trim_start_matches("Ellie ").to_ascii_lowercase().replace(' ', "_")
}

pub(crate) fn list_poses(s: &mut Session, id: ObjectId, wanted: Option<&str>) -> Result<Value, CommandError> {
    let c = character_of(s.scene.get(id).expect("checked"))?.clone();
    let file = state_of(&c).file;
    let e = load(s, &file)?;
    let nice = |clip: &str| {
        let words: Vec<&str> = clip.trim_start_matches("Ellie ").split(' ').collect();
        let last = words[1.min(words.len() - 1)..].join(" ");
        last[..1].to_ascii_uppercase() + &last[1..]
    };
    let poses: Vec<Value> = CATEGORIES
        .iter()
        .filter(|k| wanted.is_none_or(|w| w == **k))
        .flat_map(|k| e.actor.poses.iter().filter(|p| category(&e, &file, &p.name) == *k).map(|p| json!({"id": slug(&p.name), "name": nice(&p.name), "category": *k})).collect::<Vec<_>>())
        .collect();
    Ok(json!({"id": id, "base": ELLIE, "categories": CATEGORIES, "poses": poses, "last": kept(&c).last, "credit": e.index["credit"]["line"], "licence_url": "https://creativecommons.org/licenses/by/4.0/"}))
}

pub(crate) fn pose_state(c: &Character) -> Value {
    json!({"last": kept(c).last})
}

fn pack(x: &Xform) -> [f32; 10] {
    [x.t[0], x.t[1], x.t[2], x.r[0], x.r[1], x.r[2], x.r[3], x.s[0], x.s[1], x.s[2]]
}

fn unpack(a: &[f32; 10]) -> Xform {
    Xform { t: [a[0], a[1], a[2]], r: [a[3], a[4], a[5], a[6]], s: [a[7], a[8], a[9]] }
}

fn turned(name: &str) -> String {
    if let Some(at) = name.find(".L") {
        format!("{}.R{}", &name[..at], &name[at + 2..])
    } else if let Some(at) = name.find(".R") {
        format!("{}.L{}", &name[..at], &name[at + 2..])
    } else {
        name.to_string()
    }
}

/// A clip's joints on her rig: over the rest, only those it moves, mirrored across her middle when asked.
fn joints_of(rig: &Rig, clip: &ActorPose, k: f32, mirrored: bool) -> Vec<(usize, Xform)> {
    let rest: Vec<Xform> = rig.joints.iter().map(|j| j.rest).collect();
    let pack_rest: Vec<Xform> = rest.iter().map(|x| Xform { t: x.t.map(|v| v / k), ..*x }).collect();
    let mut over = clip.over(&pack_rest);
    over.iter_mut().for_each(|x| x.t = x.t.map(|v| v * k));
    if !mirrored {
        return clip.joints.iter().filter(|j| j.0 < over.len()).map(|j| (j.0, over[j.0])).collect();
    }
    let names: HashMap<&str, usize> = rig.joints.iter().enumerate().map(|(i, j)| (j.name.as_str(), i)).collect();
    let partner = |j: usize| names.get(turned(&rig.joints[j].name).as_str()).copied().unwrap_or(j);
    let flip = Mat4::from_scale(Vec3::new(-1.0, 1.0, 1.0));
    let (still, posed) = (rig.rest_world(), rig.world(&over));
    let mut world = still.clone();
    for j in 0..still.len() {
        let m = partner(j);
        world[m] = flip * (posed[j] * still[j].inverse()) * flip * still[m];
    }
    // Her ponytail hangs to one side with no partner on the other: it keeps the pose as it was made.
    let lone = |j: usize| -> bool {
        let mut at = Some(j);
        while let Some(i) = at {
            if partner(i) == i && still[i].w_axis.x.abs() > 0.004 * k {
                return true;
            }
            at = rig.joints[i].parent.map(|p| p as usize);
        }
        false
    };
    clip.joints
        .iter()
        .filter(|j| j.0 < still.len())
        .map(|j| {
            if lone(j.0) {
                return (j.0, over[j.0]);
            }
            let m = partner(j.0);
            (m, Xform::from_matrix(rig.joints[m].parent.map_or(world[m], |p| world[p as usize].inverse() * world[m])))
        })
        .collect()
}

fn blend(a: &Xform, b: &Xform, t: f32) -> Xform {
    let mix = |p: [f32; 3], q: [f32; 3]| Vec3::from(p).lerp(Vec3::from(q), t).to_array();
    Xform { t: mix(a.t, b.t), r: Quat::from_array(a.r).normalize().slerp(Quat::from_array(b.r).normalize(), t).to_array(), s: mix(a.s, b.s) }
}

/// What a part's shapes add to each vertex (metres); a mirrored pose takes its partner's, across her middle.
fn offsets(e: &Ellie, name: &str, shapes: &Shapes) -> Vec<Vec3> {
    let find = |n: &str| e.actor.parts.iter().find(|p| p.name == n);
    let Some(part) = find(name) else { return Vec::new() };
    let sum = |p: &ActorPart, w: &[f32]| -> Vec<Vec3> {
        let mut out = vec![Vec3::ZERO; p.mesh.vertex_count()];
        for (t, w) in p.targets.iter().zip(w).filter(|(_, w)| **w != 0.0) {
            t.iter().for_each(|(v, d)| out[*v as usize] += Vec3::from(*d) * *w);
        }
        out
    };
    let mut out = sum(part, &shapes.own);
    if shapes.mirrored.iter().any(|w| *w != 0.0) {
        let other = find(&turned(name)).unwrap_or(part);
        let moved = sum(other, &shapes.mirrored);
        let across: Vec<[f32; 3]> = other.mesh.positions.iter().map(|p| [-p[0], p[1], p[2]]).collect();
        let to: Vec<[f32; 3]> = across.iter().zip(&moved).map(|(p, d)| [p[0] - d.x, p[1] + d.y, p[2] + d.z]).collect();
        if let Some(m) = crate::base_cmds::Moves::new(&across, &to, 0.012) {
            out.iter_mut().zip(&part.mesh.positions).for_each(|(o, p)| *o += m.at(Vec3::from(*p)));
        }
    }
    out
}

fn mixed(a: &[f32], b: &[f32], t: f32) -> Vec<f32> {
    let n = a.len().max(b.len());
    let at = |v: &[f32], i: usize| v.get(i).copied().unwrap_or(0.0);
    let out: Vec<f32> = (0..n).map(|i| at(a, i) + (at(b, i) - at(a, i)) * t).collect();
    if out.iter().all(|x| x.abs() < 1e-5) {
        Vec::new()
    } else {
        out
    }
}

/// Puts her in a pose with her shapes: each part's rest takes the change in its shapes under anything sculpted on it.
fn put(s: &mut Session, id: ObjectId, label: &str, pose: Vec<Xform>, shapes: BTreeMap<String, Shapes>, next: Option<Kept>) -> Result<(), CommandError> {
    let c = character_of(s.scene.get(id).expect("checked"))?.clone();
    let mut st = state_of(&c);
    let e = load(s, &st.file)?;
    let k = units(s);
    let mut edits = Vec::new();
    let mut list: Vec<(String, ObjectId)> = st.parts.iter().map(|(n, i)| (n.clone(), *i)).collect();
    list.push((BODY.into(), id));
    let none = Shapes::default();
    for (name, pid) in list {
        let Some(o) = s.scene.get(pid).filter(|o| o.rig_fits()) else { continue };
        let Some(rig) = o.rig.as_deref().filter(|r| r.joints.len() == pose.len()) else { continue };
        let mut rest = crate::base_cmds::rest_of(o);
        let (was, now) = (st.shapes.get(&name).unwrap_or(&none), shapes.get(&name).unwrap_or(&none));
        if was != now {
            let (a, b) = (offsets(&e, &name, was), offsets(&e, &name, now));
            if a.len() == rest.len() {
                rest.iter_mut().zip(a.iter().zip(&b)).for_each(|(p, (a, b))| *p = (Vec3::from(*p) + (*b - *a) * k).to_array());
            }
        }
        let rig = Rig { pose: pose.clone(), rest: Arc::new(rest), ..rig.clone() };
        let shown = if rig.posed() { crate::form3d::skinned(&rig, &o.mesh.indices) } else { rig.rest.as_ref().clone() };
        let o = s.scene.get_mut(pid).expect("checked");
        let old = o.rig.replace(Box::new(rig));
        let positions = std::mem::replace(&mut o.mesh.positions, shown);
        o.mesh.recompute_normals();
        o.bvh.refit(&o.mesh);
        o.revision += 1;
        edits.push(Edit::Rig { label: String::new(), object: pid, rig: old, positions });
    }
    st.shapes = shapes;
    let o = s.scene.get_mut(id).expect("checked");
    let old = o.character.clone();
    if let Some(c) = o.character.as_deref_mut() {
        c.data = serde_json::to_string(&st).unwrap_or_default();
        c.pose = next.map(|n| serde_json::to_string(&n).unwrap_or_default()).unwrap_or_default();
    }
    edits.push(Edit::Character { label: String::new(), object: id, character: old, rig: o.rig.clone(), positions: Vec::new() });
    s.history.push(Edit::Many { label: label.into(), edits });
    s.scene.active = Some(id);
    Ok(())
}

pub(crate) fn apply(s: &mut Session, id: ObjectId, taken: Taken) -> Result<Value, CommandError> {
    let started = fsc_core::time::Instant::now();
    let c = character_of(s.scene.get(id).expect("checked"))?.clone();
    let st = state_of(&c);
    let e = load(s, &st.file)?;
    let clip = e.actor.poses.iter().find(|p| slug(&p.name) == taken.id).ok_or_else(|| bad(format!("she has no pose {}; list_poses names them", taken.id)))?;
    let k = units(s);
    let rig = s.scene.get(id).and_then(|o| o.rig.as_deref()).ok_or_else(|| CommandError::new("no_rig", "she has no rig to pose"))?.clone();
    let was = kept(&c);
    let again = was.last.as_ref().is_some_and(|t| t.id == taken.id && t.hands == taken.hands) && was.mark == mark_of(&rig.pose);
    let (from, shapes) = if again {
        let mut from: Vec<Xform> = rig.joints.iter().map(|j| j.rest).collect();
        for (j, x) in &was.joints {
            if let Some(slot) = from.get_mut(*j as usize) {
                *slot = unpack(x);
            }
        }
        (from, was.shapes.clone())
    } else {
        (rig.pose.clone(), st.shapes.clone())
    };
    // Her hand poses are her left hand's; the other takes them mirrored.
    let sides: Vec<bool> = if category(&e, &st.file, &clip.name) == "hands" {
        match taken.hands.as_str() {
            "left" => vec![false],
            "right" => vec![true],
            "both" => vec![false, true],
            _ => return Err(bad("hands is left, right or both")),
        }
    } else {
        vec![taken.mirrored]
    };
    let (mut pose, mut next) = (from.clone(), shapes.clone());
    for mirrored in sides {
        for (j, x) in joints_of(&rig, clip, k, mirrored) {
            pose[j] = blend(&from[j], &x, taken.amount);
        }
        for (part, w) in &clip.weights {
            let to = if mirrored { turned(part) } else { part.clone() };
            let now = shapes.get(&to).cloned().unwrap_or_default();
            let goal = if mirrored { Shapes { own: Vec::new(), mirrored: w.clone() } } else { Shapes { own: w.clone(), mirrored: Vec::new() } };
            next.insert(to, Shapes { own: mixed(&now.own, &goal.own, taken.amount), mirrored: mixed(&now.mirrored, &goal.mirrored, taken.amount) });
        }
    }
    let joints = from.iter().zip(&rig.joints).enumerate().filter(|(_, (x, j))| **x != j.rest).map(|(i, (x, _))| (i as u16, pack(x))).collect();
    let record = Kept { joints, shapes, mark: mark_of(&pose), last: Some(taken.clone()) };
    put(s, id, "Pose", pose, next, Some(record))?;
    Ok(json!({"object": summary(s.scene.get(id).expect("checked")), "last": taken, "ms": started.elapsed().as_millis()}))
}

pub(crate) fn reset(s: &mut Session, id: ObjectId) -> Result<Value, CommandError> {
    let rig = s.scene.get(id).and_then(|o| o.rig.as_deref()).ok_or_else(|| CommandError::new("no_rig", "she has no rig to pose"))?;
    let pose = rig.joints.iter().map(|j| j.rest).collect();
    put(s, id, "Rest Pose", pose, BTreeMap::new(), None)?;
    Ok(json!({"object": summary(s.scene.get(id).expect("checked"))}))
}

/// The steps that carry her parts along when a joint of her body is turned.
pub(crate) fn follow(s: &mut Session, id: ObjectId) -> Vec<Edit> {
    let Some(o) = s.scene.get(id) else { return Vec::new() };
    let (Some(c), Some(of)) = (o.character.as_deref(), o.rig.as_deref()) else { return Vec::new() };
    let (parts, pose) = (state_of(c).parts, of.pose.clone());
    let mut edits = Vec::new();
    for pid in parts.into_values() {
        let Some(o) = s.scene.get(pid).filter(|o| o.rig_fits()) else { continue };
        let Some(rig) = o.rig.as_deref().filter(|r| r.joints.len() == pose.len() && r.pose != pose) else { continue };
        let rig = Rig { pose: pose.clone(), rest: Arc::new(crate::base_cmds::rest_of(o)), ..rig.clone() };
        let shown = if rig.posed() { crate::form3d::skinned(&rig, &o.mesh.indices) } else { rig.rest.as_ref().clone() };
        let o = s.scene.get_mut(pid).expect("checked");
        let old = o.rig.replace(Box::new(rig));
        let positions = std::mem::replace(&mut o.mesh.positions, shown);
        o.mesh.recompute_normals();
        o.bvh.refit(&o.mesh);
        o.revision += 1;
        edits.push(Edit::Rig { label: String::new(), object: pid, rig: old, positions });
    }
    edits
}
