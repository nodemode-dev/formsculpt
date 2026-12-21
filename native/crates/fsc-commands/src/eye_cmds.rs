//! A Character's eyes: two eyeballs at the body's eye joints with the cornea's bulge, textured with frg-look's eye
//! material (procedural iris and sclera on the front-hemisphere projection), turned by a gaze in the head's frame,
//! and frg-face's eye motion generator for previews and channel exports. The eyes are ordinary objects under the
//! character; the Character keeps their material, ids, radius and gaze, and places them again whenever its rig or
//! shape changes.

use std::f32::consts::{PI, TAU};
use std::sync::Arc;

use frg_face::{EyeMotion, EyeSettings, EYE_CHANNELS};
use frg_look::eye::{eye_texture, iris_atlas, palette, palette_image, EyeLook, IrisBands};
use fsc_core::{Character, Material, Mesh, ObjectId, Texture};
use glam::{Mat4, Quat, Vec3};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

use crate::character_cmds::character_of;
use crate::history::Edit;
use crate::scene_cmds::summary;
use crate::sculpt_cmds::target;
use crate::{CommandError, Session};

const RINGS: usize = 40;
const SEGMENTS: usize = 48;
/// The cornea's sphere radius as a share of the eyeball's (7.8 mm on 12 mm).
const CORNEA_RADIUS: f32 = 0.65;
/// How far the default cornea rises beyond the eyeball, as a share of its radius.
const APEX: f32 = 0.09;
/// How far the gaze turns, yaw then pitch, in degrees either way.
const GAZE_LIMITS: [f32; 2] = [45.0, 35.0];
const RESOLUTIONS: [u32; 3] = [512, 1024, 2048];
const LEFT: [&str; 4] = ["l_eye", "eye.l", "eye_l", "lefteye"];
const RIGHT: [&str; 4] = ["r_eye", "eye.r", "eye_r", "righteye"];

fn bad(msg: impl Into<String>) -> CommandError {
    CommandError::new("bad_arguments", msg)
}

fn radius_default() -> f32 {
    12.0
}

fn resolution_default() -> u32 {
    1024
}

/// The eyes as a Character keeps them.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct Eyes {
    pub look: EyeLook,
    pub objects: [ObjectId; 2],
    #[serde(default = "radius_default")]
    pub radius_mm: f32,
    #[serde(default = "resolution_default")]
    pub resolution: u32,
    pub gaze: [[f32; 2]; 2],
}

impl Default for Eyes {
    fn default() -> Self {
        Eyes { look: EyeLook::default(), objects: [0, 0], radius_mm: radius_default(), resolution: resolution_default(), gaze: [[0.0; 2]; 2] }
    }
}

fn eyes_of(c: &Character) -> Option<Eyes> {
    if c.eyes.is_empty() {
        return None;
    }
    serde_json::from_str(&c.eyes).ok()
}

/// The eye material a character keeps, or the default with no eyes.
pub(crate) fn look_of(c: &Character) -> EyeLook {
    eyes_of(c).map(|e| e.look).unwrap_or_default()
}

fn no_eyes(id: ObjectId) -> CommandError {
    CommandError::new("no_eyes", format!("Character {id} has no eyes; add_eyes gives it a pair"))
}

/// Each eye's rest centre and radius (scene units) and how the posed head has moved it from its rest.
struct Sockets {
    centre: [Vec3; 2],
    radius: [f32; 2],
    head: [Mat4; 2],
}

/// The most forward rest point within `r` of a vertical line through `at`, between `lo` and `hi` in depth.
fn front(body: &[[f32; 3]], at: Vec3, r: f32, lo: f32, hi: f32) -> Option<f32> {
    let z = body.iter().filter(|p| (p[0] - at.x).hypot(p[1] - at.y) < r && p[2] > lo && p[2] < hi).map(|p| p[2]).fold(f32::NEG_INFINITY, f32::max);
    z.is_finite().then_some(z)
}

