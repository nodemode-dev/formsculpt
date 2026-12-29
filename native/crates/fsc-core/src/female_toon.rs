//! The female toon head: Blender Studio's generic head in its female cartoon shape (CC0, from form3d-basemeshes),
//! 1,266 points in quads, smoothed `subdivisions` times by Catmull and Clark's rules. The face looks along +z.

use std::collections::HashMap;

use glam::Vec3;

use crate::Mesh;

static DATA: &[u8] = include_bytes!("../assets/female_toon.bin");

pub(crate) fn female_toon(size: f32, subdivisions: u32) -> Mesh {
    let (mut points, mut quads) = stored();
    for _ in 0..subdivisions {
        (points, quads) = smooth(&points, &quads);
    }
    let positions = points.iter().map(|p| (*p * size).to_array()).collect();
    let indices = quads.iter().flat_map(|&[a, b, c, d]| [a, b, c, a, c, d]).collect();
    let mut mesh = Mesh::new(positions, indices);
    mesh.quads = true;
    mesh
}

fn stored() -> (Vec<Vec3>, Vec<[u32; 4]>) {
    let count = |at: usize| u32::from_le_bytes(DATA[at..at + 4].try_into().expect("four bytes")) as usize;
    let (points, quads) = (count(0), count(4));
    let (floats, corners) = DATA[8..].split_at(points * 12);
    let points = floats.as_chunks::<4>().0.as_chunks::<3>().0.iter().map(|p| Vec3::from_array(p.map(f32::from_le_bytes))).collect();
    let quads = corners.as_chunks::<2>().0.as_chunks::<4>().0[..quads].iter().map(|q| q.map(|c| u32::from(u16::from_le_bytes(c)))).collect();
    (points, quads)
}

/// One step on a closed surface of quads: old points first, then one per edge, then one per face.
fn smooth(points: &[Vec3], quads: &[[u32; 4]]) -> (Vec<Vec3>, Vec<[u32; 4]>) {
    let faces: Vec<Vec3> = quads.iter().map(|q| q.iter().map(|&c| points[c as usize]).sum::<Vec3>() / 4.0).collect();
    let mut edges: HashMap<(u32, u32), usize> = HashMap::with_capacity(quads.len() * 2);
    let mut split: Vec<(u32, u32, Vec3)> = Vec::with_capacity(quads.len() * 2);
    let mut sides = Vec::with_capacity(quads.len());
    for (q, face) in quads.iter().zip(&faces) {
        sides.push([0, 1, 2, 3].map(|k| {
            let (a, b) = (q[k], q[(k + 1) % 4]);
            let at = *edges.entry((a.min(b), a.max(b))).or_insert_with(|| {
                split.push((a, b, Vec3::ZERO));
                split.len() - 1
            });
            split[at].2 += *face;
            at
        }));
    }
    let mut around = vec![(Vec3::ZERO, Vec3::ZERO, 0.0f32); points.len()];
    for (q, face) in quads.iter().zip(&faces) {
        for &c in q {
            around[c as usize].0 += *face;
            around[c as usize].2 += 1.0;
        }
    }
    for &(a, b, _) in &split {
        let middle = (points[a as usize] + points[b as usize]) * 0.5;
        around[a as usize].1 += middle;
        around[b as usize].1 += middle;
    }
    let mut out: Vec<Vec3> = points.iter().zip(&around).map(|(p, (f, e, n))| (*f / *n + *e * 2.0 / *n + *p * (n - 3.0)) / *n).collect();
    out.extend(split.iter().map(|&(a, b, f)| (points[a as usize] + points[b as usize] + f) * 0.25));
    out.extend(&faces);
    let (first_edge, first_face) = (points.len(), points.len() + split.len());
    let quads = quads
        .iter()
        .zip(&sides)
        .enumerate()
        .flat_map(|(f, (q, s))| [0, 1, 2, 3].map(|k| [q[k], (first_edge + s[k]) as u32, (first_face + f) as u32, (first_edge + s[(k + 3) % 4]) as u32]))
        .collect();
    (out, quads)
}
