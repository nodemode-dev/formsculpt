//! Blender Studio's Human Base Meshes (CC0) as Characters and as plain objects, read from the form3d-basemeshes pack
//! through frg-basemesh: the realistic female is the default base, a level is one of the pack's subdivision levels,
//! and a sculpt carries the joints, the eyes and the hair with it (`settle`, run after every step that moved the skin).
//! `surface` gives the head of any base (these, the GNM head, a sculpted slider body) to the groom and the skin look.

use std::collections::{BTreeMap, HashMap};
use std::sync::Arc;

use frg_basemesh::{triangulate, BaseMesh, Category, Index, Part, PolyMesh, Refined, Rigged};
use frg_groom::{Anchors, Field, Head, Scalp};
use fsc_core::character::MESH_BASES;
use fsc_core::scene::{to_display, to_linear};
use fsc_core::{Character, Material, Mesh, Object, ObjectId, Paint, Rig, RigJoint, Skin, Xform, DEFAULT_PAINT};
use glam::{Mat4, Quat, Vec3};
use serde_json::{json, Value};

use crate::character_cmds::{read_pack, units};
use crate::history::Edit;
use crate::scene_cmds::summary;
use crate::sculpt_cmds::target;
use crate::{CommandError, Session};

fn bad(msg: impl Into<String>) -> CommandError {
    CommandError::new("bad_arguments", msg)
}

fn failed(msg: impl Into<String>) -> CommandError {
    CommandError::new("base_mesh_failed", msg)
}

/// Face marks as vertices of the bodies' cages, chosen by eye on the two topologies (the realistic pair shares one and
/// the stylized pair the other): the names frg-facesolve uses, so the groom and the look read any base alike.
const REALISTIC: [(&str, u32); 19] = [
    ("head_top", 8063), ("forehead", 8027), ("nose_bridge", 8019), ("nose_tip", 8014), ("nose_base", 8009), ("lip_upper", 8006), ("mouth", 8005), ("lip_lower", 7984), ("chin", 9281),
    ("brow_l", 6824), ("brow_r", 1691), ("cheek_l", 6808), ("cheek_r", 1675), ("mouth_l", 6833), ("mouth_r", 1700), ("jaw_l", 7405), ("jaw_r", 2272), ("ear_l", 7744), ("ear_r", 2610),
];
const STYLIZED: [(&str, u32); 19] = [
    ("head_top", 917), ("forehead", 794), ("nose_bridge", 792), ("nose_tip", 784), ("nose_base", 797), ("lip_upper", 781), ("mouth", 779), ("lip_lower", 776), ("chin", 802),
    ("brow_l", 401), ("brow_r", 6730), ("cheek_l", 702), ("cheek_r", 7031), ("mouth_l", 238), ("mouth_r", 6567), ("jaw_l", 542), ("jaw_r", 6871), ("ear_l", 2043), ("ear_r", 8255),
];

/// How much smaller than its own size the stylized heads are groomed at, so the styles, made for an adult head's
/// proportions, fit their larger one.
const STYLIZED_GROOM: f32 = 0.66;

/// The level a body starts at: smooth to work on, with the finer ones a choice.
const START_LEVEL: u32 = 2;

pub(crate) fn index(s: &mut Session) -> Result<Arc<Index>, CommandError> {
    if let Some(i) = &s.bodies.index {
        return Ok(i.clone());
    }
    let i = Arc::new(Index::from_bytes(&read_pack("basemeshes", "index.json")?).map_err(failed)?);
    s.bodies.index = Some(i.clone());
    Ok(i)
}

/// A base mesh by its entry id, read once a session.
pub(crate) fn base_mesh(s: &mut Session, entry: &str) -> Result<Arc<BaseMesh>, CommandError> {
    if let Some(b) = s.bodies.meshes.get(entry) {
        return Ok(b.clone());
    }
    let file = index(s)?.entry(entry).ok_or_else(|| bad(format!("there is no base mesh {entry}; list_base_meshes names them")))?.file.clone();
    let b = Arc::new(BaseMesh::from_bytes(&read_pack("basemeshes", &file)?).map_err(failed)?);
    s.bodies.meshes.insert(entry.to_string(), b.clone());
    Ok(b)
}

/// The base layer some bodies wear as part of their own surface: the parts it covers, each with the face set that is
/// the layer (none: the whole part), and its colour in linear light. The mesh reader gives a body one material, so
/// without this the layer would be drawn as skin.
#[derive(Debug, Clone, Default, serde::Deserialize)]
pub(crate) struct BaseLayer {
    #[serde(default)]
    id: String,
    #[serde(default, rename = "base_layer")]
    worn: bool,
    #[serde(default, rename = "base_layer_parts")]
    parts: HashMap<String, Option<u16>>,
    #[serde(default, rename = "base_layer_color")]
    color: [f32; 4],
}

impl BaseLayer {
    /// The layer's paint: matte and opaque.
    fn paint(&self) -> Paint {
        [self.color[0], self.color[1], self.color[2], 0.85, 0.0, 1.0, 0.0]
    }

    /// The vertices of a part's mesh whose every face is the layer.
    fn vertices(&self, part: &str, p: &PolyMesh) -> Vec<u32> {
        let Some(set) = self.parts.get(part) else { return Vec::new() };
        let mut layer = vec![true; p.positions.len()];
        let mut at = 0;
        for (f, n) in p.sizes.iter().enumerate() {
            let corners = &p.corners[at..at + *n as usize];
            at += *n as usize;
            if set.is_some_and(|set| p.face_sets.get(f) != Some(&set)) {
                corners.iter().for_each(|v| layer[*v as usize] = false);
            }
        }
        (0..layer.len() as u32).filter(|v| layer[*v as usize]).collect()
    }

    /// A part's paint in linear light with nothing on it but the layer.
    fn coat(&self, part: &str, p: &PolyMesh) -> Vec<Paint> {
        let mut out = vec![bare(); p.positions.len()];
        self.vertices(part, p).into_iter().for_each(|v| out[v as usize] = self.paint());
        out
    }
}

/// The colour of an unpainted surface, in linear light.
fn bare() -> Paint {
    let mut p = DEFAULT_PAINT;
    (0..3).for_each(|i| p[i] = to_linear(p[i]));
    p
}

fn base_layer(s: &mut Session, entry: &str) -> Result<Option<BaseLayer>, CommandError> {
    let all = match &s.bodies.layers {
        Some(all) => all.clone(),
        None => {
            #[derive(serde::Deserialize)]
            struct Entries {
                entries: Vec<BaseLayer>,
            }
            let read: Entries = serde_json::from_slice(&read_pack("basemeshes", "index.json")?).map_err(|e| failed(format!("the base mesh index is broken: {e}")))?;
            let all = Arc::new(read.entries.into_iter().filter(|l| l.worn).map(|l| (l.id.clone(), l)).collect::<HashMap<_, _>>());
            s.bodies.layers = Some(all.clone());
            all
        }
    };
    Ok(all.get(entry).cloned())
}