/// Where an eye goes on the rest body, from a first guess (the eye joint, or the face's eye marker on the lids).
/// An open socket (MPFB2's lids open onto a cavity) centres the eye over the cavity's floor with the cornea's apex
/// half a millimetre in front of the lids around it. A closed opening (MHR's lids close over a surface that stands
/// for the eyeball, about 16 mm round its eye joint) keeps the joint as the centre and makes the eyeball just larger
/// than that surface, so the surface stays inside it.
fn seat(body: &[[f32; 3]], guess: Vec3, eye_joint: bool, radius: f32, k: f32) -> (Vec3, f32) {
    let mm = 0.001 * k;
    let apex = |r: f32| r * (1.0 + APEX);
    if eye_joint {
        return match front(body, guess, 2.5 * mm, guess.z, guess.z + 30.0 * mm) {
            Some(z) => (guess, radius.max(z - guess.z + 0.3 * mm)),
            None => (guess, radius),
        };
    }
    // The opening is where a 1 mm grid round the guess sees no surface near the lids' depth but the cavity behind.
    let local: Vec<[f32; 3]> = body.iter().filter(|p| (p[0] - guess.x).hypot(p[1] - guess.y) < 20.0 * mm).copied().collect();
    let (mut open, mut lids) = (Vec::new(), Vec::new());
    for i in -16..=16 {
        for j in -16..=16 {
            let p = guess + Vec3::new(i as f32 * mm, j as f32 * mm, 0.0);
            match front(&local, p, 1.2 * mm, guess.z - 10.0 * mm, guess.z + 6.0 * mm) {
                Some(z) => lids.push(Vec3::new(p.x, p.y, z)),
                None if front(&local, p, 2.0 * mm, guess.z - 45.0 * mm, guess.z - 10.0 * mm).is_some() => open.push(p),
                None => {}
            }
        }
    }
    if open.len() >= 10 {
        let c = open.iter().copied().sum::<Vec3>() / open.len() as f32;
        let ring: Vec<f32> = lids.iter().filter(|q| (q.x - c.x).hypot(q.y - c.y) < 9.0 * mm).map(|q| q.z).collect();
        let z = if ring.is_empty() { guess.z } else { ring.iter().sum::<f32>() / ring.len() as f32 };
        return (Vec3::new(c.x, c.y, z + 0.5 * mm - apex(radius)), radius);
    }
    match front(body, guess, 2.5 * mm, guess.z - 5.0 * mm, guess.z + 30.0 * mm) {
        Some(z) => (Vec3::new(guess.x, guess.y, z + 0.5 * mm - apex(radius)), radius),
        None => (guess, radius),
    }
}

/// Each eye is seated in its socket (`seat`) and moves with its eye joint (MHR) or, on a skeleton without eye
/// joints (MPFB2's), with the head joint.
fn sockets(s: &mut Session, id: ObjectId, radius: f32) -> Result<Sockets, CommandError> {
    let o = s.scene.get(id).expect("checked");
    let rig = o.rig.as_deref().ok_or_else(|| CommandError::new("no_rig", format!("Character {id} has no rig to place eyes by")))?;
    let find = |names: &[&str]| rig.joints.iter().position(|j| names.contains(&j.name.to_ascii_lowercase().as_str()));
    let no_joints = || CommandError::new("no_eye_joints", "the character's skeleton has no eye joints or head joint to place eyes by");
    let (eye_joints, joints) = match (find(&LEFT), find(&RIGHT), find(&["head"])) {
        (Some(l), Some(r), _) => (true, [l, r]),
        (_, _, Some(h)) => (false, [h, h]),
        _ => return Err(no_joints()),
    };
    let rest = rig.rest_world();
    let posed = rig.world(&rig.pose);
    let head = joints.map(|j| posed[j] * rest[j].inverse());
    let body: Vec<[f32; 3]> = rig.rest.as_ref().clone();
    let guesses = if eye_joints {
        joints.map(|j| rest[j].w_axis.truncate())
    } else {
        let base = o.character.as_deref().map(|c| c.base.clone()).unwrap_or_default();
        let m = crate::character_cmds::model(s, &base)?;
        let kit = crate::face_cmds::kit(s, &base, &m)?;
        let mark = |name: &str| kit.face.landmarks.iter().find(|l| l.name == name).and_then(|l| body.get(l.vertex as usize)).map(|p| Vec3::from(*p));
        let (Some(l), Some(r)) = (mark("eye_l"), mark("eye_r")) else { return Err(no_joints()) };
        [l, r]
    };
    let k = crate::character_cmds::units(s);
    let seats = guesses.map(|g| seat(&body, g, eye_joints, radius, k));
    Ok(Sockets { centre: seats.map(|x| x.0), radius: seats.map(|x| x.1), head })
}

fn turn(gaze: [f32; 2]) -> Quat {
    Quat::from_rotation_y(gaze[0].to_radians()) * Quat::from_rotation_x(-gaze[1].to_radians())
}

