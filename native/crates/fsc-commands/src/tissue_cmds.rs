//! Body tissue on frg-tissue (soft tissue of the breasts, glutes, belly, thighs and upper arms settling under
//! gravity on the posed body, kept as sculpted detail) and the stylised head on frg-toon (a generated toon head
//! with eyeballs in its apertures and its painted mouth).

use fsc_core::time::Instant;

use frg_body::{Options, Pose};
use frg_look::eye::EyeLook;
use frg_toon::{generate, HeadParams};
use fsc_core::{Material, Mesh, ObjectId, Texture, DEFAULT_PAINT};
use glam::{Mat4, Vec3};
use serde_json::{json, Value};

use crate::character_cmds::{character_of, model, shaped, table, units};
use crate::history::Edit;
use crate::parts_cmds::{id_schema, merged};
use crate::scene_cmds::summary;
use crate::sculpt_cmds::target;
use crate::{CommandError, Session};

fn bad(msg: impl Into<String>) -> CommandError {
    CommandError::new("bad_arguments", msg)
}

fn failed(msg: impl Into<String>) -> CommandError {
    CommandError::new("tissue_failed", msg)
}

pub(crate) fn body_schema() -> Value {
    id_schema(json!({
        "regions": {"type": "array", "items": {"type": "string", "enum": frg_tissue::REGIONS}, "description": "The regions to settle; all nine when omitted."},
        "seconds": {"type": "number", "minimum": 0.1, "maximum": 3, "default": 1, "description": "How long the tissue settles under gravity from the body's current pose."},
        "gravity": {"type": "array", "items": {"type": "number"}, "minItems": 3, "maxItems": 3, "description": "World gravity in m/s^2; [0, -9.81, 0] when omitted."}
    }))
}

/// Body tissue: each region's soft tissue (two layers of prism tetrahedra under the skin, carried by the posed body,
/// moved by frg-tissue's implicit Neo-Hookean solve) settles under gravity for a while on the character as it is
/// posed now; the result is kept as sculpted detail, carried back to the rest when posed. One undo step.
pub(crate) fn settle_body(s: &mut Session, args: &Value) -> Result<Value, CommandError> {
    let started = Instant::now();
    let id = target(s, args)?;
    let c = character_of(s.scene.get(id).expect("checked"))?.clone();
    let m = model(s, &c.base)?;
    let t = table(s)?;
    let k = units(s);
    let sh = shaped(&m, &t, &c)?;
    let rest = m.evaluate(&sh.shape, &Pose::default(), &Options { height_m: Some(sh.height_m), ..Default::default() }).map_err(failed)?;
    let names: Vec<String> = match args.get("regions").and_then(Value::as_array) {
        Some(a) => a.iter().filter_map(Value::as_str).map(str::to_string).collect(),
        None => frg_tissue::REGIONS.iter().map(|r| r.to_string()).collect(),
    };
    if let Some(unknown) = names.iter().find(|n| !frg_tissue::REGIONS.contains(&n.as_str())) {
        return Err(bad(format!("there is no tissue region {unknown}; {}", frg_tissue::REGIONS.join(", "))));
    }
    let seconds = args.get("seconds").and_then(Value::as_f64).unwrap_or(1.0).clamp(0.1, 3.0);
    let gravity = match args.get("gravity").and_then(Value::as_array).filter(|a| a.len() == 3) {
        Some(a) => [a[0].as_f64().unwrap_or(0.0), a[1].as_f64().unwrap_or(-9.81), a[2].as_f64().unwrap_or(0.0)],
        None => [0.0, -9.81, 0.0],
    };
    let o = s.scene.get(id).expect("checked");
    let posed: Vec<[f32; 3]> = o.mesh.positions.iter().map(|p| (Vec3::from(*p) / k).to_array()).collect();
    if posed.len() != rest.positions.len() {
        return Err(failed("the character's mesh does not match its body"));
    }
    let mut out = posed.clone();
    let dt = 1.0 / 120.0;
    let steps = (seconds / dt).ceil() as usize;
    let mut report = Vec::new();
    for name in &names {
        let region = frg_tissue::region(&m, &rest, name).map_err(failed)?;
        let mut tissue = frg_tissue::SoftTissue::new(&rest, &region, &frg_tissue::TissueSpec::for_region(name)).map_err(failed)?;
        tissue.reset(&posed);
        for _ in 0..steps {
            tissue.step(&posed, dt, gravity);
        }
        let before = out.clone();
        tissue.apply(&mut out);
        let moved = out.iter().zip(&before).map(|(a, b)| Vec3::from(*a).distance(Vec3::from(*b))).fold(0.0f32, f32::max);
        report.push(json!({"region": name, "vertices": region.vertices.len(), "largest_mm": (moved * 10000.0).round() / 10.0}));
    }
    let o = s.scene.get_mut(id).expect("checked");
    let mut mesh = o.mesh.clone();
    mesh.positions = out.iter().map(|p| (Vec3::from(*p) * k).to_array()).collect();
    mesh.recompute_normals();
    let mask = o.mask.clone();
    let (old, old_mask) = o.replace_mesh(mesh, mask);
    let mut edits = vec![Edit::Topology { label: String::new(), object: id, mesh: old, mask: old_mask }];
    edits.extend(crate::skin_cmds::carry_stroke(s, id));
    if s.scene.get(id).and_then(|o| o.rig.as_deref()).is_some_and(|r| !r.posed()) {
        let o = s.scene.get_mut(id).expect("checked");
        let shown = o.mesh.positions.clone();
        let rig = o.rig.as_deref().cloned().expect("checked");
        let old_rig = o.rig.replace(Box::new(fsc_core::Rig { rest: std::sync::Arc::new(shown), ..rig }));
        edits.push(Edit::Rig { label: String::new(), object: id, rig: old_rig, positions: Vec::new() });
    }
    s.history.push(Edit::Many { label: "Body Tissue".into(), edits });
    Ok(json!({"id": id, "regions": report, "seconds": seconds, "ms": started.elapsed().as_millis()}))
}

