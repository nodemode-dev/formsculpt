//! Characters: objects made from a form3d body (the Momentum Human Rig by default, MPFB2 as the option), shaped by the
//! 30 body sliders of the form3d-bodies pack and handed to FormFabric as a rigged GLB. The body maths is frg-body's;
//! this file reads the pack, keeps the state on the object and carries sculpted detail across re-shaping.

use std::collections::{BTreeMap, HashMap};
use std::path::PathBuf;
use std::sync::Arc;

use frg_body::{BodyModel, Options, Pose, Shape, SliderTable, SliderValues};
use frg_measure::{FatOptions, Measurer, SolveOptions};
use fsc_core::{Character, Mesh, Object, ObjectId, Rig, RigJoint, Skin, Xform};
use glam::{Mat4, Quat, Vec3};
use serde_json::{json, Value};

use crate::history::Edit;
use crate::scene_cmds::summary;
use crate::sculpt_cmds::target;
use crate::{CommandError, Session};

const RECORD: &str = include_str!("../../../form3d-bodies.json");

/// Bodies read from the pack this session, by file, and the slider table; read once, kept while the engine runs.
#[derive(Default)]
pub struct Bodies {
    models: HashMap<String, Arc<BodyModel>>,
    table: Option<Arc<SliderTable>>,
}

impl std::fmt::Debug for Bodies {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Bodies").field("models", &self.models.keys().collect::<Vec<_>>()).field("table", &self.table.is_some()).finish()
    }
}

fn bad(msg: impl Into<String>) -> CommandError {
    CommandError::new("bad_arguments", msg)
}

fn failed(msg: impl Into<String>) -> CommandError {
    CommandError::new("character_failed", msg)
}

pub(crate) fn locked(id: ObjectId, what: &str) -> CommandError {
    CommandError::new("character_locked", format!("{what} would change the vertex order Character {id} is bound to; detach_character makes it a plain mesh first"))
}

/// The commands guard() does not reach that would still renumber a character's lowest level: rebuilding or deleting
/// lower levels, and a Boolean that takes a character as an input.
pub(crate) fn lock_check(s: &Session, command: &str, args: &Value) -> Result<(), CommandError> {
    let ids: Vec<ObjectId> = match command {
        "multires.reconstruct" | "multires.delete_lower" => target(s, args).ok().into_iter().collect(),
        "object.boolean" => ["a", "b"]
            .iter()
            .flat_map(|k| match args.get(*k) {
                Some(Value::Array(a)) => a.iter().filter_map(Value::as_u64).collect::<Vec<_>>(),
                Some(v) => v.as_u64().into_iter().collect(),
                None => Vec::new(),
            })
            .filter_map(|i| ObjectId::try_from(i).ok())
            .collect(),
        _ => return Ok(()),
    };
    for id in ids {
        if s.scene.get(id).is_some_and(|o| o.character.is_some()) {
            return Err(locked(id, if command == "object.boolean" { "A Boolean" } else { "Rebuilding the lowest level" }));
        }
    }
    Ok(())
}

fn record() -> Value {
    serde_json::from_str(RECORD).unwrap_or(Value::Null)
}

/// The data folder's packs folder: FSC_PACKS, else packs/ in FSC_DATA_DIR or Formsculpt in the home folder (where
/// the service downloads them).
fn packs_folder() -> Option<PathBuf> {
    let var = |k: &str| std::env::var_os(k).filter(|v| !v.is_empty()).map(PathBuf::from);
    if let Some(p) = var("FSC_PACKS") {
        return Some(p);
    }
    if let Some(d) = var("FSC_DATA_DIR") {
        return Some(d.join("packs"));
    }
    var("HOME").or_else(|| var("USERPROFILE")).map(|h| h.join("Formsculpt").join("packs"))
}

fn pack_dir(r: &Value) -> Option<PathBuf> {
    Some(packs_folder()?.join(format!("{}-{}", r["library"].as_str()?, r["version"].as_str()?)))
}

/// Whether the pack is installed: its stamp names the record's archive and every file the record lists is there at
/// its size.
fn installed(r: &Value) -> bool {
    let Some(dir) = pack_dir(r) else { return false };
    let stamp = std::fs::read_to_string(dir.join(".pack-sha256")).unwrap_or_default();
    if stamp.trim() != r["sha256"].as_str().unwrap_or("-") {
        return false;
    }
    r["files"].as_object().is_some_and(|files| files.iter().all(|(name, f)| std::fs::metadata(dir.join(name)).is_ok_and(|m| Some(m.len()) == f["bytes"].as_u64())))
}

