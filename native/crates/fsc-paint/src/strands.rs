//! Strands (hair, brows, lashes) drawn as thin lines that face the viewer. An object keeps them as flat ribbons, two
//! vertices a point, which exports and tools read as any mesh; a render turns each ribbon to the camera here and
//! shades it by its tangent, after Kajiya and Kay (1989) with the two shifted highlights Marschner and others (2003)
//! measured.

use fsc_core::{Mesh, Paint};
use glam::Vec3;

/// A ribbon's points: the middle line, its half width, tangent and the side it faced when it was grown.
struct Line {
    at: Vec<Vec3>,
    half: Vec<f32>,
    tangent: Vec<Vec3>,
    out: Vec<Vec3>,
}

fn line(mesh: &Mesh, first: usize, n: usize) -> Line {
    let p = |v: usize| Vec3::from(mesh.positions[v]);
    let at: Vec<Vec3> = (0..n).map(|j| (p(first + 2 * j) + p(first + 2 * j + 1)) * 0.5).collect();
    let across: Vec<Vec3> = (0..n).map(|j| p(first + 2 * j + 1) - p(first + 2 * j)).collect();
    let tangent: Vec<Vec3> = (0..n).map(|j| (at[(j + 1).min(n - 1)] - at[j.saturating_sub(1)]).normalize_or(Vec3::Y)).collect();
    let out = (0..n).map(|j| across[j].cross(tangent[j]).normalize_or(Vec3::from(mesh.normals[first + 2 * j]))).collect();
    Line { half: across.iter().map(|a| a.length() * 0.5).collect(), at, tangent, out }
}

/// The strands of `mesh` (`points` a strand) turned to `eye`, each point at least `pixel` times its distance wide. Where
/// that is wider than the strand, the share of it the strand fills goes into the opacity and, one a vertex, the UVs, so
/// tips and far hair fade instead of ending in a hard line.
/// `shading` puts what `shade` reads into the result (the tangent as the normal, the outward side in paint 3 to 5 and
/// the place along the strand in paint 6); without it the result is an ordinary surface facing the eye.
pub(crate) fn facing(mesh: &Mesh, points: usize, eye: Vec3, pixel: f32, shading: bool) -> Mesh {
    let mut out = Mesh { indices: mesh.indices.clone(), hidden: mesh.hidden.clone(), ..Mesh::default() };
    out.positions.reserve(mesh.positions.len());
    out.normals.reserve(mesh.positions.len());
    out.paint.reserve(mesh.positions.len());
    for first in (0..mesh.positions.len()).step_by(2 * points) {
        let l = line(mesh, first, points);
        for j in 0..points {
            let to = eye - l.at[j];
            let side = l.tangent[j].cross(to).normalize_or(Vec3::X);
            let least = 0.5 * pixel * to.length();
            let half = l.half[j].max(least);
            let share = if least > 0.0 { (l.half[j] / least).min(1.0) } else { 1.0 };
            let front = side.cross(l.tangent[j]).normalize_or(Vec3::Z);
            let n = (l.out[j] * 0.75 + front * 0.45).normalize_or(front);
            for (k, s) in [(0, -1.0f32), (1, 1.0)] {
                let mut own = mesh.paint.get(first + 2 * j + k).copied().unwrap_or(fsc_core::DEFAULT_PAINT);
                out.uvs.push([share, 0.0]);
                own[5] *= share;
                out.positions.push((l.at[j] + side * (half * s)).to_array());
                if shading {
                    out.normals.push(l.tangent[j].to_array());
                    let o = l.out[j];
                    let paint: Paint = [own[0], own[1], own[2], o.x, o.y, o.z, j as f32 / (points - 1) as f32];
                    out.paint.push(paint);
                } else {
                    out.normals.push(n.to_array());
                    out.paint.push(own);
                }
            }
        }
    }
    out
}

/// One light on a strand: its diffuse part wraps with the side of the head it lies on, and the two highlights sit
/// either side of the mirror cone, white at the surface and the hair's own colour after a pass through it.
pub(crate) fn lit(tangent: Vec3, out: Vec3, v: Vec3, l: Vec3, color: Vec3) -> Vec3 {
    let tl = tangent.dot(l).clamp(-1.0, 1.0);
    let sin_tl = (1.0 - tl * tl).max(0.0).sqrt();
    let wrap = (0.5 + 0.5 * out.dot(l)).clamp(0.0, 1.0).powf(1.3);
    let h = (l + v).normalize_or(v);
    let lobe = |shift: f32, power: f32| {
        let t = (tangent + out * shift).normalize_or(tangent);
        let c = t.dot(h).clamp(-1.0, 1.0);
        (1.0 - c * c).max(0.0).sqrt().powf(power)
    };
    let tint = color / color.max_element().max(1e-3);
    color * (sin_tl * wrap) + (Vec3::splat(0.045) * lobe(0.12, 120.0) + tint * (0.11 * color.max_element().powf(0.5)) * lobe(-0.16, 36.0)) * wrap
}