/// Paint for every vertex, and the vertices that are the base layer.
type Coat = (Vec<Paint>, Vec<u32>);

/// A character's paint with nothing on it but the base layer its body wears, in linear light or as the object keeps
/// its paint, and the layer's vertices; none for a body without one. A body that has one is an error when its pack is
/// gone, so nothing paints her as if she wore none.
pub(crate) fn undercoat(s: &mut Session, id: ObjectId, linear: bool) -> Result<Option<Coat>, CommandError> {
    let Some(c) = s.scene.get(id).and_then(|o| o.character.as_deref()).cloned() else { return Ok(None) };
    let Some(entry) = c.mesh_base() else { return Ok(None) };
    let layer = match base_layer(s, entry) {
        Err(_) if c.base != "female_stylized" => None,
        found => found?,
    };
    let Some(layer) = layer else { return Ok(None) };
    let b = of(s, &c)?;
    let part = &b.parts[0];
    let poly = part.at_level(c.level, &[]).map_err(failed)?;
    let o = s.scene.get(id).expect("found above");
    let mut paint = layer.coat(&part.name, &poly);
    let mut worn = layer.vertices(&part.name, &poly);
    if let Some(m) = o.multires.as_ref().filter(|m| m.current > 0) {
        // Subdivided above the level it was made at: each level's stencil spreads the coat as it spreads paint.
        for level in &m.levels[1..=m.current] {
            paint = level.stencil.apply_paint(&paint);
        }
        let grey = layer.paint();
        worn = (0..paint.len() as u32).filter(|v| (0..3).all(|i| (paint[*v as usize][i] - grey[i]).abs() < 1e-4)).collect();
    }
    if paint.len() != o.mesh.vertex_count() {
        return Err(CommandError::new("character_stale", format!("object {id}'s vertices no longer match its base mesh")));
    }
    if !linear && !o.material.linear {
        paint.iter_mut().for_each(|p| (0..3).for_each(|i| p[i] = to_display(p[i])));
    }
    Ok(Some((paint, worn)))
}

/// The base mesh a Character was made from.
fn of(s: &mut Session, c: &Character) -> Result<Arc<BaseMesh>, CommandError> {
    base_mesh(s, c.mesh_base().ok_or_else(|| CommandError::new("no_base_mesh", format!("the {} base is not a base mesh", c.base)))?)
}

/// A part as a FormSculpt mesh in scene units: its polygons as triangle fans, quads kept as pairs where every face is
/// one, corner UVs with v down, and its authored face sets as face groups.
fn mesh_of(p: &PolyMesh, k: f32) -> Mesh {
    let corners = triangulate(&p.sizes);
    let positions = p.positions.iter().map(|q| q.map(|x| x * k)).collect();
    let mut mesh = Mesh::new(positions, corners.iter().flatten().map(|&c| p.corners[c as usize]).collect());
    if !p.uv_corners.is_empty() {
        mesh.uvs = corners.iter().flatten().map(|&c| p.uvs[p.uv_corners[c as usize] as usize]).map(|[u, v]| [u, 1.0 - v]).collect();
    }
    mesh.quads = p.sizes.iter().all(|n| *n == 4);
    if p.face_sets.iter().any(|f| *f != p.face_sets[0]) {
        mesh.groups = p.sizes.iter().zip(&p.face_sets).flat_map(|(n, set)| std::iter::repeat_n(*set as u32, *n as usize - 2)).collect();
    }
    mesh
}

/// The rig of a rigged base mesh whose skin is `poly`: its skeleton in scene units and the weights on `poly`'s own
/// vertices (the document splits them at texture seams).
fn rig_from(r: &Rigged, poly: &PolyMesh, k: f32) -> Result<Rig, CommandError> {
    let doc = &r.document;
    let skel = doc.skeleton.as_ref().ok_or_else(|| failed("the base mesh has no skeleton"))?;
    let world = doc.world_matrices();
    let joints = joints_of(&skel.joints.iter().map(|j| (j.name.clone(), j.parent, world[j.node])).collect::<Vec<_>>(), k);
    let source = poly.to_mesh("").1;
    let set = doc.meshes[0].skin.first().ok_or_else(|| failed("the base mesh has no skin"))?;
    let mut lists: Vec<Vec<(u16, f32)>> = vec![Vec::new(); poly.positions.len()];
    for (corner, v) in source.iter().enumerate() {
        let list = &mut lists[*v as usize];
        if list.is_empty() {
            list.extend((0..4).map(|q| (set.joints[corner][q], set.weights[corner][q])).filter(|(_, w)| *w > 0.0));
        }
    }
    let rest = poly.positions.iter().map(|q| q.map(|x| x * k)).collect();
    let mut rig = Rig::new(joints, rest);
    rig.skin = Arc::new(Skin::from_lists(&lists));
    rig.valid().map_err(failed)?;
    Ok(rig)
}

/// Joints from world matrices in metres, as a rig keeps them in scene units.
pub(crate) fn joints_of(list: &[(String, Option<usize>, Mat4)], k: f32) -> Vec<RigJoint> {
    let mut joints: Vec<RigJoint> = list
        .iter()
        .map(|(name, parent, world)| {
            let local = parent.map_or(*world, |p| list[p].2.inverse() * *world);
            let mut rest = Xform::from_matrix(local);
            rest.t = (Vec3::from(rest.t) * k).to_array();
            RigJoint { name: name.clone(), parent: parent.map(|p| p as u16), rest, inverse_bind: Mat4::IDENTITY.to_cols_array() }
        })
        .collect();
    let probe = Rig::new(joints.clone(), Vec::new());
    for (j, w) in joints.iter_mut().zip(probe.rest_world()) {
        j.inverse_bind = w.inverse().to_cols_array();
    }
    joints
}

/// Whether the skin is what this pack's body has at the character's level.
fn cage_count(b: &BaseMesh) -> usize {
    b.parts[0].positions.len()
}