/// The eyeball in its own frame (centre at the origin, +Z the line of sight, +X the character's left): a sphere
/// whose front within the limbus rises onto the cornea's smaller sphere, and corner UVs on frg-look's front-hemisphere
/// projection (texture radius 0.5 at 90 degrees off axis; the back half sits on that rim).
pub(crate) fn eyeball(look: &EyeLook, radius: f32) -> Mesh {
    let e = look.clamped();
    let limbus = e.cornea.size * PI;
    let (s, c) = limbus.sin_cos();
    let rc = CORNEA_RADIUS;
    let d = c - (rc * rc - s * s).max(0.0).sqrt();
    let lift = |theta: f32| -> f32 {
        if theta >= limbus {
            return 1.0;
        }
        let ct = theta.cos();
        (d * ct + (d * d * ct * ct - d * d + rc * rc).max(0.0).sqrt()).max(1.0)
    };
    let mut positions = Vec::with_capacity(2 + (RINGS - 1) * SEGMENTS);
    let mut uv = Vec::with_capacity(positions.capacity());
    let mut put = |theta: f32, phi: f32| {
        let dir = Vec3::new(theta.sin() * phi.cos(), theta.sin() * phi.sin(), theta.cos());
        positions.push((dir * lift(theta) * radius).to_array());
        let r = (theta / PI).min(0.5);
        uv.push([0.5 + r * phi.cos(), 0.5 + r * phi.sin()]);
    };
    put(0.0, 0.0);
    for i in 1..RINGS {
        let theta = PI * i as f32 / RINGS as f32;
        for j in 0..SEGMENTS {
            put(theta, TAU * j as f32 / SEGMENTS as f32);
        }
    }
    put(PI, 0.0);
    let ring = |i: usize, j: usize| (1 + (i - 1) * SEGMENTS + j % SEGMENTS) as u32;
    let back = (positions.len() - 1) as u32;
    let mut indices = Vec::with_capacity(6 * RINGS * SEGMENTS);
    for j in 0..SEGMENTS {
        indices.extend([0, ring(1, j), ring(1, j + 1)]);
    }
    for i in 1..RINGS - 1 {
        for j in 0..SEGMENTS {
            let (a, b, c, d) = (ring(i, j), ring(i, j + 1), ring(i + 1, j + 1), ring(i + 1, j));
            indices.extend([a, d, c, a, c, b]);
        }
    }
    for j in 0..SEGMENTS {
        indices.extend([back, ring(RINGS - 1, j + 1), ring(RINGS - 1, j)]);
    }
    let corners: Vec<[f32; 2]> = indices.iter().map(|&v| uv[v as usize]).collect();
    let mut mesh = Mesh::new(positions, indices);
    mesh.uvs = corners;
    mesh
}

/// The eye texture as paint: colour from frg-look (linear RGB), a glossy cornea over the iris and a softer sclera.
pub(crate) fn texture(s: &mut Session, look: &EyeLook, size: usize, mesh: &Mesh) -> Texture {
    let e = look.clamped();
    let key = (e.seed, e.iris.pattern, size);
    let bands = match &s.bodies.iris {
        Some((k, b)) if *k == key => b.clone(),
        _ => {
            let b = Arc::new(IrisBands::new(e.seed, e.iris.pattern, (size / 2).max(64), (size / 8).max(16)));
            s.bodies.iris = Some((key, b.clone()));
            b
        }
    };
    let atlas = iris_atlas(&bands, &e.iris);
    let img = eye_texture(&e, &atlas, size);
    let mut t = Texture::blank(size);
    let px = size as f32;
    for y in 0..size {
        for x in 0..size {
            let p = img.pixel(x, y);
            let r = ((x as f32 + 0.5) / px - 0.5).hypot((y as f32 + 0.5) / px - 0.5);
            let rough = if r < e.cornea.size { 0.04 } else { 0.32 };
            t.texels[y * size + x] = [p[0], p[1], p[2], rough, 0.0, 1.0, 0.0];
        }
    }
    t.mark_interior(mesh);
    t
}

/// Eye `e` at its seat, turned by `gaze`, in scene space.
fn place(look: &EyeLook, sk: &Sockets, e: usize, gaze: [f32; 2]) -> Vec<[f32; 3]> {
    let m = frame(sk, e, gaze);
    eyeball(look, sk.radius[e]).positions.iter().map(|p| m.transform_point3(Vec3::from(*p)).to_array()).collect()
}

fn frame(sk: &Sockets, e: usize, gaze: [f32; 2]) -> Mat4 {
    sk.head[e] * Mat4::from_rotation_translation(turn(gaze), sk.centre[e])
}

fn radius_units(s: &mut Session, eyes: &Eyes) -> f32 {
    eyes.radius_mm / 1000.0 * crate::character_cmds::units(s)
}

/// Puts new positions (and with `mesh`, new geometry) on an eye object and returns the step that undoes it.
fn move_eye(s: &mut Session, id: ObjectId, positions: Vec<[f32; 3]>) -> Option<Edit> {
    let o = s.scene.get_mut(id)?;
    if o.mesh.vertex_count() != positions.len() || o.mesh.positions == positions {
        return None;
    }
    let mut mesh = o.mesh.clone();
    mesh.positions = positions;
    mesh.recompute_normals();
    let mask = o.mask.clone();
    let (old, old_mask) = o.replace_mesh(mesh, mask);
    Some(Edit::Topology { label: String::new(), object: id, mesh: old, mask: old_mask })
}

/// The steps that place a character's eyes where its rig and gaze now put them; none without eyes, or for eye
/// objects deleted or remeshed since.
fn follow(s: &mut Session, id: ObjectId) -> Vec<Edit> {
    let Some(o) = s.scene.get(id) else { return Vec::new() };
    let Some(eyes) = o.character.as_deref().and_then(eyes_of) else { return Vec::new() };
    let radius = radius_units(s, &eyes);
    let Ok(sk) = sockets(s, id, radius) else { return Vec::new() };
    let mut out = Vec::new();
    for e in 0..2 {
        let positions = place(&eyes.look, &sk, e, eyes.gaze[e]);
        out.extend(move_eye(s, eyes.objects[e], positions));
    }
    out
}