pub(crate) fn toon_schema() -> Value {
    json!({
        "type": "object",
        "properties": {
            "params": {"type": "object", "description": "frg-toon's head settings over its defaults: height_m, width, depth, jaw, chin_forward, cheek, forehead, crown, ears, neck_length, neck_radius, eyes {...}, nose {...}, mouth {...}, rings, segments."},
            "skin": {"type": "array", "items": {"type": "number", "minimum": 0, "maximum": 1}, "minItems": 3, "maxItems": 3, "description": "Skin colour, linear RGB."},
            "eyes": {"type": "boolean", "default": true, "description": "Put textured eyeballs in the eye apertures."},
            "name": {"type": "string", "maxLength": 120}
        },
        "required": [],
        "additionalProperties": false
    })
}

/// Adds a stylised head from frg-toon: sections in head heights with almond eye apertures, nose, ears and neck,
/// its painted mouth as a texture over the skin colour, and (by default) eyeballs with frg-look's eye texture in
/// the apertures, hung under it. One undo step.
pub(crate) fn add_toon_head(s: &mut Session, args: &Value) -> Result<Value, CommandError> {
    let started = Instant::now();
    let params: HeadParams = merged(&HeadParams::default(), args.get("params"), "head")?;
    if !(0.1..=0.6).contains(&params.height_m) || params.rings > 256 || params.segments > 384 {
        return Err(bad("height_m is 0.1 to 0.6 and rings and segments are at most 256 and 384"));
    }
    let skin: [f32; 3] = match args.get("skin").and_then(Value::as_array).filter(|a| a.len() == 3) {
        Some(a) => [0, 1, 2].map(|i| a[i].as_f64().unwrap_or(0.6).clamp(0.0, 1.0) as f32),
        None => [0.78, 0.55, 0.45],
    };
    let head = generate(&params);
    let k = units(s);
    // The head stands beside what is already in the scene (to its +x, a tenth of a head apart), not inside it.
    let mut taken = fsc_core::Aabb::EMPTY;
    for o in s.scene.objects.iter().filter(|o| o.visible) {
        let b = o.mesh.bounds();
        taken.grow(b.min);
        taken.grow(b.max);
    }
    let lowest = head.mesh.positions.iter().map(|p| p[0]).fold(f32::INFINITY, f32::min) * k;
    let shift = if taken.min.x <= taken.max.x { Vec3::X * (taken.max.x - lowest + 0.1 * params.height_m * k) } else { Vec3::ZERO };
    let positions: Vec<[f32; 3]> = head.mesh.positions.iter().map(|p| (Vec3::from(*p) * k + shift).to_array()).collect();
    let mut mesh = Mesh::new(positions, head.mesh.indices.clone());
    mesh.uvs = head.mesh.indices.iter().map(|&i| head.mesh.uvs.get(i as usize).copied().unwrap_or([0.0; 2])).collect();
    mesh.recompute_normals();
    let size = 1024usize;
    let mut tex = Texture::blank(size);
    let (pw, ph) = (head.mouth_paint.width.max(1), head.mouth_paint.height.max(1));
    for j in 0..size {
        for i in 0..size {
            let (x, y) = ((i * pw / size).min(pw - 1), (j * ph / size).min(ph - 1));
            let p = head.mouth_paint.rgba.get((y * pw + x) * 4..(y * pw + x) * 4 + 4).unwrap_or(&[0, 0, 0, 0]);
            let a = p[3] as f32 / 255.0;
            let lin = |c: u8| (c as f32 / 255.0).powf(2.2);
            let mut texel = DEFAULT_PAINT;
            for ch in 0..3 {
                texel[ch] = skin[ch] * (1.0 - a) + lin(p[ch]) * a;
            }
            texel[3] = 0.45;
            tex.texels[j * size + i] = texel;
        }
    }
    tex.mark_interior(&mesh);
    let base = args.get("name").and_then(Value::as_str).map(str::trim).filter(|n| !n.is_empty()).unwrap_or("Stylised Head");
    let name = s.scene.unique_name(base);
    let id = s.scene.add(name, mesh);
    let index = s.scene.index_of(id).expect("just added");
    let o = s.scene.get_mut(id).expect("just added");
    o.texture = Some(Texture { revision: o.revision + 1, ..tex });
    o.material = Material { subsurface: 0.3, smooth: Some(true), linear: true, ..Material::default() };
    o.revision += 1;
    let mut edits = vec![Edit::Add { id, index, parked: None }];
    let mut eyes: Vec<ObjectId> = Vec::new();
    if args.get("eyes").and_then(Value::as_bool).unwrap_or(true) {
        let look = EyeLook::default();
        for (e, base) in head.eyes.iter().zip(["Left Eye", "Right Eye"]) {
            let local = crate::eye_cmds::eyeball(&look, e.radius * k, 1.0);
            let m = Mat4::from_translation(Vec3::from(e.center) * k + shift);
            let mut mesh = local.clone();
            mesh.positions = local.positions.iter().map(|p| m.transform_point3(Vec3::from(*p)).to_array()).collect();
            mesh.recompute_normals();
            let tex = crate::eye_cmds::texture(s, &look, 1024, &local);
            let name = s.scene.unique_name(base);
            let eid = s.scene.add(name, mesh);
            let index = s.scene.index_of(eid).expect("just added");
            let _ = s.scene.set_parent(eid, Some(id));
            let eo = s.scene.get_mut(eid).expect("just added");
            eo.texture = Some(Texture { revision: eo.revision + 1, ..tex });
            eo.material = Material { smooth: Some(true), linear: true, ..Material::default() };
            eo.revision += 1;
            eyes.push(eid);
            edits.push(Edit::Add { id: eid, index, parked: None });
        }
    }
    s.history.push(Edit::Many { label: "Stylised Head".into(), edits });
    s.scene.active = Some(id);
    Ok(json!({"object": summary(s.scene.get(id).expect("added")), "eyes": eyes, "height_m": head.height_m, "ms": started.elapsed().as_millis()}))
}
