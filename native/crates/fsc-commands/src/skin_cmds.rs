//! The saved rig: made from an Armature Spheres skeleton or a joint list, weighted by form3d's auto weights and weight
//! tools, posed joint by joint and shown through form3d's linear blend or dual quaternion skinning.

use std::sync::Arc;

use base64::Engine as _;
use fsc_core::{Object, ObjectId, Rig, RigJoint, Skinning, Xform};
use glam::{Mat4, Quat, Vec3};
use serde_json::{json, Value};

use crate::form3d;
use crate::history::Edit;
use crate::scene_cmds::summary;
use crate::sculpt_cmds::target;
use crate::{CommandError, Session};

fn bad(msg: impl Into<String>) -> CommandError {
    CommandError::new("bad_arguments", msg)
}

fn vec3(v: &Value) -> Option<Vec3> {
    let a = v.as_array().filter(|a| a.len() == 3)?;
    let p = Vec3::new(a[0].as_f64()? as f32, a[1].as_f64()? as f32, a[2].as_f64()? as f32);
    p.is_finite().then_some(p)
}

fn weight_fail(e: frg_weights::Fail) -> CommandError {
    let code = match e.code {
        "no_skin" => "no_weights",
        "locked" => "locked",
        "no_mirror" => "no_mirror",
        _ => "bad_arguments",
    };
    CommandError::new(code, e.message)
}

fn rig_of(o: &Object) -> Result<&Rig, CommandError> {
    o.rig.as_deref().ok_or_else(|| CommandError::new("no_rig", format!("object {} has no rig; create_rig makes one", o.id)))
}

fn fresh(o: &Object) -> Result<&Rig, CommandError> {
    let rig = rig_of(o)?;
    if !rig.fits(o.mesh.vertex_count()) {
        return Err(CommandError::new("rig_stale", format!("object {}'s vertex count changed since its weights were made; auto_weights weights it again", o.id)));
    }
    Ok(rig)
}

/// A copy of the rig to change; while it is unposed its rest is the mesh as it is now, so sculpting at rest carries over.
fn settled(o: &Object, rig: &Rig) -> Rig {
    let mut out = rig.clone();
    if !rig.posed() && rig.rest.len() == o.mesh.vertex_count() && rig.rest.as_slice() != o.mesh.positions.as_slice() {
        out.rest = Arc::new(o.mesh.positions.clone());
    }
    out
}

fn joint_arg(rig: &Rig, v: Option<&Value>) -> Result<Option<usize>, CommandError> {
    match v {
        None | Some(Value::Null) => Ok(None),
        Some(Value::String(name)) => match (rig.find(name), name.trim().parse::<usize>()) {
            (Some(j), _) => Ok(Some(j)),
            (None, Ok(j)) if j < rig.joints.len() => Ok(Some(j)),
            _ => Err(bad(format!("the rig has no joint named {name}; get_rig lists them"))),
        },
        Some(x) => {
            let j = x.as_u64().ok_or_else(|| bad("joint is a joint index or a joint name"))? as usize;
            if j >= rig.joints.len() {
                return Err(bad(format!("joint {j} is past the rig's {} joints", rig.joints.len())));
            }
            Ok(Some(j))
        }
    }
}

pub(crate) fn rig_state(o: &Object) -> Value {
    let Some(rig) = o.rig.as_deref() else { return Value::Null };
    let rest = rig.rest_world();
    let posed = rig.world(&rig.pose);
    let joints: Vec<Value> = rig
        .joints
        .iter()
        .enumerate()
        .map(|(i, j)| json!({"index": i, "name": j.name, "parent": j.parent, "head": posed[i].w_axis.truncate().to_array(), "rest_head": rest[i].w_axis.truncate().to_array()}))
        .collect();
    json!({
        "joints": joints,
        "skinning": rig.skinning.name(),
        "posed": rig.posed(),
        "weighted": rig.weighted(),
        "stale": !rig.fits(o.mesh.vertex_count()),
        "max_influences": rig.skin.most(),
        "vertices": rig.vertex_count(),
    })
}

