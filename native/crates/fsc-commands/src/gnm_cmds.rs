//! Google's GNM Head (Apache-2.0) as a Character, read from the form3d-gnm pack through frg-gnm: an identity, the
//! face controls as its expression and the sculpt as a layer over both. The skin is the character's object and the
//! eyes, teeth and tongue are its parts. Every identity and layer goes through frg-gnm's adult range; a stroke it holds
//! back says so in its reply, which the window shows in its status line.

use std::collections::{BTreeMap, HashMap};
use std::sync::{Arc, OnceLock};

use frg_gnm::{Evaluated, GnmFace, GnmModel, GnmMouth, GnmRig, IdentitySampler, ETHNICITIES, GENDERS, IDENTITY_LIMIT};
use fsc_core::character::GNM;
use fsc_core::{Character, Mesh, ObjectId};
use glam::{Mat4, Vec3};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

use crate::character_cmds::{character_of, read_pack, units};
use crate::history::Edit;
use crate::parts_cmds::id_schema;
use crate::scene_cmds::summary;
use crate::sculpt_cmds::target;
use crate::{CommandError, Session};

fn bad(msg: impl Into<String>) -> CommandError {
    CommandError::new("bad_arguments", msg)
}

fn failed(msg: impl Into<String>) -> CommandError {
    CommandError::new("gnm_failed", msg)
}

/// What a GNM Character keeps beside its sculpt.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct State {
    pub identity: Vec<f32>,
    /// frg-facesolve's face controls, 0 to 1.
    pub expression: BTreeMap<String, f32>,
}

/// The model with what is read off it once: the skin's vertices (every one that is not an eye, a tooth, a gum or the
/// tongue), its triangles over them, their UVs, and the mouth's parts. The rig needs the pack's second head and a
/// second to build, so it waits for the first expression.
pub struct GnmKit {
    model: GnmModel,
    skin: Vec<u32>,
    triangles: Vec<[u32; 3]>,
    uvs: Vec<[f32; 2]>,
    mouth: GnmMouth,
    face: GnmFace,
    rig: OnceLock<Result<GnmRig, String>>,
}

pub(crate) fn kit(s: &mut Session) -> Result<Arc<GnmKit>, CommandError> {
    if let Some(k) = &s.bodies.gnm {
        return Ok(k.clone());
    }
    let model = GnmModel::from_bytes(&read_pack("gnm", "gnm/gnm-head.f3gnm")?).map_err(failed)?;
    let mut keep = vec![true; model.vertex_count()];
    for v in model.group_vertices(&["left_eye", "right_eye", "upper_teeth_and_gums", "lower_teeth_and_gums", "tongue"]).map_err(failed)? {
        keep[v as usize] = false;
    }
    let mut index = vec![u32::MAX; keep.len()];
    let (mut skin, mut triangles, mut uvs) = (Vec::new(), Vec::new(), Vec::new());
    // GNM's own two triangles of each quad, side by side, so the mesh stays quads.
    for (quad, uv) in model.quads().iter().zip(model.quad_uvs()) {
        if !quad.iter().all(|v| keep[*v as usize]) {
            continue;
        }
        for corners in [[0, 1, 2], [0, 2, 3]] {
            triangles.push(corners.map(|q: usize| {
                let v = quad[q] as usize;
                if index[v] == u32::MAX {
                    index[v] = skin.len() as u32;
                    skin.push(v as u32);
                }
                index[v]
            }));
            uvs.extend(corners.map(|q| uv[q]));
        }
    }
    let kit = Arc::new(GnmKit { mouth: GnmMouth::new(&model).map_err(failed)?, face: model.face().map_err(failed)?, model, skin, triangles, uvs, rig: OnceLock::new() });
    s.bodies.gnm = Some(kit.clone());
    Ok(kit)
}