/// A step on a character with the steps that move its eyes and parts after it, as one undo step; `reshaped` when
/// the body itself changed, so the parts grown on it grow again.
pub(crate) fn with_eyes(s: &mut Session, id: ObjectId, step: Edit, reshaped: bool) -> Edit {
    let mut moved = follow(s, id);
    moved.extend(crate::parts_cmds::follow(s, id, reshaped));
    if moved.is_empty() {
        return step;
    }
    let label = step.label();
    let mut edits = vec![step];
    edits.extend(moved);
    Edit::Many { label, edits }
}

/// The eyes as get_character reports them: material, objects (null when deleted), radius, resolution and gaze.
pub(crate) fn state(s: &Session, c: &Character) -> Value {
    let Some(eyes) = eyes_of(c) else { return Value::Null };
    let objects: Vec<Value> = eyes.objects.iter().map(|&i| if s.scene.get(i).is_some() { json!(i) } else { Value::Null }).collect();
    json!({"look": eyes.look, "objects": objects, "radius_mm": eyes.radius_mm, "resolution": eyes.resolution, "gaze": {"left": eyes.gaze[0], "right": eyes.gaze[1]}})
}

/// The character's eyes record swapped for `next`, as an undo step that puts the old record back.
fn keep(s: &mut Session, id: ObjectId, label: &str, next: &Eyes) -> Edit {
    let o = s.scene.get_mut(id).expect("checked");
    let old = o.character.clone();
    if let Some(c) = o.character.as_deref_mut() {
        c.eyes = serde_json::to_string(next).unwrap_or_default();
    }
    o.revision += 1;
    Edit::Character { label: label.to_string(), object: id, character: old, rig: o.rig.clone(), positions: Vec::new() }
}

fn merged(look: &EyeLook, v: &Value) -> Result<EyeLook, CommandError> {
    let mut base = serde_json::to_value(look).unwrap_or(Value::Null);
    fn merge(into: &mut Value, from: &Value) {
        match (into, from) {
            (Value::Object(a), Value::Object(b)) => {
                for (k, x) in b {
                    merge(a.entry(k.clone()).or_insert(Value::Null), x);
                }
            }
            (slot, x) => *slot = x.clone(),
        }
    }
    merge(&mut base, v);
    let out: EyeLook = serde_json::from_value(base).map_err(|e| bad(format!("the eye material is not readable: {e}")))?;
    Ok(out.clamped())
}

fn look_schema() -> Value {
    let pair = json!({"type": "array", "items": {"type": "number", "minimum": 0, "maximum": 1}, "minItems": 2, "maxItems": 2});
    let rgb = json!({"type": "array", "items": {"type": "number", "minimum": 0, "maximum": 1}, "minItems": 3, "maxItems": 3});
    json!({
        "type": "object",
        "properties": {
            "iris": {"type": "object", "properties": {
                "rotation_deg": {"type": "number"},
                "primary": pair.clone(), "secondary": pair,
                "blend": {"type": "number", "minimum": 0, "maximum": 1},
                "blend_softness": {"type": "number", "minimum": 0, "maximum": 1},
                "shadow_detail": {"type": "number", "minimum": 0, "maximum": 1},
                "limbal_ring_size": {"type": "number", "minimum": 0.6, "maximum": 0.85},
                "limbal_ring_softness": {"type": "number", "minimum": 0.02, "maximum": 0.15},
                "saturation": {"type": "number", "minimum": 0, "maximum": 4},
                "pattern": {"type": "integer", "minimum": 0, "maximum": 3},
                "blend_method": {"type": "string", "enum": ["radial", "sectoral", "speckled"]}
            }, "additionalProperties": false, "description": "primary and secondary are places on the iris palette (iris_palette): u from slate blue through sage and hazel to warm brown, v from dark to light."},
            "pupil": {"type": "object", "properties": {"dilation": {"type": "number", "minimum": 0.85, "maximum": 1.2}, "feather": {"type": "number", "minimum": 0, "maximum": 0.5}}, "additionalProperties": false},
            "cornea": {"type": "object", "properties": {"size": {"type": "number", "minimum": 0.145, "maximum": 0.185}, "limbus_softness": {"type": "number", "minimum": 0.03, "maximum": 0.15}}, "additionalProperties": false},
            "sclera": {"type": "object", "properties": {
                "rotation_deg": {"type": "number"},
                "transmission_spread": {"type": "number", "minimum": 0.03, "maximum": 0.2},
                "vascularity": {"type": "number", "minimum": 0, "maximum": 2},
                "coverage": {"type": "number", "minimum": 0.1, "maximum": 0.4},
                "tint": rgb.clone(), "vessel_tint": rgb
            }, "additionalProperties": false},
            "seed": {"type": "integer", "minimum": 0, "maximum": 4294967295u64}
        },
        "additionalProperties": false
    })
}