fn no_pack() -> CommandError {
    CommandError::new("no_body_pack", "the bodies are not downloaded yet: character_pack with action download fetches the form3d-bodies pack (144 MB) once")
}

fn read(name: &str) -> Result<Vec<u8>, CommandError> {
    let r = record();
    if !installed(&r) {
        return Err(no_pack());
    }
    let path = pack_dir(&r).ok_or_else(no_pack)?.join(name);
    std::fs::read(&path).map_err(|e| CommandError::new("io_failed", format!("could not read {}: {e}", path.display())))
}

fn model(s: &mut Session, base: &str) -> Result<Arc<BodyModel>, CommandError> {
    let file = fsc_core::character::BASES.iter().find(|(b, _)| *b == base).map(|(_, f)| *f).ok_or_else(|| bad(format!("base is {}", base_names())))?;
    if let Some(m) = s.bodies.models.get(file) {
        return Ok(m.clone());
    }
    let bytes = read(&format!("bodies/{file}.f3body"))?;
    let m = Arc::new(BodyModel::from_bytes(&bytes).map_err(failed)?);
    s.bodies.models.insert(file.to_string(), m.clone());
    Ok(m)
}

fn table(s: &mut Session) -> Result<Arc<SliderTable>, CommandError> {
    if let Some(t) = &s.bodies.table {
        return Ok(t.clone());
    }
    let t = Arc::new(SliderTable::from_bytes(&read("sliders.json")?).map_err(failed)?);
    s.bodies.table = Some(t.clone());
    Ok(t)
}

fn base_names() -> String {
    fsc_core::character::BASES.iter().map(|(b, _)| *b).collect::<Vec<_>>().join(", ")
}

/// Scene units per metre: a character is made in metres, and a scene with no real size takes a metre per unit.
fn units(s: &mut Session) -> f32 {
    let mm = *s.scene.mm_per_unit.get_or_insert(1000.0);
    1000.0 / mm
}

/// What a set of slider values makes: the welded body at rest (scene units), its triangles and corner UVs, the
/// skeleton with inverse binds from its own rest, the skin weights, and what the sliders came to.
pub(crate) struct Made {
    pub positions: Vec<[f32; 3]>,
    pub indices: Vec<u32>,
    pub uvs: Vec<[f32; 2]>,
    pub joints: Vec<RigJoint>,
    pub skin: Skin,
    pub height_m: f32,
    pub age_years: f32,
    pub limited: BTreeMap<String, f32>,
}

/// What a Character's state makes before it is evaluated: the sliders' shape and height, fitted to the pinned tapes
/// by frg-measure's staged solve, then the fat adjustment with the height, shoulder height, neck and every pinned
/// tape held. `fit` reports each pin's target, value reached and residual, and the fat score.
pub(crate) struct Shaped {
    pub shape: Shape,
    pub height_m: f32,
    pub age_years: f32,
    pub limited: BTreeMap<String, f32>,
    pub fit: Value,
    /// The sliders' shape the tapes are resolved on.
    pub prior: Shape,
}

pub(crate) fn shaped(m: &BodyModel, t: &SliderTable, c: &Character) -> Result<Shaped, CommandError> {
    let body = t.apply(m, &SliderValues { values: c.sliders.clone() }).map_err(failed)?;
    let (mut shape, mut height_m) = (body.shape.clone(), body.height_m);
    let mut fit = json!({});
    // One set of tapes, resolved on the sliders' own body, measures the pins, the fat adjustment's held tapes and
    // the readings, so a pinned value reads back as the value it was pinned to.
    let measurer = Measurer::new(m, &body.shape).map_err(failed)?;
    if !c.pins.is_empty() {
        let solved = measurer.solve(&shape, &c.pins, &SolveOptions { height_m: Some(height_m), ..Default::default() }).map_err(failed)?;
        fit["pins"] = solved.pins.iter().map(|(n, target, reached, residual)| json!({"tape": n, "target_cm": target, "reached_cm": reached, "residual_cm": residual})).collect();
        shape = solved.shape;
        height_m = solved.height_m.unwrap_or(height_m);
    }
    if c.fat != 0.0 {
        let axis = measurer.fat_axis(t).map_err(failed)?;
        let mut held = FatOptions::default().held;
        held.extend(c.pins.keys().filter(|p| p.as_str() != "height" && !held.contains(p)).cloned().collect::<Vec<_>>());
        let adjusted = measurer.adjust_fat(&shape, &axis, c.fat, &FatOptions { held, height_m: Some(height_m), ..Default::default() }).map_err(failed)?;
        fit["fat"] = json!({"before": adjusted.score.0, "asked": adjusted.score.1, "reached": adjusted.score.2, "held": adjusted.held.iter().map(|(n, a, b)| json!({"tape": n, "before_cm": a, "after_cm": b})).collect::<Vec<_>>()});
        shape = adjusted.shape;
        height_m = adjusted.height_m;
    }
    Ok(Shaped { shape, height_m, age_years: body.age_years, limited: body.limited, fit, prior: body.shape })
}

