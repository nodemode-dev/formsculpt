//! A Character's face on frg-facesolve: marker sculpting over the base's own face basis, the precision handles,
//! fairing of that layer, and the face rig's expressions and jaw edits. The face is state on the Character (JSON in
//! `Character::face`) evaluated with the body every time; nothing here touches posed positions.

use std::collections::BTreeMap;
use std::sync::{Arc, OnceLock};

use frg_body::{BodyModel, Pose, Shape};
use frg_facesolve::{Face, FaceInput, FaceRig, FairOptions, Fairing, JawEdit, MarkerSolve, Precision, JAW_LIMITS, LAMBDA, MAX_HANDLES};
use fsc_core::ObjectId;
use glam::Vec3;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

use crate::character_cmds::{character_of, model, reshape};
use crate::sculpt_cmds::target;
use crate::{CommandError, Session};

fn bad(msg: impl Into<String>) -> CommandError {
    CommandError::new("bad_arguments", msg)
}

fn failed(msg: impl Into<String>) -> CommandError {
    CommandError::new("face_failed", msg)
}

/// What a base's face needs, built once per base and kept for the session: the head, markers and basis, the face
/// rig, and (when first asked for) the fairing operator precomputed from the base's rest mesh.
pub struct FaceKit {
    pub face: Face,
    pub rig: Option<FaceRig>,
    fairing: OnceLock<Fairing>,
}

impl FaceKit {
    fn fairing(&self, m: &BodyModel) -> &Fairing {
        self.fairing.get_or_init(|| self.face.fairing(m, &FairOptions::default()))
    }
}

pub(crate) fn kit(s: &mut Session, base: &str, m: &BodyModel) -> Result<Arc<FaceKit>, CommandError> {
    if let Some(k) = s.bodies.faces.get(base) {
        return Ok(k.clone());
    }
    let face = Face::new(m).map_err(failed)?;
    let k = Arc::new(FaceKit { face, rig: FaceRig::new(m).ok(), fairing: OnceLock::new() });
    s.bodies.faces.insert(base.to_string(), k.clone());
    Ok(k)
}

