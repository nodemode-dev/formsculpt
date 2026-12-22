//! A Character's skin look and makeup on frg-look: the spectral pigment model gives each vertex its colour, the
//! regional modifiers (flush, joint redness, under-eye, mottling, sun, patches, T-zone oil) vary it by anchors built
//! from the face markers and the joints, and makeup layers are projected through the face chart. The result is the
//! character's vertex paint with its subsurface material, which the window and the path tracer show; the look record
//! goes to FormShot for the final render.

use std::collections::HashMap;

use fsc_core::scene::{to_display, to_linear};
use frg_look::makeup::{composite, vertex_masks, FaceChart, FaceFrame, Kind, Layer, Surface, KINDS};
use frg_look::regions::{evaluate_all, Anchor, Anchors, Role};
use frg_look::{color, subsurface_color, LookRecord, Pigment, SkinLook};
use fsc_core::{Character, Mesh, ObjectId, Paint, DEFAULT_PAINT};
use glam::{Vec2, Vec3};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

use crate::character_cmds::{character_of, make, model, shaped, table, units};
use crate::history::Edit;
use crate::parts_cmds::{id_schema, keep, merged, parts_of};
use crate::sculpt_cmds::target;
use crate::{CommandError, Session};

fn bad(msg: impl Into<String>) -> CommandError {
    CommandError::new("bad_arguments", msg)
}

fn failed(msg: impl Into<String>) -> CommandError {
    CommandError::new("look_failed", msg)
}

/// One makeup layer as the person sets it: a kind with its built-in mask, a colour (linear RGB) and an opacity.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub(crate) struct Makeup {
    pub kind: Kind,
    pub color: [f32; 3],
    pub opacity: f32,
}

/// The look a Character keeps: frg-look's skin and the makeup layers in order.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(default)]
pub(crate) struct Look {
    pub skin: SkinLook,
    pub makeup: Vec<Makeup>,
}

/// Skin presets of our own: melanin and its eumelanin share, from fair to deep.
const PRESETS: [(&str, f32, f32); 6] = [("fair", 0.02, 0.6), ("light", 0.05, 0.7), ("medium", 0.1, 0.75), ("olive", 0.15, 0.62), ("brown", 0.25, 0.85), ("deep", 0.42, 0.9)];

/// What a repaint changed: how many vertices the lips and the makeup reached.
pub(crate) struct Painted {
    pub lips: usize,
    pub makeup: usize,
}

/// The body's regions: cheeks, nose, under-eyes, forehead, chin, upper lip and ears from the face markers (radii in
/// eye spacings), elbows and knees from the joints, in metres on the rest body.
fn anchors(marks: &dyn Fn(&str) -> Option<Vec3>, joint: &dyn Fn(&str) -> Option<Vec3>) -> Anchors {
    let mut out = Anchors::default();
    let spacing = match (marks("eye_l"), marks("eye_r")) {
        (Some(l), Some(r)) => l.distance(r),
        _ => 0.064,
    };
    let mut put = |role: Role, p: Option<Vec3>, r: f32| {
        if let Some(p) = p {
            out.anchors.push(Anchor { role, position: p.to_array(), radius: r });
        }
    };
    for (role, name, r) in [(Role::Cheek, "cheek_l", 0.75), (Role::Cheek, "cheek_r", 0.75), (Role::Nose, "nose_tip", 0.45), (Role::Forehead, "forehead", 0.9), (Role::Chin, "chin", 0.5), (Role::UpperLip, "lip_upper", 0.35), (Role::Ear, "ear_l", 0.4), (Role::Ear, "ear_r", 0.4)] {
        put(role, marks(name), r * spacing);
    }
    for name in ["eye_l", "eye_r"] {
        put(Role::UnderEye, marks(name).map(|p| p - Vec3::Y * 0.22 * spacing), 0.32 * spacing);
    }
    for (role, names, r) in [(Role::Elbow, ["l_lowarm", "r_lowarm", "lowerarm_l", "lowerarm_r", "leftLowerArm", "rightLowerArm"], 0.05), (Role::Knee, ["l_lowleg", "r_lowleg", "calf_l", "calf_r", "leftLowerLeg", "rightLowerLeg"], 0.07)] {
        for n in names {
            put(role, joint(n), r);
        }
    }
    out
}

/// What a look is painted by, in metres in the base's own frame: each vertex of the rest skin, the face marks and the
/// joints. A slider body is read without its sculpt, the other bases with it, as their marks are.
struct Canvas {
    body: Vec<[f32; 3]>,
    marks: HashMap<String, Vec3>,
    joints: HashMap<String, Vec3>,
    surface: Option<crate::base_cmds::Surface>,
}