pub(crate) fn make(m: &BodyModel, sh: &Shaped, k: f32) -> Result<Made, CommandError> {
    let opts = Options { height_m: Some(sh.height_m), ..Default::default() };
    let ev = m.evaluate(&sh.shape, &Pose::default(), &opts).map_err(failed)?;
    let doc = m.rigged(&sh.shape, &opts).map_err(failed)?;
    let mut positions: Vec<[f32; 3]> = ev.positions.iter().map(|p| [p[0] * k, p[1] * k, p[2] * k]).collect();
    // The rigged document's vertices are where its skeleton was placed; the welded body takes them, so the joints sit
    // exactly where they bind.
    if let Some(mesh) = doc.meshes.first() {
        for (r, &(v, _)) in m.seam_map().iter().enumerate() {
            if let (Some(p), Some(out)) = (mesh.positions.get(r), positions.get_mut(v as usize)) {
                *out = [p[0] * k, p[1] * k, p[2] * k];
            }
        }
    }
    let rm = m.render_mesh(&ev);
    let uvs = if rm.indices.len() == ev.indices.len() { rm.indices.iter().map(|&i| rm.uvs[i as usize]).collect() } else { Vec::new() };
    let skel = doc.skeleton.as_ref().ok_or_else(|| failed("the body has no skeleton"))?;
    let mut joints: Vec<RigJoint> = skel
        .joints
        .iter()
        .enumerate()
        .map(|(i, j)| {
            let n = &doc.nodes[j.node];
            let s = n.scale[0];
            RigJoint {
                name: j.name.clone(),
                parent: m.parents.get(i).copied().flatten().map(|p| p as u16),
                rest: Xform { t: (Vec3::from(n.translation) * k).to_array(), r: Quat::from_array(n.rotation).normalize().to_array(), s: [s; 3] },
                inverse_bind: Mat4::IDENTITY.to_cols_array(),
            }
        })
        .collect();
    let probe = Rig::new(joints.clone(), Vec::new());
    for (j, w) in joints.iter_mut().zip(probe.rest_world()) {
        j.inverse_bind = w.inverse().to_cols_array();
    }
    let lists: Vec<Vec<(u16, f32)>> = (0..positions.len()).map(|v| m.influences_of(v).into_iter().map(|(j, w)| (j as u16, w)).collect()).collect();
    Ok(Made { positions, indices: ev.indices, uvs, joints, skin: Skin::from_lists(&lists), height_m: ev.height_m, age_years: sh.age_years, limited: sh.limited.clone() })
}

/// Slider values given as the person sees them (most -100 to 100, height in centimetres, age in years), checked
/// against the table and turned into stored units over `into`. `<id>.left` and `<id>.right` set one side.
fn sliders_arg(t: &SliderTable, v: Option<&Value>, into: &mut BTreeMap<String, f32>) -> Result<(), CommandError> {
    let Some(v) = v.filter(|v| !v.is_null()) else { return Ok(()) };
    let map = v.as_object().ok_or_else(|| bad("sliders is an object of slider id to value; list_body_controls names them"))?;
    for (key, x) in map {
        let (id, side) = match key.rsplit_once('.') {
            Some((id, side @ ("left" | "right"))) => (id, Some(side)),
            _ => (key.as_str(), None),
        };
        let def = t.slider(id).ok_or_else(|| bad(format!("there is no slider {id}; list_body_controls names them")))?;
        if side.is_some() && !def.sides {
            return Err(bad(format!("slider {id} has no sides")));
        }
        let shown = x.as_f64().filter(|f| f.is_finite()).ok_or_else(|| bad(format!("slider {key} needs a number")))? as f32;
        into.insert(key.clone(), def.clamp(def.from_display(shown)));
    }
    Ok(())
}