fn rig(k: &GnmKit) -> Result<&GnmRig, CommandError> {
    let build = || -> Result<GnmRig, String> {
        let open = GnmModel::from_bytes(&read_pack("gnm", "gnm/gnm-openxr-head.f3gnm").map_err(|e| e.message)?)?;
        GnmRig::head(&k.model, &open)
    };
    k.rig.get_or_init(build).as_ref().map_err(|e| failed(e.clone()))
}

pub(crate) fn state_of(c: &Character) -> State {
    serde_json::from_str(&c.data).unwrap_or_default()
}

fn evaluate(k: &GnmKit, st: &State) -> Result<Evaluated, CommandError> {
    let expression = if st.expression.values().any(|v| *v != 0.0) { rig(k)?.expression(&st.expression).map_err(failed)? } else { Vec::new() };
    let identity = if st.identity.is_empty() { Vec::new() } else { k.model.adult_identity(&st.identity) };
    k.model.evaluate(&frg_gnm::Params { identity, expression, rotations: Vec::new(), translation: [0.0; 3] }).map_err(failed)
}

fn skin_at(k: &GnmKit, positions: &[[f32; 3]], units: f32) -> Vec<[f32; 3]> {
    k.skin.iter().map(|v| positions[*v as usize].map(|x| x * units)).collect()
}

/// Adds a GNM head as a Character, its neck's edge on the floor's height it was scanned at, with nothing sculpted.
pub(crate) fn add(s: &mut Session, args: &Value) -> Result<ObjectId, CommandError> {
    let k = kit(s)?;
    let u = units(s);
    let st = State::default();
    let ev = evaluate(&k, &st)?;
    let body = skin_at(&k, &ev.positions, u);
    let mut mesh = Mesh::new(body.clone(), k.triangles.iter().flatten().copied().collect());
    mesh.uvs = k.uvs.iter().map(|[a, b]| [*a, 1.0 - *b]).collect();
    mesh.quads = true;
    let reply = crate::build_cmds::add(s, args, "Character", mesh, fsc_core::time::Instant::now());
    let id = reply["active"].as_u64().map(|i| i as ObjectId).ok_or_else(|| failed("the head was not added"))?;
    let o = s.scene.get_mut(id).expect("just added");
    o.character = Some(Box::new(Character { base: GNM.into(), body: Arc::new(body), blend_self: [1.0; 4], data: serde_json::to_string(&st).unwrap_or_default(), ..Default::default() }));
    o.material.subsurface = o.material.subsurface.max(0.35);
    o.material.subsurface_radius = 0.004 * u;
    Ok(id)
}

/// The sculpted layer of a GNM Character in GNM's own frame (metres, one offset a GNM vertex), and where the head
/// stands in the scene.
fn layer(k: &GnmKit, c: &Character, now: &[[f32; 3]], units: f32) -> (Vec<Vec3>, Mat4) {
    let body: Vec<Vec3> = c.body.iter().map(|p| Vec3::from(*p) / units).collect();
    let shown: Vec<Vec3> = now.iter().map(|p| Vec3::from(*p) / units).collect();
    let place = crate::base_cmds::placement(&body, &shown);
    let back = place.inverse();
    let mut out = vec![Vec3::ZERO; k.model.vertex_count()];
    for ((v, b), p) in k.skin.iter().zip(&body).zip(&shown) {
        out[*v as usize] = back.transform_point3(*p) - *b;
    }
    (out, place)
}

/// The skin's positions for a layer held to the adult range over an identity, and the share of it that was kept.
fn held(k: &GnmKit, st: &State, body: &[Vec3], offsets: &[Vec3], place: Mat4, units: f32) -> Result<(Vec<[f32; 3]>, f32), CommandError> {
    let identity = k.model.adult_identity(&st.identity);
    let kept = k.model.adult_layer(&identity, offsets).map_err(failed)?;
    Ok((k.skin.iter().zip(body).map(|(v, b)| (place.transform_point3(*b + kept.offsets[*v as usize]) * units).to_array()).collect(), kept.share))
}