/// Where `now` stands against `then`: the turn, uniform size and place most of the points share. A sculpt moves some
/// of them, so the ones furthest off are left out until the rest agree; identity when no such place exists.
pub(crate) fn placement(then: &[Vec3], now: &[Vec3]) -> Mat4 {
    let n = then.len().min(now.len());
    let step = (n / 600).max(1);
    let mut picked: Vec<usize> = (0..n).step_by(step).collect();
    let size = then.iter().fold(Vec3::ZERO, |m, p| m.max(p.abs())).max_element().max(1e-6);
    if picked.iter().filter(|&&i| then[i].distance(now[i]) < size * 1e-6).count() * 3 > picked.len() {
        return Mat4::IDENTITY;
    }
    let fit = |of: &[usize]| -> Mat4 {
        let (a, b): (Vec<Vec3>, Vec<Vec3>) = of.iter().map(|&i| (then[i], now[i])).unzip();
        let middle = |p: &[Vec3]| p.iter().copied().sum::<Vec3>() / p.len().max(1) as f32;
        let (ca, cb) = (middle(&a), middle(&b));
        let spread = |p: &[Vec3], c: Vec3| p.iter().map(|q| q.distance_squared(c)).sum::<f32>().sqrt();
        let grow = spread(&b, cb) / spread(&a, ca).max(1e-9);
        let small: Vec<Vec3> = b.iter().map(|q| (*q - cb) / grow.max(1e-9)).collect();
        let from: Vec<Vec3> = a.iter().map(|q| *q - ca).collect();
        let (turn, _) = frg_groom::rigid_fit(&from, &small, &vec![1.0; from.len()]);
        Mat4::from_translation(cb) * Mat4::from_scale_rotation_translation(Vec3::splat(grow), turn, Vec3::ZERO) * Mat4::from_translation(-ca)
    };
    let mut m = Mat4::IDENTITY;
    for _ in 0..12 {
        m = fit(&picked);
        let mut off: Vec<(f32, usize)> = picked.iter().map(|&i| (m.transform_point3(then[i]).distance(now[i]), i)).collect();
        off.sort_by(|x, y| x.0.total_cmp(&y.0));
        if off.last().is_none_or(|w| w.0 < size * 2e-5) {
            return m;
        }
        off.truncate((off.len() * 4 / 5).max(12));
        picked = off.into_iter().map(|x| x.1).collect();
    }
    let agree = picked.iter().filter(|&&i| m.transform_point3(then[i]).distance(now[i]) < size * 2e-4).count();
    if agree * 10 >= picked.len() * 9 && m.is_finite() {
        m
    } else {
        Mat4::IDENTITY
    }
}

/// The character's rest skin now: what it shows, or with a posed rig its rest with anything sculpted while posed.
pub(crate) fn rest_of(o: &Object) -> Vec<[f32; 3]> {
    match o.rig.as_deref().filter(|r| r.posed() && o.rig_fits()) {
        Some(rig) => crate::skin_cmds::carried(o, rig).unwrap_or_else(|| rig.rest.as_ref().clone()),
        None => o.mesh.positions.clone(),
    }
}

/// A base mesh Character's cage in the pack's own frame (metres) with its sculpt, and where that frame stands in the
/// scene (its rest).
struct Cage {
    base: Arc<BaseMesh>,
    sculpted: Vec<[f32; 3]>,
    place: Mat4,
}

/// A skin's positions before a change and after it, vertex by vertex.
pub(crate) type BeforeAfter = (Vec<[f32; 3]>, Vec<[f32; 3]>);

/// The character's unsculpted skin where the character stands now (scene units), beside its rest: what a sculpt or an
/// expression moved it from.
pub(crate) fn plain(s: &mut Session, id: ObjectId) -> Option<BeforeAfter> {
    let k = units(s);
    let o = s.scene.get(id)?;
    let rest = rest_of(o);
    let body = o.character.as_deref()?.body.clone();
    let metres = |list: &[[f32; 3]]| -> Vec<Vec3> { list.iter().map(|p| Vec3::from(*p) / k).collect() };
    let place = placement(&metres(&body), &metres(&rest));
    if place == Mat4::IDENTITY {
        return Some((body.as_ref().clone(), rest));
    }
    Some((metres(&body).into_iter().map(|p| (place.transform_point3(p) * k).to_array()).collect(), rest))
}

/// Where the base's own frame stands in the scene, in metres.
pub(crate) fn stands(s: &mut Session, id: ObjectId) -> Result<Mat4, CommandError> {
    if s.scene.get(id).and_then(|o| o.character.as_deref()).is_some_and(|c| c.base == fsc_core::character::GNM) {
        return crate::gnm_cmds::stands(s, id);
    }
    Ok(cage(s, id)?.place)
}

/// `cage` with the pack's own cage in place of the sculpted one.
fn plain_cage(s: &mut Session, id: ObjectId) -> Result<Cage, CommandError> {
    let c = cage(s, id)?;
    Ok(Cage { sculpted: c.base.parts[0].positions.clone(), ..c })
}

fn cage(s: &mut Session, id: ObjectId) -> Result<Cage, CommandError> {
    let o = s.scene.get(id).ok_or_else(|| CommandError::new("not_found", format!("no object {id}")))?;
    let c = crate::character_cmds::character_of(o)?.clone();
    let rest = rest_of(o);
    let base = of(s, &c)?;
    let k = units(s);
    let n = cage_count(&base).min(rest.len());
    let body: Vec<Vec3> = c.body[..n].iter().map(|p| Vec3::from(*p) / k).collect();
    let now: Vec<Vec3> = rest[..n].iter().map(|p| Vec3::from(*p) / k).collect();
    let place = placement(&body, &now);
    let back = place.inverse();
    Ok(Cage { base, sculpted: now.iter().map(|p| back.transform_point3(*p).to_array()).collect(), place })
}

/// The skeleton of a base mesh Character for frg-pose, its joints where the sculpt has them.
pub(crate) fn pose_skeleton(s: &mut Session, id: ObjectId) -> Result<frg_pose::Skeleton, CommandError> {
    let c = cage(s, id)?;
    Ok(c.base.rigged(0, Some(&c.sculpted)).map_err(failed)?.skeleton)
}

/// The joints a base mesh Character's rig has once they follow its sculpt.
pub(crate) fn joints_now(s: &mut Session, id: ObjectId) -> Result<Vec<RigJoint>, CommandError> {
    let c = cage(s, id)?;
    let k = units(s);
    let rigged = c.base.rigged(0, Some(&c.sculpted)).map_err(failed)?;
    let skel = rigged.document.skeleton.as_ref().ok_or_else(|| failed("the base mesh has no skeleton"))?;
    let world = rigged.document.world_matrices();
    Ok(joints_of(&skel.joints.iter().map(|j| (j.name.clone(), j.parent, c.place * world[j.node])).collect::<Vec<_>>(), k))
}

/// Each eye's centre and radius on a base mesh Character's rest (scene units), carried by its sculpt, and how the
/// place turned them: the pack's own eyeballs, which its lids were made round.
pub(crate) fn eyeballs(s: &mut Session, id: ObjectId) -> Result<([Vec3; 2], [f32; 2], Quat), CommandError> {
    let c = cage(s, id)?;
    balls_of(s, &c)
}

fn balls_of(s: &mut Session, c: &Cage) -> Result<([Vec3; 2], [f32; 2], Quat), CommandError> {
    let k = units(s);
    let parts = c.base.followed(0, &c.sculpted).map_err(failed)?;
    let (grow, turn, _) = c.place.to_scale_rotation_translation();
    let find = |side: char| c.base.parts.iter().position(|p| p.side == Some(side) && p.role == frg_basemesh::Role::Eye).ok_or_else(|| CommandError::new("no_eye_joints", "this base mesh has no eyes"));
    let ball = |i: usize| -> (Vec3, f32) {
        let (lo, hi) = parts[i].iter().fold((Vec3::INFINITY, Vec3::NEG_INFINITY), |(a, b), p| (a.min(Vec3::from(*p)), b.max(Vec3::from(*p))));
        let r = 0.25 * (hi.x - lo.x + hi.y - lo.y);
        (c.place.transform_point3((lo + hi) * 0.5) * k, r * grow.x * k)
    };
    let (l, r) = (ball(find('l')?), ball(find('r')?));
    Ok(([l.0, r.0], [l.1, r.1], turn))
}

