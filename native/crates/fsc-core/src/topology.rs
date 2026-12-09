use glam::Vec3;

use crate::ids::IdMap;
use crate::mesh::Mesh;

#[derive(Debug, Clone, Default)]
pub struct Topology {
    pub face_offsets: Vec<u32>,
    pub faces: Vec<u32>,
    pub neighbor_offsets: Vec<u32>,
    pub neighbors: Vec<u32>,
    /// Faces and neighbours of the vertices whose lists changed since the build, and of vertices added since; read
    /// before the built lists (see `patch`).
    patched: IdMap<(Vec<u32>, Vec<u32>)>,
}

impl Topology {
    pub fn build(mesh: &Mesh) -> Topology {
        let n = mesh.vertex_count();
        let mut counts = vec![0u32; n + 1];
        for &i in &mesh.indices {
            counts[i as usize + 1] += 1;
        }
        for i in 0..n {
            counts[i + 1] += counts[i];
        }
        let face_offsets = counts.clone();
        let mut cursor = counts;
        let mut faces = vec![0u32; mesh.indices.len()];
        for t in 0..mesh.triangle_count() {
            for v in mesh.triangle(t) {
                faces[cursor[v as usize] as usize] = t as u32;
                cursor[v as usize] += 1;
            }
        }
        let mut neighbor_offsets = Vec::with_capacity(n + 1);
        let mut neighbors = Vec::with_capacity(mesh.indices.len());
        neighbor_offsets.push(0);
        let mut scratch: Vec<u32> = Vec::with_capacity(16);
        for v in 0..n {
            scratch.clear();
            for &t in &faces[face_offsets[v] as usize..face_offsets[v + 1] as usize] {
                for w in mesh.triangle(t as usize) {
                    if w as usize != v {
                        scratch.push(w);
                    }
                }
            }
            scratch.sort_unstable();
            scratch.dedup();
            neighbors.extend_from_slice(&scratch);
            neighbor_offsets.push(neighbors.len() as u32);
        }
        Topology { face_offsets, faces, neighbor_offsets, neighbors, patched: IdMap::default() }
    }

    pub fn faces_of(&self, v: u32) -> &[u32] {
        if !self.patched.is_empty() {
            if let Some((faces, _)) = self.patched.get(&v) {
                return faces;
            }
        }
        match (self.face_offsets.get(v as usize), self.face_offsets.get(v as usize + 1)) {
            (Some(&a), Some(&b)) => &self.faces[a as usize..b as usize],
            _ => &[],
        }
    }

    pub fn neighbors_of(&self, v: u32) -> &[u32] {
        if !self.patched.is_empty() {
            if let Some((_, neighbors)) = self.patched.get(&v) {
                return neighbors;
            }
        }
        match (self.neighbor_offsets.get(v as usize), self.neighbor_offsets.get(v as usize + 1)) {
            (Some(&a), Some(&b)) => &self.neighbors[a as usize..b as usize],
            _ => &[],
        }
    }

    /// Vertices whose lists are held as patches.
    pub fn patched_len(&self) -> usize {
        self.patched.len()
    }

    /// After triangles were rewritten in place or appended, with none removed or renumbered: recomputes the lists of
    /// every vertex those triangles touch, before and after, exactly as `build` would make them (faces ascending, a
    /// face listed once per corner the vertex holds; neighbours sorted and unique). `rewritten` holds each rewritten
    /// triangle with its corners before; triangles from `appended_from` on are new.
    pub fn patch(&mut self, mesh: &Mesh, rewritten: &[(u32, [u32; 3])], appended_from: usize) {
        let mut changed: Vec<u32> = rewritten.iter().map(|r| r.0).collect();
        changed.extend(appended_from as u32..mesh.triangle_count() as u32);
        crate::sort::sort_dedup(&mut changed);
        let mut affected: Vec<u32> = rewritten.iter().flat_map(|r| r.1).collect();
        let mut gained: IdMap<Vec<u32>> = IdMap::default();
        for &t in &changed {
            for v in mesh.triangle(t as usize) {
                affected.push(v);
                gained.entry(v).or_default().push(t);
            }
        }
        crate::sort::sort_dedup(&mut affected);
        let mut lists = Vec::with_capacity(affected.len());
        for &v in &affected {
            let mut candidates: Vec<u32> = self.faces_of(v).to_vec();
            if let Some(more) = gained.get(&v) {
                candidates.extend_from_slice(more);
            }
            crate::sort::sort_dedup(&mut candidates);
            let mut faces = Vec::with_capacity(candidates.len());
            let mut neighbors = Vec::with_capacity(candidates.len() * 2);
            for t in candidates {
                let tri = mesh.triangle(t as usize);
                for &c in &tri {
                    if c == v {
                        faces.push(t);
                    }
                }
            }
            for &t in &faces {
                for w in mesh.triangle(t as usize) {
                    if w != v {
                        neighbors.push(w);
                    }
                }
            }
            neighbors.sort_unstable();
            neighbors.dedup();
            lists.push((v, (faces, neighbors)));
        }
        self.patched.extend(lists);
    }

    pub fn update_normals(&self, mesh: &mut Mesh, verts: &[u32]) {
        let normal = |mesh: &Mesh, v: u32| {
            let mut acc = Vec3::ZERO;
            for &t in self.faces_of(v) {
                let [a, b, c] = mesh.triangle(t as usize);
                let (pa, pb, pc) = (mesh.position(a), mesh.position(b), mesh.position(c));
                acc += (pb - pa).cross(pc - pa);
            }
            acc.normalize_or(Vec3::Y).to_array()
        };
        // Each vertex's normal reads only positions and writes only itself, so the parallel result is the serial one.
        // Not in the threaded browser engine: there, waking the pool for one dab's normals cost more than it saved
        // (smooth samples 27 to 34 ms).
        #[cfg(all(feature = "parallel", not(target_arch = "wasm32")))]
        if verts.len() >= 4096 {
            use rayon::prelude::*;
            let computed: Vec<[f32; 3]> = verts.par_iter().map(|&v| normal(mesh, v)).collect();
            for (&v, n) in verts.iter().zip(computed) {
                mesh.normals[v as usize] = n;
            }
            return;
        }
        for &v in verts {
            mesh.normals[v as usize] = normal(mesh, v);
        }
    }

    pub fn ring_vertices(&self, verts: &[u32], out: &mut Vec<u32>) {
        out.clear();
        out.extend_from_slice(verts);
        for &v in verts {
            out.extend_from_slice(self.neighbors_of(v));
        }
        crate::sort::sort_dedup(out);
    }
}