pub(crate) fn add_schema() -> Value {
    json!({
        "type": "object",
        "properties": {
            "id": {"type": "integer", "minimum": 1, "description": "Character object id; the active object when omitted."},
            "radius_mm": {"type": "number", "minimum": 9, "maximum": 14, "default": 12, "description": "The eyeball's radius; the cornea rises about 1 mm more."},
            "resolution": {"type": "integer", "enum": RESOLUTIONS, "default": 1024, "description": "Texture side of each eye."},
            "look": look_schema()
        },
        "required": [],
        "additionalProperties": false
    })
}

fn resolution_arg(v: Option<&Value>, default: u32) -> Result<u32, CommandError> {
    match v.filter(|v| !v.is_null()) {
        None => Ok(default),
        Some(v) => v.as_u64().map(|n| n as u32).filter(|n| RESOLUTIONS.contains(n)).ok_or_else(|| bad("resolution is 512, 1024 or 2048")),
    }
}

/// Gives a Character two eyes: textured eyeballs at its eye joints, under it in the scene, as one undo step.
pub(crate) fn add(s: &mut Session, args: &Value) -> Result<Value, CommandError> {
    let started = fsc_core::time::Instant::now();
    let id = target(s, args)?;
    let o = s.scene.get(id).expect("checked");
    let c = character_of(o)?;
    if let Some(e) = eyes_of(c) {
        if e.objects.iter().any(|&i| s.scene.get(i).is_some()) {
            return Err(CommandError::new("has_eyes", format!("Character {id} has eyes already (objects {} and {}); set_eye_material changes them", e.objects[0], e.objects[1])));
        }
    }
    let radius_mm = args.get("radius_mm").and_then(Value::as_f64).map_or(12.0, |r| r as f32);
    if !(9.0..=14.0).contains(&radius_mm) {
        return Err(bad("radius_mm is from 9 to 14"));
    }
    let resolution = resolution_arg(args.get("resolution"), 1024)?;
    let look = match args.get("look").filter(|v| !v.is_null()) {
        Some(v) => merged(&EyeLook::default(), v)?,
        None => EyeLook::default(),
    };
    let mut eyes = Eyes { look, radius_mm, resolution, ..Default::default() };
    let k = crate::character_cmds::units(s);
    let sk = sockets(s, id, radius_mm / 1000.0 * k)?;
    let local = eyeball(&eyes.look, radius_mm / 1000.0 * k);
    let tex = texture(s, &eyes.look, resolution as usize, &local);
    let mut edits = Vec::new();
    for (e, base) in ["Left Eye", "Right Eye"].into_iter().enumerate() {
        let mut mesh = local.clone();
        mesh.positions = place(&eyes.look, &sk, e, [0.0; 2]);
        mesh.recompute_normals();
        let name = s.scene.unique_name(base);
        let eid = s.scene.add(name, mesh);
        let index = s.scene.index_of(eid).expect("just added");
        let _ = s.scene.set_parent(eid, Some(id));
        let eo = s.scene.get_mut(eid).expect("just added");
        eo.texture = Some(Texture { revision: eo.revision + 1, ..tex.clone() });
        eo.material = Material { subsurface: 0.2, subsurface_color: [0.9, 0.45, 0.4], subsurface_radius: 0.004 * k, smooth: Some(true), ..Material::default() };
        eo.revision += 1;
        eyes.objects[e] = eid;
        edits.push(Edit::Add { id: eid, index, parked: None });
    }
    edits.push(keep(s, id, "Add Eyes", &eyes));
    s.history.push(Edit::Many { label: "Add Eyes".into(), edits });
    s.scene.active = Some(id);
    let objects: Vec<Value> = eyes.objects.iter().filter_map(|&i| s.scene.get(i).map(summary)).collect();
    let fitted = sk.radius.map(|r| (r / k * 10000.0).round() / 10.0);
    Ok(json!({"id": id, "eyes": objects, "radius_mm": radius_mm, "fitted_radius_mm": fitted, "resolution": resolution, "ms": started.elapsed().as_millis()}))
}

pub(crate) fn material_schema() -> Value {
    let mut schema = look_schema();
    let p = schema["properties"].as_object_mut().expect("object");
    p.insert("id".into(), json!({"type": "integer", "minimum": 1, "description": "Character object id (or one of its eyes); the active object when omitted."}));
    p.insert("reset".into(), json!({"type": "boolean", "default": false, "description": "Start from the default material instead of the eyes' own."}));
    p.insert("resolution".into(), json!({"type": "integer", "enum": RESOLUTIONS, "description": "A new texture side for each eye."}));
    schema
}

/// The character an id names, or the character whose eye it is.
fn owner(s: &Session, id: ObjectId) -> ObjectId {
    if s.scene.get(id).is_some_and(|o| o.character.is_some()) {
        return id;
    }
    s.scene
        .objects
        .iter()
        .find(|o| o.character.as_deref().and_then(eyes_of).is_some_and(|e| e.objects.contains(&id)))
        .map_or(id, |o| o.id)
}