fn canvas(s: &mut Session, id: ObjectId, c: &Character, joints: bool) -> Result<Canvas, CommandError> {
    let k = units(s);
    if c.base == fsc_core::character::ELLIE {
        return Err(CommandError::new("not_on_this_base", "Ellie keeps her own painted skin; paint on her with the brushes"));
    }
    if let Some(f) = crate::base_cmds::surface(s, id, false)? {
        let back = f.place.inverse();
        let o = s.scene.get(id).expect("checked");
        let at = |p: Vec3| back.transform_point3(p / k);
        let body = crate::base_cmds::rest_of(o).iter().map(|p| at(Vec3::from(*p)).to_array()).collect();
        let joints = o.rig.as_deref().map(|r| r.joints.iter().zip(r.rest_world()).map(|(j, w)| (j.name.clone(), at(w.w_axis.truncate()))).collect()).unwrap_or_default();
        return Ok(Canvas { body, marks: f.marks.clone(), joints, surface: Some(f) });
    }
    let m = model(s, &c.base)?;
    let kit = crate::face_cmds::kit(s, &c.base, &m)?;
    let body: Vec<[f32; 3]> = c.body.iter().map(|p| (Vec3::from(*p) / k).to_array()).collect();
    let marks = kit.face.landmarks.iter().filter_map(|l| Some((l.name.clone(), Vec3::from(*body.get(l.vertex as usize)?)))).collect();
    let mut at = HashMap::new();
    if joints {
        let t = table(s)?;
        let sh = shaped(&m, &t, c)?;
        let made = make(&m, &sh, 1.0, None)?;
        at = m.joints.iter().cloned().zip(made.evaluated.joints.iter().map(|w| w.w_axis.truncate())).collect();
    }
    Ok(Canvas { body, marks, joints: at, surface: None })
}

/// The skin under a character's hair, darkened by its roots: a multiplier a vertex, or none with no hair.
fn under_hair(s: &mut Session, id: ObjectId, cv: &Canvas, hair: &crate::parts_cmds::Hair) -> Option<Vec<[f32; 3]>> {
    let g = crate::parts_cmds::groomed_head(s, id).ok()?;
    let groom = crate::parts_cmds::groom_on(s, hair, &g).ok()?;
    let Some(f) = &cv.surface else { return Some(frg_groom::scalp_shade(&groom, &g.head, &cv.body)) };
    // The hair is grown on the bare head, so the shade is read there, on the cage, and spread to the finer levels.
    let bare = crate::base_cmds::surface(s, id, true).ok()??;
    let points: Vec<[f32; 3]> = bare.positions.iter().map(|p| (f.origin + (*p - f.origin) * f.size).to_array()).collect();
    let shade = frg_groom::scalp_shade(&groom, &g.head, &points);
    let c = character_of(s.scene.get(id)?).ok()?.clone();
    if c.mesh_base().is_none() {
        return Some(shade);
    }
    crate::base_cmds::spread(s, &c, shade).ok()
}

