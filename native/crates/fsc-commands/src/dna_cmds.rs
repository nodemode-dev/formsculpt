//! Bring-your-own MetaHuman on frg-dna: DNA files the person chooses are read into sculptable objects and a
//! sculpted neutral is written back into a DNA template the person supplies, each read or write behind the
//! warning the person accepted for it.

use frg_dna::{export_neutral, Accepted, Dna, WARNING};
use fsc_core::{Material, ObjectId};
use glam::Vec3;
use serde_json::{json, Value};

use crate::character_cmds::units;
use crate::history::Edit;
use crate::scene_cmds::summary;
use crate::sculpt_cmds::target;
use crate::{CommandError, Session};

const IMPORTING: &str = "You are importing files made with Epic Games' MetaHuman.";
const EXPORTING: &str = "You are exporting with templates made with Epic Games' MetaHuman.";

fn bad(msg: impl Into<String>) -> CommandError {
    CommandError::new("bad_arguments", msg)
}

fn failed(msg: impl Into<String>) -> CommandError {
    CommandError::new("dna_failed", msg)
}

pub(crate) fn export_warning() -> String {
    WARNING.replacen(IMPORTING, EXPORTING, 1)
}

fn accepted(args: &Value, export: bool) -> Result<Accepted, CommandError> {
    let shown = args.get("accepted_warning").and_then(Value::as_str).unwrap_or("");
    let expected = if export { export_warning() } else { WARNING.to_string() };
    if shown != expected {
        return Err(CommandError::new("warning_not_accepted", format!("show the person this warning and pass it, word for word, as accepted_warning once they accept it: {expected}")));
    }
    Accepted::from_warning(&shown.replacen(EXPORTING, IMPORTING, 1)).map_err(failed)
}

fn file_bytes(args: &Value, data: &str) -> Result<Vec<u8>, CommandError> {
    match (args.get(data).and_then(Value::as_str), args.get("path").and_then(Value::as_str)) {
        (Some(b), None) => base64::Engine::decode(&base64::engine::general_purpose::STANDARD, b.trim()).map_err(|e| bad(format!("{data} is not base64: {e}"))),
        (None, Some(p)) => std::fs::read(p).map_err(|e| CommandError::new("io_failed", format!("could not read {p}: {e}"))),
        _ => Err(bad(format!("give exactly one of {data} or path"))),
    }
}

fn warning_schema(export: bool) -> Value {
    let text = if export { export_warning() } else { WARNING.to_string() };
    json!({"type": "string", "description": format!("The warning the person accepted for this {}, word for word: {text}", if export { "export" } else { "import" })})
}

pub(crate) fn warning_text_schema() -> Value {
    json!({
        "type": "object",
        "properties": {"export": {"type": "boolean", "default": false, "description": "The export warning instead of the import warning."}},
        "required": [],
        "additionalProperties": false
    })
}

/// The warning to show the person, word for word, before a DNA import or export; the text they accept is passed
/// back as accepted_warning.
pub(crate) fn warning_text(_s: &mut Session, args: &Value) -> Result<Value, CommandError> {
    let export = args.get("export").and_then(Value::as_bool).unwrap_or(false);
    Ok(json!({"export": export, "text": if export { export_warning() } else { WARNING.to_string() }}))
}

pub(crate) fn inspect_schema() -> Value {
    json!({
        "type": "object",
        "properties": {
            "path": {"type": "string", "description": "A DNA file the person chose, on the engine's machine."},
            "dna_base64": {"type": "string", "description": "The DNA file's bytes as base64, instead of path."},
            "accepted_warning": warning_schema(false)
        },
        "required": ["accepted_warning"],
        "additionalProperties": false
    })
}

fn read(args: &Value) -> Result<Dna, CommandError> {
    let accepted = accepted(args, false)?;
    let bytes = file_bytes(args, "dna_base64")?;
    Dna::from_bytes(&bytes, accepted).map_err(failed)
}

fn meshes(dna: &Dna) -> Vec<Value> {
    dna.meshes
        .iter()
        .enumerate()
        .map(|(i, m)| json!({"index": i, "name": dna.definition.mesh_names.get(i).cloned().unwrap_or_default(), "vertices": m.positions.len(), "faces": m.faces.len()}))
        .collect()
}