/// Changes the eyes' material: the given fields over the current ones (or the defaults), clamped to their ranges;
/// both eyes are textured again and their corneas reshaped, as one undo step.
pub(crate) fn material(s: &mut Session, args: &Value) -> Result<Value, CommandError> {
    let started = fsc_core::time::Instant::now();
    let id = owner(s, target(s, args)?);
    let c = character_of(s.scene.get(id).expect("checked"))?;
    let mut eyes = eyes_of(c).ok_or_else(|| no_eyes(id))?;
    let mut fields = args.clone();
    if let Some(m) = fields.as_object_mut() {
        for k in ["id", "reset", "resolution"] {
            m.remove(k);
        }
    }
    let from = if args.get("reset").and_then(Value::as_bool).unwrap_or(false) { EyeLook::default() } else { eyes.look };
    eyes.look = merged(&from, &fields)?;
    eyes.resolution = resolution_arg(args.get("resolution"), eyes.resolution)?;
    let radius = radius_units(s, &eyes);
    let sk = sockets(s, id, radius)?;
    let local = eyeball(&eyes.look, radius);
    let tex = texture(s, &eyes.look, eyes.resolution as usize, &local);
    let mut edits = Vec::new();
    for e in 0..2 {
        let eid = eyes.objects[e];
        let positions = place(&eyes.look, &sk, e, eyes.gaze[e]);
        let Some(eo) = s.scene.get_mut(eid) else { continue };
        if eo.mesh.vertex_count() != positions.len() {
            continue;
        }
        let old = eo.texture.replace(Texture { revision: eo.revision + 1, ..tex.clone() });
        eo.revision += 1;
        edits.push(Edit::TextureState { label: String::new(), object: eid, texture: old });
        edits.extend(move_eye(s, eid, positions));
    }
    edits.push(keep(s, id, "Eye Material", &eyes));
    s.history.push(Edit::Many { label: "Eye Material".into(), edits });
    Ok(json!({"id": id, "look": eyes.look, "resolution": eyes.resolution, "ms": started.elapsed().as_millis()}))
}

pub(crate) fn palette_schema() -> Value {
    json!({
        "type": "object",
        "properties": {
            "width": {"type": "integer", "minimum": 8, "maximum": 512, "default": 160},
            "height": {"type": "integer", "minimum": 8, "maximum": 512, "default": 96},
            "at": {"type": "array", "items": {"type": "number", "minimum": 0, "maximum": 1}, "minItems": 2, "maxItems": 2, "description": "A place [u, v] on the palette to read the colour of."}
        },
        "required": [],
        "additionalProperties": false
    })
}

fn srgb(x: f32) -> u8 {
    let x = x.clamp(0.0, 1.0);
    let e = if x <= 0.003_130_8 { 12.92 * x } else { 1.055 * x.powf(1.0 / 2.4) - 0.055 };
    (e * 255.0).round() as u8
}

/// The 2D iris palette as a PNG (u across from slate blue through sage and hazel to warm brown, brightness rising
/// upwards), and the colour at a place on it.
pub(crate) fn iris_palette(_: &mut Session, args: &Value) -> Result<Value, CommandError> {
    let w = args.get("width").and_then(Value::as_u64).unwrap_or(160).clamp(8, 512) as usize;
    let h = args.get("height").and_then(Value::as_u64).unwrap_or(96).clamp(8, 512) as usize;
    let img = palette_image(w, h);
    let pixels: Vec<[u8; 4]> = (0..w * h).map(|i| [srgb(img.data[3 * i]), srgb(img.data[3 * i + 1]), srgb(img.data[3 * i + 2]), 255]).collect();
    let png = fsc_paint::png_rgba_rect(w, h, &pixels).map_err(|e| CommandError::new("encode_failed", e))?;
    let mut out = json!({"width": w, "height": h, "png_base64": base64::Engine::encode(&base64::engine::general_purpose::STANDARD, &png)});
    if let Some(a) = args.get("at").and_then(Value::as_array).filter(|a| a.len() == 2) {
        let (u, v) = (a[0].as_f64().unwrap_or(0.5) as f32, a[1].as_f64().unwrap_or(0.5) as f32);
        let c = palette(u, v);
        out["at"] = json!({"u": u, "v": v, "linear": c, "hex": format!("#{:02x}{:02x}{:02x}", srgb(c[0]), srgb(c[1]), srgb(c[2]))});
    }
    Ok(out)
}

pub(crate) fn gaze_schema() -> Value {
    let pair = json!({"type": "array", "items": {"type": "number"}, "minItems": 2, "maxItems": 2});
    json!({
        "type": "object",
        "properties": {
            "id": {"type": "integer", "minimum": 1, "description": "Character object id (or one of its eyes); the active object when omitted."},
            "yaw": {"type": "number", "minimum": -45, "maximum": 45, "description": "Degrees toward the character's left, both eyes."},
            "pitch": {"type": "number", "minimum": -35, "maximum": 35, "description": "Degrees up, both eyes."},
            "left": pair.clone(),
            "right": pair,
            "target": {"type": "array", "items": {"type": "number"}, "minItems": 3, "maxItems": 3, "description": "A scene point both eyes turn to (each eye on its own line, so near points converge)."},
            "preview": {"type": "boolean", "default": false, "description": "Move the eyes for a preview only: no undo step and the kept gaze stays, so a later preview call with it puts them back."}
        },
        "required": [],
        "additionalProperties": false
    })
}