/// Adds a base mesh Character at a level: the skin with its UVs, skeleton and weights, standing on the floor.
pub(crate) fn add(s: &mut Session, base: &str, level: Option<u32>, args: &Value) -> Result<ObjectId, CommandError> {
    let entry = MESH_BASES.iter().find(|(b, _)| *b == base).map(|(_, e)| *e).ok_or_else(|| bad(format!("there is no base mesh body {base}")))?;
    let b = base_mesh(s, entry)?;
    let level = level.unwrap_or(START_LEVEL).min(b.parts[0].levels);
    let k = units(s);
    let poly = b.parts[0].at_level(level, &[]).map_err(failed)?;
    let mut mesh = mesh_of(&poly, k);
    let layer = base_layer(s, entry)?;
    if let Some(l) = &layer {
        mesh.paint = l.coat(&b.parts[0].name, &poly);
    }
    let rig = rig_from(&b.rigged(level, None).map_err(failed)?, &poly, k)?;
    let body = Arc::new(mesh.positions.clone());
    let reply = crate::build_cmds::add(s, args, "Character", mesh, fsc_core::time::Instant::now());
    let id = reply["active"].as_u64().map(|i| i as ObjectId).ok_or_else(|| failed("the character was not added"))?;
    let o = s.scene.get_mut(id).expect("just added");
    o.rig = Some(Box::new(rig));
    o.character = Some(Box::new(Character { base: base.to_string(), level, body, blend_self: [1.0; 4], ..Default::default() }));
    o.material.linear = layer.is_some();
    o.material.subsurface = o.material.subsurface.max(0.35);
    o.material.subsurface_radius = 0.004 * k;
    Ok(id)
}

pub(crate) fn level_schema() -> Value {
    json!({
        "type": "object",
        "properties": {
            "id": {"type": "integer", "minimum": 1, "description": "Character object id; the active object when omitted."},
            "level": {"type": "integer", "minimum": 0, "maximum": 5, "description": "0 the authored cage, higher ones finer, up to the finest the base has (get_character gives it as levels)."}
        },
        "required": ["level"],
        "additionalProperties": false
    })
}

/// The levels a character can be at: how many above the cage its base has.
pub(crate) fn levels(s: &mut Session, c: &Character) -> Option<u32> {
    c.mesh_base()?;
    of(s, c).ok().map(|b| b.parts[0].levels)
}

/// Puts a base mesh Character at another subdivision level, its sculpt carried: down keeps the vertices both levels
/// share, up spreads each move onto the vertices between them. Paint is carried the same way. One undo step.
pub(crate) fn set_level(s: &mut Session, args: &Value) -> Result<Value, CommandError> {
    let started = fsc_core::time::Instant::now();
    let id = target(s, args)?;
    let c = crate::character_cmds::character_of(s.scene.get(id).expect("checked"))?.clone();
    let b = of(s, &c)?;
    let part = &b.parts[0];
    let level = args.get("level").and_then(Value::as_u64).ok_or_else(|| bad("level is required"))? as u32;
    if level > part.levels {
        return Err(bad(format!("this base has levels 0 to {}", part.levels)));
    }
    if !s.scene.get(id).expect("checked").layers.list.is_empty() {
        return Err(CommandError::new("has_layers", "a Character with sculpt layers keeps its level; layer_apply or layer_delete them first"));
    }
    if level == c.level {
        return Ok(json!({"object": summary(s.scene.get(id).expect("checked")), "level": level, "levels": part.levels}));
    }
    crate::multires_cmds::paint_guard(s, id, "Changing level")?;
    let k = units(s);
    let o = s.scene.get(id).expect("checked");
    let rest = rest_of(o);
    let paint = o.mesh.paint.clone();
    let mask = o.mask.clone();
    let from = part.at_level(c.level, &[]).map_err(failed)?;
    let to = part.at_level(level, &[]).map_err(failed)?;
    if rest.len() != from.positions.len() {
        return Err(CommandError::new("character_stale", format!("object {id}'s vertices no longer match its base mesh")));
    }
    let then: Vec<Vec3> = from.positions.iter().map(|p| Vec3::from(*p)).collect();
    let now: Vec<Vec3> = rest.iter().map(|p| Vec3::from(*p) / k).collect();
    let place = placement(&then, &now);
    let back = place.inverse();
    let moved: Vec<[f32; 3]> = then.iter().zip(&now).map(|(a, b)| (back.transform_point3(*b) - *a).to_array()).collect();
    let map = (level > c.level).then(|| Refined::new(&shell(&from), level - c.level));
    let carry = |values: Vec<[f32; 3]>| -> Vec<[f32; 3]> { map.as_ref().map_or_else(|| values[..to.positions.len()].to_vec(), |m| m.spread(&values).into_iter().map(|v| v.map(|x| x as f32)).collect()) };
    let moved = carry(moved);
    let mut mesh = mesh_of(&to, k);
    let body = Arc::new(mesh.positions.clone());
    let settled: Vec<[f32; 3]> = to.positions.iter().zip(&moved).map(|(p, d)| (place.transform_point3(Vec3::from(*p) + Vec3::from(*d)) * k).to_array()).collect();
    if paint.len() == rest.len() {
        let half = |a: usize| -> Vec<[f32; 3]> { carry(paint.iter().map(|p| [p[a], p[a + 1], p[a + 2]]).collect()) };
        let (colour, rest_of_it) = (half(0), half(3));
        let glow = carry(paint.iter().map(|p| [p[6], 0.0, 0.0]).collect());
        mesh.paint = colour.iter().zip(&rest_of_it).zip(&glow).map(|((a, b), g)| [a[0], a[1], a[2], b[0], b[1], b[2], g[0]]).collect();
    }
    let mask: Vec<f32> = carry(mask.iter().map(|m| [*m, 0.0, 0.0]).collect()).iter().map(|m| m[0]).collect();
    let rigged = b.rigged(level, None).map_err(failed)?;
    let fresh = rig_from(&rigged, &to, k)?;
    let old = s.scene.get(id).and_then(|o| o.rig.as_deref().cloned());
    let rig = match old {
        Some(old) if old.joints.len() == fresh.joints.len() => Rig { skin: fresh.skin, rest: Arc::new(settled.clone()), corrective: Arc::default(), ..old },
        _ => Rig { rest: Arc::new(settled.clone()), ..fresh },
    };
    mesh.positions = if rig.posed() { crate::form3d::skinned(&rig, &mesh.indices) } else { settled };
    mesh.recompute_normals();
    let o = s.scene.get_mut(id).expect("checked");
    let old_rig = o.rig.replace(Box::new(rig));
    let old_character = o.character.replace(Box::new(Character { level, body, ..c }));
    let (old_mesh, old_mask, texture) = crate::history::replace_mesh(o, mesh, mask);
    let step = Edit::Many {
        label: "Character Level".into(),
        edits: vec![
            Edit::Character { label: String::new(), object: id, character: old_character, rig: old_rig, positions: Vec::new() },
            Edit::Topology { label: "Character Level".into(), object: id, mesh: old_mesh, mask: old_mask }.with_texture(id, texture),
        ],
    };
    s.history.push(step);
    s.scene.active = Some(id);
    s.bodies.settled.remove(&id);
    remember(s);
    let o = s.scene.get(id).expect("checked");
    Ok(json!({"object": summary(o), "level": level, "levels": part.levels, "ms": started.elapsed().as_millis()}))
}

