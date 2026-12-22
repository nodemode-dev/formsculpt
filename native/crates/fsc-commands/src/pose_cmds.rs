//! The pose library (Blender Studio's Ellie Pose Library retargeted onto our bodies, the form3d-poses pack) through
//! frg-pose: a pose by amount, mirrored, on one hand or both, over what the character was doing before it. A body's
//! pose lands on its rig, a face goes through the face rig (MHR) or GNM's expression, and Ellie takes her own clips.
//! MHR's pose correctives live here too: off when the engine starts, and on only once a person accepted the warning.

use std::collections::BTreeMap;
use std::sync::Arc;

use frg_body::{BodyModel, Options, Pose, CORRECTIVES_WARNING};
use frg_pose::{Category, FacePose, Hands, Library, Limits, PoseLibrary, PoseState, Skeleton};
use fsc_core::character::{ELLIE, GNM};
use fsc_core::{Character, ObjectId, Rig, Xform};
use glam::{Quat, Vec3};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

use crate::character_cmds::{character_of, evaluation, model, read_pack, shaped, table, units};
use crate::history::Edit;
use crate::parts_cmds::id_schema;
use crate::scene_cmds::summary;
use crate::sculpt_cmds::target;
use crate::{CommandError, Session};

fn bad(msg: impl Into<String>) -> CommandError {
    CommandError::new("bad_arguments", msg)
}

fn failed(msg: impl Into<String>) -> CommandError {
    CommandError::new("pose_failed", msg)
}

/// The library pose a character took last.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(default)]
pub(crate) struct Taken {
    pub id: String,
    pub amount: f32,
    pub mirrored: bool,
    pub hands: String,
}

/// What a Character keeps of its library poses. `state` and `face` are the pose it is in, `before` and `before_face`
/// the one its last library pose went over, so moving that pose's amount starts from there again; `mark` is the rig
/// pose `state` made, which tells whether a joint was turned by hand since.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(default)]
struct Kept {
    state: PoseState,
    before: PoseState,
    face: FacePose,
    before_face: FacePose,
    mark: String,
    last: Option<Taken>,
}

fn kept(c: &Character) -> Kept {
    serde_json::from_str(&c.pose).unwrap_or_default()
}

/// A fingerprint of a rig's pose (FNV-1a over its rotations and moves).
pub(crate) fn mark_of(pose: &[Xform]) -> String {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for x in pose.iter().flat_map(|p| p.r.iter().chain(&p.t)) {
        h ^= x.to_bits() as u64;
        h = h.wrapping_mul(0x0100_0000_01b3);
    }
    format!("{h:016x}")
}

pub(crate) fn library(s: &mut Session) -> Result<Arc<PoseLibrary>, CommandError> {
    if let Some(l) = &s.bodies.poses {
        return Ok(l.clone());
    }
    let l = Arc::new(PoseLibrary::from_bytes(&read_pack("poses", "poses.json")?).map_err(failed)?);
    s.bodies.poses = Some(l.clone());
    Ok(l)
}

/// The kinds of pose a base can take: MHR has a body and a face, the other bodies no face controls, and a GNM head
/// no body.
fn takes(base: &str, category: Category) -> bool {
    let body = matches!(category, Category::Full | Category::Hands);
    match base {
        "mhr" | "mhr_lod0" => true,
        GNM => !body,
        _ => body,
    }
}

/// The kinds of pose a base takes, by name.
pub(crate) fn kinds(base: &str) -> Vec<&'static str> {
    if base == ELLIE {
        return vec!["full", "hands", "face", "eyes", "mouth", "hair"];
    }
    Category::ALL.into_iter().filter(|c| takes(base, *c)).map(|c| c.as_str()).collect()
}

pub(crate) fn list_schema() -> Value {
    id_schema(json!({"category": {"type": "string", "enum": ["full", "hands", "face", "eyes", "mouth", "hair"], "description": "Only this kind; every kind the base takes when omitted."}}))
}

