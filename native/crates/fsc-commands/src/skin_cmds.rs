//! The saved rig: made from an Armature Spheres skeleton or a joint list, weighted by form3d's auto weights and weight
//! tools, posed joint by joint and shown through form3d's linear blend or dual quaternion skinning.

use std::sync::Arc;

use base64::Engine as _;
use fsc_core::{Object, ObjectId, Rig, RigJoint, Skinning, Xform};
use fsc_sculpt::{BrushKind, BrushSettings, Stroke};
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
    if !o.rig_fits() {
        return Err(CommandError::new("rig_stale", format!("object {}'s vertex count changed since its weights were made; auto_weights weights it again", o.id)));
    }
    Ok(rig)
}

/// A copy of the rig to change. Unposed, its rest is the mesh as it is now, so sculpting at rest carries over; posed,
/// whatever moved the shown mesh since the last pose is carried back to the rest (`carried`), so it survives the next one.
fn settled(o: &Object, rig: &Rig) -> Rig {
    let mut out = rig.clone();
    if !rig.posed() {
        if rig.rest.as_slice() != o.mesh.positions.as_slice() {
            out.rest = Arc::new(o.mesh.positions.clone());
        }
    } else if let Some(rest) = carried(o, rig) {
        out.rest = Arc::new(rest);
    }
    out
}

/// The rig at the shown level: its weights carried up the subdivision levels, for skinning the shown mesh.
fn at_level(o: &Object, rig: &Rig) -> Option<Rig> {
    Some(Rig { skin: o.shown_skin(rig)?, ..rig.clone() })
}

/// A posed rig's rest with what moved the shown mesh off the skinned rest carried back: each moved vertex's offset goes
/// through the inverse of the linear part of its own skinning (form3d's deformer gives the forward map). None when
/// nothing moved or the rig does not fit. A vertex whose skinning cannot be inverted (its weights cancel out) keeps the
/// offset as it is.
pub(crate) fn carried(o: &Object, rig: &Rig) -> Option<Vec<[f32; 3]>> {
    let view = at_level(o, rig)?;
    let n = o.mesh.vertex_count();
    if !view.weighted() || view.rest.len() != n {
        return None;
    }
    let expected = form3d::skinned(&view, &o.mesh.indices);
    let size = o.mesh.bounds().extent().length().max(1e-6);
    let moved: Vec<u32> = (0..n as u32).filter(|&v| Vec3::from(expected[v as usize]).distance(Vec3::from(o.mesh.positions[v as usize])) > size * 1e-6).collect();
    if moved.is_empty() {
        return None;
    }
    let parts = form3d::linear_parts(&view, &moved, size);
    let mut rest = view.rest.as_ref().clone();
    for (k, &v) in moved.iter().enumerate() {
        let d = Vec3::from(o.mesh.positions[v as usize]) - Vec3::from(expected[v as usize]);
        let m = parts[k];
        let back = if m.determinant().abs() > 1e-6 { m.inverse() * d } else { d };
        rest[v as usize] = (Vec3::from(rest[v as usize]) + back).to_array();
    }
    Some(rest)
}

/// The rig an export writes for an object: at the shown level, with anything sculpted while posed carried back.
pub(crate) fn export_rig(o: &Object) -> Option<Rig> {
    let mut rig = o.shown_rig()?;
    if rig.posed() {
        if let Some(rest) = carried(o, o.rig.as_deref()?) {
            rig.rest = Arc::new(rest);
        }
    }
    Some(rig)
}

/// The rig with its rest and triangles on the lowest level, where weights are made and edited.
fn base_rig(o: &Object, rig: &Rig) -> (Rig, Vec<u32>) {
    match o.multires.as_ref().filter(|m| m.current > 0) {
        Some(m) => (Rig { rest: Arc::new(m.levels[0].mesh.positions.clone()), ..rig.clone() }, m.levels[0].mesh.indices.clone()),
        None => (rig.clone(), o.mesh.indices.clone()),
    }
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
        "stale": !o.rig_fits(),
        "max_influences": rig.skin.most(),
        "vertices": rig.skin.vertex_count(),
        "mirror": rig.joints.iter().any(|j| j.name.ends_with("_l") || j.name.ends_with("_r") || j.name.to_ascii_lowercase().contains("left") || j.name.to_ascii_lowercase().contains("right")),
    })
}

/// Puts a changed rig on the object as one undo step. With `shown`, the mesh takes those positions too.
fn commit(s: &mut Session, id: ObjectId, label: &str, rig: Option<Rig>, shown: Option<Vec<[f32; 3]>>) -> Value {
    let step = swap(s, id, label, rig, shown);
    let step = crate::eye_cmds::with_eyes(s, id, step, crate::parts_cmds::Moved::Pose);
    let o = s.scene.get(id).expect("checked");
    let reply = json!({"object": summary(o), "rig": rig_state(o)});
    s.scene.active = Some(id);
    s.history.push(step);
    reply
}