fn slider_state(t: &SliderTable, c: &Character) -> Value {
    let mut shown = serde_json::Map::new();
    for def in &t.sliders {
        let v = c.sliders.get(&def.id).copied().unwrap_or(def.default);
        shown.insert(def.id.clone(), json!((def.to_display(v) * 100.0).round() / 100.0));
        for side in ["left", "right"] {
            if let Some(x) = c.sliders.get(&format!("{}.{side}", def.id)) {
                shown.insert(format!("{}.{side}", def.id), json!((def.to_display(*x) * 100.0).round() / 100.0));
            }
        }
    }
    Value::Object(shown)
}

pub(crate) fn character_state(o: &Object) -> Value {
    match o.character.as_deref() {
        Some(c) => json!({"base": c.base, "fits": o.character_fits(), "levels": o.levels().1}),
        None => Value::Null,
    }
}

fn character_of(o: &Object) -> Result<&Character, CommandError> {
    let c = o.character.as_deref().ok_or_else(|| CommandError::new("no_character", format!("object {} is not a Character; add_character makes one", o.id)))?;
    if !o.character_fits() {
        return Err(CommandError::new("character_stale", format!("object {}'s vertices no longer match its body; detach_character keeps it as a mesh", o.id)));
    }
    if o.multires.is_some() {
        return Err(CommandError::new("has_levels", "a Character is re-shaped on its lowest level alone; multires_delete_higher first"));
    }
    Ok(c)
}

/// The rest the character has now: the shown mesh, or with a posed rig its rest with anything sculpted while posed
/// carried back.
fn rest_now(o: &Object) -> Vec<[f32; 3]> {
    match o.rig.as_deref().filter(|r| r.posed() && o.rig_fits()) {
        Some(rig) => crate::skin_cmds::carried(o, rig).unwrap_or_else(|| rig.rest.as_ref().clone()),
        None => o.mesh.positions.clone(),
    }
}

/// Re-evaluates a character from new slider values: the new body plus what the person sculpted (the rest's
/// difference from the old body), the skeleton moved to the new shape with the pose kept, as one undo step.
pub(crate) fn reshape(s: &mut Session, id: ObjectId, label: &str, change: impl FnOnce(&mut Character)) -> Result<Value, CommandError> {
    let mut next = character_of(s.scene.get(id).expect("checked"))?.clone();
    change(&mut next);
    let old_body = next.body.clone();
    let m = model(s, &next.base)?;
    let t = table(s)?;
    let k = units(s);
    let sh = shaped(&m, &t, &next)?;
    let made = make(&m, &sh, k)?;
    let o = s.scene.get(id).expect("checked");
    if made.positions.len() != old_body.len() {
        return Err(failed("the body pack's vertex count differs from the one this character was made with"));
    }
    let now = rest_now(o);
    let rest: Vec<[f32; 3]> = made.positions.iter().zip(now.iter().zip(old_body.iter())).map(|(p, (r, b))| (Vec3::from(*p) + Vec3::from(*r) - Vec3::from(*b)).to_array()).collect();
    let rig = match o.rig.as_deref() {
        Some(old) if old.joints.len() == made.joints.len() => {
            let pose = old.pose.iter().zip(old.joints.iter().zip(&made.joints)).map(|(p, (was, now))| if *p == was.rest { now.rest } else { Xform { t: (Vec3::from(now.rest.t) + Vec3::from(p.t) - Vec3::from(was.rest.t)).to_array(), ..*p } }).collect();
            Rig { joints: made.joints.clone(), pose, rest: Arc::new(rest), ..old.clone() }
        }
        _ => Rig { joints: made.joints.clone(), pose: made.joints.iter().map(|j| j.rest).collect(), skin: Arc::new(made.skin), skinning: Default::default(), rest: Arc::new(rest) },
    };
    let shown = if rig.posed() { crate::form3d::skinned(&rig, &o.mesh.indices) } else { rig.rest.as_ref().clone() };
    let character = Character { body: Arc::new(made.positions), ..next };
    let o = s.scene.get_mut(id).expect("checked");
    let old_character = o.character.replace(Box::new(character));
    let old_rig = o.rig.replace(Box::new(rig));
    let positions = std::mem::replace(&mut o.mesh.positions, shown);
    o.mesh.recompute_normals();
    o.bvh.refit(&o.mesh);
    o.revision += 1;
    s.scene.active = Some(id);
    s.history.push(Edit::Character { label: label.to_string(), object: id, character: old_character, rig: old_rig, positions });
    let o = s.scene.get(id).expect("checked");
    let c = o.character.as_deref().expect("set");
    Ok(json!({"object": summary(o), "sliders": slider_state(&t, c), "pins": c.pins, "fat": (c.fat * 1000.0).round() / 10.0, "fit": sh.fit, "height_cm": (made.height_m * 1000.0).round() / 10.0, "age_years": made.age_years.round(), "limited": made.limited}))
}