/// The poses a Character's base can take, with their credit.
pub(crate) fn list(s: &mut Session, args: &Value) -> Result<Value, CommandError> {
    let id = target(s, args)?;
    let c = character_of(s.scene.get(id).expect("checked"))?.clone();
    let wanted = args.get("category").and_then(Value::as_str);
    if c.base == ELLIE {
        return crate::ellie_cmds::list_poses(s, id, wanted);
    }
    let l = library(s)?;
    let poses: Vec<Value> = l
        .poses
        .iter()
        .filter(|p| takes(&c.base, p.category) && wanted.is_none_or(|w| w == p.category.as_str()))
        .map(|p| json!({"id": p.id, "name": p.name, "category": p.category.as_str(), "tags": p.tags, "approximate": p.residual.is_some_and(|r| r > 0.5)}))
        .collect();
    let categories: Vec<&str> = l.categories().into_iter().filter(|k| takes(&c.base, *k)).map(|k| k.as_str()).collect();
    Ok(json!({"id": id, "base": c.base, "categories": categories, "poses": poses, "last": kept(&c).last, "credit": l.credit.line, "licence_url": l.credit.licence_url}))
}

/// What a character's library pose is, as get_character gives it.
pub(crate) fn state(c: &Character) -> Value {
    if c.pose.is_empty() {
        return Value::Null;
    }
    if c.base == ELLIE {
        return crate::ellie_cmds::pose_state(c);
    }
    json!({"last": kept(c).last})
}

pub(crate) fn apply_schema() -> Value {
    id_schema(json!({
        "pose": {"type": "string", "description": "A pose id from list_poses."},
        "amount": {"type": "number", "minimum": 0, "maximum": 1, "default": 1, "description": "How much of the pose; asking for the same pose again with another amount starts from what the character was doing before it."},
        "mirrored": {"type": "boolean", "default": false, "description": "Left and right exchanged."},
        "hands": {"type": "string", "enum": ["left", "right", "both"], "default": "both", "description": "For a hand pose: which hands take it."}
    }))
}

fn skeleton(s: &mut Session, id: ObjectId, c: &Character) -> Result<Skeleton, CommandError> {
    if c.mesh_base().is_some() {
        return crate::base_cmds::pose_skeleton(s, id);
    }
    let m = model(s, &c.base)?;
    let t = table(s)?;
    let sh = shaped(&m, &t, c)?;
    let e = evaluation(&m, &sh, None)?;
    Skeleton::from_layered(&m, &e.shape, &e.opts, &e.offsets, &e.joints).map_err(failed)
}

/// The height the skeleton's own rest stands off the floor by; the character's rest stands on it.
fn rest_lift(skel: &Skeleton) -> f32 {
    let w = skel.world(&skel.rest_rotations(), Vec3::ZERO);
    let low = (0..2).filter_map(|k| skel.sole_low(k, &w).map(|p| p.y)).fold(f32::INFINITY, f32::min);
    if low.is_finite() {
        -low
    } else {
        0.0
    }
}

fn quat(r: [f32; 4]) -> Quat {
    let q = Quat::from_array(r);
    if q.length_squared() > 1e-12 {
        q.normalize()
    } else {
        Quat::IDENTITY
    }
}

/// The rig's pose for a solved one: each joint's turn from its rest, and the roots moved as the solve placed the body.
fn posed(rig: &Rig, skel: &Skeleton, solved: &frg_pose::Solved, floor: bool, k: f32) -> Vec<Xform> {
    let rest = skel.world(&skel.rest_rotations(), Vec3::ZERO);
    let lift = if floor { rest_lift(skel) } else { 0.0 };
    rig.joints
        .iter()
        .enumerate()
        .map(|(j, joint)| {
            let turn = (skel.rest[j].r.inverse() * solved.locals[j]).normalize();
            let mut out = Xform { r: (quat(joint.rest.r) * turn).normalize().to_array(), ..joint.rest };
            if joint.parent.is_none() {
                let d = solved.world[j].p - rest[j].p - Vec3::Y * lift;
                out.t = (Vec3::from(joint.rest.t) + d * k).to_array();
            }
            out
        })
        .collect()
}

/// The pose state a rig is in after joints were turned by hand: every joint's own turn, with no limits, since a hand
/// may turn one past them.
fn from_rig(rig: &Rig, skel: &Skeleton, stances: &Library, limits: &Limits, last: &PoseState) -> Result<PoseState, CommandError> {
    let solved = last.solve(skel, stances, limits).map_err(failed)?;
    let locals: Vec<Quat> = rig.joints.iter().zip(&rig.pose).enumerate().map(|(j, (rest, now))| (skel.rest[j].r * (quat(rest.rest.r).inverse() * quat(now.r))).normalize()).collect();
    let mut out = PoseState { limits: false, ..last.clone() };
    out.store(skel, &solved, &locals, &(0..skel.len()).collect::<Vec<_>>());
    Ok(out)
}