fn one() -> f32 {
    1.0
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
struct HandleState {
    vertex: u32,
    radius_mm: f32,
    offset_mm: [f32; 3],
}

/// The face as a Character keeps it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
struct FaceState {
    coefficients: Vec<f32>,
    handles: Vec<HandleState>,
    #[serde(default = "one")]
    precision_strength: f32,
    expression: BTreeMap<String, f32>,
    jaw: JawEdit,
    fair: f32,
    /// Facial tissue: muscle cable activations by name (0..1), solved on frg-tissue's cage over the skull.
    muscles: BTreeMap<String, f32>,
}

impl Default for FaceState {
    fn default() -> Self {
        FaceState { coefficients: Vec::new(), handles: Vec::new(), precision_strength: 1.0, expression: BTreeMap::new(), jaw: JawEdit::default(), fair: 0.0, muscles: BTreeMap::new() }
    }
}

fn state_of(text: &str) -> Result<FaceState, CommandError> {
    if text.is_empty() {
        return Ok(FaceState::default());
    }
    serde_json::from_str(text).map_err(|e| failed(format!("the face is not readable: {e}")))
}

fn text_of(f: &FaceState) -> String {
    if *f == FaceState::default() {
        String::new()
    } else {
        serde_json::to_string(f).unwrap_or_default()
    }
}

/// The face's part of an evaluation: the shape to evaluate (the neutral one when expressions are in play), the
/// rest-space offsets per vertex (model units) and the pose with the face's joint turns.
pub(crate) fn face_offsets(m: &BodyModel, kit: &FaceKit, shape: &Shape, text: &str) -> Result<(Shape, Vec<Vec3>, Pose), CommandError> {
    let f = state_of(text)?;
    let n = m.vertex_count();
    let mut layer = if f.coefficients.is_empty() { vec![Vec3::ZERO; n] } else { kit.face.offsets(&f.coefficients, None) };
    if !f.handles.is_empty() {
        let upm = 1.0 / m.metres_per_unit;
        let mut p = Precision::new(upm);
        p.strength = f.precision_strength;
        for h in &f.handles {
            p.add(h.vertex, h.radius_mm / 1000.0 * upm, Vec3::from(h.offset_mm) / 1000.0 * upm).map_err(failed)?;
        }
        let rest: Vec<Vec3> = m.rest(shape).positions.iter().zip(&layer).map(|(p, d)| *p + *d).collect();
        p.factor(&rest).map_err(failed)?;
        for (l, d) in layer.iter_mut().zip(p.displacement(&rest, &kit.face.head.mask).map_err(failed)?) {
            *l += d;
        }
    }
    if f.muscles.values().any(|a| *a > 0.0) {
        let tissue = tissue_for(m, shape)?;
        let (offsets, _) = tissue.solve(&f.muscles);
        if offsets.len() == layer.len() {
            for (l, o) in layer.iter_mut().zip(offsets) {
                *l += o;
            }
        }
    }
    if f.fair > 0.0 {
        let mut faired = layer.clone();
        kit.fairing(m).apply(&mut faired);
        let t = f.fair.clamp(0.0, 1.0);
        for (l, s) in layer.iter_mut().zip(faired) {
            *l = l.lerp(s, t);
        }
    }
    let input = FaceInput { expression: f.expression.clone(), jaw: f.jaw.clamped(), ..Default::default() };
    match &kit.rig {
        Some(rig) if !input.expression.is_empty() || !input.jaw.is_zero() => {
            let (neutral, offsets) = rig.offsets(m, shape, &input, Some(&layer)).map_err(failed)?;
            Ok((neutral, offsets, rig.pose(m, &Pose::default(), &input)))
        }
        _ => Ok((shape.clone(), layer, Pose::default())),
    }
}

/// The face rig's input (expression controls and jaw edit) a Character's face state gives, for the mouth's jaw.
pub(crate) fn face_input(text: &str) -> Result<FaceInput, CommandError> {
    let f = state_of(text)?;
    Ok(FaceInput { expression: f.expression, jaw: f.jaw.clamped(), ..Default::default() })
}

/// The facial tissue of a base at a shape: frg-tissue's cage between the skin and the form3d-anatomy skull
/// registered to this head. Building it takes a while, so the last one is kept by its base and shape.
pub(crate) fn tissue_for(m: &BodyModel, shape: &Shape) -> Result<Arc<frg_tissue::FaceTissue>, CommandError> {
    static LAST: std::sync::Mutex<Option<(String, Arc<frg_tissue::FaceTissue>)>> = std::sync::Mutex::new(None);
    let key = format!("{}|{}", m.name, serde_json::to_string(shape).unwrap_or_default());
    if let Some((k, t)) = LAST.lock().ok().and_then(|l| l.clone()) {
        if k == key {
            return Ok(t);
        }
    }
    let atlas = frg_tissue::SkullAtlas::from_bytes(&crate::character_cmds::read_pack("anatomy", "anatomy/skull.f3anat")?).map_err(failed)?;
    let reg = frg_tissue::register(m, shape, &atlas).map_err(failed)?;
    let t = Arc::new(frg_tissue::FaceTissue::new(m, shape, &atlas, &reg, &frg_tissue::CageSpec::default()).map_err(failed)?);
    if let Ok(mut l) = LAST.lock() {
        *l = Some((key, t.clone()));
    }
    Ok(t)
}

pub(crate) fn muscles_schema() -> Value {
    id_schema(json!({
        "activations": {"type": "object", "additionalProperties": {"type": "number", "minimum": 0, "maximum": 1}, "description": "Muscle cable activations by name (list_face_muscles names the 27), merged over the face's own; 0 relaxes one."},
        "reset": {"type": "boolean", "default": false, "description": "Relax every muscle first."}
    }))
}

/// Facial tissue: contracts the face's muscle cables on frg-tissue's two-layer cage over the registered skull, a
/// quasi-static solve whose skin offsets join the face layer. One undo step.
pub(crate) fn set_muscles(s: &mut Session, args: &Value) -> Result<Value, CommandError> {
    let id = target(s, args)?;
    let reset = args.get("reset").and_then(Value::as_bool).unwrap_or(false);
    let given: BTreeMap<String, f32> = match args.get("activations").filter(|v| !v.is_null()) {
        Some(v) => serde_json::from_value(v.clone()).map_err(|e| bad(format!("activations are names to numbers: {e}")))?,
        None => BTreeMap::new(),
    };
    let c = character_of(s.scene.get(id).expect("checked"))?.clone();
    let m = model(s, &c.base)?;
    let t = crate::character_cmds::table(s)?;
    let sh = crate::character_cmds::shaped(&m, &t, &c)?;
    let names = tissue_for(&m, &sh.shape)?.cable_names();
    if let Some(unknown) = given.keys().find(|k| !names.contains(k)) {
        return Err(bad(format!("there is no muscle {unknown}; list_face_muscles names them")));
    }
    let mut reply = change(s, id, "Face Muscles", |f| {
        if reset {
            f.muscles.clear();
        }
        for (k, v) in given {
            if v > 0.0 {
                f.muscles.insert(k, v.clamp(0.0, 1.0));
            } else {
                f.muscles.remove(&k);
            }
        }
        Ok(())
    })?;
    reply["muscles"] = json!(names);
    Ok(reply)
}

/// The face's muscle cables (names from the form3d-anatomy pack) and their activations now.
pub(crate) fn list_muscles(s: &mut Session, args: &Value) -> Result<Value, CommandError> {
    let id = target(s, args)?;
    let c = character_of(s.scene.get(id).expect("checked"))?.clone();
    let m = model(s, &c.base)?;
    let t = crate::character_cmds::table(s)?;
    let sh = crate::character_cmds::shaped(&m, &t, &c)?;
    let names = tissue_for(&m, &sh.shape)?.cable_names();
    Ok(json!({"id": id, "muscles": names, "activations": state_of(&c.face)?.muscles}))
}

pub(crate) fn photo_schema() -> Value {
    id_schema(json!({
        "png_base64": {"type": "string", "description": "A front photograph of a face with a neutral expression, as a base64 PNG."},
        "path": {"type": "string", "description": "A PNG file on the engine's machine, instead of png_base64."},
        "fov_deg": {"type": "number", "minimum": 10, "maximum": 120, "default": 50, "description": "The camera's vertical field of view."},
        "focal_mm": {"type": "number", "minimum": 10, "maximum": 300, "description": "The lens's 35 mm equivalent focal length, instead of fov_deg."}
    }))
}

/// Photo fitting: finds the face in a photograph (MediaPipe's face detector and landmark model from the
/// form3d-vision pack, run by frg-photofit's own reader), fits the head pose and then the face basis to the
/// landmarks over a few rounds, and makes that the character's sculpted face. One undo step.
pub(crate) fn fit_photo(s: &mut Session, args: &Value) -> Result<Value, CommandError> {
    let started = fsc_core::time::Instant::now();
    let id = target(s, args)?;
    let bytes = match (args.get("png_base64").and_then(Value::as_str), args.get("path").and_then(Value::as_str)) {
        (Some(b), None) => base64::Engine::decode(&base64::engine::general_purpose::STANDARD, b.trim()).map_err(|e| bad(format!("png_base64 is not base64: {e}")))?,
        (None, Some(p)) => std::fs::read(p).map_err(|e| CommandError::new("io_failed", format!("could not read {p}: {e}")))?,
        _ => return Err(bad("give exactly one of png_base64 or path")),
    };
    let (w, h, px) = fsc_paint::png_rgba_decode(&bytes).map_err(|e| bad(format!("the photo is not a readable PNG: {e}")))?;
    let flat: Vec<u8> = px.iter().flatten().copied().collect();
    let image = frg_photofit::Image::new(w, h, 4, &flat).map_err(failed)?;
    let detector = frg_photofit::Detector::from_bytes(&crate::character_cmds::read_pack("vision", "models/face_detection_short_range.tflite")?).map_err(failed)?;
    let landmarker = frg_photofit::Landmarker::from_bytes(&crate::character_cmds::read_pack("vision", "models/face_landmark.tflite")?).map_err(failed)?;
    let found = detector.detect(&image).map_err(failed)?;
    let det = found.first().ok_or_else(|| CommandError::new("no_face_found", "no face was found in the photo; use a clear front view"))?;
    let marks = landmarker.landmarks(&image, det, 1).map_err(failed)?;
    let camera = match args.get("focal_mm").and_then(Value::as_f64) {
        Some(f) => frg_photofit::Camera::from_focal_35mm(w, h, f),
        None => frg_photofit::Camera::from_fov(w, h, args.get("fov_deg").and_then(Value::as_f64).unwrap_or(50.0).clamp(10.0, 120.0)),
    };
    let c = character_of(s.scene.get(id).expect("checked"))?.clone();
    if c.base == fsc_core::character::GNM {
        let mut reply = crate::gnm_cmds::fit(s, id, &marks, &camera)?;
        reply["photo"]["width"] = json!(w);
        reply["photo"]["height"] = json!(h);
        reply["photo"]["faces"] = json!(found.len());
        reply["photo"]["ms"] = json!(started.elapsed().as_millis());
        return Ok(reply);
    }
    let m = model(s, &c.base)?;
    let k = kit(s, &c.base, &m)?;
    let t = crate::character_cmds::table(s)?;
    let sh = crate::character_cmds::shaped(&m, &t, &c)?;
    let fit =frg_photofit::fit_face(&m, &sh.shape, &k.face, &marks, &camera, &frg_photofit::FitOptions::default()).map_err(failed)?;
    let coefficients = fit.coefficients.clone();
    let mut reply = change(s, id, "Fit Photo", |f| {
        f.coefficients = coefficients;
        Ok(())
    })?;
    reply["photo"] = json!({"width": w, "height": h, "faces": found.len(), "markers": fit.markers.len(), "error_before_px": fit.error_before_px, "error_after_px": fit.error_after_px, "calibration": fit.calibration, "note": "a starting point for sculpting, not a likeness", "ms": started.elapsed().as_millis()});
    Ok(reply)
}

/// Runs a change to the face state as one undo step.
fn change(s: &mut Session, id: ObjectId, label: &str, edit: impl FnOnce(&mut FaceState) -> Result<(), CommandError>) -> Result<Value, CommandError> {
    let mut f = state_of(&character_of(s.scene.get(id).expect("checked"))?.face)?;
    edit(&mut f)?;
    let text = text_of(&f);
    let mut reply = reshape(s, id, label, |c| c.face = text)?;
    reply["face"] = summary(&f);
    Ok(reply)
}

/// Sets a face's expression controls whole, for a library pose. One undo step.
pub(crate) fn set_controls(s: &mut Session, id: ObjectId, controls: BTreeMap<String, f32>) -> Result<Value, CommandError> {
    change(s, id, "Expression", |f| {
        f.expression = controls.into_iter().filter(|(_, v)| *v != 0.0).collect();
        Ok(())
    })
}

fn summary(f: &FaceState) -> Value {
    json!({
        "sculpted": f.coefficients.iter().any(|c| *c != 0.0),
        "handles": f.handles.iter().enumerate().map(|(i, h)| json!({"handle": i, "vertex": h.vertex, "radius_mm": h.radius_mm, "offset_mm": h.offset_mm})).collect::<Vec<_>>(),
        "precision_strength": f.precision_strength, "expression": f.expression, "jaw": f.jaw, "fair": f.fair, "muscles": f.muscles
    })
}

fn id_schema(extra: Value) -> Value {
    let mut props = json!({"id": {"type": "integer", "minimum": 1, "description": "Character object id; the active object when omitted."}});
    if let (Some(p), Some(e)) = (props.as_object_mut(), extra.as_object()) {
        for (k, v) in e {
            p.insert(k.clone(), v.clone());
        }
    }
    json!({"type": "object", "properties": props, "required": [], "additionalProperties": false})
}

pub(crate) fn markers_schema() -> Value {
    id_schema(json!({}))
}

/// The face's markers where the shown mesh has them, the controls and poses the base can drive, the jaw edit
/// ranges, and the face state.
pub(crate) fn markers(s: &mut Session, args: &Value) -> Result<Value, CommandError> {
    let id = target(s, args)?;
    let c = character_of(s.scene.get(id).expect("checked"))?.clone();
    if c.base == fsc_core::character::GNM {
        return crate::gnm_cmds::markers(s, id);
    }
    let m = model(s, &c.base)?;
    let k = kit(s, &c.base, &m)?;
    let o = s.scene.get(id).expect("checked");
    let marks: Vec<Value> = k.face.landmarks.iter().map(|l| json!({"name": l.name, "vertex": l.vertex, "position": o.mesh.positions.get(l.vertex as usize)})).collect();
    let controls: Vec<Value> = k.rig.as_ref().map(|r| r.controls().iter().map(|c| json!({"id": c.id, "group": c.group, "side": c.side})).collect()).unwrap_or_default();
    let jaw: Vec<Value> = JAW_LIMITS.iter().map(|(n, lo, hi)| json!({"name": n, "min": lo, "max": hi})).collect();
    let state = state_of(&c.face)?;
    let handles: Vec<Value> = state.handles.iter().enumerate().map(|(i, h)| json!({"handle": i, "vertex": h.vertex, "position": o.mesh.positions.get(h.vertex as usize), "radius_mm": h.radius_mm, "offset_mm": h.offset_mm})).collect();
    Ok(json!({
        "id": id, "markers": marks, "handles": handles, "basis": k.face.basis.source, "basis_columns": k.face.basis.columns.len(),
        "controls": controls, "poses": frg_facesolve::pose_names(), "jaw": jaw, "face": summary(&state_of(&c.face)?)
    }))
}

fn vec3(v: Option<&Value>) -> Option<Vec3> {
    let a = v?.as_array().filter(|a| a.len() == 3)?;
    let p = Vec3::new(a[0].as_f64()? as f32, a[1].as_f64()? as f32, a[2].as_f64()? as f32);
    p.is_finite().then_some(p)
}

/// Metres per model unit on the character as its state makes it, and scene units per metre.
fn scales(s: &mut Session, id: ObjectId) -> Result<(f32, f32), CommandError> {
    let c = character_of(s.scene.get(id).expect("checked"))?.clone();
    let m = model(s, &c.base)?;
    let t = crate::character_cmds::table(s)?;
    let k = crate::character_cmds::units(s);
    let sh = crate::character_cmds::shaped(&m, &t, &c)?;
    let made = crate::character_cmds::make(&m, &sh, k, None)?;
    Ok((made.metres_per_unit, k))
}

pub(crate) fn drag_schema() -> Value {
    id_schema(json!({
        "marker": {"type": "string", "description": "The marker dragged, by name (list_face_markers names the 23: head_top, forehead, nose_bridge, nose_tip, chin, eye_l, brow_r, mouth_l, jaw_l, ear_r and the others)."},
        "delta": {"type": "array", "items": {"type": "number"}, "minItems": 3, "maxItems": 3, "description": "How far to move it, in scene units."},
        "depth_only": {"type": "boolean", "default": false, "description": "Move it only in depth (towards or away from the face front), by the delta's front-back part."},
        "pinned": {"type": "array", "items": {"type": "string"}, "description": "Markers held exactly where they are."},
        "lambda": {"type": "number", "exclusiveMinimum": 0, "maximum": 10, "description": "How strongly the solve keeps the whole head's change small (0.03 by default): higher moves less around the marker."}
    }))
}

/// Marker sculpting: the face basis solved so the dragged marker moves by the delta, pinned markers hold, and the
/// rest of the face stays as still as the basis allows. One undo step.
pub(crate) fn drag(s: &mut Session, args: &Value) -> Result<Value, CommandError> {
    let id = target(s, args)?;
    let base = character_of(s.scene.get(id).expect("checked"))?.base.clone();
    let m = model(s, &base)?;
    let k = kit(s, &base, &m)?;
    let name = args.get("marker").and_then(Value::as_str).ok_or_else(|| bad("marker is required"))?;
    let dragged = k.face.marker(name).ok_or_else(|| bad(format!("there is no marker {name}; list_face_markers names them")))?;
    let mut delta = vec3(args.get("delta")).ok_or_else(|| bad("delta is three numbers in scene units"))?;
    if args.get("depth_only").and_then(Value::as_bool).unwrap_or(false) {
        delta = Vec3::new(0.0, 0.0, delta.z);
    }
    let pinned: Vec<usize> = args
        .get("pinned")
        .and_then(Value::as_array)
        .map(|a| a.iter().filter_map(Value::as_str).filter_map(|n| k.face.marker(n)).filter(|i| *i != dragged).collect())
        .unwrap_or_default();
    let lambda = args.get("lambda").and_then(Value::as_f64).map(|l| l as f32).unwrap_or(LAMBDA);
    let (mpu, upm_scene) = scales(s, id)?;
    let target_move = delta / upm_scene / mpu;
    let solve = MarkerSolve::new(&k.face.basis, &k.face.landmarks, &[dragged], &pinned, lambda).map_err(failed)?;
    change(s, id, "Face Marker", |f| {
        f.coefficients = solve.solve(&k.face.basis, &f.coefficients, &[target_move]);
        Ok(())
    })
}

pub(crate) fn precision_schema() -> Value {
    id_schema(json!({
        "action": {"type": "string", "enum": ["add", "move", "remove", "clear", "strength"], "default": "add", "description": "add a handle at a head vertex, a marker or the head vertex nearest point; move a handle's offset; remove one; clear all; or set the layer's strength."},
        "vertex": {"type": "integer", "minimum": 0},
        "marker": {"type": "string"},
        "point": {"type": "array", "items": {"type": "number"}, "minItems": 3, "maxItems": 3, "description": "A point in scene units; the nearest head vertex takes the handle."},
        "handle": {"type": "integer", "minimum": 0, "description": "The handle moved or removed."},
        "offset": {"type": "array", "items": {"type": "number"}, "minItems": 3, "maxItems": 3, "description": "Where the handle should move the surface, in scene units (at most 20 mm a direction)."},
        "radius_mm": {"type": "number", "minimum": 4, "maximum": 90, "default": 22, "description": "The handle's reach."},
        "strength": {"type": "number", "minimum": 0, "maximum": 2, "description": "The whole precision layer's strength (with action strength)."}
    }))
}

/// Precision handles: up to 256 points on the head, each moving the surface by its offset with a smooth kernel,
/// solved together so every handle lands exactly. One undo step.
pub(crate) fn precision(s: &mut Session, args: &Value) -> Result<Value, CommandError> {
    let id = target(s, args)?;
    let base = character_of(s.scene.get(id).expect("checked"))?.base.clone();
    let m = model(s, &base)?;
    let k = kit(s, &base, &m)?;
    let action = args.get("action").and_then(Value::as_str).unwrap_or("add");
    let (_, upm_scene) = scales(s, id)?;
    let mm = |v: Vec3| -> [f32; 3] { (v / upm_scene * 1000.0).clamp(Vec3::splat(-20.0), Vec3::splat(20.0)).to_array() };
    let offset = vec3(args.get("offset")).map(mm);
    let vertex = match (args.get("vertex").and_then(Value::as_u64), args.get("marker").and_then(Value::as_str), vec3(args.get("point"))) {
        (Some(v), _, _) => Some(v as u32),
        (None, Some(name), _) => Some(k.face.landmarks.get(k.face.marker(name).ok_or_else(|| bad(format!("there is no marker {name}")))?).expect("found").vertex),
        (None, None, Some(p)) => {
            let o = s.scene.get(id).expect("checked");
            k.face.head.skin.iter().copied().min_by(|a, b| {
                let d = |v: u32| o.mesh.positions.get(v as usize).map_or(f32::INFINITY, |q| Vec3::from(*q).distance_squared(p));
                d(*a).total_cmp(&d(*b))
            })
        }
        _ => None,
    };
    let radius = args.get("radius_mm").and_then(Value::as_f64).map(|r| (r as f32).clamp(4.0, 90.0)).unwrap_or(22.0);
    let handle = args.get("handle").and_then(Value::as_u64).map(|h| h as usize);
    let strength = args.get("strength").and_then(Value::as_f64).map(|v| (v as f32).clamp(0.0, 2.0));
    let head = k.face.head.mask.clone();
    change(s, id, "Precision Handle", |f| {
        match action {
            "add" => {
                let v = vertex.ok_or_else(|| bad("add needs a vertex, a marker or a point"))?;
                if head.get(v as usize).is_none_or(|w| *w <= 0.0) {
                    return Err(bad("precision handles go on the head"));
                }
                if f.handles.len() >= MAX_HANDLES {
                    return Err(bad(format!("a face holds at most {MAX_HANDLES} precision handles")));
                }
                f.handles.push(HandleState { vertex: v, radius_mm: radius, offset_mm: offset.unwrap_or([0.0; 3]) });
            }
            "move" => {
                let h = f.handles.get_mut(handle.ok_or_else(|| bad("move needs handle"))?).ok_or_else(|| bad("there is no such handle"))?;
                h.offset_mm = offset.ok_or_else(|| bad("move needs offset"))?;
            }
            "remove" => {
                let h = handle.ok_or_else(|| bad("remove needs handle"))?;
                if h >= f.handles.len() {
                    return Err(bad("there is no such handle"));
                }
                f.handles.remove(h);
            }
            "clear" => f.handles.clear(),
            "strength" => f.precision_strength = strength.ok_or_else(|| bad("strength needs strength"))?,
            _ => return Err(bad("action is add, move, remove, clear or strength")),
        }
        Ok(())
    })
}

pub(crate) fn fair_schema() -> Value {
    id_schema(json!({"strength": {"type": "number", "minimum": 0, "maximum": 1, "description": "How much of the faired face to use: 0 leaves the sculpted face as it is, 1 fairs it fully (creases at the lids, lips and nostrils are smoothed along themselves, never across)."}}))
}

/// Fairing of the face layer (marker sculpt and precision handles), by an operator precomputed once from the base's
/// rest mesh; posed positions are never touched. One undo step.
pub(crate) fn fair(s: &mut Session, args: &Value) -> Result<Value, CommandError> {
    let id = target(s, args)?;
    let strength = args.get("strength").and_then(Value::as_f64).ok_or_else(|| bad("strength is required"))? as f32;
    change(s, id, "Fair Face", |f| {
        f.fair = strength.clamp(0.0, 1.0);
        Ok(())
    })
}

pub(crate) fn expression_schema() -> Value {
    id_schema(json!({
        "pose": {"type": "string", "description": "A built-in expression: smile, grin, frown, surprise, fear, anger, disgust, sadness, contempt, kiss, blow, wide_open, squint, blink, wink_left, wink_right, pout, sneer_left."},
        "amount": {"type": "number", "minimum": 0, "maximum": 1, "default": 1, "description": "How much of the pose."},
        "controls": {"type": "object", "additionalProperties": {"type": "number"}, "description": "Face controls 0 to 1 by id (list_face_markers lists the 72: brow_inner_up_l, lid_close_r, mouth_corner_up_l, jaw_open and the others), merged over the pose."},
        "reset": {"type": "boolean", "default": false, "description": "Back to a neutral face first."}
    }))
}

/// Expressions through the face rig's 72 controls (the Momentum Human Rig's expression shapes; MPFB2 has none).
/// One undo step.
pub(crate) fn expression(s: &mut Session, args: &Value) -> Result<Value, CommandError> {
    let id = target(s, args)?;
    let c = character_of(s.scene.get(id).expect("checked"))?.clone();
    let base = c.base.clone();
    let gnm = base == fsc_core::character::GNM;
    let k = if gnm {
        None
    } else {
        let m = model(s, &base)?;
        let k = kit(s, &base, &m)?;
        if k.rig.as_ref().is_none_or(|r| !r.has_expressions()) {
            return Err(CommandError::new("no_expressions", format!("the {base} base has no expression shapes; its jaw edits still work")));
        }
        Some(k)
    };
    let mut next: BTreeMap<String, f32> = BTreeMap::new();
    let keep = !args.get("reset").and_then(Value::as_bool).unwrap_or(false) && args.get("pose").is_none();
    if let Some(p) = args.get("pose").and_then(Value::as_str) {
        let amount = args.get("amount").and_then(Value::as_f64).unwrap_or(1.0).clamp(0.0, 1.0) as f32;
        next = frg_facesolve::pose(p).ok_or_else(|| bad(format!("there is no pose {p}")))?.into_iter().map(|(c, v)| (c, v * amount)).collect();
    }
    let mut given = BTreeMap::new();
    if let Some(map) = args.get("controls").and_then(Value::as_object) {
        for (c, v) in map {
            given.insert(c.clone(), v.as_f64().filter(|f| f.is_finite()).ok_or_else(|| bad(format!("control {c} needs a number")))?.clamp(0.0, 1.0) as f32);
        }
    }
    if gnm {
        let mut all = if keep { crate::gnm_cmds::state_of(&c).expression } else { next };
        all.extend(given);
        return crate::gnm_cmds::set_expression(s, id, all);
    }
    if let Some(rig) = k.as_ref().and_then(|k| k.rig.as_ref()) {
        rig.weights(&given).map_err(bad)?;
    }
    change(s, id, "Expression", |f| {
        if !keep {
            f.expression = next;
        }
        f.expression.extend(given);
        f.expression.retain(|_, v| *v != 0.0);
        Ok(())
    })
}

pub(crate) fn jaw_schema() -> Value {
    let props: serde_json::Map<String, Value> = JAW_LIMITS.iter().map(|(n, lo, hi)| (n.to_string(), json!({"type": "number", "minimum": lo, "maximum": hi}))).collect();
    let mut extra = Value::Object(props);
    extra["reset"] = json!({"type": "boolean", "default": false, "description": "Back to the body's own jaw first."});
    id_schema(extra)
}

/// Jaw edits on the neutral face, in millimetres and degrees: rest opening, protrusion and sideways about the jaw
/// pivot, width at the angles, angle height, and the chin's projection, length and width; expressions act on the
/// edited jaw. One undo step.
pub(crate) fn jaw(s: &mut Session, args: &Value) -> Result<Value, CommandError> {
    let id = target(s, args)?;
    let reset = args.get("reset").and_then(Value::as_bool).unwrap_or(false);
    let mut given = serde_json::Map::new();
    for (n, _, _) in JAW_LIMITS {
        if let Some(v) = args.get(n) {
            given.insert(n.to_string(), json!(v.as_f64().filter(|f| f.is_finite()).ok_or_else(|| bad(format!("{n} needs a number")))?));
        }
    }
    change(s, id, "Edit Jaw", |f| {
        let mut j = if reset { json!({}) } else { serde_json::to_value(f.jaw).unwrap_or(json!({})) };
        for (k, v) in given {
            j[k] = v;
        }
        f.jaw = serde_json::from_value::<JawEdit>(j).map_err(|e| bad(e.to_string()))?.clamped();
        Ok(())
    })
}

pub(crate) fn reset_schema() -> Value {
    id_schema(json!({"part": {"type": "string", "enum": ["all", "sculpt", "precision", "expression", "jaw", "fair"], "default": "all"}}))
}

pub(crate) fn reset(s: &mut Session, args: &Value) -> Result<Value, CommandError> {
    let id = target(s, args)?;
    let part = args.get("part").and_then(Value::as_str).unwrap_or("all").to_string();
    change(s, id, "Reset Face", |f| {
        match part.as_str() {
            "all" => *f = FaceState::default(),
            "sculpt" => f.coefficients.clear(),
            "precision" => f.handles.clear(),
            "expression" => f.expression.clear(),
            "jaw" => f.jaw = JawEdit::default(),
            "fair" => f.fair = 0.0,
            _ => return Err(bad("part is all, sculpt, precision, expression, jaw or fair")),
        }
        Ok(())
    })
}