/// Puts a changed rig on the object as one undo step. With `shown`, the mesh takes those positions too.
fn commit(s: &mut Session, id: ObjectId, label: &str, rig: Option<Rig>, shown: Option<Vec<[f32; 3]>>) -> Value {
    let o = s.scene.get_mut(id).expect("checked");
    let old = std::mem::replace(&mut o.rig, rig.map(Box::new));
    let mut positions = Vec::new();
    if let Some(p) = shown.filter(|p| p.len() == o.mesh.vertex_count() && p.as_slice() != o.mesh.positions.as_slice()) {
        positions = std::mem::replace(&mut o.mesh.positions, p);
        o.mesh.recompute_normals();
        o.bvh.refit(&o.mesh);
    }
    o.revision += 1;
    let reply = json!({"object": summary(o), "rig": rig_state(o)});
    s.scene.active = Some(id);
    s.history.push(Edit::Rig { label: label.to_string(), object: id, rig: old, positions });
    reply
}

fn show(rig: &Rig, o: &Object) -> Option<Vec<[f32; 3]>> {
    rig.posed().then(|| form3d::skinned(rig, &o.mesh.indices))
}

const JOINT: &str = "A joint by index (get_rig lists them) or by name.";

fn id_prop() -> Value {
    json!({"type": "integer", "minimum": 1, "description": "The object; the active object when omitted."})
}

fn joint_prop() -> Value {
    json!({"type": ["integer", "string"], "description": JOINT})
}

pub(crate) fn create_schema() -> Value {
    json!({
        "type": "object",
        "properties": {
            "id": id_prop(),
            "from": {"type": "string", "enum": ["skeleton", "joints"], "description": "skeleton: the Armature Spheres skeleton the object was built from in this session (skeleton_mesh), one joint per sphere; joints: the joints list. Default skeleton when the object has one, otherwise joints."},
            "joints": {"type": "array", "maxItems": 1024, "items": {"type": "object", "properties": {"name": {"type": "string"}, "parent": {"type": ["integer", "string", "null"], "description": "The parent's index in this list or its name; none for a root."}, "head": {"type": "array", "items": {"type": "number"}, "minItems": 3, "maxItems": 3, "description": "Where the joint sits, in scene units."}}, "required": ["name", "head"], "additionalProperties": false}, "description": "The joints for from joints."},
            "weights": {"type": "string", "enum": ["voxel", "heat", "closest", "hierarchy", "none"], "default": "voxel", "description": "Weight the mesh at once with this auto weights method, or none to leave it unweighted."},
            "max_influences": {"type": "integer", "minimum": 1, "maximum": 8, "default": 4, "description": "The most joints one vertex follows."},
            "skinning": {"type": "string", "enum": ["lbs", "dqs"], "default": "lbs", "description": "Linear blend (lbs) or dual quaternion (dqs) skinning."},
            "replace": {"type": "boolean", "default": false, "description": "Replace a rig the object already has."}
        },
        "required": [],
        "additionalProperties": false
    })
}

fn rest_for(heads: &[Vec3], parents: &[Option<u16>]) -> Vec<(Xform, [f32; 16])> {
    heads
        .iter()
        .zip(parents)
        .map(|(h, p)| {
            let t = p.map_or(*h, |p| *h - heads[p as usize]);
            (Xform { t: t.to_array(), ..Xform::default() }, Mat4::from_translation(-*h).to_cols_array())
        })
        .collect()
}

/// Joint names, heads and parents, as create_rig reads them from a skeleton or a list.
type Joints = (Vec<String>, Vec<Vec3>, Vec<Option<u16>>);