pub(crate) fn apply(s: &mut Session, args: &Value) -> Result<Value, CommandError> {
    let started = fsc_core::time::Instant::now();
    let id = target(s, args)?;
    let c = character_of(s.scene.get(id).expect("checked"))?.clone();
    let taken = Taken {
        id: args.get("pose").and_then(Value::as_str).ok_or_else(|| bad("pose is required; list_poses names them"))?.to_string(),
        amount: args.get("amount").and_then(Value::as_f64).unwrap_or(1.0).clamp(0.0, 1.0) as f32,
        mirrored: args.get("mirrored").and_then(Value::as_bool).unwrap_or(false),
        hands: args.get("hands").and_then(Value::as_str).unwrap_or("both").to_string(),
    };
    if c.base == ELLIE {
        return crate::ellie_cmds::apply(s, id, taken);
    }
    let l = library(s)?;
    let pose = l.get(&taken.id).ok_or_else(|| bad(format!("there is no pose {}; list_poses names them", taken.id)))?.clone();
    if !takes(&c.base, pose.category) {
        return Err(CommandError::new("not_on_this_base", format!("the {} base cannot take a {} pose", c.base, pose.category.as_str())));
    }
    let was = kept(&c);
    let again = was.last.as_ref().is_some_and(|t| t.id == taken.id && t.hands == taken.hands);
    let mut next = Kept { last: Some(taken.clone()), ..was.clone() };
    let first = s.history.pushed();
    let body = matches!(pose.category, Category::Full | Category::Hands);
    let mut rig_pose = None;
    if body {
        if c.mesh_base().is_some() && s.scene.get(id).and_then(|o| o.rig.as_deref()).is_none() {
            return Err(CommandError::new("no_rig", format!("Character {id} has no rig to pose")));
        }
        let skel = skeleton(s, id, &c)?;
        let (stances, limits) = (Library::builtin(), Limits::builtin(&skel));
        let k = units(s);
        let rig = settled_rig(s, id)?;
        if rig.joints.len() != skel.len() {
            return Err(CommandError::new("no_rig", format!("Character {id}'s rig is not its body's own skeleton, which the library poses")));
        }
        let by_hand = was.mark != mark_of(&rig.pose) && (rig.posed() || !was.mark.is_empty());
        let now = if by_hand { from_rig(&rig, &skel, &stances, &limits, &was.state)? } else { was.state.clone() };
        next.before = if again && !by_hand { was.before.clone() } else { now };
        next.state = if pose.category == Category::Full {
            l.full(&skel, &stances, &limits, &next.before, &taken.id, taken.amount, taken.mirrored)
        } else {
            let hands = match taken.hands.as_str() {
                "left" => Hands::Left,
                "right" => Hands::Right,
                "both" => Hands::Both,
                _ => return Err(bad("hands is left, right or both")),
            };
            l.hand(&skel, &stances, &limits, &next.before, &taken.id, hands, taken.amount)
        }
        .map_err(failed)?;
        let solved = next.state.solve(&skel, &stances, &limits).map_err(failed)?;
        let joints = posed(&rig, &skel, &solved, next.state.stance.is_some(), k);
        next.mark = mark_of(&joints);
        rig_pose = Some(Rig { pose: joints, ..rig });
    }
    if pose.face.is_some() && takes(&c.base, Category::Face) {
        let gaze = crate::eye_cmds::gaze_of(&c);
        let current = FacePose { controls: expression_of(&c)?, gaze };
        next.before_face = if again && current.controls == was.face.controls { was.before_face.clone() } else { current };
        next.face = l.face(&taken.id, &next.before_face, taken.amount, taken.mirrored).map_err(failed)?;
        if c.base == GNM {
            crate::gnm_cmds::set_expression(s, id, next.face.controls.clone())?;
        } else {
            crate::face_cmds::set_controls(s, id, next.face.controls.clone())?;
        }
        if let (Some(_), Some(to)) = (gaze, next.face.gaze) {
            if let Some(edits) = crate::eye_cmds::look_to(s, id, to) {
                s.history.push(Edit::Many { label: String::new(), edits });
            }
        }
    }
    if let Some(rig) = rig_pose {
        // The face just set is in the rest now; the rest taken before it would undo it and leave its opposite behind.
        let rest = Arc::new(crate::base_cmds::rest_of(s.scene.get(id).expect("checked")));
        crate::skin_cmds::take_pose(s, id, "Pose", Rig { rest, ..rig })?;
    }
    keep(s, id, serde_json::to_string(&next).unwrap_or_default());
    join(s, first, "Pose");
    s.scene.active = Some(id);
    Ok(json!({"object": summary(s.scene.get(id).expect("checked")), "last": taken, "ms": started.elapsed().as_millis()}))
}