/// A part holding only `p`'s polygons, which frg-basemesh refines with the same vertex numbers as the pack's own
/// next levels.
fn shell(p: &PolyMesh) -> Part {
    Part { name: String::new(), role: frg_basemesh::Role::Surface, side: None, positions: p.positions.clone(), sizes: p.sizes.clone(), corners: p.corners.clone(), uvs: Vec::new(), uv_corners: Vec::new(), face_sets: Vec::new(), creases: Vec::new(), levels: 0, detail: None, keys: Vec::new() }
}

pub(crate) fn list_schema() -> Value {
    json!({
        "type": "object",
        "properties": {
            "category": {"type": "string", "enum": Category::ALL.iter().map(|c| c.as_str()).collect::<Vec<_>>(), "description": "Only this kind; every base mesh when omitted."},
            "thumbnails": {"type": "boolean", "default": false, "description": "Give each entry's picture too, as a base64 PNG."}
        },
        "required": [],
        "additionalProperties": false
    })
}

/// Blender Studio's base meshes as the pack lists them, with the Character base each body is, its shapes and whom
/// each shape shows.
pub(crate) fn list(s: &mut Session, args: &Value) -> Result<Value, CommandError> {
    let i = index(s)?;
    let category = args.get("category").and_then(Value::as_str);
    let pictures = args.get("thumbnails").and_then(Value::as_bool).unwrap_or(false);
    let mut out = Vec::new();
    for e in i.entries.iter().filter(|e| category.is_none_or(|c| e.category.as_str() == c)) {
        let mut row = json!({
            "id": e.id, "name": e.name, "category": e.category.as_str(), "style": e.style.as_str(), "description": e.description, "authors": e.authors,
            "height_m": e.height, "parts": e.parts, "levels": e.levels, "vertices": e.vertices, "detail_vertices": e.detail_vertices,
            "shapes": e.keys.iter().map(|key| json!({"name": key, "depicts": e.key_depicts.get(key)})).collect::<Vec<_>>(),
            "character": MESH_BASES.iter().find(|(_, id)| *id == e.id).map(|(b, _)| *b)
        });
        if pictures {
            let png = read_pack("basemeshes", &e.thumbnail)?;
            row["png_base64"] = json!(base64::Engine::encode(&base64::engine::general_purpose::STANDARD, &png));
        }
        out.push(row);
    }
    Ok(json!({"version": i.version, "default": i.default, "credit": "Human Base Meshes by Blender Studio, CC0 1.0", "entries": out}))
}

pub(crate) fn add_schema() -> Value {
    json!({
        "type": "object",
        "properties": {
            "mesh": {"type": "string", "description": "A base mesh id from list_base_meshes."},
            "level": {"type": "integer", "minimum": 0, "maximum": 5, "description": "Subdivision level: 0 the authored cage, higher ones finer. A middle one when omitted."},
            "shapes": {"type": "object", "additionalProperties": {"type": "number", "minimum": 0, "maximum": 1}, "description": "Shape amounts by name, for a mesh that has them (head-generic); together they reach 1 at most."},
            "name": {"type": "string", "maxLength": 120}
        },
        "required": ["mesh"],
        "additionalProperties": false
    })
}

/// Adds one base mesh as an ordinary object to sculpt: its parts in one mesh, or a head's or a body's eyes as an
/// object of their own under it, beside what is in the scene. One undo step.
pub(crate) fn add_mesh(s: &mut Session, args: &Value) -> Result<Value, CommandError> {
    let started = fsc_core::time::Instant::now();
    let entry = args.get("mesh").and_then(Value::as_str).ok_or_else(|| bad("mesh is required"))?;
    let b = base_mesh(s, entry)?;
    let k = units(s);
    let shapes: BTreeMap<String, f32> = match args.get("shapes").filter(|v| !v.is_null()) {
        Some(v) => serde_json::from_value(v.clone()).map_err(|e| bad(format!("shapes are names to numbers: {e}")))?,
        None => BTreeMap::new(),
    };
    let keys: Vec<(&str, f32)> = shapes.iter().map(|(n, w)| (n.as_str(), *w)).collect();
    if let Some(unknown) = shapes.keys().find(|n| !b.parts.iter().any(|p| p.keys.iter().any(|x| x.name == **n))) {
        return Err(bad(format!("{entry} has no shape {unknown}; list_base_meshes names them")));
    }
    let wanted = args.get("level").and_then(Value::as_u64).map(|l| l as u32);
    let mut skin: Vec<Mesh> = Vec::new();
    let mut eyes: Vec<Mesh> = Vec::new();
    let layer = base_layer(s, entry)?;
    for part in &b.parts {
        // Half way up, or as close to it as keeps the whole mesh light: some parts have 750,000 vertices at the top.
        let level = wanted.unwrap_or_else(|| part.levels.div_ceil(2)).min(part.levels);
        let own: Vec<(&str, f32)> = keys.iter().copied().filter(|(n, _)| part.keys.iter().any(|x| x.name == *n)).collect();
        let poly = part.at_level(level, &own).map_err(failed)?;
        let mut m = mesh_of(&poly, k);
        if let Some(l) = &layer {
            m.paint = l.coat(&part.name, &poly);
        }
        let eye = part.side.is_some() && matches!(part.role, frg_basemesh::Role::Eye | frg_basemesh::Role::Iris);
        if eye && b.category != Category::Eye {
            eyes.push(m);
        } else {
            skin.push(m);
        }
    }
    let join = |list: &[Mesh]| -> Mesh {
        let mut out = fsc_topo::merge(&list.iter().collect::<Vec<_>>());
        out.quads = list.iter().all(|m| m.quads);
        if list.iter().all(|m| m.uvs.len() == m.indices.len()) {
            out.uvs = list.iter().flat_map(|m| m.uvs.iter().copied()).collect();
        }
        out.paint = list.iter().flat_map(|m| m.paint.iter().copied()).collect();
        out.recompute_normals();
        out
    };
    let mut taken = fsc_core::Aabb::EMPTY;
    for o in s.scene.objects.iter().filter(|o| o.visible) {
        let q = o.mesh.bounds();
        taken.grow(q.min);
        taken.grow(q.max);
    }
    let mut mesh = join(&skin);
    let bounds = mesh.bounds();
    let shift = if taken.is_empty() { 0.0 } else { taken.max.x - bounds.min.x + 0.1 * bounds.extent().x };
    let slide = |m: &mut Mesh| m.positions.iter_mut().for_each(|p| p[0] += shift);
    slide(&mut mesh);
    let title = args.get("name").and_then(Value::as_str).map(str::trim).filter(|n| !n.is_empty()).unwrap_or(&b.name).to_string();
    let mut edits = Vec::new();
    let mut put = |s: &mut Session, name: &str, mesh: Mesh, parent: Option<ObjectId>| -> ObjectId {
        let name = s.scene.unique_name(name);
        let id = s.scene.add(name, mesh);
        let index = s.scene.index_of(id).expect("just added");
        let linear = layer.is_some();
        if parent.is_some() {
            let _ = s.scene.set_parent(id, parent);
        }
        s.scene.get_mut(id).expect("just added").material = Material { smooth: Some(true), linear, ..Material::default() };
        edits.push(Edit::Add { id, index, parked: None });
        id
    };
    let id = put(s, &title, mesh, None);
    if !eyes.is_empty() {
        let mut m = join(&eyes);
        slide(&mut m);
        put(s, "Eyes", m, Some(id));
    }
    s.history.push(Edit::Many { label: "Base Mesh".into(), edits });
    s.scene.active = Some(id);
    Ok(json!({"object": summary(s.scene.get(id).expect("added")), "mesh": entry, "ms": started.elapsed().as_millis()}))
}

