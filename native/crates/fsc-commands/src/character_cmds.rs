//! Characters: objects made from a form3d body (the Momentum Human Rig by default, MPFB2 as the option), shaped by the
//! 30 body sliders of the form3d-bodies pack and handed to FormFabric as a rigged GLB. The body maths is frg-body's;
//! this file reads the pack, keeps the state on the object and carries sculpted detail across re-shaping.

use std::collections::{BTreeMap, HashMap};
use std::path::PathBuf;
use std::sync::Arc;

use frg_body::{BodyModel, Options, Pose, RegionWeights, Shape, SliderTable, SliderValues};
use frg_layers::Layers;
use frg_measure::{FatOptions, Measurer, SolveOptions};
use fsc_core::{Character, Mesh, Object, ObjectId, Rig, RigJoint, Skin, Xform};
use glam::{Mat4, Vec3};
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
    pub(crate) faces: HashMap<String, Arc<crate::face_cmds::FaceKit>>,
    /// The last iris structure built (seed, pattern, texture size), so a colour change reshades without new noise.
    pub(crate) iris: Option<((u32, u32, usize), Arc<frg_look::eye::IrisBands>)>,
    /// Mouths built this session, by their settings.
    pub(crate) mouths: HashMap<String, Arc<crate::parts_cmds::MouthParts>>,
    pub(crate) index: Option<Arc<frg_basemesh::Index>>,
    pub(crate) layers: Option<Arc<HashMap<String, crate::base_cmds::BaseLayer>>>,
    pub(crate) meshes: HashMap<String, Arc<frg_basemesh::BaseMesh>>,
    /// Each character's skin when a step last settled on it (base_cmds::settle).
    pub(crate) settled: HashMap<ObjectId, Arc<Vec<[f32; 3]>>>,
    pub(crate) gnm: Option<Arc<crate::gnm_cmds::GnmKit>>,
    pub(crate) openings: Option<(String, Arc<crate::eye_cmds::Openings>)>,
    /// Heads read for growing hair on, and the last groom, by what made them.
    pub(crate) heads: HashMap<String, crate::parts_cmds::Groomed>,
    pub(crate) groom: Option<(String, Arc<frg_groom::Groom>)>,
    pub(crate) poses: Option<Arc<frg_pose::PoseLibrary>>,
    pub(crate) ellie: HashMap<String, Arc<crate::ellie_cmds::Ellie>>,
    /// MHR's pose correctives: off when the engine starts, and on only once a person accepted the warning.
    pub(crate) correctives: bool,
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

const GROOM_RECORD: &str = include_str!("../../../form3d-groom.json");

/// The data packs, by the name `./formsculpt packs` uses, with the error a missing one gives and its record.
const PACKS: [(&str, &str, &str); 8] = [
    ("basemeshes", "no_basemeshes_pack", include_str!("../../../form3d-basemeshes.json")),
    ("groom", "no_groom_pack", GROOM_RECORD),
    ("poses", "no_poses_pack", include_str!("../../../form3d-poses.json")),
    ("bodies", "no_body_pack", RECORD),
    ("gnm", "no_gnm_pack", include_str!("../../../form3d-gnm.json")),
    ("ellie", "no_ellie_pack", include_str!("../../../form3d-ellie.json")),
    ("anatomy", "no_anatomy_pack", include_str!("../../../form3d-anatomy.json")),
    ("vision", "no_vision_pack", include_str!("../../../form3d-vision.json")),
];

fn record_of(library: &str) -> Result<Value, CommandError> {
    let (_, _, text) = PACKS.iter().find(|p| p.0 == library).ok_or_else(|| bad(format!("there is no data pack {library}; {}", PACKS.map(|p| p.0).join(", "))))?;
    Ok(serde_json::from_str(text).unwrap_or(Value::Null))
}

/// Whether a data pack is on this computer.
pub(crate) fn have(library: &str) -> bool {
    record_of(library).is_ok_and(|r| installed(&r))
}

/// A file of an installed data pack other than the bodies.
pub(crate) fn read_pack(library: &str, name: &str) -> Result<Vec<u8>, CommandError> {
    let r = record_of(library)?;
    let code = PACKS.iter().find(|p| p.0 == library).map_or("no_pack", |p| p.1);
    let missing = || {
        let bytes = r["bytes"].as_u64().unwrap_or(0);
        let size = if bytes < 1 << 20 { format!("{} KB", bytes / 1024) } else { format!("{} MB", (bytes + 500_000) / 1_000_000) };
        CommandError::new(code, format!("the form3d-{library} pack is not downloaded yet: character_pack with library {library} and action download fetches it ({size}) once"))
    };
    if !installed(&r) {
        return Err(missing());
    }
    let path = pack_dir(&r).ok_or_else(missing)?.join(name);
    std::fs::read(&path).map_err(|e| CommandError::new("io_failed", format!("could not read {}: {e}", path.display())))
}