/// The rig a pose starts from: a base mesh's joints where its sculpt has them, and anything sculpted while posed in
/// the rest.
fn settled_rig(s: &mut Session, id: ObjectId) -> Result<Rig, CommandError> {
    let o = s.scene.get(id).expect("checked");
    let rig = o.rig.as_deref().ok_or_else(|| CommandError::new("no_rig", format!("Character {id} has no rig to pose")))?.clone();
    if !o.rig_fits() {
        return Err(CommandError::new("rig_stale", format!("Character {id}'s rig no longer fits its mesh")));
    }
    let rest = Arc::new(crate::base_cmds::rest_of(o));
    let mesh = o.character.as_deref().is_some_and(|c| c.mesh_base().is_some());
    if !mesh {
        return Ok(Rig { rest, ..rig });
    }
    let joints = crate::base_cmds::joints_now(s, id)?;
    if joints.len() != rig.joints.len() {
        return Ok(Rig { rest, ..rig });
    }
    // Each joint keeps its turn from its rest while the rest moves under it.
    let pose = rig.pose.iter().zip(rig.joints.iter().zip(&joints)).map(|(p, (was, now))| if *p == was.rest { now.rest } else { Xform { r: (quat(now.rest.r) * quat(was.rest.r).inverse() * quat(p.r)).normalize().to_array(), t: (Vec3::from(now.rest.t) + Vec3::from(p.t) - Vec3::from(was.rest.t)).to_array(), ..now.rest } }).collect();
    Ok(Rig { joints, pose, rest, ..rig })
}

fn expression_of(c: &Character) -> Result<BTreeMap<String, f32>, CommandError> {
    if c.base == GNM {
        return Ok(crate::gnm_cmds::state_of(c).expression);
    }
    Ok(crate::face_cmds::face_input(&c.face)?.expression)
}

fn keep(s: &mut Session, id: ObjectId, pose: String) {
    let o = s.scene.get_mut(id).expect("checked");
    let old = o.character.clone();
    if let Some(c) = o.character.as_deref_mut() {
        c.pose = pose;
    }
    let rig = o.rig.clone();
    s.history.push(Edit::Character { label: String::new(), object: id, character: old, rig, positions: Vec::new() });
}

/// Makes the steps pushed since `first` one.
pub(crate) fn join(s: &mut Session, first: u64, label: &str) {
    let n = (s.history.pushed() - first) as usize;
    s.history.join(n, label);
}

/// Puts a character back in its rest pose, its face neutral and its eyes ahead. One undo step.
pub(crate) fn reset(s: &mut Session, args: &Value) -> Result<Value, CommandError> {
    let id = target(s, args)?;
    let c = character_of(s.scene.get(id).expect("checked"))?.clone();
    if c.base == ELLIE {
        return crate::ellie_cmds::reset(s, id);
    }
    let first = s.history.pushed();
    if takes(&c.base, Category::Face) && !expression_of(&c)?.is_empty() {
        if c.base == GNM {
            crate::gnm_cmds::set_expression(s, id, BTreeMap::new())?;
        } else {
            crate::face_cmds::set_controls(s, id, BTreeMap::new())?;
        }
    }
    if crate::eye_cmds::gaze_of(&c).is_some_and(|g| g != [[0.0; 2]; 2]) {
        if let Some(edits) = crate::eye_cmds::look_to(s, id, [[0.0; 2]; 2]) {
            s.history.push(Edit::Many { label: String::new(), edits });
        }
    }
    if s.scene.get(id).and_then(|o| o.rig.as_deref()).is_some_and(Rig::posed) {
        let rig = settled_rig(s, id)?;
        let pose = rig.joints.iter().map(|j| j.rest).collect();
        crate::skin_cmds::take_pose(s, id, "Rest Pose", Rig { pose, ..rig })?;
    }
    keep(s, id, String::new());
    join(s, first, "Rest Pose");
    s.scene.active = Some(id);
    Ok(json!({"object": summary(s.scene.get(id).expect("checked"))}))
}