pub(crate) fn pack_schema() -> Value {
    json!({
        "type": "object",
        "properties": {
            "action": {"type": "string", "enum": ["status", "download"], "default": "status", "description": "status says whether the bodies are on this computer and where; download fetches the form3d-bodies pack (144 MB, once) through the engine service, checked against the SHA-256 the engine carries."}
        },
        "required": [],
        "additionalProperties": false
    })
}

/// The bodies pack: installed or not, where, and the record the service downloads it by.
pub(crate) fn pack(_: &mut Session, args: &Value) -> Result<Value, CommandError> {
    let r = record();
    let action = args.get("action").and_then(Value::as_str).unwrap_or("status");
    let ready = installed(&r);
    if action == "download" && !ready {
        return Err(CommandError::new("needs_service", "the engine service downloads the bodies; start formsculpt's service, or run ./formsculpt packs bodies"));
    }
    if action != "status" && action != "download" {
        return Err(bad("action is status or download"));
    }
    let bases: Vec<Value> = fsc_core::character::BASES.iter().map(|(b, f)| json!({"base": b, "file": f, "vertices": r["bodies"][*f]["vertices"], "licence": r["bodies"][*f]["licence"]})).collect();
    Ok(json!({
        "installed": ready, "library": r["library"], "version": r["version"], "bytes": r["bytes"],
        "folder": pack_dir(&r).map(|d| d.to_string_lossy().to_string()), "bases": bases,
        "record": {"library": r["library"], "version": r["version"], "asset": r["asset"], "url": r["url"], "sha256": r["sha256"]}
    }))
}

/// The 30 sliders as the person sees them: groups, names, ranges and defaults in display units, hints, sides.
pub(crate) fn controls(s: &mut Session, _: &Value) -> Result<Value, CommandError> {
    let t = table(s)?;
    let groups: Vec<Value> = t.groups.iter().map(|g| json!({"id": g.id, "name": g.name})).collect();
    let sliders: Vec<Value> = t
        .sliders
        .iter()
        .map(|d| json!({"id": d.id, "name": d.name, "group": d.group, "unit": d.unit, "min": d.to_display(d.min), "max": d.to_display(d.max), "default": d.to_display(d.default), "low": d.low, "high": d.high, "hint": d.hint, "sides": d.sides}))
        .collect();
    Ok(json!({"groups": groups, "sliders": sliders, "bases": fsc_core::character::BASES.iter().map(|(b, _)| *b).collect::<Vec<_>>()}))
}

pub(crate) fn add_schema() -> Value {
    json!({
        "type": "object",
        "properties": {
            "base": {"type": "string", "enum": fsc_core::character::BASES.iter().map(|(b, _)| *b).collect::<Vec<_>>(), "default": "mhr", "description": "mhr: the Momentum Human Rig (18,439 vertices, 127 joints, the default); mhr_lod0: its 73,639-vertex level; mpfb2: the MakeHuman base (13,380 vertices, 53 joints)."},
            "name": {"type": "string", "maxLength": 120, "description": "The object's name; Character when omitted."},
            "sliders": {"type": "object", "additionalProperties": {"type": "number"}, "description": "Slider values to start from, as shown (most -100 to 100 with 0 average, height in cm 145 to 210, age in years 18 to 90); list_body_controls names them. Unset sliders are at their default."}
        },
        "required": [],
        "additionalProperties": false
    })
}