fn no_groom() -> CommandError {
    CommandError::new("no_groom_pack", "the brow, lash and hairstyle library is not downloaded yet: character_pack with library groom and action download fetches the form3d-groom pack (100 KB) once")
}

/// A file of the form3d-groom pack, which must be installed.
pub(crate) fn read_groom(name: &str) -> Result<Vec<u8>, CommandError> {
    let r = record_of("groom")?;
    if !installed(&r) {
        return Err(no_groom());
    }
    let path = pack_dir(&r).ok_or_else(no_groom)?.join(name);
    std::fs::read(&path).map_err(|e| CommandError::new("io_failed", format!("could not read {}: {e}", path.display())))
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

pub(crate) fn model(s: &mut Session, base: &str) -> Result<Arc<BodyModel>, CommandError> {
    let file = fsc_core::character::BASES.iter().find(|(b, _)| *b == base).map(|(_, f)| *f).ok_or_else(|| {
        if fsc_core::character::ALL_BASES.contains(&base) {
            CommandError::new("not_on_this_base", format!("the {base} base has no body sliders or face rig, so this works only on a Character with the base {}", base_names()))
        } else {
            bad(format!("base is {}", fsc_core::character::ALL_BASES.join(", ")))
        }
    })?;
    if let Some(m) = s.bodies.models.get(file) {
        return Ok(m.clone());
    }
    let bytes = read(&format!("bodies/{file}.f3body"))?;
    let m = Arc::new(BodyModel::from_bytes(&bytes).map_err(failed)?);
    s.bodies.models.insert(file.to_string(), m.clone());
    Ok(m)
}

pub(crate) fn table(s: &mut Session) -> Result<Arc<SliderTable>, CommandError> {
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
pub(crate) fn units(s: &mut Session) -> f32 {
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
    /// Metres per model unit on this body (the height pin's scale).
    pub metres_per_unit: f32,
    /// The evaluation itself (metres), for parts grown on the head.
    pub evaluated: frg_body::Evaluated,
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
    pub layers: String,
    pub face: String,
    /// What a blend adds to the shape for each vertex and joint (model units): the regions' own forms the shape's
    /// values cannot hold. Empty with no blend.
    pub blend: (Vec<Vec3>, Vec<Vec3>),
}

fn region_weights(w: [f32; 4]) -> RegionWeights {
    RegionWeights { head: w[0], torso: w[1], arms: w[2], legs: w[3] }
}

/// The edit layers a Character keeps as JSON, checked; None when there are none or they change nothing.
fn layers_of(text: &str) -> Result<Option<Layers>, CommandError> {
    if text.is_empty() {
        return Ok(None);
    }
    let layers: Layers = serde_json::from_str(text).map_err(|e| bad(format!("the edit layers are not readable: {e}")))?;
    layers.check().map_err(bad)?;
    Ok((layers != Layers::default()).then_some(layers))
}

pub(crate) fn shaped(m: &BodyModel, t: &SliderTable, c: &Character) -> Result<Shaped, CommandError> {
    let mut body = t.apply(m, &SliderValues { values: c.sliders.clone() }).map_err(failed)?;
    let mut fit = json!({});
    let mut extra = (Vec::new(), Vec::new());
    // A blend mixes the character's own slider body with its donors by region (frg-body projects the mix back onto
    // the model's values); the height is the donors' heights weighted by their mean region weight.
    if !c.blend.is_empty() {
        let mut donors = vec![(body.shape.clone(), region_weights(c.blend_self), body.height_m)];
        for d in &c.blend {
            let b = t.apply(m, &SliderValues { values: d.sliders.clone() }).map_err(failed)?;
            donors.push((b.shape, region_weights(d.weights), b.height_m));
        }
        let mix: Vec<(Shape, RegionWeights)> = donors.iter().map(|(s, w, _)| (s.clone(), *w)).collect();
        let blended = m.blend(&mix).map_err(failed)?;
        let share = |w: &RegionWeights| (w.head + w.torso + w.arms + w.legs) / 4.0;
        let total: f32 = donors.iter().map(|(_, w, _)| share(w)).sum();
        if total > 0.0 {
            body.height_m = donors.iter().map(|(_, w, h)| share(w) * h).sum::<f32>() / total;
        }
        fit["blend"] = json!({"rms_mm": blended.rms_mm, "max_mm": blended.max_mm});
        body.shape = blended.shape;
        extra = (blended.offsets, blended.joints);
    }
    let (mut shape, mut height_m) = (body.shape.clone(), body.height_m);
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
    Ok(Shaped { shape, height_m, age_years: body.age_years, limited: body.limited, fit, prior: body.shape, layers: c.layers.clone(), face: c.face.clone(), blend: extra })
}

/// What a body is evaluated from: its shape, the rest offsets of its vertices and joints, the face's joint turns and
/// the options.
pub(crate) struct Evaluation {
    pub shape: Shape,
    pub offsets: Vec<Vec3>,
    pub joints: Vec<Vec3>,
    pub pose: Pose,
    pub opts: Options,
}

fn add_to(sum: &mut Vec<Vec3>, more: &[Vec3]) {
    if sum.is_empty() {
        sum.extend_from_slice(more);
    } else {
        sum.iter_mut().zip(more).for_each(|(a, b)| *a += *b);
    }
}

pub(crate) fn evaluation(m: &BodyModel, sh: &Shaped, kit: Option<&crate::face_cmds::FaceKit>) -> Result<Evaluation, CommandError> {
    let opts = Options { height_m: Some(sh.height_m), ..Default::default() };
    // The face is offsets on the neutral head (marker sculpt, precision handles, fairing, then the jaw edit and the
    // expression carried through it), added to the edit layers' offsets; the layers move the joints.
    let (shape, mut offsets, pose) = match kit {
        Some(kit) => crate::face_cmds::face_offsets(m, kit, &sh.shape, &sh.face)?,
        None => (sh.shape.clone(), Vec::new(), Pose::default()),
    };
    let mut joints = sh.blend.1.clone();
    add_to(&mut offsets, &sh.blend.0);
    if let Some(layers) = layers_of(&sh.layers)? {
        let applied = layers.apply(m, &shape, &opts).map_err(failed)?;
        add_to(&mut offsets, &applied.offsets);
        add_to(&mut joints, &applied.joints);
    }
    Ok(Evaluation { shape, offsets, joints, pose, opts })
}

pub(crate) fn make(m: &BodyModel, sh: &Shaped, k: f32, kit: Option<&crate::face_cmds::FaceKit>) -> Result<Made, CommandError> {
    let Evaluation { shape, offsets, joints, pose, opts } = evaluation(m, sh, kit)?;
    let ev = if offsets.is_empty() && joints.is_empty() { m.evaluate(&shape, &pose, &opts) } else { m.evaluate_layered(&shape, &pose, &opts, &offsets, &joints) }.map_err(failed)?;
    let positions: Vec<[f32; 3]> = ev.positions.iter().map(|p| [p[0] * k, p[1] * k, p[2] * k]).collect();
    let rm = m.render_mesh(&ev);
    let uvs = if rm.indices.len() == ev.indices.len() { rm.indices.iter().map(|&i| rm.uvs[i as usize]).collect() } else { Vec::new() };
    // The skeleton is the evaluation's own (moved by any layers), so the joints sit where the body was built round
    // them; each rest local is the joint's world matrix in its parent's, with translations in scene units.
    if ev.joints.len() != m.joints.len() {
        return Err(failed("the body's evaluation has no skeleton"));
    }
    let mut joints: Vec<RigJoint> = (0..m.joints.len())
        .map(|i| {
            let parent = m.parents.get(i).copied().flatten();
            let local = parent.map_or(ev.joints[i], |p| ev.joints[p].inverse() * ev.joints[i]);
            let mut rest = Xform::from_matrix(local);
            rest.t = (Vec3::from(rest.t) * k).to_array();
            RigJoint { name: m.joints[i].clone(), parent: parent.map(|p| p as u16), rest, inverse_bind: Mat4::IDENTITY.to_cols_array() }
        })
        .collect();
    let probe = Rig::new(joints.clone(), Vec::new());
    for (j, w) in joints.iter_mut().zip(probe.rest_world()) {
        j.inverse_bind = w.inverse().to_cols_array();
    }
    let lists: Vec<Vec<(u16, f32)>> = (0..positions.len()).map(|v| m.influences_of(v).into_iter().map(|(j, w)| (j as u16, w)).collect()).collect();
    Ok(Made { positions, indices: ev.indices.clone(), uvs, joints, skin: Skin::from_lists(&lists), height_m: ev.height_m, age_years: sh.age_years, limited: sh.limited.clone(), metres_per_unit: ev.scale, evaluated: ev })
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

pub(crate) fn character_of(o: &Object) -> Result<&Character, CommandError> {
    let c = o.character.as_deref().ok_or_else(|| CommandError::new("no_character", format!("object {} is not a Character; add_character makes one", o.id)))?;
    if !o.character_fits() {
        return Err(CommandError::new("character_stale", format!("object {}'s vertices no longer match its body; detach_character keeps it as a mesh", o.id)));
    }
    if o.multires.is_some() {
        return Err(CommandError::new("has_levels", "a Character is re-shaped on its lowest level alone; multires_delete_higher first"));
    }
    Ok(c)
}

/// Re-evaluates a character from new slider values: the new body plus what the person sculpted (the rest's
/// difference from the old body), the skeleton moved to the new shape with the pose kept, as one undo step.
pub(crate) fn reshape(s: &mut Session, id: ObjectId, label: &str, change: impl FnOnce(&mut Character)) -> Result<Value, CommandError> {
    let was = character_of(s.scene.get(id).expect("checked"))?.clone();
    let mut next = was.clone();
    change(&mut next);
    let face_only = Character { face: was.face.clone(), ..next.clone() } == was;
    let old_body = next.body.clone();
    let m = model(s, &next.base)?;
    let t = table(s)?;
    let k = units(s);
    let sh = shaped(&m, &t, &next)?;
    let kit = if next.face.is_empty() { None } else { Some(crate::face_cmds::kit(s, &next.base, &m)?) };
    let made = make(&m, &sh, k, kit.as_deref())?;
    let o = s.scene.get(id).expect("checked");
    if made.positions.len() != old_body.len() {
        return Err(failed("the body pack's vertex count differs from the one this character was made with"));
    }
    let now = crate::base_cmds::rest_of(o);
    let rest: Vec<[f32; 3]> = made.positions.iter().zip(now.iter().zip(old_body.iter())).map(|(p, (r, b))| (Vec3::from(*p) + Vec3::from(*r) - Vec3::from(*b)).to_array()).collect();
    let rig = match o.rig.as_deref() {
        Some(old) if old.joints.len() == made.joints.len() => {
            let pose = old.pose.iter().zip(old.joints.iter().zip(&made.joints)).map(|(p, (was, now))| if *p == was.rest { now.rest } else { Xform { t: (Vec3::from(now.rest.t) + Vec3::from(p.t) - Vec3::from(was.rest.t)).to_array(), ..*p } }).collect();
            Rig { joints: made.joints.clone(), pose, rest: Arc::new(rest), ..old.clone() }
        }
        _ => Rig { joints: made.joints.clone(), pose: made.joints.iter().map(|j| j.rest).collect(), skin: Arc::new(made.skin), skinning: Default::default(), rest: Arc::new(rest), corrective: Arc::default() },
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
    let step = Edit::Character { label: label.to_string(), object: id, character: old_character, rig: old_rig, positions };
    let step = crate::eye_cmds::with_eyes(s, id, step, if face_only { crate::parts_cmds::Moved::Face } else { crate::parts_cmds::Moved::Body });
    s.history.push(step);
    s.bodies.settled.remove(&id);
    crate::base_cmds::remember(s);
    let o = s.scene.get(id).expect("checked");
    let c = o.character.as_deref().expect("set");
    Ok(json!({"object": summary(o), "sliders": slider_state(&t, c), "pins": c.pins, "fat": (c.fat * 1000.0).round() / 10.0, "fit": sh.fit, "height_cm": (made.height_m * 1000.0).round() / 10.0, "age_years": made.age_years.round(), "limited": made.limited}))
}

pub(crate) fn pack_schema() -> Value {
    json!({
        "type": "object",
        "properties": {
            "action": {"type": "string", "enum": ["status", "download", "remove", "list"], "default": "status", "description": "status says whether the pack is on this computer and where; download fetches it once through the engine service, checked against the SHA-256 the engine carries; remove deletes it from this computer (it can be downloaded again); list gives the status of every pack."},
            "library": {"type": "string", "enum": PACKS.map(|p| p.0), "default": "bodies", "description": "basemeshes: Blender Studio's Human Base Meshes (57 MB, CC0), the default bodies and the base mesh library; groom: 24 hairstyles, 12 brow and 8 lash styles (100 KB); poses: Blender Studio's pose library (220 KB, CC-BY); bodies: the MHR and MPFB2 bodies the sliders shape (144 MB); gnm: Google's GNM Head (104 MB, Apache-2.0); ellie: Blender Studio's Ellie (166 MB, CC-BY); anatomy: the skull facial tissue is built on (620 KB, BodyParts3D, CC BY 4.0); vision: the face models photo fitting runs (1.5 MB, MediaPipe, Apache-2.0)."}
        },
        "required": [],
        "additionalProperties": false
    })
}

/// A data pack: installed or not, where, and the record the service downloads it by.
pub(crate) fn pack(_: &mut Session, args: &Value) -> Result<Value, CommandError> {
    let library = args.get("library").and_then(Value::as_str).unwrap_or("bodies");
    let r = record_of(library)?;
    let action = args.get("action").and_then(Value::as_str).unwrap_or("status");
    let ready = installed(&r);
    if action == "list" {
        let packs: Vec<Value> = PACKS
            .iter()
            .filter_map(|p| record_of(p.0).ok().map(|r| json!({"library": p.0, "version": r["version"], "bytes": r["bytes"], "installed": installed(&r)})))
            .collect();
        return Ok(json!({"packs": packs}));
    }
    if action == "remove" {
        return Err(CommandError::new("needs_service", "the engine service removes the packs; start formsculpt's service"));
    }
    if action == "download" && !ready {
        return Err(CommandError::new("needs_service", format!("the engine service downloads the packs; start formsculpt's service, or run ./formsculpt packs {library}")));
    }
    if library != "bodies" {
        return Ok(json!({
            "installed": ready, "library": r["library"], "version": r["version"], "bytes": r["bytes"], "styles": r["styles"],
            "folder": pack_dir(&r).map(|d| d.to_string_lossy().to_string()),
            "record": {"library": r["library"], "version": r["version"], "asset": r["asset"], "url": r["url"], "sha256": r["sha256"]}
        }));
    }
    if action != "status" && action != "download" {
        return Err(bad("action is status, download, remove or list"));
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
            "base": {"type": "string", "enum": fsc_core::character::ALL_BASES, "default": fsc_core::character::ALL_BASES[0], "description": "female and male: Blender Studio's realistic bodies; female_stylized and male_stylized: its stylized ones; mhr: the Momentum Human Rig (18,439 vertices, 127 joints) and mhr_lod0 its 73,639-vertex level, shaped by body sliders with a full face rig; mpfb2: the MakeHuman base (13,380 vertices, 53 joints), with sliders; gnm: Google's GNM Head, a head with identity and expression controls; ellie: Blender Studio's Ellie, dressed. Each needs its data pack (character_pack)."},
            "name": {"type": "string", "maxLength": 120, "description": "The object's name; Character when omitted."},
            "level": {"type": "integer", "minimum": 0, "maximum": 5, "description": "For female and male: the subdivision level to start at (a middle one when omitted; set_character_level changes it)."},
            "finish": {"type": "boolean", "default": true, "description": "Give it eyes, a skin look, lips, brows, lashes, hair and, where the base has a mouth, teeth and a tongue. false adds the bare body."},
            "hair": {"type": "string", "description": "The hairstyle it starts with, an id from list_groom_styles (kind hair); for ellie, short gives her short hair."},
            "sliders": {"type": "object", "additionalProperties": {"type": "number"}, "description": "For mhr and mpfb2: slider values to start from, as shown (most -100 to 100 with 0 average, height in cm 145 to 210, age in years 18 to 90); list_body_controls names them. Unset sliders are at their default."}
        },
        "required": [],
        "additionalProperties": false
    })
}

/// Adds a Character on any base, standing on the floor at the origin, and unless told otherwise finishes it: eyes,
/// skin, lips, mouth, brows, lashes and hair, as far as the base takes them and the hair library is here. One undo step.
pub(crate) fn add(s: &mut Session, args: &Value) -> Result<Value, CommandError> {
    let started = fsc_core::time::Instant::now();
    let base = args.get("base").and_then(Value::as_str).unwrap_or(fsc_core::character::ALL_BASES[0]).to_string();
    let level = args.get("level").and_then(Value::as_u64).map(|l| l as u32);
    let first = s.history.pushed();
    let mut reply = if fsc_core::character::MESH_BASES.iter().any(|(b, _)| *b == base) {
        let id = crate::base_cmds::add(s, &base, level, args)?;
        json!({"object": {"id": id}})
    } else if base == fsc_core::character::GNM {
        json!({"object": {"id": crate::gnm_cmds::add(s, args)?}})
    } else if base == fsc_core::character::ELLIE {
        let id = crate::ellie_cmds::add(s, args)?;
        return Ok(json!({"object": summary(s.scene.get(id).expect("just added")), "missing_packs": [], "ms": started.elapsed().as_millis()}));
    } else {
        add_body(s, &base, args)?
    };
    let id = reply["object"]["id"].as_u64().map(|i| i as ObjectId).ok_or_else(|| failed("the character was not added"))?;
    let mut missing: Vec<&str> = Vec::new();
    if args.get("finish").and_then(Value::as_bool).unwrap_or(true) {
        if !have("groom") {
            missing.push("groom");
        }
        if let Err(e) = finish(s, id, &base, args) {
            // Take back the steps already done, so a refused hairstyle leaves nothing behind.
            crate::pose_cmds::join(s, first, "Add Character");
            let _ = s.history.undo(&mut s.scene);
            return Err(e);
        }
    }
    crate::pose_cmds::join(s, first, "Add Character");
    s.scene.active = Some(id);
    reply["object"] = summary(s.scene.get(id).expect("just added"));
    reply["missing_packs"] = json!(missing);
    reply["ms"] = json!(started.elapsed().as_millis());
    Ok(reply)
}

/// The hairstyle and brows a base starts with.
fn first_hair(base: &str) -> (&'static str, &'static str) {
    match base {
        "male" | "male_stylized" => ("side_part_taper", "straight"),
        "female_stylized" => ("long_layers", "soft_arch"),
        "mpfb2" => ("textured_crop", "natural"),
        "gnm" => ("crew", "natural"),
        _ => ("shoulder_straight", "soft_arch"),
    }
}

fn finish(s: &mut Session, id: ObjectId, base: &str, args: &Value) -> Result<(), CommandError> {
    crate::eye_cmds::add(s, &json!({"id": id}))?;
    if !base.starts_with("female") && !base.starts_with("male") {
        crate::parts_cmds::set_mouth(s, &json!({"id": id}))?;
    }
    let (hair, brows) = first_hair(base);
    if have("groom") {
        let style = args.get("hair").and_then(Value::as_str).unwrap_or(hair);
        crate::parts_cmds::set_hairstyle(s, &json!({"id": id, "style": style}))?;
        crate::parts_cmds::set_brows(s, &json!({"id": id, "style": brows}))?;
        crate::parts_cmds::set_lashes(s, &json!({"id": id, "style": "natural"}))?;
    }
    crate::look_cmds::first_look(s, id)
}

/// Adds a body the sliders shape: evaluated from them, with its UVs, skeleton and skin weights.
fn add_body(s: &mut Session, base: &str, args: &Value) -> Result<Value, CommandError> {
    let started = fsc_core::time::Instant::now();
    let base = base.to_string();
    let m = model(s, &base)?;
    let t = table(s)?;
    let mut sliders = BTreeMap::new();
    sliders_arg(&t, args.get("sliders"), &mut sliders)?;
    let k = units(s);
    let state = Character { base, sliders, ..Default::default() };
    let made = make(&m, &shaped(&m, &t, &state)?, k, None)?;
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

pub(crate) fn layers_schema() -> Value {
    json!({
        "type": "object",
        "properties": {
            "id": {"type": "integer", "minimum": 1, "description": "Character object id; the active object when omitted."},
            "layers": {"type": "object", "description": "Edit layers merged over the character's own by top-level key, in bind space so they survive posing and re-shaping: proportions {segments: {pelvis|abdomen|chest|neck|head|clavicle_l|clavicle_r|upper_arm_l|upper_arm_r|forearm_l|forearm_r|hand_l|hand_r|thigh_l|thigh_r|shin_l|shin_r|foot_l|foot_r: {length_pct, width_pct, depth_pct}}, landmarks: [{segment, end, shift_mm: [x,y,z], radius_mm}]}; contours [{segment, samples (mm out from the axis every 2 cm), facing: all|front|back|outer|inner}]; arm_section {left, right: {upper_arm, forearm: {width_pct, depth_pct}}}; shin_relief {left, right: {crest_mm, calf_mm, calf_height, calf_balance}}; back_surface {spine_groove_mm, scapula_mm, lumbar_mm, erector_mm}; foot_profile {left, right: {arch_mm, instep_mm, heel_width_pct, ball_width_pct}}; breasts and glutes {left, right: {projection_mm, lift_mm, spread_mm, radius_mm, upper_pole, centre_mm: [u,v], fold_mm}}; keep_height."},
            "reset": {"type": "boolean", "default": false, "description": "Remove every edit layer first."}
        },
        "required": [],
        "additionalProperties": false
    })
}

/// Sets a Character's edit layers: the given top-level layers replace its own, checked by frg-layers before the
/// body is evaluated again.
pub(crate) fn set_layers(s: &mut Session, args: &Value) -> Result<Value, CommandError> {
    let id = target(s, args)?;
    let own = character_of(s.scene.get(id).expect("checked"))?.layers.clone();
    let mut merged: serde_json::Map<String, Value> = if args.get("reset").and_then(Value::as_bool).unwrap_or(false) || own.is_empty() {
        serde_json::Map::new()
    } else {
        serde_json::from_str(&own).unwrap_or_default()
    };
    if let Some(v) = args.get("layers").filter(|v| !v.is_null()) {
        let map = v.as_object().ok_or_else(|| bad("layers is an object of layer name to its settings"))?;
        for (k, x) in map {
            merged.insert(k.clone(), x.clone());
        }
    }
    let text = Value::Object(merged).to_string();
    let parsed = layers_of(&text)?;
    let text = if parsed.is_some() { text } else { String::new() };
    let mut reply = reshape(s, id, "Edit Layers", |c| c.layers = text.clone())?;
    reply["layers"] = serde_json::from_str(&text).unwrap_or(Value::Null);
    Ok(reply)
}

pub(crate) fn blend_schema() -> Value {
    let region = json!({"oneOf": [{"type": "number", "minimum": 0}, {"type": "object", "properties": {"head": {"type": "number", "minimum": 0}, "torso": {"type": "number", "minimum": 0}, "arms": {"type": "number", "minimum": 0}, "legs": {"type": "number", "minimum": 0}}, "additionalProperties": false}]});
    json!({
        "type": "object",
        "properties": {
            "id": {"type": "integer", "minimum": 1, "description": "Character object id; the active object when omitted."},
            "donors": {"type": "array", "maxItems": 4, "items": {"type": "object", "properties": {"id": {"type": "integer", "minimum": 1}, "weight": region}, "required": ["id"], "additionalProperties": false}, "description": "Other Characters on the same base to mix in, each with a weight (one number, or per region: head, torso, arms, legs). Their slider values are taken now; later changes to them do not follow."},
            "self": region,
            "clear": {"type": "boolean", "default": false, "description": "Remove the blend: the body is its own sliders again."}
        },
        "required": [],
        "additionalProperties": false
    })
}

fn region_arg(v: Option<&Value>, default: f32) -> Result<[f32; 4], CommandError> {
    let num = |x: &Value| x.as_f64().filter(|f| f.is_finite() && *f >= 0.0).map(|f| f as f32);
    match v {
        None | Some(Value::Null) => Ok([default; 4]),
        Some(Value::Object(m)) => Ok(["head", "torso", "arms", "legs"].map(|r| m.get(r).and_then(num).unwrap_or(default))),
        Some(x) => num(x).map(|w| [w; 4]).ok_or_else(|| bad("a blend weight is a number of at least 0, or one per region")),
    }
}

/// Mixes other Characters' bodies into this one by region (the three corners of the window's triangle pad are the
/// character and two donors). One undo step.
pub(crate) fn blend(s: &mut Session, args: &Value) -> Result<Value, CommandError> {
    let id = target(s, args)?;
    let base = character_of(s.scene.get(id).expect("checked"))?.base.clone();
    if args.get("clear").and_then(Value::as_bool).unwrap_or(false) {
        return reshape(s, id, "Body Blend", |c| {
            c.blend.clear();
            c.blend_self = [1.0; 4];
        });
    }
    let mut donors = Vec::new();
    for d in args.get("donors").and_then(Value::as_array).ok_or_else(|| bad("donors lists the Characters to mix in"))? {
        let did = d.get("id").and_then(Value::as_u64).and_then(|i| ObjectId::try_from(i).ok()).ok_or_else(|| bad("each donor needs an id"))?;
        if did == id {
            return Err(bad("a Character is its own first donor; give its weight as self"));
        }
        let o = s.scene.get(did).ok_or_else(|| CommandError::new("not_found", format!("no object {did}")))?;
        let c = o.character.as_deref().ok_or_else(|| bad(format!("object {did} is not a Character")))?;
        if c.base != base {
            return Err(bad(format!("object {did} is on the {} base; a blend mixes bodies of one base", c.base)));
        }
        donors.push(fsc_core::character::Donor { name: o.name.clone(), sliders: c.sliders.clone(), weights: region_arg(d.get("weight"), 1.0)? });
    }
    let own = region_arg(args.get("self"), 1.0)?;
    if own.iter().enumerate().any(|(r, w)| w + donors.iter().map(|d| d.weights[r]).sum::<f32>() <= 0.0) {
        return Err(bad("every region needs some weight on a donor or on the character itself"));
    }
    reshape(s, id, "Body Blend", |c| {
        c.blend = donors;
        c.blend_self = own;
    })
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
    let t = if c.has_sliders() { table(s).ok() } else { None };
    let kinds = crate::pose_cmds::kinds(&c.base);
    let blend: Vec<Value> = c.blend.iter().map(|d| json!({"name": d.name, "weights": {"head": d.weights[0], "torso": d.weights[1], "arms": d.weights[2], "legs": d.weights[3]}})).collect();
    let own = c.blend_self;
    Ok(json!({
        "id": id, "base": c.base, "file": c.file(), "fits": fits, "has_sliders": c.has_sliders(), "has_mouth": c.has_sliders() || c.base == fsc_core::character::GNM,
        "level": c.level, "levels": crate::base_cmds::levels(s, &c), "pose": crate::pose_cmds::state(&c), "pose_kinds": kinds,
        "gnm": crate::gnm_cmds::state(s, &c), "ellie": crate::ellie_cmds::info(s, &c), "face_box": face_box(s, &c), "stored": c.sliders, "sliders": t.map(|t| slider_state(&t, &c)),
        "pins": c.pins, "fat": (c.fat * 1000.0).round() / 10.0,
        "layers": serde_json::from_str::<Value>(&c.layers).unwrap_or(Value::Null),
        "face": serde_json::from_str::<Value>(&c.face).unwrap_or(Value::Null),
        "eyes": crate::eye_cmds::state(s, &c),
        "parts": crate::parts_cmds::state(s, &c),
        "look": crate::look_cmds::state(&c),
        "blend": if blend.is_empty() { Value::Null } else { json!({"self": {"head": own[0], "torso": own[1], "arms": own[2], "legs": own[3]}, "donors": blend}) }
    }))
}

/// The box round a character's head and shoulders, for a view to frame: Ellie's head, or a head's size about the eyes.
fn face_box(s: &Session, c: &Character) -> Value {
    let bounds = |id: &ObjectId| s.scene.get(*id).map(|o| o.mesh.bounds());
    if let Some(b) = crate::ellie_cmds::head_of(c).as_ref().and_then(bounds) {
        return json!({"min": b.min.to_array(), "max": b.max.to_array()});
    }
    let eyes: Vec<fsc_core::Aabb> = crate::eye_cmds::objects_of(c).iter().filter_map(bounds).collect();
    let [l, r] = eyes.as_slice() else { return Value::Null };
    let (a, b) = ((l.min + l.max) * 0.5, (r.min + r.max) * 0.5);
    let span = a.distance(b);
    // Measured in eyes, a stylized head is smaller, and the same box would reach far down the body.
    let (down, size) = if c.base.ends_with("_stylized") { (-0.15, 0.68) } else { (0.35, 0.92) };
    let middle = (a + b) * 0.5 - Vec3::Y * down * span;
    let half = Vec3::new(1.3, 1.9, 1.0) * size * span;
    json!({"min": (middle - half).to_array(), "max": (middle + half).to_array()})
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
    let library = if c.mesh_base().is_some() { "basemeshes" } else if c.has_sliders() { "bodies" } else { c.base.as_str() };
    let r = record_of(library).unwrap_or(Value::Null);
    let sliders = if c.has_sliders() { table(s).map(|t| slider_state(&t, &c)).unwrap_or(Value::Null) } else { Value::Null };
    let look = crate::look_cmds::record(s, id).ok().and_then(|r| serde_json::from_str::<Value>(&r.to_json()).ok()).unwrap_or(Value::Null);
    json!({"base": c.base, "file": c.file(), "pack": {"library": r["library"], "version": r["version"]}, "sliders": sliders, "stored": c.sliders, "look": look})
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