fn from_skeleton(s: &Session, id: ObjectId) -> Result<Joints, CommandError> {
    let (record, _) = crate::rig_cmds::made(s, id, "skeleton")?;
    let spheres: Vec<(Vec3, f32)> = record["spheres"].as_array().map(|a| a.iter().filter_map(|v| Some((vec3(&json!([v.get(0)?, v.get(1)?, v.get(2)?]))?, v.get(3)?.as_f64()? as f32))).collect()).unwrap_or_default();
    let links: Vec<(usize, usize)> = record["links"].as_array().map(|a| a.iter().filter_map(|l| Some((l.get(0)?.as_u64()? as usize, l.get(1)?.as_u64()? as usize))).collect()).unwrap_or_default();
    let n = spheres.len();
    if n == 0 || n > 1024 {
        return Err(CommandError::new("no_rig", "the skeleton has no spheres to make joints from"));
    }
    let mut parent: Vec<Option<u16>> = vec![None; n];
    let mut seen = vec![false; n];
    for root in 0..n {
        if seen[root] {
            continue;
        }
        seen[root] = true;
        let mut queue = std::collections::VecDeque::from([root]);
        while let Some(j) = queue.pop_front() {
            for &(a, b) in &links {
                let other = if a == j { b } else if b == j { a } else { continue };
                if other < n && !seen[other] {
                    seen[other] = true;
                    parent[other] = Some(j as u16);
                    queue.push_back(other);
                }
            }
        }
    }
    let extent = spheres.iter().map(|(p, _)| p.abs().max_element()).fold(0.0f32, f32::max).max(1e-6);
    let names = (0..n)
        .map(|j| {
            let (p, r) = spheres[j];
            if p.x.abs() <= extent * 1e-3 {
                return format!("joint{j}");
            }
            let mirror = Vec3::new(-p.x, p.y, p.z);
            let partner = (0..n).filter(|&k| k != j).min_by(|&a, &b| spheres[a].0.distance(mirror).total_cmp(&spheres[b].0.distance(mirror)));
            match partner.filter(|&k| spheres[k].0.distance(mirror) <= r.max(extent * 1e-3) * 0.5) {
                Some(k) => format!("joint{}_{}", j.min(k), if p.x > 0.0 { "l" } else { "r" }),
                None => format!("joint{j}"),
            }
        })
        .collect();
    Ok((names, spheres.iter().map(|s| s.0).collect(), parent))
}

fn from_joints(list: &[Value]) -> Result<Joints, CommandError> {
    if list.is_empty() || list.len() > 1024 {
        return Err(bad("joints needs between 1 and 1024 entries"));
    }
    let names: Vec<String> = list.iter().map(|j| j["name"].as_str().unwrap_or("").chars().take(120).collect()).collect();
    if names.iter().any(String::is_empty) {
        return Err(bad("every joint needs a name"));
    }
    if (1..names.len()).any(|i| names[..i].contains(&names[i])) {
        return Err(bad("joint names must be different"));
    }
    let heads: Vec<Vec3> = list.iter().map(|j| vec3(&j["head"]).ok_or_else(|| bad(format!("joint {} needs head [x, y, z]", j["name"])))).collect::<Result<_, _>>()?;
    let parents = list
        .iter()
        .enumerate()
        .map(|(i, j)| match &j["parent"] {
            Value::Null => Ok(None),
            Value::String(n) => names.iter().position(|x| x == n).map(|p| Some(p as u16)).ok_or_else(|| bad(format!("joint {} names parent {n}, which is not in the list", names[i]))),
            v => v.as_u64().filter(|p| (*p as usize) < list.len() && *p as usize != i).map(|p| Some(p as u16)).ok_or_else(|| bad(format!("joint {}'s parent is not an index in the list", names[i]))),
        })
        .collect::<Result<Vec<_>, _>>()?;
    Ok((names, heads, parents))
}

fn bind(rig: &mut Rig, indices: &[u32], method: &str, max_influences: usize) -> Result<Value, CommandError> {
    form3d::bind(rig, indices, method, max_influences).map_err(|(code, message)| CommandError::new(code, message))
}