/// Adds a Character: the body evaluated from the sliders, with its UVs, skeleton and skin weights, standing on the
/// floor at the origin.
pub(crate) fn add(s: &mut Session, args: &Value) -> Result<Value, CommandError> {
    let started = std::time::Instant::now();
    let base = args.get("base").and_then(Value::as_str).unwrap_or("mhr").to_string();
    let m = model(s, &base)?;
    let t = table(s)?;
    let mut sliders = BTreeMap::new();
    sliders_arg(&t, args.get("sliders"), &mut sliders)?;
    let k = units(s);
    let state = Character { base, sliders, ..Default::default() };
    let made = make(&m, &shaped(&m, &t, &state)?, k)?;
    let mut mesh = Mesh::new(made.positions.clone(), made.indices);
    mesh.uvs = made.uvs;
    let mut rig = Rig::new(made.joints, made.positions.clone());
    rig.skin = Arc::new(made.skin);
    let reply = crate::build_cmds::add(s, args, "Character", mesh, started);
    let id = reply["active"].as_u64().map(|i| i as ObjectId).ok_or_else(|| failed("the character was not added"))?;
    let o = s.scene.get_mut(id).expect("just added");
    o.rig = Some(Box::new(rig));
    o.character = Some(Box::new(Character { body: Arc::new(made.positions), ..state }));
    o.material.subsurface = o.material.subsurface.max(0.35);
    let o = s.scene.get(id).expect("just added");
    Ok(json!({"object": summary(o), "sliders": slider_state(&t, o.character.as_deref().expect("set")), "height_cm": (made.height_m * 1000.0).round() / 10.0, "age_years": made.age_years.round(), "limited": made.limited, "ms": started.elapsed().as_millis()}))
}

pub(crate) fn shape_schema() -> Value {
    json!({
        "type": "object",
        "properties": {
            "id": {"type": "integer", "minimum": 1, "description": "Character object id; the active object when omitted."},
            "sliders": {"type": "object", "additionalProperties": {"type": "number"}, "description": "Slider values as shown (most -100 to 100, height in cm, age in years), merged over the character's own; <id>.left or <id>.right sets one side of a slider with sides."},
            "reset": {"type": "boolean", "default": false, "description": "Start from every slider at its default instead of the character's values."}
        },
        "required": [],
        "additionalProperties": false
    })
}

pub(crate) fn shape(s: &mut Session, args: &Value) -> Result<Value, CommandError> {
    let id = target(s, args)?;
    let mut sliders = character_of(s.scene.get(id).expect("checked"))?.sliders.clone();
    if args.get("reset").and_then(Value::as_bool).unwrap_or(false) {
        sliders.clear();
    }
    let t = table(s)?;
    sliders_arg(&t, args.get("sliders"), &mut sliders)?;
    reshape(s, id, "Body Shape", |c| c.sliders = sliders)
}

/// The tapes on the character's body as its state shapes it (before anything sculpted on it), in centimetres,
/// with the pins, and with `lines` each tape's points in scene units for drawing.
pub(crate) fn measurements(s: &mut Session, id: ObjectId, lines: bool) -> Result<Value, CommandError> {
    let c = character_of(s.scene.get(id).expect("checked"))?.clone();
    let m = model(s, &c.base)?;
    let t = table(s)?;
    let k = units(s);
    let sh = shaped(&m, &t, &c)?;
    let measurer = Measurer::new(&m, &sh.prior).map_err(failed)?;
    let readings = measurer.measure(&sh.shape, Some(sh.height_m)).map_err(failed)?;
    let tapes: Vec<Value> = readings
        .iter()
        .map(|r| json!({"tape": r.name, "label": r.label, "group": r.group.name(), "cm": (r.cm * 10.0).round() / 10.0, "pinned_cm": c.pins.get(&r.name)}))
        .collect();
    let mut csv = String::from("tape,label,group,cm,pinned_cm\n");
    for r in &readings {
        csv.push_str(&format!("{},{},{},{:.1},{}\n", r.name, r.label, r.group.name(), r.cm, c.pins.get(&r.name).map(|p| format!("{p:.1}")).unwrap_or_default()));
    }
    let mut out = json!({"id": id, "tapes": tapes, "pins": c.pins, "fat": (c.fat * 1000.0).round() / 10.0, "fit": sh.fit, "csv": csv});
    if lines {
        let polylines = measurer.polylines(&sh.shape, Some(sh.height_m)).map_err(failed)?;
        out["lines"] = polylines.into_iter().map(|(n, pts)| json!({"tape": n, "points": pts.iter().map(|p| (*p * k).to_array()).collect::<Vec<_>>()})).collect();
    }
    Ok(out)
}