/// Puts a rig (and with `shown` the mesh's positions) on the object and returns the step that undoes it, unpushed.
fn swap(s: &mut Session, id: ObjectId, label: &str, rig: Option<Rig>, shown: Option<Vec<[f32; 3]>>) -> Edit {
    let o = s.scene.get_mut(id).expect("checked");
    let old = std::mem::replace(&mut o.rig, rig.map(Box::new));
    let mut positions = Vec::new();
    if let Some(p) = shown.filter(|p| p.len() == o.mesh.vertex_count() && p.as_slice() != o.mesh.positions.as_slice()) {
        positions = std::mem::replace(&mut o.mesh.positions, p);
        o.mesh.recompute_normals();
        o.bvh.refit(&o.mesh);
    }
    o.revision += 1;
    Edit::Rig { label: label.to_string(), object: id, rig: old, positions }
}

/// After a stroke on a posed rig: what it moved is carried back to the rest at once (`carried`), and the step that
/// undoes that goes with the stroke's own. None with no posed rig or nothing moved.
pub(crate) fn carry_stroke(s: &mut Session, id: ObjectId) -> Option<Edit> {
    let o = s.scene.get(id)?;
    let rig = o.rig.as_deref().filter(|r| r.posed() && o.rig_fits())?;
    let rest = carried(o, rig)?;
    let next = Rig { rest: Arc::new(rest), ..rig.clone() };
    // The shown mesh does not move, so the revision the window holds stays good.
    let o = s.scene.get_mut(id)?;
    let old = o.rig.replace(Box::new(next));
    Some(Edit::Rig { label: String::new(), object: id, rig: old, positions: Vec::new() })
}

/// Runs a subdivision level change with the rig following it. A posed rig has what was sculpted carried back and the
/// mesh put at its rest first; the change runs at rest; then the weights move to a new lowest level (deleting lower
/// levels keeps the shown level's, rebuilding one below keeps those of the vertices it keeps), the rest is taken from
/// the new level and the pose is shown again there. All of it is one undo step with the change.
pub(crate) fn around_levels(s: &mut Session, id: ObjectId, run: impl FnOnce(&mut Session) -> Result<Value, CommandError>) -> Result<Value, CommandError> {
    let Some((posed, shown_before)) = s.scene.get(id).and_then(|o| o.rig.as_deref().map(|r| (r.posed() && o.rig_fits(), o.shown_skin(r)))) else { return run(s) };
    let before = posed.then(|| {
        let o = s.scene.get(id).expect("checked");
        let next = settled(o, o.rig.as_deref().expect("checked"));
        let rest = next.rest.as_ref().clone();
        swap(s, id, "", Some(next), Some(rest))
    });
    let depth = s.history.depth().0;
    let out = run(s);
    if out.is_err() || s.history.depth().0 == depth {
        if let Some(mut step) = before {
            let _ = step.apply(&mut s.scene, false);
        }
        return out;
    }
    let after = following(s, id, shown_before, posed);
    s.history.wrap_last(before, after);
    out
}

fn following(s: &mut Session, id: ObjectId, shown_before: Option<Arc<fsc_core::Skin>>, posed: bool) -> Option<Edit> {
    let o = s.scene.get(id)?;
    let rig = o.rig.as_deref()?;
    let base = o.base_vertex_count();
    let mut next = rig.clone();
    if rig.skin.vertex_count() != base {
        if let Some(b) = shown_before.filter(|b| b.vertex_count() == base) {
            next.skin = b;
        } else if let Some(l) = o.multires.as_ref().and_then(|m| m.levels.get(1)).filter(|l| l.evens.len() == base && rig.skin.vertex_count() == l.vertices) {
            next.skin = Arc::new(rig.skin.picked(base, &l.evens));
        }
    }
    next.rest = Arc::new(o.mesh.positions.clone());
    let shown = if posed { show(&next, o) } else { None };
    if next == *rig && shown.is_none() {
        return None;
    }
    Some(swap(s, id, "", Some(next), shown))
}