pub(crate) fn correctives_schema() -> Value {
    json!({
        "type": "object",
        "properties": {
            "on": {"type": "boolean", "description": "Turn the correctives on or off; the setting as it is when omitted."},
            "accepted_warning": {"type": "string", "description": format!("Needed to turn them on: the warning, word for word, once the person has read it and agreed. It says: {CORRECTIVES_WARNING}")}
        },
        "required": [],
        "additionalProperties": false
    })
}

/// MHR's pose correctives, for this run of the engine. Only this turns them on, and only with the warning accepted;
/// nothing a project holds does.
pub(crate) fn correctives(s: &mut Session, args: &Value) -> Result<Value, CommandError> {
    let was = s.bodies.correctives;
    match args.get("on").and_then(Value::as_bool) {
        Some(true) if !was => {
            if args.get("accepted_warning").and_then(Value::as_str) != Some(CORRECTIVES_WARNING) {
                return Err(CommandError::new("warning_not_accepted", CORRECTIVES_WARNING));
            }
            s.bodies.correctives = true;
        }
        Some(false) => s.bodies.correctives = false,
        _ => {}
    }
    let mut changed = Vec::new();
    if s.bodies.correctives != was {
        let first = s.history.pushed();
        let ids: Vec<ObjectId> = s.scene.objects.iter().filter(|o| o.rig.as_deref().is_some_and(Rig::posed) && o.character.as_deref().is_some_and(|c| c.base.starts_with("mhr"))).map(|o| o.id).collect();
        for id in ids {
            let rig = settled_rig(s, id)?;
            crate::skin_cmds::take_pose(s, id, "Pose Correctives", rig)?;
            changed.push(id);
        }
        join(s, first, "Pose Correctives");
    }
    Ok(json!({"on": s.bodies.correctives, "warning": CORRECTIVES_WARNING, "objects": changed}))
}

/// What MHR's correctives add to the rest skin in a rig's pose (scene units); empty while they are off, on every other
/// body and at rest.
pub(crate) fn corrective(s: &mut Session, id: ObjectId, rig: &Rig) -> Arc<Vec<[f32; 3]>> {
    if !s.bodies.correctives || !rig.posed() {
        return Arc::default();
    }
    let Some(c) = s.scene.get(id).and_then(|o| o.character.as_deref()).filter(|c| c.base.starts_with("mhr")).cloned() else { return Arc::default() };
    let mut made = || -> Result<Vec<[f32; 3]>, CommandError> {
        let m = model(s, &c.base)?;
        let t = table(s)?;
        let sh = shaped(&m, &t, &c)?;
        let e = evaluation(&m, &sh, None)?;
        let k = units(s);
        let mut rotations = BTreeMap::new();
        for (j, p) in rig.joints.iter().zip(&rig.pose) {
            let d = (quat(j.rest.r).inverse() * quat(p.r)).normalize();
            if d.w.abs() < 1.0 - 1e-9 {
                rotations.insert(j.name.clone(), d.to_array());
            }
        }
        let pose = Pose { rotations, ..Pose::default() };
        let at = |m: &BodyModel, on: bool| m.evaluate_layered(&e.shape, &pose, &Options { ground: false, plant_feet: false, ..e.opts.clone() }.with_correctives(on), &e.offsets, &e.joints).map_err(failed);
        let (with, without) = (at(&m, true)?, at(&m, false)?);
        let moved: Vec<u32> = (0..with.positions.len() as u32).filter(|v| with.positions[*v as usize] != without.positions[*v as usize]).collect();
        let parts = crate::form3d::linear_parts(rig, &moved, 1.0);
        let mut out = vec![[0.0; 3]; rig.rest.len()];
        for (v, back) in moved.iter().zip(parts) {
            let d = (Vec3::from(with.positions[*v as usize]) - Vec3::from(without.positions[*v as usize])) * k;
            if let Some(slot) = out.get_mut(*v as usize).filter(|_| back.determinant().abs() > 1e-6) {
                *slot = (back.inverse() * d).to_array();
            }
        }
        Ok(out)
    };
    made().map(Arc::new).unwrap_or_default()
}