pub(crate) fn measure_schema() -> Value {
    json!({
        "type": "object",
        "properties": {
            "id": {"type": "integer", "minimum": 1, "description": "Character object id; the active object when omitted."},
            "lines": {"type": "boolean", "default": false, "description": "Also give each tape's points in scene units, for drawing the tapes."}
        },
        "required": [],
        "additionalProperties": false
    })
}

pub(crate) fn measure(s: &mut Session, args: &Value) -> Result<Value, CommandError> {
    let id = target(s, args)?;
    measurements(s, id, args.get("lines").and_then(Value::as_bool).unwrap_or(false))
}

fn tape_names() -> Vec<String> {
    frg_measure::default_names()
}

pub(crate) fn pin_schema() -> Value {
    json!({
        "type": "object",
        "properties": {
            "id": {"type": "integer", "minimum": 1, "description": "Character object id; the active object when omitted."},
            "pins": {"type": "object", "additionalProperties": {"type": ["number", "null"]}, "description": "Tape name to a target in centimetres, or null to unpin it: height, shoulder_width, inseam, shoulder_height, neck, chest, waist, hip, arm_length, upper_arm, thigh, calf, wrist, head. A height pin sets the height exactly; the others are fitted by the staged solve (frame, torso, limbs, extremities) and hold while the sliders move."},
            "clear": {"type": "boolean", "default": false, "description": "Unpin every tape first."}
        },
        "required": [],
        "additionalProperties": false
    })
}

pub(crate) fn pin(s: &mut Session, args: &Value) -> Result<Value, CommandError> {
    let id = target(s, args)?;
    let mut pins = character_of(s.scene.get(id).expect("checked"))?.pins.clone();
    if args.get("clear").and_then(Value::as_bool).unwrap_or(false) {
        pins.clear();
    }
    let names = tape_names();
    if let Some(map) = args.get("pins").and_then(Value::as_object) {
        for (tape, v) in map {
            if !names.contains(tape) {
                return Err(bad(format!("there is no tape {tape}; it is one of {}", names.join(", "))));
            }
            match v {
                Value::Null => {
                    pins.remove(tape);
                }
                x => {
                    let cm = x.as_f64().filter(|f| f.is_finite() && *f > 0.0 && *f < 300.0).ok_or_else(|| bad(format!("pin {tape} needs centimetres between 0 and 300, or null")))? as f32;
                    pins.insert(tape.clone(), cm);
                }
            }
        }
    }
    reshape(s, id, "Pin Measurement", |c| c.pins = pins)
}

pub(crate) fn fat_schema() -> Value {
    json!({
        "type": "object",
        "properties": {
            "id": {"type": "integer", "minimum": 1, "description": "Character object id; the active object when omitted."},
            "amount": {"type": "number", "minimum": -200, "maximum": 200, "description": "Add this much fat, -100 to 100 being the Body fat slider's whole change from 0 to 100, with the height, shoulder height, neck and every pinned tape held."},
            "value": {"type": "number", "minimum": -200, "maximum": 200, "description": "Or set the fat adjustment to this value (0 takes it away)."}
        },
        "required": [],
        "additionalProperties": false
    })
}

pub(crate) fn fat(s: &mut Session, args: &Value) -> Result<Value, CommandError> {
    let id = target(s, args)?;
    let now = character_of(s.scene.get(id).expect("checked"))?.fat;
    let num = |k: &str| args.get(k).and_then(Value::as_f64).filter(|f| f.is_finite()).map(|f| f as f32 / 100.0);
    let next = match (num("value"), num("amount")) {
        (Some(v), None) => v,
        (None, Some(a)) => now + a,
        (Some(_), Some(_)) => return Err(bad("give amount or value, not both")),
        (None, None) => return Err(bad("give amount (added) or value (set), as the Body fat slider shows them")),
    };
    reshape(s, id, "Adjust Fat", |c| c.fat = next.clamp(-2.0, 2.0))
}

pub(crate) fn export_schema() -> Value {
    json!({
        "type": "object",
        "properties": {
            "id": {"type": "integer", "minimum": 1, "description": "Character object id; the active object when omitted."},
            "path": {"type": "string", "minLength": 1, "description": "The .csv file to write: tape, label, group, centimetres and the pin, one row a tape."}
        },
        "required": ["path"],
        "additionalProperties": false
    })
}