pub(crate) fn create_rig(s: &mut Session, args: &Value) -> Result<Value, CommandError> {
    let id = target(s, args)?;
    let o = s.scene.get(id).expect("checked");
    if o.rig.is_some() && !args.get("replace").and_then(Value::as_bool).unwrap_or(false) {
        return Err(CommandError::new("has_rig", format!("object {id} already has a rig; pass replace to make a new one")));
    }
    let has_skeleton = o.primitive.as_ref().is_some_and(|(a, _)| a.contains("\"build\":\"skeleton\""));
    let from = args.get("from").and_then(Value::as_str).unwrap_or(if has_skeleton { "skeleton" } else { "joints" });
    let (names, heads, parents) = match from {
        "skeleton" => from_skeleton(s, id)?,
        "joints" => from_joints(args.get("joints").and_then(Value::as_array).map(Vec::as_slice).ok_or_else(|| bad("give joints, or from skeleton on an object skeleton_mesh made"))?)?,
        other => return Err(bad(format!("from is skeleton or joints, not {other}"))),
    };
    let joints: Vec<RigJoint> = rest_for(&heads, &parents).into_iter().zip(names).zip(&parents).map(|(((rest, inverse_bind), name), parent)| RigJoint { name, parent: *parent, rest, inverse_bind }).collect();
    let o = s.scene.get(id).expect("checked");
    let mut rig = Rig::new(joints, o.mesh.positions.clone());
    rig.skinning = args.get("skinning").and_then(Value::as_str).map(|m| Skinning::parse(m).ok_or_else(|| bad("skinning is lbs or dqs"))).transpose()?.unwrap_or_default();
    rig.valid().map_err(bad)?;
    let method = args.get("weights").and_then(Value::as_str).unwrap_or("voxel");
    let max = args.get("max_influences").and_then(Value::as_u64).unwrap_or(4).clamp(1, 8) as usize;
    let report = if method == "none" { Value::Null } else { bind(&mut rig, &o.mesh.indices, method, max)? };
    let mut reply = commit(s, id, "Create Rig", Some(rig), None);
    reply["weights"] = report;
    Ok(reply)
}

pub(crate) fn get_schema() -> Value {
    json!({"type": "object", "properties": {"id": id_prop()}, "required": [], "additionalProperties": false})
}

pub(crate) fn get_rig(s: &mut Session, args: &Value) -> Result<Value, CommandError> {
    let id = target(s, args)?;
    let o = s.scene.get(id).expect("checked");
    rig_of(o)?;
    Ok(json!({"id": id, "rig": rig_state(o)}))
}

pub(crate) fn delete_schema() -> Value {
    json!({"type": "object", "properties": {"id": id_prop(), "keep_pose": {"type": "boolean", "default": true, "description": "Keep the mesh as posed; false returns it to its rest shape first."}}, "required": [], "additionalProperties": false})
}

pub(crate) fn delete_rig(s: &mut Session, args: &Value) -> Result<Value, CommandError> {
    let id = target(s, args)?;
    let o = s.scene.get(id).expect("checked");
    let rig = rig_of(o)?;
    let keep = args.get("keep_pose").and_then(Value::as_bool).unwrap_or(true);
    let shown = (!keep && rig.posed() && rig.fits(o.mesh.vertex_count())).then(|| rig.rest.as_ref().clone());
    Ok(commit(s, id, "Delete Rig", None, shown))
}

pub(crate) fn auto_weights_schema() -> Value {
    json!({
        "type": "object",
        "properties": {
            "id": id_prop(),
            "method": {"type": "string", "enum": ["voxel", "heat", "closest", "hierarchy"], "default": "voxel", "description": "voxel: by distance inside the body, the default; heat: by heat diffusion over the surface; closest: the nearest bone; hierarchy: the nearest bone, blended along the chain."},
            "max_influences": {"type": "integer", "minimum": 1, "maximum": 8, "default": 4, "description": "The most joints one vertex follows."}
        },
        "required": [],
        "additionalProperties": false
    })
}

pub(crate) fn auto_weights(s: &mut Session, args: &Value) -> Result<Value, CommandError> {
    let id = target(s, args)?;
    let o = s.scene.get(id).expect("checked");
    let current = rig_of(o)?;
    let mut rig = settled(o, current);
    if !current.fits(o.mesh.vertex_count()) {
        rig.rest = Arc::new(o.mesh.positions.clone());
        rig.pose = rig.joints.iter().map(|j| j.rest).collect();
    }
    let method = args.get("method").and_then(Value::as_str).unwrap_or("voxel");
    let max = args.get("max_influences").and_then(Value::as_u64).unwrap_or(4).clamp(1, 8) as usize;
    let report = bind(&mut rig, &o.mesh.indices, method, max)?;
    let shown = show(&rig, o);
    let mut reply = commit(s, id, "Auto Weights", Some(rig), shown);
    reply["weights"] = report;
    Ok(reply)
}

fn stats(st: &frg_weights::Stats) -> Value {
    json!({"changed": st.changed, "unmatched": st.unmatched, "symmetry_before": st.symmetry_before, "symmetry_after": st.symmetry_after})
}