fn show(rig: &Rig, o: &Object) -> Option<Vec<[f32; 3]>> {
    if !rig.posed() {
        return None;
    }
    at_level(o, rig).filter(|r| r.rest.len() == o.mesh.vertex_count()).map(|r| form3d::skinned(&r, &o.mesh.indices))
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

/// Auto weights on the lowest level's rest and triangles; the rig keeps those weights and the shown level follows them.
fn bind(o: &Object, rig: &mut Rig, method: &str, max_influences: usize) -> Result<Value, CommandError> {
    let (mut base, indices) = base_rig(o, rig);
    let report = form3d::bind(&mut base, &indices, method, max_influences).map_err(|(code, message)| CommandError::new(code, message))?;
    rig.skin = base.skin;
    Ok(report)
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
    rig.skin = Arc::new(fsc_core::Skin::empty(o.base_vertex_count()));
    let report = if method == "none" { Value::Null } else { bind(o, &mut rig, method, max)? };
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
    let shown = (!keep && rig.posed() && o.rig_fits()).then(|| settled(o, rig).rest.as_ref().clone());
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
    if !o.rig_fits() {
        rig.rest = Arc::new(o.mesh.positions.clone());
        rig.pose = rig.joints.iter().map(|j| j.rest).collect();
    }
    let method = args.get("method").and_then(Value::as_str).unwrap_or("voxel");
    let max = args.get("max_influences").and_then(Value::as_u64).unwrap_or(4).clamp(1, 8) as usize;
    let report = bind(o, &mut rig, method, max)?;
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
    let (base, indices) = base_rig(o, &rig);
    let mut doc = form3d::document(&base, &indices);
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
            "points": {"type": "array", "minItems": 1, "maxItems": 4096, "items": {"type": "array", "items": {"type": "number"}, "minItems": 3, "maxItems": 4}, "description": "The stroke's path on the surface as [x, y, z] or [x, y, z, pressure], in scene units; dabs are spaced along it as for a sculpt stroke."},
            "radius": {"type": "number", "exclusiveMinimum": 0, "description": "The brush radius, in scene units."},
            "mode": {"type": "string", "enum": BrushKind::WEIGHT_MODES, "default": "add"},
            "value": {"type": "number", "minimum": 0, "maximum": 2, "default": 0.5, "description": "The weight to paint toward (replace), add or take away, the factor for scale, or the strength for smooth and sharpen."},
            "falloff": {"type": "string", "enum": fsc_sculpt::Falloff::NAMES, "default": "smooth", "description": "How the brush fades from its centre to its rim, as for the sculpt brushes."},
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
    let mut points = Vec::new();
    for p in args.get("points").and_then(Value::as_array).map(Vec::as_slice).unwrap_or_default() {
        let a = p.as_array().filter(|a| (3..=4).contains(&a.len())).ok_or_else(|| bad("points must be [[x, y, z], ...]"))?;
        let at = vec3(&json!([a[0], a[1], a[2]])).ok_or_else(|| bad("point values must be finite numbers"))?;
        points.push((at, a.get(3).and_then(Value::as_f64).unwrap_or(1.0).clamp(0.0, 1.0) as f32));
    }
    if points.is_empty() {
        return Err(bad("points needs at least one point"));
    }
    let radius = args.get("radius").and_then(Value::as_f64).filter(|r| *r > 0.0 && r.is_finite()).ok_or_else(|| bad("radius must be above 0"))? as f32;
    let mode = args.get("mode").and_then(Value::as_str).unwrap_or("add");
    let weight_mode = BrushKind::WEIGHT_MODES.iter().position(|m| *m == mode).ok_or_else(|| bad("mode is add, subtract, replace, smooth, scale or sharpen"))? as u8;
    let value = args.get("value").and_then(Value::as_f64).unwrap_or(0.5).clamp(0.0, 2.0) as f32;
    let falloff_name = args.get("falloff").and_then(Value::as_str).unwrap_or("smooth");
    let falloff = fsc_sculpt::Falloff::parse(falloff_name).ok_or_else(|| bad(format!("falloff is one of {}", fsc_sculpt::Falloff::NAMES.join(", "))))?;
    let mirror = args.get("mirror").and_then(Value::as_bool).unwrap_or(false);
    let settings = BrushSettings { kind: BrushKind::Weight, radius, falloff, strength: value, symmetry: fsc_sculpt::Symmetry { x: mirror, ..Default::default() }, joint: joint as u16, weight_mode, ..BrushSettings::default() };
    let object = s.scene.get_mut(id).expect("checked");
    let mut stroke = Stroke::new(settings);
    for (p, pressure) in points {
        stroke.sample_point(object, p, pressure);
    }
    let reach = stroke.take_weights();
    weight_stroke(s, id, &settings, &reach, "Paint Weights")
}

/// Checks a weight brush stroke can run on the object and sets its joint and mode from the brush keys `joint` and
/// `weight_mode`; dynamic topology is off, since the weights follow a fixed vertex order.
pub(crate) fn weight_settings(s: &Session, id: ObjectId, args: &Value, settings: &mut BrushSettings) -> Result<(), CommandError> {
    let o = s.scene.get(id).ok_or_else(|| CommandError::new("not_found", format!("no object {id}")))?;
    let rig = fresh(o)?;
    if !rig.weighted() {
        return Err(CommandError::new("no_weights", "the rig has no weights yet; auto_weights makes them"));
    }
    settings.joint = joint_arg(rig, args.get("joint"))?.ok_or_else(|| bad("the weight brush needs joint"))? as u16;
    let mode = args.get("weight_mode").and_then(Value::as_str).unwrap_or("add");
    settings.weight_mode = BrushKind::WEIGHT_MODES.iter().position(|m| *m == mode).ok_or_else(|| bad("weight_mode is add, subtract, replace, smooth, scale or sharpen"))? as u8;
    settings.dyntopo = None;
    settings.dyntopo_size = None;
    Ok(())
}

/// Paints one joint's weights where a weight brush stroke reached (each shown vertex with its largest falloff), on the
/// lowest level, as one undo step: the brush's mode (invert swaps add and subtract) at its strength, with Mirror X
/// painting the mirror joint on the other side through form3d's pairs.
pub(crate) fn weight_stroke(s: &mut Session, id: ObjectId, settings: &BrushSettings, reach: &[(u32, f32)], label: &str) -> Result<Value, CommandError> {
    let name = match (BrushKind::WEIGHT_MODES.get(settings.weight_mode as usize).copied().unwrap_or("add"), settings.invert) {
        ("add", true) => "subtract",
        ("subtract", true) => "add",
        (m, _) => m,
    };
    let mode = frg_weights::Mode::parse(name).ok_or_else(|| bad("unknown weight mode"))?;
    let o = s.scene.get(id).expect("checked");
    let base = o.to_base(reach);
    let count = base.len();
    let (indices, falloff): (Vec<u32>, Vec<f32>) = base.into_iter().unzip();
    let (joint, value, mirror) = (settings.joint as usize, settings.strength.clamp(0.0, 2.0), settings.symmetry.x);
    let mut reply = weigh(s, &json!({"id": id}), label, |doc, _| {
        let targets = [frg_weights::Target { mesh: 0, indices, falloff }];
        match frg_weights::stroke(doc, joint, mode, value, &targets, frg_weights::Norm::Interactive, mirror) {
            Err(e) if mirror && e.code == "no_mirror" => frg_weights::stroke(doc, joint, mode, value, &targets, frg_weights::Norm::Interactive, false),
            other => other,
        }
        .map_err(weight_fail)
    })?;
    reply["vertices_reached"] = json!(count);
    reply["joint"] = json!(joint);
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
    let mut rig = settled(o, current);
    rig.pose = rig.joints.iter().map(|j| j.rest).collect();
    rig.corrective = std::sync::Arc::default();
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
    let skin = o.shown_skin(rig).ok_or_else(|| CommandError::new("rig_stale", "the rig's weights do not match the shown level"))?;
    let bytes: Vec<u8> = (0..skin.vertex_count()).map(|v| (skin.weight(v, joint as u16).clamp(0.0, 1.0) * 255.0).round() as u8).collect();
    let reached = bytes.iter().filter(|b| **b > 0).count();
    Ok(json!({"id": id, "joint": joint, "name": rig.joints[joint].name, "vertices": bytes.len(), "reached": reached, "revision": o.revision, "weights_u8_base64": base64::engine::general_purpose::STANDARD.encode(&bytes)}))
}

/// pose_joint on an object with a rig: the joint turns about its own head by angle degrees around a world axis, and
/// the mesh follows through the rig's weights.
/// Shows a character in a rig's pose, its rest already settled, with its eyes and parts after it. One undo step.
pub(crate) fn take_pose(s: &mut Session, id: ObjectId, label: &str, mut rig: Rig) -> Result<Value, CommandError> {
    rig.corrective = crate::pose_cmds::corrective(s, id, &rig);
    let o = s.scene.get(id).expect("checked");
    let shown = if rig.posed() { form3d::skinned(&rig, &o.mesh.indices) } else { rig.rest.as_ref().clone() };
    Ok(commit(s, id, label, Some(rig), Some(shown)))
}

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
    rig.corrective = crate::pose_cmds::corrective(s, id, &rig);
    let o = s.scene.get(id).expect("checked");
    let shown = at_level(o, &rig).map(|r| form3d::skinned(&r, &o.mesh.indices));
    let name = rig.joints[joint].name.clone();
    let mut reply = commit(s, id, "Pose Joint", Some(rig), shown);
    reply["joint"] = json!(joint);
    reply["joint_name"] = json!(name);
    Ok(reply)
}