/// Holds a GNM Character's sculpt to adult proportions: when it left them, the mesh takes the held layer and the step
/// that undoes that comes back with the share kept. None while it is inside.
pub(crate) fn hold(s: &mut Session, id: ObjectId) -> Result<Option<(f32, Edit)>, CommandError> {
    let k = kit(s)?;
    let u = units(s);
    let o = s.scene.get(id).expect("checked");
    let c = character_of(o)?.clone();
    let (offsets, place) = layer(&k, &c, &o.mesh.positions, u);
    let body: Vec<Vec3> = c.body.iter().map(|p| Vec3::from(*p) / u).collect();
    let (positions, share) = held(&k, &state_of(&c), &body, &offsets, place, u)?;
    if share >= 1.0 {
        return Ok(None);
    }
    Ok(Some((share, put(s, id, positions, ""))))
}

fn put(s: &mut Session, id: ObjectId, positions: Vec<[f32; 3]>, label: &str) -> Edit {
    let o = s.scene.get_mut(id).expect("checked");
    let mut mesh = o.mesh.clone();
    mesh.positions = positions;
    mesh.recompute_normals();
    let mask = o.mask.clone();
    let (old, old_mask, texture) = crate::history::replace_mesh(o, mesh, mask);
    Edit::Topology { label: label.into(), object: id, mesh: old, mask: old_mask }.with_texture(id, texture)
}

/// Gives a GNM Character another identity or expression: the skin takes the new head with the sculpt over it, held to
/// the adult range, and the eyes, teeth, tongue and hair follow. One undo step.
pub(crate) fn change(s: &mut Session, id: ObjectId, label: &str, edit: impl FnOnce(&GnmKit, &mut State) -> Result<(), CommandError>) -> Result<Value, CommandError> {
    let k = kit(s)?;
    let u = units(s);
    let o = s.scene.get(id).expect("checked");
    let c = character_of(o)?.clone();
    if c.base != GNM {
        return Err(CommandError::new("not_gnm", format!("Character {id} is not a GNM head")));
    }
    let was = c.clone();
    let mut st = state_of(&c);
    edit(&k, &mut st)?;
    st.identity = k.model.adult_identity(&st.identity);
    let (offsets, place) = layer(&k, &c, &o.mesh.positions, u);
    let ev = evaluate(&k, &st)?;
    let body = skin_at(&k, &ev.positions, u);
    let metres: Vec<Vec3> = body.iter().map(|p| Vec3::from(*p) / u).collect();
    let (positions, share) = held(&k, &st, &metres, &offsets, place, u)?;
    let mut edits = vec![put(s, id, positions, label)];
    let o = s.scene.get_mut(id).expect("checked");
    let old = o.character.replace(Box::new(Character { body: Arc::new(body), data: serde_json::to_string(&st).unwrap_or_default(), ..c }));
    edits.push(Edit::Character { label: String::new(), object: id, character: old, rig: o.rig.clone(), positions: Vec::new() });
    s.scene.active = Some(id);
    let step = Edit::Many { label: label.into(), edits };
    let by = if st.identity == state_of(&was).identity { crate::parts_cmds::Moved::Face } else { crate::parts_cmds::Moved::Body };
    let step = crate::eye_cmds::with_eyes(s, id, step, by);
    s.history.push(step);
    s.bodies.settled.remove(&id);
    crate::base_cmds::remember(s);
    Ok(json!({"object": summary(s.scene.get(id).expect("checked")), "gnm": report(&k, &st), "held": (share < 1.0).then_some(share)}))
}

fn report(k: &GnmKit, st: &State) -> Value {
    let names = &k.model.identity_names;
    json!({
        "identity": st.identity.iter().enumerate().filter(|(_, v)| **v != 0.0).filter_map(|(i, v)| Some((names.get(i)?.clone(), json!((*v * 1000.0).round() / 1000.0)))).collect::<serde_json::Map<_, _>>(),
        "expression": st.expression
    })
}