/// The character's paint made again from its look, lips and makeup, with the skin's subsurface on its material:
/// the steps that undo it, and what was reached.
pub(crate) fn repaint(s: &mut Session, id: ObjectId) -> Result<(Painted, Vec<Edit>), CommandError> {
    let c = character_of(s.scene.get(id).expect("checked"))?.clone();
    let parts = parts_of(&c);
    let k = units(s);
    let cv = canvas(s, id, &c, parts.look.is_some())?;
    let coat = crate::base_cmds::undercoat(s, id, true)?;
    let body = &cv.body;
    let o = s.scene.get(id).expect("checked");
    let n = o.mesh.vertex_count();
    let mut rest = Mesh::new(body.clone(), o.mesh.indices.clone());
    rest.recompute_normals();
    // A look or a first coat of paint is kept in linear light; paint that is there already stays as it was kept, and
    // is only worked on in linear light.
    let painted = o.mesh.paint.len() == n;
    let keep_display = painted && parts.look.is_none() && !o.material.linear;
    let mut paint: Vec<Paint> = if painted && parts.look.is_none() { o.mesh.paint.clone() } else { vec![DEFAULT_PAINT; n] };
    if !(painted && parts.look.is_none() && o.material.linear) {
        paint.iter_mut().for_each(|p| (0..3).for_each(|i| p[i] = to_linear(p[i])));
    }
    let mut makeup_reached = 0;
    let mark = |name: &str| cv.marks.get(name).copied();
    if let Some(look) = &parts.look {
        let joint = |name: &str| cv.joints.get(name).copied();
        let regions = anchors(&mark, &joint);
        let points = evaluate_all(&look.skin.pigment.clamped(), &look.skin.modifiers, &regions, body, &rest.normals);
        for (out, p) in paint.iter_mut().zip(&points) {
            let c = color(&p.pigment).linear_srgb.map(|v| v.clamp(0.0, 1.0));
            *out = [c[0], c[1], c[2], (0.55 - 0.3 * p.oil - 0.3 * p.wetness).clamp(0.08, 1.0), 0.0, 1.0, 0.0];
        }
        if let Some(shade) = parts.hair.as_ref().and_then(|h| under_hair(s, id, &cv, h)) {
            paint.iter_mut().zip(&shade).for_each(|(p, m)| (0..3).for_each(|i| p[i] *= m[i]));
        }
    }
    if parts.look.is_some() || !painted {
        if let Some((coat, worn)) = coat {
            worn.iter().for_each(|v| paint[*v as usize] = coat[*v as usize]);
        }
    }
    // The lip strips need a slider body's lip contour; on the other bases the lips are the lipstick mask in the lip
    // colour.
    let mut coats: Vec<Makeup> = Vec::new();
    let mut lips = 0;
    if let Some(l) = &parts.lips {
        if c.has_sliders() {
            lips = crate::parts_cmds::paint_lips(s, &c, l, &c.body, &mut paint)?;
        } else {
            coats.push(Makeup { kind: Kind::Lipstick, color: l.color, opacity: 0.85 });
        }
    }
    let own = coats.len();
    coats.extend(parts.look.iter().flat_map(|l| l.makeup.iter().copied()));
    if !coats.is_empty() {
        let (Some(el), Some(er)) = (mark("eye_l"), mark("eye_r")) else { return Err(failed("the face has no eye markers to place makeup by")) };
        let frame = FaceFrame::from_eyes(el, er, Vec3::Y);
        let on = |name: &str| mark(name).map(|p| frame.chart(p));
        let chart = FaceChart::fitted(on("eye_l"), on("nose_tip"), on("mouth"), on("mouth_l"), on("chin"));
        let layers: Vec<Layer> = coats.iter().map(|l| Layer::of(l.kind, l.color, l.opacity.clamp(0.0, 1.0), &chart)).collect();
        let masks = vertex_masks(&layers, &frame, body, &rest.normals);
        lips += masks.iter().take(own).flatten().filter(|w| **w > 0.0).count();
        for (v, out) in paint.iter_mut().enumerate() {
            let at: Vec<(&Layer, f32)> = layers.iter().zip(&masks).map(|(l, m)| (l, m[v])).filter(|(_, w)| *w > 0.0).collect();
            if at.is_empty() {
                continue;
            }
            let s = composite(Surface { albedo: [out[0], out[1], out[2]], roughness: out[3], oil: 0.0, shimmer: 0.0 }, &at);
            *out = [s.albedo[0], s.albedo[1], s.albedo[2], (s.roughness - 0.3 * s.oil).clamp(0.05, 1.0), out[4], out[5], (0.15 * s.shimmer).clamp(0.0, 1.0)];
            makeup_reached += usize::from(own < coats.len());
        }
    }
    if keep_display {
        paint.iter_mut().for_each(|p| (0..3).for_each(|i| p[i] = to_display(p[i])));
    }
    let o = s.scene.get_mut(id).expect("checked");
    let old_paint = if o.mesh.paint.len() == n { o.mesh.paint.clone() } else { Vec::new() };
    let layers = o.paint_layers.clone();
    o.mesh.paint = paint;
    let old_material = o.material;
    o.material.linear = !keep_display;
    if let Some(look) = &parts.look {
        let scale = look.skin.subsurface.scale.clamp(0.0, 5.0);
        o.material.subsurface = (0.25 + 0.15 * scale).min(1.0);
        o.material.subsurface_color = subsurface_color(&look.skin.pigment.clamped());
        o.material.subsurface_radius = 0.003 * k * scale.max(0.1);
    }
    o.revision += 1;
    let mut edits = vec![Edit::PaintLayers { label: String::new(), object: id, layers, paint: old_paint }];
    if o.material != old_material {
        edits.push(Edit::Material { object: id, material: old_material });
    }
    Ok((Painted { lips, makeup: makeup_reached }, edits))
}