/// Runs one form3d weight tool on a copy of the rig and keeps the result as one step.
fn weigh(s: &mut Session, args: &Value, label: &str, run: impl FnOnce(&mut frg_core::Document, &Rig) -> Result<frg_weights::Stats, CommandError>) -> Result<Value, CommandError> {
    let id = target(s, args)?;
    let o = s.scene.get(id).expect("checked");
    let current = fresh(o)?;
    let mut rig = settled(o, current);
    let mut doc = form3d::document(&rig, &o.mesh.indices);
    let st = run(&mut doc, &rig)?;
    form3d::take_weights(&mut rig, &doc);
    let shown = show(&rig, o);
    let mut reply = commit(s, id, label, Some(rig), shown);
    reply["weights"] = stats(&st);
    Ok(reply)
}

pub(crate) fn paint_schema() -> Value {
    json!({
        "type": "object",
        "properties": {
            "id": id_prop(),
            "joint": joint_prop(),
            "points": {"type": "array", "minItems": 1, "maxItems": 4096, "items": {"type": "array", "items": {"type": "number"}, "minItems": 3, "maxItems": 3}, "description": "The stroke's path on the surface, in scene units."},
            "radius": {"type": "number", "exclusiveMinimum": 0, "description": "The brush radius, in scene units."},
            "mode": {"type": "string", "enum": ["replace", "add", "subtract", "scale", "smooth", "sharpen"], "default": "add"},
            "value": {"type": "number", "minimum": 0, "maximum": 2, "default": 0.5, "description": "The weight to paint toward (replace), add or take away, the factor for scale, or the strength for smooth and sharpen."},
            "mirror": {"type": "boolean", "default": false, "description": "Paint the mirror side's joint too (joints named with left and right, or _l and _r)."}
        },
        "required": ["joint", "points", "radius"],
        "additionalProperties": false
    })
}

pub(crate) fn paint_weights(s: &mut Session, args: &Value) -> Result<Value, CommandError> {
    let id = target(s, args)?;
    let o = s.scene.get(id).expect("checked");
    let rig = fresh(o)?;
    let joint = joint_arg(rig, args.get("joint"))?.ok_or_else(|| bad("joint is required"))?;
    let points: Vec<Vec3> = args.get("points").and_then(Value::as_array).map(|a| a.iter().map(vec3).collect::<Option<Vec<_>>>()).unwrap_or_default().ok_or_else(|| bad("points must be [[x, y, z], ...]"))?;
    if points.is_empty() {
        return Err(bad("points needs at least one point"));
    }
    let radius = args.get("radius").and_then(Value::as_f64).filter(|r| *r > 0.0 && r.is_finite()).ok_or_else(|| bad("radius must be above 0"))? as f32;
    let mode_name = args.get("mode").and_then(Value::as_str).unwrap_or("add");
    let mode = frg_weights::Mode::parse(mode_name).ok_or_else(|| bad("mode is replace, add, subtract, scale, smooth or sharpen"))?;
    let value = args.get("value").and_then(Value::as_f64).unwrap_or(0.5).clamp(0.0, 2.0) as f32;
    let mirror = args.get("mirror").and_then(Value::as_bool).unwrap_or(false);
    let (lo, hi) = points.iter().fold((Vec3::splat(f32::INFINITY), Vec3::splat(f32::NEG_INFINITY)), |(lo, hi), p| (lo.min(*p - radius), hi.max(*p + radius)));
    let (mut indices, mut falloff) = (Vec::new(), Vec::new());
    for (v, p) in o.mesh.positions.iter().enumerate() {
        let p = Vec3::from(*p);
        if p.cmplt(lo).any() || p.cmpgt(hi).any() {
            continue;
        }
        let d = if points.len() == 1 {
            p.distance(points[0])
        } else {
            points.windows(2).map(|w| {
                let ab = w[1] - w[0];
                let t = ((p - w[0]).dot(ab) / ab.length_squared().max(1e-20)).clamp(0.0, 1.0);
                (w[0] + ab * t).distance(p)
            }).fold(f32::INFINITY, f32::min)
        };
        if d < radius {
            let t = d / radius;
            indices.push(v as u32);
            falloff.push((1.0 - t * t) * (1.0 - t * t));
        }
    }
    let count = indices.len();
    let mut reply = weigh(s, args, "Paint Weights", |doc, _| {
        let targets = [frg_weights::Target { mesh: 0, indices, falloff }];
        frg_weights::stroke(doc, joint, mode, value, &targets, frg_weights::Norm::Interactive, mirror).map_err(weight_fail)
    })?;
    reply["vertices_reached"] = json!(count);
    Ok(reply)
}