/// The GNM part of get_character: the identity's components that are set, every component's name in the order they
/// matter, and the expression.
pub(crate) fn state(s: &mut Session, c: &Character) -> Value {
    if c.base != GNM {
        return Value::Null;
    }
    let Ok(k) = kit(s) else { return Value::Null };
    let mut out = report(&k, &state_of(c));
    out["components"] = json!(k.model.identity_names);
    out["limit"] = json!(IDENTITY_LIMIT);
    out
}

pub(crate) fn identity_schema() -> Value {
    id_schema(json!({
        "components": {"type": "object", "additionalProperties": {"type": "number", "minimum": -3, "maximum": 3}, "description": "Identity components by name (get_character lists them under gnm), -3 to 3, merged over the head's own."},
        "sample": {"type": "object", "properties": {
            "gender": {"type": "string", "enum": GENDERS},
            "ethnicity": {"type": "string", "enum": ETHNICITIES},
            "seed": {"type": "integer", "minimum": 0}
        }, "required": ["gender", "ethnicity", "seed"], "additionalProperties": false, "description": "Draw a whole identity from GNM's sampler: its two class labels are GNM's own and rough; the same seed gives the same face."},
        "reset": {"type": "boolean", "default": false, "description": "Start from the mean face."}
    }))
}

/// Shapes a GNM head: identity components, a face drawn from its sampler, or back to the mean face. Every identity is
/// held to adult proportions. One undo step.
pub(crate) fn set_identity(s: &mut Session, args: &Value) -> Result<Value, CommandError> {
    let id = target(s, args)?;
    let components: BTreeMap<String, f32> = match args.get("components").filter(|v| !v.is_null()) {
        Some(v) => serde_json::from_value(v.clone()).map_err(|e| bad(format!("components are names to numbers: {e}")))?,
        None => BTreeMap::new(),
    };
    let reset = args.get("reset").and_then(Value::as_bool).unwrap_or(false);
    let sample = args.get("sample").filter(|v| !v.is_null()).cloned();
    change(s, id, "Head Identity", |k, st| {
        let n = k.model.identity_dim();
        if reset {
            st.identity.clear();
        }
        if let Some(p) = &sample {
            let word = |key: &str| p[key].as_str().ok_or_else(|| bad(format!("sample needs {key}")));
            st.identity = IdentitySampler::new(&k.model).map_err(failed)?.sample(word("gender")?, word("ethnicity")?, p["seed"].as_u64().unwrap_or(0)).map_err(bad)?;
        }
        st.identity.resize(n, 0.0);
        for (name, v) in &components {
            let i = k.model.identity_index(name).ok_or_else(|| bad(format!("the GNM head has no identity component {name}")))?;
            st.identity[i] = v.clamp(-IDENTITY_LIMIT, IDENTITY_LIMIT);
        }
        Ok(())
    })
}

/// Fits the head's identity to a photograph's landmarks, inside the adult range, as a starting point to sculpt from.
/// The expression in the photo is fitted too, so it does not go into the identity, and then left out. One undo step.
pub(crate) fn fit(s: &mut Session, id: ObjectId, marks: &frg_photofit::Landmarks, camera: &frg_photofit::Camera) -> Result<Value, CommandError> {
    let k = kit(s)?;
    let m = frg_photofit::gnm_mediapipe(&k.model, marks).map_err(failed)?;
    let fit = frg_photofit::fit_gnm(&k.model, &m.pairs, camera, &m.options).map_err(failed)?;
    let identity = fit.identity.clone();
    let mut reply = change(s, id, "Fit Photo", |_, st| {
        st.identity = identity;
        Ok(())
    })?;
    let calibration = match m.fallback {
        Some(reason) => json!({"state": "refused", "reason": reason}),
        None => json!({"state": "applied", "base": GNM}),
    };
    reply["photo"] = json!({"markers": fit.points, "error_before_px": fit.error_before_px, "error_after_px": fit.error_after_px, "calibration": calibration, "held_adult": fit.held_adult, "note": "a starting point for sculpting, not a likeness"});
    Ok(reply)
}