/// The skin and lips a new character starts with.
pub(crate) fn first_look(s: &mut Session, id: ObjectId) -> Result<(), CommandError> {
    let mut parts = parts_of(character_of(s.scene.get(id).expect("checked"))?);
    parts.lips = Some(crate::parts_cmds::Lips::default());
    let kept = keep(s, id, "Skin", &parts);
    s.history.push(kept);
    let (_, melanin, eumelanin) = PRESETS[1];
    commit(s, id, "Skin", Look { skin: SkinLook { pigment: Pigment { melanin, eumelanin, ..Pigment::default() }, ..SkinLook::default() }, makeup: Vec::new() }).map(|_| ())
}

/// Stores a new look, repaints, and pushes both as one step; a failed repaint takes the stored look back.
fn commit(s: &mut Session, id: ObjectId, label: &str, look: Look) -> Result<(Painted, Look), CommandError> {
    let c = character_of(s.scene.get(id).expect("checked"))?;
    let mut parts = parts_of(c);
    parts.look = Some(look.clone());
    let mut edits = vec![keep(s, id, label, &parts)];
    match repaint(s, id) {
        Ok((painted, steps)) => {
            edits.extend(steps);
            s.history.push(Edit::Many { label: label.into(), edits });
            Ok((painted, look))
        }
        Err(e) => {
            let mut undo = edits.pop().expect("pushed");
            let _ = undo.apply(&mut s.scene, false);
            Err(e)
        }
    }
}

fn look_of(s: &Session, id: ObjectId) -> Result<Look, CommandError> {
    Ok(parts_of(character_of(s.scene.get(id).expect("checked"))?).look.unwrap_or_default())
}

pub(crate) fn skin_schema() -> Value {
    id_schema(json!({
        "preset": {"type": "string", "enum": PRESETS.iter().map(|p| p.0).collect::<Vec<_>>(), "description": "Start from a pigment preset of ours, fair to deep."},
        "pigment": {"type": "object", "description": "melanin (0 to 0.5), eumelanin (its share, 0 to 1, the rest pheomelanin), epidermis_um (35 to 160), hemoglobin (0.001 to 0.1), oxygenation (0 to 1)."},
        "modifiers": {"type": "object", "description": "Regional strengths 0 to 1: flush, joint_redness, under_eye, mottling, sun, patches (freckle-like), t_zone_oil, sweat, fuzz; mottling_scale_m, patch_scale_m, patch_density, seed."},
        "subsurface": {"type": "object", "description": "scale (0 to 5) of how far light travels in the skin, spread per channel."},
        "reset": {"type": "boolean", "default": false}
    }))
}

/// Sets the skin's look: the pigment (from a preset, then fields), the regional modifiers and the subsurface; the
/// body is repainted with the lips and makeup over it. One undo step.
pub(crate) fn set_skin(s: &mut Session, args: &Value) -> Result<Value, CommandError> {
    let started = fsc_core::time::Instant::now();
    let id = target(s, args)?;
    let mut look = if args.get("reset").and_then(Value::as_bool).unwrap_or(false) { Look::default() } else { look_of(s, id)? };
    if let Some(p) = args.get("preset").and_then(Value::as_str) {
        let (_, melanin, eu) = PRESETS.iter().find(|x| x.0 == p).ok_or_else(|| bad(format!("preset is one of {}", PRESETS.map(|x| x.0).join(", "))))?;
        look.skin.pigment = Pigment { melanin: *melanin, eumelanin: *eu, ..Pigment::default() };
    }
    look.skin.pigment = merged(&look.skin.pigment, args.get("pigment"), "pigment")?.clamped();
    look.skin.modifiers = merged(&look.skin.modifiers, args.get("modifiers"), "modifier")?;
    look.skin.subsurface = merged(&look.skin.subsurface, args.get("subsurface"), "subsurface")?;
    let (painted, look) = commit(s, id, "Skin", look)?;
    Ok(json!({"id": id, "skin": {"pigment": look.skin.pigment, "modifiers": look.skin.modifiers, "subsurface": look.skin.subsurface}, "base_color": look.skin.base_color(), "lips": painted.lips, "makeup_vertices": painted.makeup, "ms": started.elapsed().as_millis()}))
}

pub(crate) fn makeup_schema() -> Value {
    id_schema(json!({
        "add": {"type": "object", "properties": {
            "kind": {"type": "string", "enum": KINDS.iter().map(|k| k.name()).collect::<Vec<_>>()},
            "color": {"type": "array", "items": {"type": "number", "minimum": 0, "maximum": 1}, "minItems": 3, "maxItems": 3, "description": "Linear RGB."},
            "opacity": {"type": "number", "minimum": 0, "maximum": 1, "default": 0.6}
        }, "required": ["kind", "color"], "additionalProperties": false, "description": "A layer on top of the others, with the kind's built-in mask fitted to this face."},
        "remove": {"type": "integer", "minimum": 0, "description": "Take away the layer at this index."},
        "clear": {"type": "boolean", "default": false, "description": "Take away every layer."}
    }))
}