fn pair_arg(v: Option<&Value>) -> Result<Option<[f32; 2]>, CommandError> {
    let Some(v) = v.filter(|v| !v.is_null()) else { return Ok(None) };
    let a = v.as_array().filter(|a| a.len() == 2).ok_or_else(|| bad("an eye's gaze is [yaw, pitch] in degrees"))?;
    let (y, p) = (a[0].as_f64().unwrap_or(f64::NAN) as f32, a[1].as_f64().unwrap_or(f64::NAN) as f32);
    if !(y.is_finite() && p.is_finite()) {
        return Err(bad("an eye's gaze is [yaw, pitch] in degrees"));
    }
    Ok(Some([y, p]))
}

fn limit(g: [f32; 2]) -> [f32; 2] {
    [g[0].clamp(-GAZE_LIMITS[0], GAZE_LIMITS[0]), g[1].clamp(-GAZE_LIMITS[1], GAZE_LIMITS[1])]
}

/// Each eye's [yaw, pitch] toward a scene point, in its head's rest frame.
fn toward(sk: &Sockets, point: Vec3) -> [[f32; 2]; 2] {
    std::array::from_fn(|e| {
        let d = sk.head[e].inverse().transform_point3(point) - sk.centre[e];
        limit([d.x.atan2(d.z).to_degrees(), d.y.atan2(d.x.hypot(d.z)).to_degrees()])
    })
}

/// Turns the eyes: both by yaw and pitch, each by its own pair, or toward a point; one undo step unless a preview.
pub(crate) fn gaze(s: &mut Session, args: &Value) -> Result<Value, CommandError> {
    let id = owner(s, target(s, args)?);
    let c = character_of(s.scene.get(id).expect("checked"))?;
    let mut eyes = eyes_of(c).ok_or_else(|| no_eyes(id))?;
    let radius = radius_units(s, &eyes);
    let sk = sockets(s, id, radius)?;
    let mut g = eyes.gaze;
    let num = |k: &str| args.get(k).and_then(Value::as_f64).map(|x| x as f32).filter(|x| x.is_finite());
    if num("yaw").is_some() || num("pitch").is_some() {
        g = [[num("yaw").unwrap_or(g[0][0]), num("pitch").unwrap_or(g[0][1])]; 2];
    }
    if let Some(l) = pair_arg(args.get("left"))? {
        g[0] = l;
    }
    if let Some(r) = pair_arg(args.get("right"))? {
        g[1] = r;
    }
    if let Some(p) = args.get("target").and_then(Value::as_array).filter(|a| a.len() == 3) {
        let v: Vec<f32> = p.iter().filter_map(Value::as_f64).map(|x| x as f32).collect();
        if v.len() != 3 || v.iter().any(|x| !x.is_finite()) {
            return Err(bad("target is [x, y, z]"));
        }
        g = toward(&sk, Vec3::new(v[0], v[1], v[2]));
    }
    let g = [limit(g[0]), limit(g[1])];
    let preview = args.get("preview").and_then(Value::as_bool).unwrap_or(false);
    let mut edits = Vec::new();
    for (e, turn_to) in g.iter().enumerate() {
        let positions = place(&eyes.look, &sk, e, *turn_to);
        edits.extend(move_eye(s, eyes.objects[e], positions));
    }
    if !preview {
        eyes.gaze = g;
        edits.push(keep(s, id, "Gaze", &eyes));
        s.history.push(Edit::Many { label: "Gaze".into(), edits });
    }
    Ok(json!({"id": id, "gaze": {"left": g[0], "right": g[1]}, "preview": preview}))
}

pub(crate) fn motion_schema() -> Value {
    json!({
        "type": "object",
        "properties": {
            "id": {"type": "integer", "minimum": 1, "description": "Character object id; the active object when omitted. Needed for target; without eyes on it the motion is still made."},
            "seconds": {"type": "number", "minimum": 0.5, "maximum": 120, "default": 8},
            "fps": {"type": "integer", "minimum": 5, "maximum": 120, "default": 30},
            "seed": {"type": "integer", "minimum": 0, "default": 1},
            "settings": {"type": "object", "description": "frg-face's eye motion settings over its defaults: direction [yaw, pitch], range [yaw, up, down], fixation [min, max] s, look_away [min, max] s, look_away_chance, look_away_size [min, max] deg, scatter, micro_interval, micro_size, micro_decay, drift, blink_gap, blink_mean, blink_max, double_blink, partial_blink, gaze_blink, widen, relax, squint, cheek, pupil, hippus."},
            "target": {"type": "array", "items": {"type": "number"}, "minItems": 3, "maxItems": 3, "description": "A scene point to follow instead of idle looking (pursuit with catch-up saccades)."},
            "channels": {"type": "boolean", "default": false, "description": "Give each frame's twelve channels per eye too."},
            "path": {"type": "string", "description": "Also write every frame to this .csv file: time, then per eye yaw, pitch, pupil and the twelve channels."}
        },
        "required": [],
        "additionalProperties": false
    })
}