/// The skin of a character's head and shoulders for the groom and the look: metres in the base's own frame with the
/// sculpt, the named face marks, which vertices the neck and head and the head alone move, the head joint, the size it
/// is groomed at and where that frame stands in the scene's rest.
pub(crate) struct Surface {
    pub positions: Vec<Vec3>,
    pub triangles: Vec<[u32; 3]>,
    pub marks: HashMap<String, Vec3>,
    pub neck: Vec<bool>,
    pub head: Vec<bool>,
    pub origin: Vec3,
    pub size: f32,
    /// The eyeballs' radius in metres.
    pub eye: f32,
    pub place: Mat4,
}

/// The surface of a base mesh or GNM Character, as it is sculpted or, `bare`, as its base has it; None on a slider
/// body, which frg-groom reads itself.
pub(crate) fn surface(s: &mut Session, id: ObjectId, bare: bool) -> Result<Option<Surface>, CommandError> {
    let c = crate::character_cmds::character_of(s.scene.get(id).ok_or_else(|| CommandError::new("not_found", format!("no object {id}")))?)?.clone();
    if c.base == fsc_core::character::GNM {
        return crate::gnm_cmds::surface(s, id, bare).map(Some);
    }
    if c.mesh_base().is_none() {
        return Ok(None);
    }
    let cg = if bare { plain_cage(s, id)? } else { cage(s, id)? };
    let k = units(s);
    let (centres, radii, turn) = balls_of(s, &cg)?;
    let part = &cg.base.parts[0];
    let positions: Vec<Vec3> = cg.sculpted.iter().map(|p| Vec3::from(*p)).collect();
    let triangles = triangulate(&part.sizes).into_iter().map(|t| t.map(|q| part.corners[q as usize])).collect();
    let stylized = c.base.ends_with("stylized");
    let mut marks: HashMap<String, Vec3> = if stylized { STYLIZED } else { REALISTIC }.iter().filter_map(|(n, v)| Some((n.to_string(), *positions.get(*v as usize)?))).collect();
    let back = cg.place.inverse();
    for (side, (at, r)) in ["eye_l", "eye_r"].into_iter().zip(centres.iter().zip(radii)) {
        marks.insert(side.into(), back.transform_point3((*at + turn * Vec3::Z * r) / k));
    }
    let weights = cg.base.weights.as_ref().ok_or_else(|| failed("the base mesh has no weights"))?;
    let share = |names: &[&str]| -> Vec<bool> {
        let of: Vec<bool> = weights.joints.iter().map(|n| names.contains(&n.as_str())).collect();
        weights.rows.iter().map(|r| r.iter().filter(|(j, _)| of.get(*j as usize).copied().unwrap_or(false)).map(|x| x.1).sum::<f32>() >= 0.5).collect()
    };
    let head_joints = ["head", "jaw", "leftEye", "rightEye"];
    let head = share(&head_joints);
    let neck = share(&["neck", head_joints[0], head_joints[1], head_joints[2], head_joints[3]]);
    let origin = cg.base.joints(Some(&cg.sculpted)).map_err(failed)?.into_iter().find(|j| j.name == "head").map(|j| Vec3::from(j.position)).ok_or_else(|| failed("the base mesh has no head joint"))?;
    Ok(Some(Surface { positions, triangles, marks, neck, head, origin, size: if stylized { STYLIZED_GROOM } else { 1.0 }, eye: radii[0] / k, place: cg.place }))
}

/// Values on a base mesh's cage spread onto the vertices of the level the character is at.
pub(crate) fn spread(s: &mut Session, c: &Character, values: Vec<[f32; 3]>) -> Result<Vec<[f32; 3]>, CommandError> {
    if c.level == 0 {
        return Ok(values);
    }
    let b = of(s, c)?;
    let map = Refined::new(&shell(&b.parts[0].at_level(0, &[]).map_err(failed)?), c.level);
    Ok(map.spread(&values).into_iter().map(|v| v.map(|x| x as f32)).collect())
}

const FIELD_CELL: f32 = 0.004;
const BODY_CELL: f32 = 0.008;