/// list_face_markers on a GNM head: its marks where the skin has them, and the face controls its expression takes. It
/// has no marker sculpt or jaw edit: the brushes and the identity shape it.
pub(crate) fn markers(s: &mut Session, id: ObjectId) -> Result<Value, CommandError> {
    let k = kit(s)?;
    let f = surface(s, id, false)?;
    let u = units(s);
    let st = state_of(character_of(s.scene.get(id).expect("checked"))?);
    let marks: Vec<Value> = k.face.face.landmarks.iter().filter_map(|l| Some(json!({"name": l.name, "position": (f.place.transform_point3(*f.marks.get(&l.name)?) * u).to_array()}))).collect();
    let names: Vec<String> = rig(&k)?.controls().into_iter().map(str::to_string).collect();
    let controls: Vec<Value> = frg_facesolve::controls().iter().filter(|c| names.contains(&c.id)).map(|c| json!({"id": c.id, "group": c.group, "side": c.side})).collect();
    Ok(json!({"id": id, "markers": marks, "handles": [], "basis": "gnm", "basis_columns": 0, "controls": controls, "poses": frg_facesolve::pose_names(), "jaw": [], "face": {"expression": st.expression}}))
}

/// The controls GNM can show; a pose that asks for others loses those parts.
pub(crate) fn set_expression(s: &mut Session, id: ObjectId, expression: BTreeMap<String, f32>) -> Result<Value, CommandError> {
    let mut lost: Vec<String> = Vec::new();
    let mut reply = change(s, id, "Expression", |k, st| {
        let r = rig(k)?;
        lost = r.undriven(&expression).map_err(bad)?.into_iter().map(str::to_string).collect();
        st.expression = expression.into_iter().filter(|(_, v)| *v != 0.0).collect();
        Ok(())
    })?;
    reply["undriven"] = json!(lost);
    Ok(reply)
}

/// Each eye's centre and radius on the head (scene units).
pub(crate) fn eyeballs(s: &mut Session, id: ObjectId) -> Result<([Vec3; 2], [f32; 2], glam::Quat), CommandError> {
    let k = kit(s)?;
    let u = units(s);
    let o = s.scene.get(id).expect("checked");
    let c = character_of(o)?.clone();
    let (_, place) = layer(&k, &c, &o.mesh.positions, u);
    let ev = evaluate(&k, &state_of(&c))?;
    let (grow, turn, _) = place.to_scale_rotation_translation();
    let ball = |joint: &str, group: &str| -> Result<(Vec3, f32), CommandError> {
        let j = k.model.joint(joint).ok_or_else(|| failed(format!("GNM has no {joint} joint")))?;
        let at = Vec3::from(ev.joints[j]);
        let mut far: Vec<f32> = k.model.group_vertices(&[group]).map_err(failed)?.iter().map(|v| Vec3::from(ev.positions[*v as usize]).distance(at)).collect();
        far.sort_by(f32::total_cmp);
        // The cornea stands out of the ball, so the ball's own radius is the middle one, not the largest.
        let r = far.get(far.len() / 2).copied().unwrap_or(0.012);
        Ok((place.transform_point3(at) * u, r * grow.x * u))
    };
    let (l, r) = (ball("left_eye", "left_eye")?, ball("right_eye", "right_eye")?);
    Ok(([l.0, r.0], [l.1, r.1], turn))
}

/// A mesh with a colour a vertex.
type Coloured = (Mesh, Vec<[u8; 4]>);