pub(crate) fn export_csv(s: &mut Session, args: &Value) -> Result<Value, CommandError> {
    let id = target(s, args)?;
    let path = args.get("path").and_then(Value::as_str).ok_or_else(|| bad("path is required"))?;
    if !path.to_ascii_lowercase().ends_with(".csv") {
        return Err(bad("the measurements are written as a .csv file"));
    }
    let m = measurements(s, id, false)?;
    let csv = m["csv"].as_str().unwrap_or_default();
    std::fs::write(path, csv).map_err(|e| CommandError::new("io_failed", format!("could not write {path}: {e}")))?;
    Ok(json!({"id": id, "path": path, "bytes": csv.len(), "tapes": m["tapes"].as_array().map(Vec::len)}))
}

pub(crate) fn target_schema() -> Value {
    json!({
        "type": "object",
        "properties": {"id": {"type": "integer", "minimum": 1, "description": "Character object id; the active object when omitted."}},
        "required": [],
        "additionalProperties": false
    })
}

pub(crate) fn get(s: &mut Session, args: &Value) -> Result<Value, CommandError> {
    let id = target(s, args)?;
    let o = s.scene.get(id).expect("checked");
    let c = o.character.as_deref().ok_or_else(|| CommandError::new("no_character", format!("object {id} is not a Character")))?.clone();
    let fits = o.character_fits();
    let t = table(s).ok();
    Ok(json!({"id": id, "base": c.base, "file": c.file(), "fits": fits, "stored": c.sliders, "sliders": t.map(|t| slider_state(&t, &c))}))
}

pub(crate) fn detach(s: &mut Session, args: &Value) -> Result<Value, CommandError> {
    let id = target(s, args)?;
    let o = s.scene.get_mut(id).expect("checked");
    let old = o.character.take().ok_or_else(|| CommandError::new("no_character", format!("object {id} is not a Character")))?;
    let rig = o.rig.clone();
    o.revision += 1;
    s.history.push(Edit::Character { label: "Detach Character".into(), object: id, character: Some(old), rig, positions: Vec::new() });
    Ok(json!({"object": summary(s.scene.get(id).expect("checked"))}))
}

/// What a GoF entry says of a Character: its base, body file and slider values as shown, so the receiving app can
/// make the same body from its own copy of the pack. Null for any other object.
pub(crate) fn gof_entry(s: &mut Session, id: ObjectId) -> Value {
    let Some(c) = s.scene.get(id).and_then(|o| o.character.as_deref().cloned()) else { return Value::Null };
    let r = record();
    let sliders = table(s).map(|t| slider_state(&t, &c)).unwrap_or(Value::Null);
    json!({"base": c.base, "file": c.file(), "pack": {"library": r["library"], "version": r["version"]}, "sliders": sliders, "stored": c.sliders})
}

/// The character's rig with its weights reduced to four a vertex by form3d's exact reduction over sample poses, for
/// apps that read four (FormFabric's garment solver, game engines). The reduction's error is reported in millimetres.
pub(crate) fn four_influences(o: &Object, mm_per_unit: f32) -> Result<(Rig, Value), CommandError> {
    let rig = crate::skin_cmds::export_rig(o).ok_or_else(|| CommandError::new("no_rig", "the character has no rig to send"))?;
    if rig.skin.most() <= 4 {
        return Ok((rig, json!({"reduced": 0})));
    }
    let doc = crate::form3d::document(&rig, &o.mesh.indices);
    let poses = frg_weights::four::sample_poses(&doc, 24, 35.0, 0x5eed).map_err(failed)?;
    let out = frg_weights::four::reduce(&doc, 0, &poses, &frg_weights::four::ReduceOptions::default()).map_err(failed)?;
    let lists: Vec<Vec<(u16, f32)>> = out.skin.joints.iter().zip(&out.skin.weights).map(|(j, w)| (0..4).map(|k| (j[k], w[k])).collect()).collect();
    let report = json!({"reduced": out.reduced, "mean_error_mm": out.mean_error * mm_per_unit, "max_error_mm": out.max_error * mm_per_unit});
    Ok((Rig { skin: Arc::new(Skin::from_lists(&lists)), ..rig }, report))
}