/// Lists what a DNA file holds (version, meshes with their vertex and face counts, joints), after the person
/// accepted the warning for reading it.
pub(crate) fn inspect(_s: &mut Session, args: &Value) -> Result<Value, CommandError> {
    let dna = read(args)?;
    Ok(json!({"version": format!("{}.{}", dna.generation, dna.version), "meshes": meshes(&dna), "joints": dna.definition.joint_names.len(), "lods": dna.descriptor.lod_count}))
}

pub(crate) fn import_schema() -> Value {
    let mut schema = inspect_schema();
    if let Some(p) = schema["properties"].as_object_mut() {
        p.insert("meshes".into(), json!({"type": "array", "items": {"type": ["integer", "string"]}, "minItems": 1, "maxItems": 64, "description": "The meshes to bring in, by index or name; the first mesh when omitted."}));
    }
    schema
}

fn mesh_of(dna: &Dna, v: &Value) -> Result<usize, CommandError> {
    let i = match v {
        Value::String(n) => dna.mesh_index(n).ok_or_else(|| bad(format!("the DNA has no mesh named {n}")))?,
        _ => v.as_u64().ok_or_else(|| bad("a mesh is an index or a name"))? as usize,
    };
    if i >= dna.meshes.len() {
        return Err(bad(format!("the DNA has {} meshes", dna.meshes.len())));
    }
    Ok(i)
}

fn corner_uvs(dna: &Dna, mesh: usize, tris: &[[u32; 3]]) -> Vec<[f32; 2]> {
    let m = &dna.meshes[mesh];
    let uv = |layout: u32| -> [f32; 2] {
        let t = m.layout_texture_coordinates.get(layout as usize).copied().unwrap_or(0) as usize;
        [m.us.get(t).copied().unwrap_or(0.0), m.vs.get(t).copied().unwrap_or(0.0)]
    };
    let pos = |layout: u32| m.layout_positions.get(layout as usize).copied().unwrap_or(0);
    let mut out = Vec::with_capacity(tris.len() * 3);
    let mut t = 0usize;
    for face in &m.faces {
        for k in 1..face.len().saturating_sub(1) {
            let (a, b, c) = (face[0], face[k], face[k + 1]);
            let flipped = tris.get(t).is_some_and(|tri| tri[1] == pos(c) && tri[2] == pos(b) && pos(b) != pos(c));
            out.extend(if flipped { [uv(a), uv(c), uv(b)] } else { [uv(a), uv(b), uv(c)] });
            t += 1;
        }
    }
    out
}

/// Brings meshes of a DNA file the person chose into the scene as ordinary objects (the neutral positions in the
/// scene's units, the faces as triangles, the texture coordinates), after they accepted the warning for this
/// import. Nothing of the file is kept but the objects. One undo step.
pub(crate) fn import(s: &mut Session, args: &Value) -> Result<Value, CommandError> {
    let dna = read(args)?;
    if dna.meshes.is_empty() {
        return Err(failed("the DNA has no meshes"));
    }
    let picks: Vec<usize> = match args.get("meshes").and_then(Value::as_array) {
        Some(list) => list.iter().map(|v| mesh_of(&dna, v)).collect::<Result<_, _>>()?,
        None => vec![0],
    };
    let k = units(s);
    let mut edits = Vec::new();
    let mut made: Vec<Value> = Vec::new();
    let mut last: Option<ObjectId> = None;
    for &i in &picks {
        let positions: Vec<[f32; 3]> = dna.mesh_positions(i).map_err(failed)?.into_iter().map(|p| (Vec3::from(p) * k).to_array()).collect();
        let tris = dna.mesh_triangles(i).map_err(failed)?;
        if positions.is_empty() || tris.is_empty() {
            return Err(failed(format!("mesh {i} has no faces")));
        }
        let mut mesh = fsc_core::Mesh::new(positions, tris.iter().flatten().copied().collect());
        let uvs = corner_uvs(&dna, i, &tris);
        if uvs.len() == mesh.indices.len() && !dna.meshes[i].us.is_empty() {
            mesh.uvs = uvs;
        }
        let base = dna.definition.mesh_names.get(i).map(String::as_str).filter(|n| !n.trim().is_empty()).unwrap_or("DNA Mesh");
        let name = s.scene.unique_name(base);
        let id = s.scene.add(name, mesh);
        let index = s.scene.index_of(id).expect("just added");
        let o = s.scene.get_mut(id).expect("just added");
        o.material = Material { smooth: Some(true), ..Material::default() };
        o.revision += 1;
        edits.push(Edit::Add { id, index, parked: None });
        made.push(json!({"object": summary(s.scene.get(id).expect("added")), "mesh": i}));
        origins().insert(id, i);
        last = Some(id);
    }
    s.history.push(Edit::Many { label: "Import DNA".into(), edits });
    s.scene.active = last;
    Ok(json!({"imported": made, "version": format!("{}.{}", dna.generation, dna.version)}))
}