fn smoothstep(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// `own`, a field of part of a closed body, outside wherever the rest of the body is nearer.
fn only(mut own: Field, whole: &Field) -> Field {
    for (v, w) in own.values.iter_mut().zip(&whole.values) {
        if w.abs() + 1e-6 < v.abs() {
            *v = v.abs();
        }
    }
    own
}

/// A surface as the head frg-groom grows on, at the size it is groomed at: the scalp from frg-groom's own hairline on
/// the face marks, and distance fields of the head and of the body under it.
pub(crate) fn groom_head(f: &Surface) -> Result<Head, CommandError> {
    let at = |p: Vec3| (p - f.origin) * f.size;
    let mark = |n: &str| f.marks.get(n).map(|p| at(*p).to_array()).ok_or_else(|| failed(format!("the head has no {n} mark")));
    let anchors = Anchors {
        top: mark("head_top")?,
        forehead: mark("forehead")?,
        bridge: mark("nose_bridge")?,
        nose_base: mark("nose_base")?,
        mouth: mark("mouth")?,
        chin: mark("chin")?,
        eye: [mark("eye_l")?, mark("eye_r")?],
        brow: [mark("brow_l")?, mark("brow_r")?],
        ear: [mark("ear_l")?, mark("ear_r")?],
        jaw: [mark("jaw_l")?, mark("jaw_r")?],
    };
    let all: Vec<Vec3> = f.positions.iter().map(|p| at(*p)).collect();
    let vertices: Vec<u32> = (0..all.len() as u32).filter(|v| f.neck[*v as usize]).collect();
    let mut index = vec![u32::MAX; all.len()];
    for (k, v) in vertices.iter().enumerate() {
        index[*v as usize] = k as u32;
    }
    let skin: Vec<Vec3> = vertices.iter().map(|v| all[*v as usize]).collect();
    let skin_triangles: Vec<[u32; 3]> = f.triangles.iter().map(|t| t.map(|v| index[v as usize])).filter(|t| t.iter().all(|v| *v != u32::MAX)).collect();
    let centre = frg_groom::chart_centre(&anchors);
    let normals = frg_groom::vertex_normals(&skin, &skin_triangles);
    let mut density: Vec<f32> = skin.iter().zip(&normals).map(|(p, n)| frg_groom::hairline_density(&anchors, centre, *p) * smoothstep(0.1, 0.4, n.dot((*p - centre).normalize_or_zero()))).collect();
    from_the_top(&skin, &skin_triangles, &mut density);
    let scalp = Scalp::new(skin.clone(), skin_triangles.clone(), density, centre).map_err(failed)?;
    let near = |lo: Vec3, hi: Vec3| -> Vec<[u32; 3]> {
        let (lo, hi) = (lo - Vec3::splat(0.06), hi + Vec3::splat(0.06));
        f.triangles.iter().filter(|t| t.iter().any(|v| all[*v as usize].cmpge(lo).all() && all[*v as usize].cmple(hi).all())).copied().collect()
    };
    let lo = skin.iter().fold(Vec3::INFINITY, |m, p| m.min(*p)) - Vec3::splat(0.05);
    let hi = skin.iter().fold(Vec3::NEG_INFINITY, |m, p| m.max(*p)) + Vec3::splat(0.05);
    let of_head = |t: &[u32; 3]| t.iter().all(|v| f.head[*v as usize]);
    let part = |cell: f32, lo: Vec3, hi: Vec3, keep: &dyn Fn(&[u32; 3]) -> bool| -> Result<(Field, Field), CommandError> {
        let close = near(lo, hi);
        let whole = Field::in_box_closed(&all, &close, &f.triangles, cell, lo, hi).map_err(failed)?;
        let own: Vec<[u32; 3]> = close.into_iter().filter(|t| keep(t)).collect();
        let own = if own.is_empty() { whole.clone() } else { only(Field::in_box_closed(&all, &own, &f.triangles, cell, lo, hi).map_err(failed)?, &whole) };
        Ok((own, whole))
    };
    let (field, whole) = part(FIELD_CELL, lo, hi, &of_head)?;
    let (body, _) = part(BODY_CELL, Vec3::new(-0.42, -0.96, -0.36), Vec3::new(0.42, 0.08, 0.32), &|t| !of_head(t))?;
    Ok(Head { origin: f.origin, skin, skin_triangles, vertices, scalp, field, body, capsules: Vec::new(), anchors, whole })
}

/// Clears the hair density of every vertex not joined to the crown through vertices that grow hair, so the inside of
/// the ears, nose and mouth stays bare.
fn from_the_top(p: &[Vec3], triangles: &[[u32; 3]], density: &mut [f32]) {
    let Some(top) = (0..p.len()).filter(|v| density[*v] > 0.0).max_by(|a, b| p[*a].y.total_cmp(&p[*b].y)) else { return };
    let mut next: Vec<Vec<u32>> = vec![Vec::new(); p.len()];
    for t in triangles {
        for k in 0..3 {
            let (a, b) = (t[k] as usize, t[(k + 1) % 3] as usize);
            if density[a] > 0.0 && density[b] > 0.0 {
                next[a].push(b as u32);
                next[b].push(a as u32);
            }
        }
    }
    let mut keep = vec![false; p.len()];
    let mut stack = vec![top];
    keep[top] = true;
    while let Some(v) = stack.pop() {
        for &u in &next[v] {
            if !std::mem::replace(&mut keep[u as usize], true) {
                stack.push(u as usize);
            }
        }
    }
    density.iter_mut().zip(keep).filter(|(_, k)| !k).for_each(|(d, _)| *d = 0.0);
}

/// The vertices `settle` watches: a base mesh's cage, or every vertex of another base.
fn watched(s: &mut Session, id: ObjectId) -> Option<Arc<Vec<[f32; 3]>>> {
    let o = s.scene.get(id).filter(|o| o.character_fits() && o.multires.is_none())?;
    let c = o.character.as_deref()?.clone();
    if c.base == fsc_core::character::ELLIE {
        return None;
    }
    let mut rest = match o.rig.as_deref().filter(|r| r.posed() && o.rig_fits()) {
        Some(rig) => rig.rest.as_ref().clone(),
        None => o.mesh.positions.clone(),
    };
    if c.mesh_base().is_some() {
        let b = of(s, &c).ok()?;
        rest.truncate(cage_count(&b));
    }
    Some(Arc::new(rest))
}

/// Notes each character's skin as it is, for `settle` to see what a step moved. Cheap once a character is known.
pub(crate) fn remember(s: &mut Session) {
    let new: Vec<ObjectId> = s.scene.objects.iter().filter(|o| o.character.is_some() && !s.bodies.settled.contains_key(&o.id)).map(|o| o.id).collect();
    for id in new {
        if let Some(rest) = watched(s, id) {
            s.bodies.settled.insert(id, rest);
        }
    }
}

/// After a step that moved a character's skin: a GNM head is held to adult proportions, a base mesh's joints and eyes
/// follow, and the brows, lashes and hair ride the skin at their roots, all in that step's undo. Returns the objects it
/// changed beside the character and, for a GNM head held back, the share of the sculpt it kept.
pub(crate) fn settle(s: &mut Session, stepped: bool) -> (Vec<ObjectId>, Option<f32>) {
    let ids: Vec<ObjectId> = s.bodies.settled.keys().copied().collect();
    let (mut touched, mut held) = (Vec::new(), None);
    for id in ids {
        let Some(mut now) = watched(s, id) else {
            s.bodies.settled.remove(&id);
            continue;
        };
        let then = s.bodies.settled.get(&id).cloned().unwrap_or_default();
        if then.len() != now.len() || *then == *now {
            s.bodies.settled.insert(id, now);
            continue;
        }
        // Moved, turned or scaled whole: what hangs under it went along already.
        let whole = |a: &[[f32; 3]], b: &[[f32; 3]]| placement(&a.iter().map(|p| Vec3::from(*p)).collect::<Vec<_>>(), &b.iter().map(|p| Vec3::from(*p)).collect::<Vec<_>>()) != Mat4::IDENTITY;
        if stepped && !whole(&then, &now) {
            let mut edits = Vec::new();
            let base = s.scene.get(id).and_then(|o| o.character.as_deref()).map(|c| c.base.clone()).unwrap_or_default();
            if base == fsc_core::character::GNM {
                if let Ok(Some((share, edit))) = crate::gnm_cmds::hold(s, id) {
                    held = Some(share);
                    edits.push(edit);
                    now = watched(s, id).unwrap_or(now);
                }
            }
            if MESH_BASES.iter().any(|(b, _)| *b == base) {
                edits.extend(follow_joints(s, id));
                edits.extend(crate::eye_cmds::follow(s, id));
            }
            edits.extend(carry_strands(s, id, &then, &now));
            edits.iter().for_each(|e| e.objects(&mut touched));
            touched.retain(|o| *o != id);
            if !edits.is_empty() {
                s.history.wrap_last(None, Some(Edit::Many { label: String::new(), edits }));
            }
        }
        s.bodies.settled.insert(id, now);
    }
    touched.sort_unstable();
    touched.dedup();
    (touched, held)
}

/// The joints of an unposed base mesh rig moved to where its sculpt puts them; a posed one takes them at its next
/// pose, so the shown mesh does not jump under a stroke.
fn follow_joints(s: &mut Session, id: ObjectId) -> Option<Edit> {
    s.scene.get(id)?.rig.as_deref().filter(|r| !r.posed())?;
    let joints = joints_now(s, id).ok()?;
    let o = s.scene.get_mut(id)?;
    let rig = o.rig.as_deref()?;
    if rig.joints.len() != joints.len() || rig.joints == joints {
        return None;
    }
    let next = Rig { pose: joints.iter().map(|j| j.rest).collect(), joints, rest: Arc::new(o.mesh.positions.clone()), ..rig.clone() };
    let old = o.rig.replace(Box::new(next));
    Some(Edit::Rig { label: String::new(), object: id, rig: old, positions: Vec::new() })
}

/// How the skin near a point moved between `then` and `now`: the moves of the nearest vertices, weighted by closeness,
/// or nothing further than `reach` from any vertex that moved.
pub(crate) struct Moves<'a> {
    then: &'a [[f32; 3]],
    now: &'a [[f32; 3]],
    cells: HashMap<[i32; 3], Vec<u32>>,
    cell: f32,
}

