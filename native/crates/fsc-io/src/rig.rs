use std::sync::Arc;

use fsc_core::{Rig, RigJoint, Skin, Skinning, Xform};
use serde_json::{json, Value};

fn xform_json(x: &Xform) -> Value {
    json!({"t": x.t, "r": x.r, "s": x.s})
}

fn floats<const N: usize>(v: &Value) -> Option<[f32; N]> {
    let a = v.as_array().filter(|a| a.len() == N)?;
    let mut out = [0.0; N];
    for (o, x) in out.iter_mut().zip(a) {
        *o = x.as_f64().filter(|f| f.is_finite())? as f32;
    }
    Some(out)
}

pub fn xform_from(v: &Value) -> Option<Xform> {
    Some(Xform { t: floats::<3>(&v["t"])?, r: floats::<4>(&v["r"])?, s: floats::<3>(&v["s"]).unwrap_or([1.0; 3]) })
}

pub fn skeleton_json(rig: &Rig) -> Value {
    let joints: Vec<Value> = rig
        .joints
        .iter()
        .map(|j| json!({"name": j.name, "parent": j.parent, "rest": xform_json(&j.rest), "inverse_bind": j.inverse_bind}))
        .collect();
    let pose: Vec<Value> = rig.pose.iter().map(xform_json).collect();
    json!({"joints": joints, "skinning": rig.skinning.name(), "pose": pose})
}

pub fn joints_from(skeleton: &Value) -> Result<Vec<RigJoint>, String> {
    let list = skeleton["joints"].as_array().ok_or("the rig has no joint list")?;
    list.iter()
        .map(|j| {
            Ok(RigJoint {
                name: j["name"].as_str().unwrap_or("joint").chars().take(120).collect(),
                parent: j["parent"].as_u64().map(|p| p.min(u16::MAX as u64) as u16),
                rest: xform_from(&j["rest"]).ok_or("a joint has no rest transform")?,
                inverse_bind: floats::<16>(&j["inverse_bind"]).ok_or("a joint has no inverse bind matrix")?,
            })
        })
        .collect()
}

pub fn u16s(data: &[u16]) -> Vec<u8> {
    data.iter().flat_map(|x| x.to_le_bytes()).collect()
}

pub fn read_u16s(bytes: &[u8]) -> Result<Vec<u16>, String> {
    if !bytes.len().is_multiple_of(2) {
        return Err("a joint buffer has a broken length".into());
    }
    Ok(bytes.as_chunks::<2>().0.iter().map(|&c| u16::from_le_bytes(c)).collect())
}

pub fn assemble(skeleton: &Value, skin: Skin, rest: Vec<[f32; 3]>) -> Result<Rig, String> {
    let joints = joints_from(skeleton)?;
    let pose = match skeleton["pose"].as_array() {
        Some(p) if p.len() == joints.len() => p.iter().zip(&joints).map(|(x, j)| xform_from(x).unwrap_or(j.rest)).collect(),
        _ => joints.iter().map(|j| j.rest).collect(),
    };
    let rig = Rig { joints, skin: Arc::new(skin), skinning: skeleton["skinning"].as_str().and_then(Skinning::parse).unwrap_or_default(), pose, rest: Arc::new(rest), corrective: Arc::default() };
    rig.valid()?;
    Ok(rig)
}