pub(crate) fn export_schema() -> Value {
    json!({
        "type": "object",
        "properties": {
            "id": {"type": "integer", "minimum": 1, "description": "The object whose shape becomes the template mesh's neutral; the active object when omitted."},
            "template_path": {"type": "string", "description": "The DNA template the person supplied, on the engine's machine."},
            "template_base64": {"type": "string", "description": "The template's bytes as base64, instead of template_path."},
            "mesh": {"type": "integer", "minimum": 0, "description": "The index of the template mesh to replace (inspect_dna lists them); when omitted, the mesh the object was imported from in this session, else 0. It must have the object's vertex count."},
            "path": {"type": "string", "description": "Write the new DNA here (.dna); returned as base64 when omitted."},
            "accepted_warning": warning_schema(true)
        },
        "required": ["accepted_warning"],
        "additionalProperties": false
    })
}

/// Writes an object's shape as the neutral of one mesh of a DNA template the person supplied (same vertex count
/// and order, as an imported DNA mesh keeps while sculpted), at the template's own version, after they accepted
/// the warning for this export. Joints, weights, blend shapes and every other layer stay as the template has them.
pub(crate) fn export(s: &mut Session, args: &Value) -> Result<Value, CommandError> {
    let accepted = accepted(args, true)?;
    let id = target(s, args)?;
    let template = match (args.get("template_base64").and_then(Value::as_str), args.get("template_path").and_then(Value::as_str)) {
        (Some(b), None) => base64::Engine::decode(&base64::engine::general_purpose::STANDARD, b.trim()).map_err(|e| bad(format!("template_base64 is not base64: {e}")))?,
        (None, Some(p)) => std::fs::read(p).map_err(|e| CommandError::new("io_failed", format!("could not read {p}: {e}")))?,
        _ => return Err(bad("give exactly one of template_base64 or template_path")),
    };
    let k = units(s);
    let o = s.scene.get(id).ok_or_else(|| CommandError::new("no_object", format!("no object {id}")))?;
    let positions: Vec<[f32; 3]> = o.mesh.positions.iter().map(|p| (Vec3::from(*p) / k).to_array()).collect();
    let mesh = match args.get("mesh") {
        Some(Value::Number(n)) => n.as_u64().ok_or_else(|| bad("mesh is an index or a name"))? as usize,
        None | Some(Value::Null) => origins().get(&id).copied().unwrap_or(0),
        Some(_) => return Err(bad("mesh is an index")),
    };
    let bytes = export_neutral(&template, accepted, mesh, &positions, None).map_err(failed)?;
    if let Some(path) = args.get("path").and_then(Value::as_str) {
        if !path.to_ascii_lowercase().ends_with(".dna") {
            return Err(bad("path ends in .dna"));
        }
        std::fs::write(path, &bytes).map_err(|e| CommandError::new("io_failed", format!("could not write {path}: {e}")))?;
        return Ok(json!({"id": id, "mesh": mesh, "path": path, "bytes": bytes.len()}));
    }
    Ok(json!({"id": id, "mesh": mesh, "bytes": bytes.len(), "dna_base64": base64::Engine::encode(&base64::engine::general_purpose::STANDARD, &bytes)}))
}

fn origins() -> std::sync::MutexGuard<'static, std::collections::HashMap<ObjectId, usize>> {
    static FROM: std::sync::OnceLock<std::sync::Mutex<std::collections::HashMap<ObjectId, usize>>> = std::sync::OnceLock::new();
    FROM.get_or_init(Default::default).lock().unwrap_or_else(|e| e.into_inner())
}