/// The upper teeth, lower teeth and tongue at the head's identity and expression, coloured by the mouth's looks, in
/// scene units.
pub(crate) fn mouth(s: &mut Session, id: ObjectId, m: &crate::parts_cmds::Mouth) -> Result<[Coloured; 3], CommandError> {
    let k = kit(s)?;
    let u = units(s);
    let o = s.scene.get(id).expect("checked");
    let c = character_of(o)?.clone();
    let (_, place) = layer(&k, &c, &o.mesh.positions, u);
    let ev = evaluate(&k, &state_of(&c))?;
    let tints = k.mouth.tints(&ev.positions, &m.teeth, &m.gums, &m.tongue).map_err(failed)?;
    let mesh = |p: &frg_gnm::GnmPart| Mesh::new(p.vertices.iter().map(|v| (place.transform_point3(Vec3::from(ev.positions[*v as usize])) * u).to_array()).collect(), p.triangles.iter().flatten().copied().collect());
    let [a, b, t] = tints;
    Ok([(mesh(&k.mouth.upper), a), (mesh(&k.mouth.lower), b), (mesh(&k.mouth.tongue), t)])
}

/// Where the head stands in the scene, in metres.
pub(crate) fn stands(s: &mut Session, id: ObjectId) -> Result<Mat4, CommandError> {
    let k = kit(s)?;
    let u = units(s);
    let o = s.scene.get(id).expect("checked");
    Ok(layer(&k, character_of(o)?, &o.mesh.positions, u).1)
}

/// The unsculpted head with a neutral face, where the character stands (scene units), beside what it is now.
pub(crate) fn neutral(s: &mut Session, id: ObjectId) -> Result<crate::base_cmds::BeforeAfter, CommandError> {
    let k = kit(s)?;
    let u = units(s);
    let o = s.scene.get(id).expect("checked");
    let c = character_of(o)?.clone();
    let now = o.mesh.positions.clone();
    let (_, place) = layer(&k, &c, &now, u);
    let ev = evaluate(&k, &State { expression: BTreeMap::new(), ..state_of(&c) })?;
    let then = skin_at(&k, &ev.positions, 1.0).into_iter().map(|p| (place.transform_point3(Vec3::from(p)) * u).to_array()).collect();
    Ok((then, now))
}

/// The head as the groom and the look read it, with its sculpt and expression or, `bare`, without either.
pub(crate) fn surface(s: &mut Session, id: ObjectId, bare: bool) -> Result<crate::base_cmds::Surface, CommandError> {
    let k = kit(s)?;
    let u = units(s);
    let (centres, radii, turn) = eyeballs(s, id)?;
    let o = s.scene.get(id).expect("checked");
    let c = character_of(o)?.clone();
    let (offsets, place) = layer(&k, &c, &o.mesh.positions, u);
    let positions: Vec<Vec3> = if bare {
        let ev = evaluate(&k, &State { expression: BTreeMap::new(), ..state_of(&c) })?;
        skin_at(&k, &ev.positions, 1.0).into_iter().map(Vec3::from).collect()
    } else {
        k.skin.iter().zip(c.body.iter()).map(|(v, b)| Vec3::from(*b) / u + offsets[*v as usize]).collect()
    };
    let mut index: HashMap<u32, usize> = HashMap::with_capacity(k.skin.len());
    k.skin.iter().enumerate().for_each(|(i, v)| {
        index.insert(*v, i);
    });
    let mut marks: HashMap<String, Vec3> = k.face.face.landmarks.iter().filter_map(|l| Some((l.name.clone(), positions[*index.get(&l.vertex)?]))).collect();
    let back = place.inverse();
    for (side, (at, r)) in ["eye_l", "eye_r"].into_iter().zip(centres.iter().zip(radii)) {
        marks.insert(side.into(), back.transform_point3((*at + turn * Vec3::Z * r) / u));
    }
    let head = k.model.joint("head").ok_or_else(|| failed("GNM has no head joint"))?;
    let origin = Vec3::from(evaluate(&k, &state_of(&c))?.joints[head]);
    let n = positions.len();
    Ok(crate::base_cmds::Surface { positions, triangles: k.triangles.clone(), marks, neck: vec![true; n], head: vec![true; n], origin, size: 1.0, eye: radii[0] / u, place })
}