/// Seeded eye motion from frg-face's generator: fixations, look-aways, saccades, micro-saccades, drift, blinks and
/// pupil, framed at `fps`, for the window's preview (set_gaze with preview) and as channels for other apps.
pub(crate) fn motion(s: &mut Session, args: &Value) -> Result<Value, CommandError> {
    let seconds = args.get("seconds").and_then(Value::as_f64).unwrap_or(8.0).clamp(0.5, 120.0);
    let fps = args.get("fps").and_then(Value::as_u64).unwrap_or(30).clamp(5, 120);
    let seed = args.get("seed").and_then(Value::as_u64).unwrap_or(1);
    let settings: EyeSettings = match args.get("settings").filter(|v| !v.is_null()) {
        Some(v) => {
            let mut base = serde_json::to_value(EyeSettings::default()).unwrap_or(Value::Null);
            if let (Some(b), Some(o)) = (base.as_object_mut(), v.as_object()) {
                for (k, x) in o {
                    if !b.contains_key(k) {
                        return Err(bad(format!("there is no eye motion setting {k}")));
                    }
                    b.insert(k.clone(), x.clone());
                }
            }
            serde_json::from_value(base).map_err(|e| bad(format!("the eye motion settings are not readable: {e}")))?
        }
        None => EyeSettings::default(),
    };
    let mut gen = EyeMotion::new(seed, settings);
    let mut id = None;
    if let Some(p) = args.get("target").and_then(Value::as_array).filter(|a| a.len() == 3) {
        let v: Vec<f32> = p.iter().filter_map(Value::as_f64).map(|x| x as f32).collect();
        if v.len() != 3 {
            return Err(bad("target is [x, y, z]"));
        }
        let cid = owner(s, target(s, args)?);
        let radius = character_of(s.scene.get(cid).expect("checked"))?.clone();
        let radius = eyes_of(&radius).unwrap_or_default();
        let radius = radius_units(s, &radius);
        let sk = sockets(s, cid, radius)?;
        let k = crate::character_cmds::units(s);
        let rest = sk.head[0].inverse().transform_point3(Vec3::new(v[0], v[1], v[2]));
        gen.follow((rest / k).to_array(), [(sk.centre[0] / k).to_array(), (sk.centre[1] / k).to_array()]);
        id = Some(cid);
    } else if let Ok(t) = target(s, args) {
        id = Some(owner(s, t));
    }
    let channels = args.get("channels").and_then(Value::as_bool).unwrap_or(false);
    let n = (seconds * fps as f64).round() as usize + 1;
    let dt = 1.0 / fps as f64;
    let mut frames = Vec::with_capacity(n);
    let mut csv = String::from("time");
    for side in ["left", "right"] {
        for c in ["yaw", "pitch", "pupil"].iter().chain(EYE_CHANNELS.iter()) {
            csv.push_str(&format!(",{side}_{c}"));
        }
    }
    csv.push('\n');
    let mut blinks = 0;
    let mut closed = false;
    for i in 0..n {
        let f = if i == 0 { gen.advance(0.0) } else { gen.advance(dt) };
        let lid = f.eyes[0].channels[4];
        if lid > 0.8 && !closed {
            blinks += 1;
        }
        closed = lid > 0.8;
        let eye = |e: usize| {
            let st = &f.eyes[e];
            let mut v = json!({"yaw": (st.yaw * 100.0).round() / 100.0, "pitch": (st.pitch * 100.0).round() / 100.0, "pupil": (st.pupil * 1000.0).round() / 1000.0});
            if channels {
                v["channels"] = json!(st.channels.map(|c| (c * 1000.0).round() / 1000.0));
            }
            v
        };
        frames.push(json!({"t": (f.t * 1000.0).round() / 1000.0, "left": eye(0), "right": eye(1)}));
        csv.push_str(&format!("{:.4}", f.t));
        for st in &f.eyes {
            csv.push_str(&format!(",{:.3},{:.3},{:.4}", st.yaw, st.pitch, st.pupil));
            for c in st.channels {
                csv.push_str(&format!(",{c:.4}"));
            }
        }
        csv.push('\n');
    }
    let mut out = json!({"id": id, "seed": seed, "fps": fps, "seconds": seconds, "frames": frames, "blinks": blinks, "channel_names": EYE_CHANNELS});
    if let Some(path) = args.get("path").and_then(Value::as_str) {
        if !path.to_ascii_lowercase().ends_with(".csv") {
            return Err(bad("the eye motion is written as a .csv file"));
        }
        std::fs::write(path, &csv).map_err(|e| CommandError::new("io_failed", format!("could not write {path}: {e}")))?;
        out["path"] = json!(path);
        out["bytes"] = json!(csv.len());
    }
    Ok(out)
}