impl<'a> Moves<'a> {
    pub fn new(then: &'a [[f32; 3]], now: &'a [[f32; 3]], reach: f32) -> Option<Moves<'a>> {
        let (mut lo, mut hi) = (Vec3::INFINITY, Vec3::NEG_INFINITY);
        for (a, b) in then.iter().zip(now) {
            if a != b {
                lo = lo.min(Vec3::from(*a));
                hi = hi.max(Vec3::from(*a));
            }
        }
        if lo.x > hi.x {
            return None;
        }
        let (lo, hi) = (lo - Vec3::splat(2.0 * reach), hi + Vec3::splat(2.0 * reach));
        let mut out = Moves { then, now, cells: HashMap::new(), cell: reach };
        for (v, a) in then.iter().enumerate() {
            let p = Vec3::from(*a);
            if p.cmpge(lo).all() && p.cmple(hi).all() {
                out.cells.entry(out.key(p)).or_default().push(v as u32);
            }
        }
        Some(out)
    }

    fn key(&self, p: Vec3) -> [i32; 3] {
        (p / self.cell).floor().as_ivec3().to_array()
    }

    pub fn at(&self, p: Vec3) -> Vec3 {
        let k = self.key(p);
        let mut best: [(f32, u32); 4] = [(f32::INFINITY, 0); 4];
        for dx in -1..=1 {
            for dy in -1..=1 {
                for dz in -1..=1 {
                    for &v in self.cells.get(&[k[0] + dx, k[1] + dy, k[2] + dz]).into_iter().flatten() {
                        let d = Vec3::from(self.then[v as usize]).distance_squared(p);
                        if d < best[3].0 {
                            best[3] = (d, v);
                            best.sort_by(|a, b| a.0.total_cmp(&b.0));
                        }
                    }
                }
            }
        }
        let (mut sum, mut all) = (Vec3::ZERO, 0.0);
        for (d, v) in best.into_iter().filter(|b| b.0.is_finite()) {
            let w = 1.0 / (d + self.cell * self.cell * 1e-3);
            sum += (Vec3::from(self.now[v as usize]) - Vec3::from(self.then[v as usize])) * w;
            all += w;
        }
        if all > 0.0 {
            sum / all
        } else {
            Vec3::ZERO
        }
    }
}

/// Strand positions with every strand moved as the skin at its root moved; None when none did.
pub(crate) fn ride(strands: &[[f32; 3]], points: usize, moves: &Moves) -> Option<Vec<[f32; 3]>> {
    let mut out = strands.to_vec();
    let mut any = false;
    for hair in out.chunks_exact_mut(2 * points) {
        let d = moves.at((Vec3::from(hair[0]) + Vec3::from(hair[1])) * 0.5);
        if d.length_squared() > 0.0 {
            any = true;
            hair.iter_mut().for_each(|p| *p = (Vec3::from(*p) + d).to_array());
        }
    }
    any.then_some(out)
}

fn carry_strands(s: &mut Session, id: ObjectId, then: &[[f32; 3]], now: &[[f32; 3]]) -> Vec<Edit> {
    let k = units(s);
    let Some(moves) = Moves::new(then, now, 0.02 * k) else { return Vec::new() };
    let list = s.scene.get(id).and_then(|o| o.character.as_deref()).map(crate::parts_cmds::strand_objects).unwrap_or_default();
    let mut edits = Vec::new();
    for pid in list {
        let Some(o) = s.scene.get_mut(pid) else { continue };
        let Some(points) = o.material.strand_points(o.mesh.vertex_count(), o.mesh.indices.len()) else { continue };
        let posed = o.rig.as_deref().filter(|r| r.posed() && r.rest.len() == o.mesh.vertex_count()).cloned();
        let rest = posed.as_ref().map_or_else(|| o.mesh.positions.clone(), |r| r.rest.as_ref().clone());
        let Some(moved) = ride(&rest, points, &moves) else { continue };
        let old_rig = o.rig.clone();
        let shown = match posed {
            Some(r) => {
                let next = Rig { rest: Arc::new(moved), ..r };
                let shown = crate::form3d::skinned(&next, &o.mesh.indices);
                o.rig = Some(Box::new(next));
                shown
            }
            None => {
                if let Some(r) = o.rig.as_deref_mut() {
                    r.rest = Arc::new(moved.clone());
                }
                moved
            }
        };
        let positions = std::mem::replace(&mut o.mesh.positions, shown);
        o.mesh.recompute_normals();
        o.bvh.refit(&o.mesh);
        o.revision += 1;
        edits.push(Edit::Rig { label: String::new(), object: pid, rig: old_rig, positions });
    }
    edits
}
