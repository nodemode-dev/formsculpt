//! The adapter to the form3d crates: a FormSculpt rig becomes a frg_core::Document for the length of one call, and
//! what the crates return is copied back. No skinning or weight maths lives here (FormRig's law 13 binds that code).

use std::sync::Arc;

use fsc_core::{Rig, Skin, Skinning};
use frg_core::{Document, Joint, Mesh as FrgMesh, Node, Skeleton, SkinSet};
use glam::{Mat3, Mat4, Vec3};

fn skin_sets(skin: &Skin) -> Vec<SkinSet> {
    let n = skin.vertex_count();
    if skin.joints.is_empty() {
        return Vec::new();
    }
    let sets = if skin.most() > 4 { 2 } else { 1 };
    let mut out: Vec<SkinSet> = (0..sets).map(|_| SkinSet { joints: vec![[0; 4]; n], weights: vec![[0.0; 4]; n] }).collect();
    for v in 0..n {
        for (k, (j, w)) in skin.influences(v).enumerate().take(sets * 4) {
            out[k / 4].joints[v][k % 4] = j;
            out[k / 4].weights[v][k % 4] = w;
        }
    }
    out
}

pub(crate) fn skin_from(mesh: &FrgMesh) -> Skin {
    let lists: Vec<Vec<(u16, f32)>> = (0..mesh.positions.len())
        .map(|v| {
            let mut l: Vec<(u16, f32)> = Vec::new();
            for set in &mesh.skin {
                let (Some(j), Some(w)) = (set.joints.get(v), set.weights.get(v)) else { continue };
                for k in 0..4 {
                    if w[k] > 0.0 {
                        match l.iter_mut().find(|e| e.0 == j[k]) {
                            Some(e) => e.1 += w[k],
                            None => l.push((j[k], w[k])),
                        }
                    }
                }
            }
            l
        })
        .collect();
    Skin::from_lists(&lists)
}

/// The rig as a one-mesh document: a node and a joint per rig joint (the node holding the joint's rest transform),
/// and the rest mesh with the object's triangles and the rig's weights.
pub(crate) fn document(rig: &Rig, indices: &[u32]) -> Document {
    let n = rig.joints.len();
    let mut nodes: Vec<Node> = rig
        .joints
        .iter()
        .map(|j| Node { name: j.name.clone(), parent: j.parent.map(|p| p as usize), translation: j.rest.t, rotation: j.rest.r, scale: j.rest.s, ..Node::default() })
        .collect();
    for j in 0..n {
        if let Some(p) = rig.joints[j].parent {
            nodes[p as usize].children.push(j);
        }
    }
    let joints = rig.joints.iter().enumerate().map(|(i, j)| Joint { name: j.name.clone(), node: i, parent: j.parent.map(|p| p as usize), inverse_bind: j.inverse_bind }).collect();
    let mesh = FrgMesh { name: "mesh".into(), positions: rig.rest.as_ref().clone(), indices: indices.to_vec(), skin: skin_sets(&rig.skin), ..FrgMesh::default() };
    Document { name: "rig".into(), meshes: vec![mesh], nodes, skeleton: Some(Skeleton { joints }), ..Document::default() }
}

/// The rest mesh skinned by the rig's pose, through form3d's linear blend or dual quaternion deformer.
pub(crate) fn skinned(rig: &Rig, indices: &[u32]) -> Vec<[f32; 3]> {
    if !rig.weighted() {
        return rig.rest.as_ref().clone();
    }
    let mut doc = document(rig, indices);
    if rig.corrective.len() == rig.rest.len() {
        for (p, c) in doc.meshes[0].positions.iter_mut().zip(rig.corrective.iter()) {
            *p = (Vec3::from(*p) + Vec3::from(*c)).to_array();
        }
    }
    let locals: Vec<Mat4> = rig.pose.iter().map(|x| x.matrix()).collect();
    let out = match rig.skinning {
        Skinning::Linear => frg_drive::lbs(&doc, &locals),
        Skinning::Dual => frg_drive::dqs(&doc, &locals),
    };
    out.into_iter().next().unwrap_or_else(|| rig.rest.as_ref().clone())
}

/// The linear part of the deformer's map at each of `vertices`, read from form3d's own skinning: the vertex and three
/// steps of `h` along the axes go through it, and the differences over `h` are the columns. Both deformers take a rest
/// vertex through a transform its weights alone decide, so the differences are exact.
pub(crate) fn linear_parts(rig: &Rig, vertices: &[u32], h: f32) -> Vec<Mat3> {
    let lists: Vec<Vec<(u16, f32)>> = vertices.iter().map(|&v| rig.skin.influences(v as usize).collect()).collect();
    let skin = Arc::new(Skin::from_lists(&lists));
    let base: Vec<Vec3> = vertices.iter().map(|&v| Vec3::from(rig.rest[v as usize])).collect();
    let run = |step: Vec3| -> Vec<Vec3> {
        let probe = Rig { rest: Arc::new(base.iter().map(|p| (*p + step).to_array()).collect()), skin: skin.clone(), corrective: Arc::default(), ..rig.clone() };
        skinned(&probe, &[]).into_iter().map(Vec3::from).collect()
    };
    let at = run(Vec3::ZERO);
    let cols: Vec<Vec<Vec3>> = [Vec3::X, Vec3::Y, Vec3::Z].into_iter().map(|a| run(a * h)).collect();
    (0..vertices.len()).map(|k| Mat3::from_cols((cols[0][k] - at[k]) / h, (cols[1][k] - at[k]) / h, (cols[2][k] - at[k]) / h)).collect()
}

/// Weights the rig's rest mesh with form3d's auto weights, replacing any weights it had.
#[cfg(not(target_family = "wasm"))]
pub(crate) fn bind(rig: &mut Rig, indices: &[u32], method: &str, max_influences: usize) -> Result<serde_json::Value, (&'static str, String)> {
    let method = frg_skin::Method::parse(method).ok_or(("bad_arguments", "method is voxel, heat, closest or hierarchy".to_string()))?;
    let mut doc = document(rig, indices);
    doc.meshes[0].skin.clear();
    let opt = frg_skin::Options { method, max_influences: max_influences.clamp(1, fsc_core::MAX_INFLUENCES), ..frg_skin::Options::default() };
    let report = frg_skin::bind(&mut doc, &opt).map_err(|e| ("auto_weights_failed", e))?;
    take_weights(rig, &doc);
    Ok(serde_json::json!({"method": report.method.as_str(), "seconds": (report.seconds * 1000.0).round() / 1000.0, "warnings": report.warnings}))
}

/// frg-skin times itself with std's clock and spreads parts over threads, neither of which the browser engine has.
#[cfg(target_family = "wasm")]
pub(crate) fn bind(_rig: &mut Rig, _indices: &[u32], _method: &str, _max_influences: usize) -> Result<serde_json::Value, (&'static str, String)> {
    Err(("needs_service", "auto weights run in the engine service; the browser engine cannot run them yet".to_string()))
}

/// Copies the weights a form3d call left on the document's mesh back onto the rig.
pub(crate) fn take_weights(rig: &mut Rig, doc: &Document) {
    if let Some(mesh) = doc.meshes.first() {
        rig.skin = Arc::new(skin_from(mesh));
    }
}