pub(crate) fn smooth_schema() -> Value {
    json!({
        "type": "object",
        "properties": {
            "id": id_prop(),
            "joint": {"type": ["integer", "string", "null"], "description": "Smooth only this joint's weights; every joint when omitted."},
            "iterations": {"type": "integer", "minimum": 1, "maximum": 50, "default": 3},
            "strength": {"type": "number", "minimum": 0, "maximum": 1, "default": 0.5}
        },
        "required": [],
        "additionalProperties": false
    })
}

pub(crate) fn smooth_weights(s: &mut Session, args: &Value) -> Result<Value, CommandError> {
    let iterations = args.get("iterations").and_then(Value::as_u64).unwrap_or(3).clamp(1, 50) as usize;
    let strength = args.get("strength").and_then(Value::as_f64).unwrap_or(0.5).clamp(0.0, 1.0) as f32;
    let joint = args.get("joint").cloned();
    weigh(s, args, "Smooth Weights", |doc, rig| {
        let j = joint_arg(rig, joint.as_ref())?;
        frg_weights::smooth(doc, j, iterations, strength).map_err(weight_fail)
    })
}

pub(crate) fn mirror_schema() -> Value {
    json!({"type": "object", "properties": {"id": id_prop(), "from": {"type": "string", "enum": ["left", "right"], "default": "left", "description": "The side whose weights are copied across to the other, by joints named with left and right (or _l and _r)."}}, "required": [], "additionalProperties": false})
}

pub(crate) fn mirror_weights(s: &mut Session, args: &Value) -> Result<Value, CommandError> {
    let from_left = match args.get("from").and_then(Value::as_str).unwrap_or("left") {
        "left" => true,
        "right" => false,
        _ => return Err(bad("from is left or right")),
    };
    weigh(s, args, "Mirror Weights", |doc, _| frg_weights::mirror(doc, from_left).map_err(weight_fail))
}

pub(crate) fn normalize_schema() -> Value {
    json!({
        "type": "object",
        "properties": {
            "id": id_prop(),
            "max_influences": {"type": "integer", "minimum": 1, "maximum": 8, "description": "Also keep only this many joints a vertex, the heaviest."},
            "prune": {"type": "number", "minimum": 0, "maximum": 0.5, "description": "Also drop weights below this."}
        },
        "required": [],
        "additionalProperties": false
    })
}

pub(crate) fn normalize_weights(s: &mut Session, args: &Value) -> Result<Value, CommandError> {
    let max = args.get("max_influences").and_then(Value::as_u64).map(|m| m.clamp(1, 8) as usize);
    let prune = args.get("prune").and_then(Value::as_f64).map(|p| p.clamp(0.0, 0.5) as f32);
    weigh(s, args, "Normalize Weights", |doc, _| {
        let mut st = frg_weights::Stats::default();
        if let Some(p) = prune {
            st.changed += frg_weights::prune(doc, p).map_err(weight_fail)?.changed;
        }
        if let Some(m) = max {
            st.changed += frg_weights::limit(doc, m).map_err(weight_fail)?.changed;
        }
        st.changed += frg_weights::normalize(doc).map_err(weight_fail)?.changed;
        Ok(st)
    })
}

pub(crate) fn skinning_schema() -> Value {
    json!({"type": "object", "properties": {"id": id_prop(), "mode": {"type": "string", "enum": ["lbs", "dqs"], "description": "Linear blend (lbs), or dual quaternion (dqs), which keeps volume at twisting and bending joints."}}, "required": ["mode"], "additionalProperties": false})
}