/// Adds, removes or clears makeup layers (foundation, concealer, blush, contour, highlight, bronzer, eyeshadow,
/// eyeliner, brow tint, lipstick, lip gloss); masks are fitted to the face's markers. One undo step.
pub(crate) fn set_makeup(s: &mut Session, args: &Value) -> Result<Value, CommandError> {
    let id = target(s, args)?;
    let mut look = look_of(s, id)?;
    if args.get("clear").and_then(Value::as_bool).unwrap_or(false) {
        look.makeup.clear();
    }
    if let Some(i) = args.get("remove").and_then(Value::as_u64) {
        if (i as usize) >= look.makeup.len() {
            return Err(bad(format!("there are {} makeup layers", look.makeup.len())));
        }
        look.makeup.remove(i as usize);
    }
    if let Some(a) = args.get("add").filter(|v| !v.is_null()) {
        let layer: Makeup = serde_json::from_value(json!({"kind": a["kind"], "color": a["color"], "opacity": a.get("opacity").cloned().unwrap_or(json!(0.6))})).map_err(|e| bad(format!("the makeup layer is not readable: {e}")))?;
        if look.makeup.len() >= 16 {
            return Err(bad("a character takes up to 16 makeup layers"));
        }
        look.makeup.push(layer);
    }
    let (painted, look) = commit(s, id, "Makeup", look)?;
    Ok(json!({"id": id, "makeup": look.makeup, "vertices": painted.makeup}))
}

pub(crate) fn export_schema() -> Value {
    id_schema(json!({"path": {"type": "string", "description": "Write the look record here: .json as JSON, .f3look as bytes. Returned as JSON when omitted."}}))
}

/// The character's look record (skin, eyes, face chart, makeup) as FormShot reads it, with its OpenPBR mapping.
pub(crate) fn export_look(s: &mut Session, args: &Value) -> Result<Value, CommandError> {
    let id = target(s, args)?;
    let record = record(s, id)?;
    let out = json!({"id": id, "record": serde_json::from_str::<Value>(&record.to_json()).unwrap_or(Value::Null), "openpbr_skin": record.openpbr_skin(), "openpbr_eye": record.openpbr_eye()});
    if let Some(path) = args.get("path").and_then(Value::as_str) {
        let lower = path.to_ascii_lowercase();
        let bytes = if lower.ends_with(".f3look") {
            record.to_bytes()
        } else if lower.ends_with(".json") {
            record.to_json().into_bytes()
        } else {
            return Err(bad("the look is written as a .json or .f3look file"));
        };
        std::fs::write(path, &bytes).map_err(|e| CommandError::new("io_failed", format!("could not write {path}: {e}")))?;
        return Ok(json!({"id": id, "path": path, "bytes": bytes.len()}));
    }
    Ok(out)
}

/// The look record of a character: its skin, its eyes' material, the face chart and the makeup layers.
pub(crate) fn record(s: &mut Session, id: ObjectId) -> Result<LookRecord, CommandError> {
    let c: Character = character_of(s.scene.get(id).expect("checked"))?.clone();
    let look = parts_of(&c).look.unwrap_or_default();
    let eyes = crate::eye_cmds::look_of(&c);
    let cv = canvas(s, id, &c, false)?;
    let mark = |name: &str| cv.marks.get(name).copied();
    let chart = match (mark("eye_l"), mark("eye_r")) {
        (Some(l), Some(r)) => {
            let frame = FaceFrame::from_eyes(l, r, Vec3::Y);
            let on = |n: &str| mark(n).map(|p| frame.chart(p));
            FaceChart::fitted(on("eye_l"), on("nose_tip"), on("mouth"), on("mouth_l"), on("chin"))
        }
        _ => FaceChart::fitted(None::<Vec2>, None, None, None, None),
    };
    let makeup = look.makeup.iter().map(|l| Layer::of(l.kind, l.color, l.opacity, &chart)).collect();
    Ok(LookRecord { name: s.scene.get(id).map(|o| o.name.clone()).unwrap_or_default(), skin: look.skin, eyes, chart, makeup, ..LookRecord::default() })
}

/// The look as get_character reports it.
pub(crate) fn state(c: &Character) -> Value {
    match parts_of(c).look {
        Some(l) => json!({"pigment": l.skin.pigment, "modifiers": l.skin.modifiers, "subsurface": l.skin.subsurface, "base_color": l.skin.base_color(), "makeup": l.makeup}),
        None => Value::Null,
    }
}
