//! Vertex order by place. Subdivision appends each level's new vertices after the old ones, so the vertices under a
//! brush are spread over the whole array: on a sphere subdivided twice one dab's 10,000 vertices span 655,000 indices,
//! and every array touched per dab (positions, normals, mask, the window's GPU buffers) is read and written all over.
//! Renumbering a freshly made mesh along a Morton curve puts vertices that are near in space near in memory.

use crate::Mesh;

/// The vertices in Morton order of their positions (10 bits an axis over the bounds): `order[new] = old`.
pub fn morton_order(positions: &[[f32; 3]]) -> Vec<u32> {
    let mut lo = [f32::INFINITY; 3];
    let mut hi = [f32::NEG_INFINITY; 3];
    for p in positions {
        for a in 0..3 {
            lo[a] = lo[a].min(p[a]);
            hi[a] = hi[a].max(p[a]);
        }
    }
    let scale: [f32; 3] = std::array::from_fn(|a| if hi[a] > lo[a] { 1023.0 / (hi[a] - lo[a]) } else { 0.0 });
    let spread = |v: u32| {
        let mut x = v & 0x3ff;
        x = (x | (x << 16)) & 0x0300_00ff;
        x = (x | (x << 8)) & 0x0300_f00f;
        x = (x | (x << 4)) & 0x030c_30c3;
        (x | (x << 2)) & 0x0924_9249
    };
    let mut keyed: Vec<u64> = positions
        .iter()
        .enumerate()
        .map(|(i, p)| {
            let q: [u32; 3] = std::array::from_fn(|a| ((p[a] - lo[a]) * scale[a]) as u32);
            let key = spread(q[0]) | (spread(q[1]) << 1) | (spread(q[2]) << 2);
            (u64::from(key) << 32) | i as u64
        })
        .collect();
    radix_by_key(&mut keyed);
    keyed.into_iter().map(|k| k as u32).collect()
}

/// Sorts by the high 32 bits only (the low half is the index, already ascending, and the sort is stable).
fn radix_by_key(v: &mut Vec<u64>) {
    const BITS: u32 = 11;
    const BUCKETS: usize = 1 << BITS;
    let mut src = std::mem::take(v);
    let mut dst = vec![0u64; src.len()];
    let mut shift = 32;
    while shift < 62 {
        let mut start = [0usize; BUCKETS + 1];
        for &x in &src {
            start[((x >> shift) as usize & (BUCKETS - 1)) + 1] += 1;
        }
        for b in 0..BUCKETS {
            start[b + 1] += start[b];
        }
        for &x in &src {
            let b = (x >> shift) as usize & (BUCKETS - 1);
            dst[start[b]] = x;
            start[b] += 1;
        }
        std::mem::swap(&mut src, &mut dst);
        shift += BITS;
    }
    *v = src;
}

impl Mesh {
    /// Renumbers the vertices in Morton order, carrying normals, paint, creases and a per-vertex mask with them; the
    /// triangles keep their order (quads are triangle pairs) and their corners' UVs. For a mesh just made whole
    /// (subdivide, remesh, decimate), where nothing else holds its vertex numbers.
    pub fn localize(&mut self, mask: &mut Vec<f32>) {
        let n = self.positions.len();
        if n < 2 {
            return;
        }
        let order = morton_order(&self.positions);
        let mut new_of = vec![0u32; n];
        for (new, &old) in order.iter().enumerate() {
            new_of[old as usize] = new as u32;
        }
        let take = |v: &[[f32; 3]]| order.iter().map(|&o| v[o as usize]).collect::<Vec<_>>();
        self.positions = take(&self.positions);
        if self.normals.len() == n {
            self.normals = take(&self.normals);
        }
        if self.paint.len() == n {
            self.paint = order.iter().map(|&o| self.paint[o as usize]).collect();
        }
        if mask.len() == n {
            *mask = order.iter().map(|&o| mask[o as usize]).collect();
        }
        for i in &mut self.indices {
            *i = new_of[*i as usize];
        }
        for (a, b) in &mut self.creases {
            if (*a as usize) < n && (*b as usize) < n {
                let (x, y) = (new_of[*a as usize], new_of[*b as usize]);
                (*a, *b) = (x.min(y), x.max(y));
            }
        }
    }
}