pub(crate) fn set_skinning(s: &mut Session, args: &Value) -> Result<Value, CommandError> {
    let id = target(s, args)?;
    let mode = args.get("mode").and_then(Value::as_str).and_then(Skinning::parse).ok_or_else(|| bad("mode is lbs or dqs"))?;
    let o = s.scene.get(id).expect("checked");
    let current = fresh(o)?;
    let mut rig = settled(o, current);
    rig.skinning = mode;
    let shown = show(&rig, o);
    Ok(commit(s, id, "Skinning", Some(rig), shown))
}

pub(crate) fn reset_schema() -> Value {
    json!({"type": "object", "properties": {"id": id_prop()}, "required": [], "additionalProperties": false})
}

pub(crate) fn reset_pose(s: &mut Session, args: &Value) -> Result<Value, CommandError> {
    let id = target(s, args)?;
    let o = s.scene.get(id).expect("checked");
    let current = fresh(o)?;
    if !current.posed() {
        return Ok(json!({"object": summary(o), "rig": rig_state(o), "changed": false}));
    }
    let mut rig = current.clone();
    rig.pose = rig.joints.iter().map(|j| j.rest).collect();
    let shown = Some(rig.rest.as_ref().clone());
    Ok(commit(s, id, "Reset Pose", Some(rig), shown))
}

pub(crate) fn joint_weights_schema() -> Value {
    json!({"type": "object", "properties": {"id": id_prop(), "joint": joint_prop()}, "required": ["joint"], "additionalProperties": false})
}

pub(crate) fn joint_weights(s: &mut Session, args: &Value) -> Result<Value, CommandError> {
    let id = target(s, args)?;
    let o = s.scene.get(id).expect("checked");
    let rig = fresh(o)?;
    let joint = joint_arg(rig, args.get("joint"))?.ok_or_else(|| bad("joint is required"))?;
    let bytes: Vec<u8> = (0..rig.vertex_count()).map(|v| (rig.skin.weight(v, joint as u16).clamp(0.0, 1.0) * 255.0).round() as u8).collect();
    let reached = bytes.iter().filter(|b| **b > 0).count();
    Ok(json!({"id": id, "joint": joint, "name": rig.joints[joint].name, "vertices": bytes.len(), "reached": reached, "revision": o.revision, "weights_u8_base64": base64::engine::general_purpose::STANDARD.encode(&bytes)}))
}

/// pose_joint on an object with a rig: the joint turns about its own head by angle degrees around a world axis, and
/// the mesh follows through the rig's weights.
pub(crate) fn pose_rig_joint(s: &mut Session, id: ObjectId, args: &Value) -> Result<Value, CommandError> {
    let o = s.scene.get(id).expect("checked");
    let current = fresh(o)?;
    if !current.weighted() {
        return Err(CommandError::new("no_weights", "the rig has no weights yet; auto_weights makes them"));
    }
    let world = current.world(&current.pose);
    let joint = match (joint_arg(current, args.get("joint"))?, args.get("point").and_then(vec3)) {
        (Some(j), _) => j,
        (None, Some(p)) => (0..world.len()).min_by(|&a, &b| world[a].w_axis.truncate().distance(p).total_cmp(&world[b].w_axis.truncate().distance(p))).unwrap_or(0),
        (None, None) => return Err(bad("give joint or point")),
    };
    let axis = args.get("axis").map_or(Some(Vec3::Z), vec3).and_then(Vec3::try_normalize).ok_or_else(|| bad("axis must be [x, y, z], not zero"))?;
    let angle = args.get("angle").and_then(Value::as_f64).filter(|a| (-360.0..=360.0).contains(a)).ok_or_else(|| bad("angle is required, -360 to 360"))? as f32;
    let mut rig = settled(o, current);
    let pivot = world[joint].w_axis.truncate();
    let turn = Mat4::from_translation(pivot) * Mat4::from_quat(Quat::from_axis_angle(axis, angle.to_radians())) * Mat4::from_translation(-pivot);
    let moved = turn * world[joint];
    let local = rig.joints[joint].parent.map_or(moved, |p| world[p as usize].inverse() * moved);
    rig.pose[joint] = Xform::from_matrix(local);
    let shown = Some(form3d::skinned(&rig, &o.mesh.indices));
    let name = rig.joints[joint].name.clone();
    let mut reply = commit(s, id, "Pose Joint", Some(rig), shown);
    reply["joint"] = json!(joint);
    reply["joint_name"] = json!(name);
    Ok(reply)
}
