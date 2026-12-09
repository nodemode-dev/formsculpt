use glam::Vec3;

use crate::mesh::{Aabb, Mesh};

const LEAF_SIZE: usize = 8;
const BINS: usize = 12;
#[cfg(feature = "parallel")]
const PARALLEL_MIN: usize = 16_384;
const APPEND_MIN: usize = 4_096;
const MAX_GRAFTS: usize = 32;

#[derive(Debug, Clone, Copy)]
pub struct Node {
    pub bounds: Aabb,
    pub first: u32,
    pub count: u32,
}

#[derive(Debug, Clone, Default)]
pub struct Bvh {
    pub nodes: Vec<Node>,
    pub tris: Vec<u32>,
    /// Triangles added since the build, outside the tree; every query also checks them (see `append`).
    pub pending: Vec<u32>,
    parent: Vec<u32>,
    leaf_of: Vec<u32>,
    /// Triangles grafted on as their own subtrees since the build, and how many grafts (see `compact`).
    grafted: usize,
    grafts: usize,
}

/// A traversal stack holding its first 64 entries inline, so a query allocates only on an unusually deep tree. Queries
/// run per brush dab and per voxel cell, and in the threaded browser engine every allocation takes one shared lock.
pub struct NodeStack {
    inline: [usize; 64],
    len: usize,
    spill: Vec<usize>,
}

impl NodeStack {
    pub fn new(root: usize) -> NodeStack {
        NodeStack { inline: [root; 64], len: 1, spill: Vec::new() }
    }

    #[inline]
    pub fn push(&mut self, node: usize) {
        if self.len < self.inline.len() {
            self.inline[self.len] = node;
            self.len += 1;
        } else {
            self.spill.push(node);
        }
    }

    #[inline]
    pub fn pop(&mut self) -> Option<usize> {
        if let Some(node) = self.spill.pop() {
            return Some(node);
        }
        self.len = self.len.checked_sub(1)?;
        Some(self.inline[self.len])
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Hit {
    pub triangle: u32,
    pub t: f32,
    pub point: Vec3,
    pub u: f32,
    pub v: f32,
}

impl Bvh {
    pub fn build(mesh: &Mesh) -> Bvh {
        let n = mesh.triangle_count();
        let (boxes, centers) = triangle_boxes(mesh);
        let mut bvh = Bvh { nodes: Vec::new(), tris: (0..n as u32).collect(), pending: Vec::new(), parent: Vec::new(), leaf_of: Vec::new(), grafted: 0, grafts: 0 };
        if n == 0 {
            return bvh;
        }
        #[cfg(feature = "parallel")]
        {
            bvh.nodes = build_parallel(&mut bvh.tris, 0, &boxes, &centers);
        }
        #[cfg(not(feature = "parallel"))]
        {
            bvh.nodes = build_serial(&mut bvh.tris, 0, &boxes, &centers);
        }
        bvh.parent = vec![u32::MAX; bvh.nodes.len()];
        bvh.leaf_of = vec![0; n];
        for (ni, node) in bvh.nodes.iter().enumerate() {
            if Bvh::is_leaf(node) {
                for &t in &bvh.tris[node.first as usize..(node.first + node.count) as usize] {
                    bvh.leaf_of[t as usize] = ni as u32;
                }
            } else {
                bvh.parent[node.first as usize] = ni as u32;
                bvh.parent[node.first as usize + 1] = ni as u32;
            }
        }
        bvh
    }

    /// Takes in triangles appended to the mesh from `from` on, after `changed` (triangles the tree holds whose corners
    /// moved or were replaced) were rewritten in place: refits for those, and keeps the new ones aside until they are
    /// a sixteenth of the tree, then builds the tree again. Valid only while no triangle was removed or renumbered.
    pub fn append(&mut self, mesh: &Mesh, from: usize, changed: impl IntoIterator<Item = u32>) {
        self.pending.extend(from as u32..mesh.triangle_count() as u32);
        if self.pending.len() > (self.tris.len() / 16).max(APPEND_MIN) {
            *self = Bvh::build(mesh);
            return;
        }
        self.refit_triangles(mesh, changed);
    }

    /// Follows the mesh's triangles being renumbered (`tri_map[old]`, u32::MAX for a removed one, keeping their
    /// order), as at the end of a dynamic topology stroke, without building the tree again: the leaves keep the
    /// triangles that stay, empty subtrees fold into their siblings, and the pending triangles are built into a
    /// subtree of their own grafted beside the old root. The boxes only ever shrink, so they stay valid unrefit.
    /// Builds again instead once grafts hold a quarter of the tree or number MAX_GRAFTS (each deepens the tree by
    /// one), or the tree would be empty.
    pub fn compact(&mut self, mesh: &Mesh, tri_map: &[u32]) {
        let n = mesh.triangle_count();
        let pending: Vec<u32> = self.pending.iter().map(|&t| tri_map[t as usize]).filter(|&t| t != u32::MAX).collect();
        if self.nodes.is_empty() || self.grafted + pending.len() > n / 4 || self.grafts >= MAX_GRAFTS {
            *self = Bvh::build(mesh);
            return;
        }
        let mut nodes = vec![Node { bounds: Aabb::EMPTY, first: 0, count: 0 }];
        let mut tris = Vec::with_capacity(n);
        let Some(root) = self.copy_kept(0, tri_map, &mut nodes, &mut tris) else {
            *self = Bvh::build(mesh);
            return;
        };
        nodes[0] = root;
        if !pending.is_empty() {
            let boxes: Vec<Aabb> = pending
                .iter()
                .map(|&t| {
                    let mut b = Aabb::EMPTY;
                    for v in mesh.triangle(t as usize) {
                        b.grow(mesh.position(v));
                    }
                    b
                })
                .collect();
            let centers: Vec<Vec3> = boxes.iter().map(Aabb::center).collect();
            let mut local: Vec<u32> = (0..pending.len() as u32).collect();
            let sub = build_serial(&mut local, tris.len(), &boxes, &centers);
            let base = nodes.len();
            nodes.push(root);
            let shift = base as u32 + 1;
            nodes.extend(sub.iter().map(|s| if s.count == 0 { Node { first: s.first + shift, ..*s } } else { *s }));
            tris.extend(local.iter().map(|&k| pending[k as usize]));
            nodes[0] = Node { bounds: root.bounds.merge(&sub[0].bounds), first: base as u32, count: 0 };
            self.grafted += pending.len();
            self.grafts += 1;
        }
        self.nodes = nodes;
        self.tris = tris;
        self.pending.clear();
        self.parent = vec![u32::MAX; self.nodes.len()];
        self.leaf_of = vec![0; n];
        for (ni, node) in self.nodes.iter().enumerate() {
            if Bvh::is_leaf(node) {
                for &t in &self.tris[node.first as usize..(node.first + node.count) as usize] {
                    self.leaf_of[t as usize] = ni as u32;
                }
            } else {
                self.parent[node.first as usize] = ni as u32;
                self.parent[node.first as usize + 1] = ni as u32;
            }
        }
    }

    /// The node `ni` with only the triangles that stay, its subtree copied into `nodes` and `tris`; None when nothing
    /// stays, and the one child alone when the other is empty.
    fn copy_kept(&self, ni: usize, tri_map: &[u32], nodes: &mut Vec<Node>, tris: &mut Vec<u32>) -> Option<Node> {
        let node = self.nodes[ni];
        if Bvh::is_leaf(&node) {
            let first = tris.len();
            tris.extend(self.tris[node.first as usize..(node.first + node.count) as usize].iter().map(|&t| tri_map[t as usize]).filter(|&t| t != u32::MAX));
            let count = tris.len() - first;
            return (count > 0).then_some(Node { bounds: node.bounds, first: first as u32, count: count as u32 });
        }
        let left = self.copy_kept(node.first as usize, tri_map, nodes, tris);
        let right = self.copy_kept(node.first as usize + 1, tri_map, nodes, tris);
        match (left, right) {
            (Some(l), Some(r)) => {
                let slot = nodes.len();
                nodes.push(l);
                nodes.push(r);
                Some(Node { bounds: node.bounds, first: slot as u32, count: 0 })
            }
            (one, None) | (None, one) => one,
        }
    }

    pub fn refit_triangles(&mut self, mesh: &Mesh, tris: impl IntoIterator<Item = u32>) {
        // Each leaf once: a dab touches a leaf through many of its triangles' corners, and the heap paid for each.
        let mut leaves: Vec<u32> = tris.into_iter().filter_map(|t| self.leaf_of.get(t as usize).copied()).collect();
        crate::sort::sort_dedup(&mut leaves);
        let mut heap = std::collections::BinaryHeap::from(leaves);
        if heap.len() > self.tris.len() / 4 {
            self.refit(mesh);
            return;
        }
        let mut last = u32::MAX;
        while let Some(ni) = heap.pop() {
            if ni == last {
                continue;
            }
            last = ni;
            let node = self.nodes[ni as usize];
            let mut b = Aabb::EMPTY;
            if Bvh::is_leaf(&node) {
                for &t in &self.tris[node.first as usize..(node.first + node.count) as usize] {
                    for v in mesh.triangle(t as usize) {
                        b.grow(mesh.position(v));
                    }
                }
            } else {
                b = self.nodes[node.first as usize].bounds.merge(&self.nodes[node.first as usize + 1].bounds);
            }
            if b == node.bounds {
                continue;
            }
            self.nodes[ni as usize].bounds = b;
            if let Some(&p) = self.parent.get(ni as usize).filter(|&&p| p != u32::MAX) {
                heap.push(p);
            }
        }
    }

    pub fn refit(&mut self, mesh: &Mesh) {
        for ni in (0..self.nodes.len()).rev() {
            let node = self.nodes[ni];
            let mut b = Aabb::EMPTY;
            if Bvh::is_leaf(&node) {
                for &t in &self.tris[node.first as usize..(node.first + node.count) as usize] {
                    for v in mesh.triangle(t as usize) {
                        b.grow(mesh.position(v));
                    }
                }
            } else {
                let (l, r) = (self.nodes[node.first as usize].bounds, self.nodes[node.first as usize + 1].bounds);
                b = l.merge(&r);
            }
            self.nodes[ni].bounds = b;
        }
    }

    pub fn is_leaf(node: &Node) -> bool {
        node.count > 0
    }

    pub fn raycast(&self, mesh: &Mesh, origin: Vec3, dir: Vec3) -> Option<Hit> {
        if self.nodes.is_empty() && self.pending.is_empty() {
            return None;
        }
        let inv = Vec3::ONE / dir;
        let mut best: Option<Hit> = None;
        let mut t_max = f32::INFINITY;
        let mut stack = NodeStack::new(0);
        if self.nodes.is_empty() {
            stack.pop();
        }
        // Hidden faces are not there for the ray: brushes, picking and the stroke start pass through them.
        let skip_hidden = mesh.has_hidden();
        let try_triangle = |t: u32, best: &mut Option<Hit>, t_max: &mut f32| {
            if skip_hidden && mesh.hidden[t as usize] {
                return;
            }
            let [a, b, c] = mesh.triangle(t as usize);
            if let Some((d, u, v)) = intersect(origin, dir, mesh.position(a), mesh.position(b), mesh.position(c)) {
                if d < *t_max {
                    *t_max = d;
                    *best = Some(Hit { triangle: t, t: d, point: origin + dir * d, u, v });
                }
            }
        };
        while let Some(ni) = stack.pop() {
            let node = &self.nodes[ni];
            if node.bounds.ray_entry(origin, inv, t_max).is_none() {
                continue;
            }
            if Bvh::is_leaf(node) {
                for &t in &self.tris[node.first as usize..(node.first + node.count) as usize] {
                    try_triangle(t, &mut best, &mut t_max);
                }
            } else {
                stack.push(node.first as usize);
                stack.push(node.first as usize + 1);
            }
        }
        for &t in &self.pending {
            try_triangle(t, &mut best, &mut t_max);
        }
        best
    }

    /// The visible triangles whose bounding box reaches within `radius` of `center`.
    pub fn triangles_in_sphere(&self, mesh: &Mesh, center: Vec3, radius: f32, out: &mut Vec<u32>) {
        out.clear();
        let r2 = radius * radius;
        let near = |t: u32| {
            if mesh.face_hidden(t as usize) {
                return false;
            }
            let mut b = Aabb::EMPTY;
            for v in mesh.triangle(t as usize) {
                b.grow(mesh.position(v));
            }
            b.distance_sq_to(center) <= r2
        };
        let mut stack = NodeStack::new(0);
        if self.nodes.is_empty() {
            stack.pop();
        }
        while let Some(ni) = stack.pop() {
            let node = &self.nodes[ni];
            if node.bounds.distance_sq_to(center) > r2 {
                continue;
            }
            if Bvh::is_leaf(node) {
                out.extend(self.tris[node.first as usize..(node.first + node.count) as usize].iter().copied().filter(|&t| near(t)));
            } else {
                stack.push(node.first as usize);
                stack.push(node.first as usize + 1);
            }
        }
        out.extend(self.pending.iter().copied().filter(|&t| near(t)));
        crate::sort::sort_dedup(out);
    }

    /// Every triangle in a leaf whose box reaches within `radius` of `center`, and every pending one, hidden or not:
    /// a superset of the triangles near the sphere, for callers that test each one themselves (dynamic topology).
    pub fn triangles_in_reach(&self, center: Vec3, radius: f32, out: &mut Vec<u32>) {
        out.clear();
        let r2 = radius * radius;
        let mut stack = NodeStack::new(0);
        if self.nodes.is_empty() {
            stack.pop();
        }
        while let Some(ni) = stack.pop() {
            let node = &self.nodes[ni];
            if node.bounds.distance_sq_to(center) > r2 {
                continue;
            }
            if Bvh::is_leaf(node) {
                out.extend_from_slice(&self.tris[node.first as usize..(node.first + node.count) as usize]);
            } else {
                stack.push(node.first as usize);
                stack.push(node.first as usize + 1);
            }
        }
        out.extend_from_slice(&self.pending);
    }

    pub fn vertices_in_sphere(&self, mesh: &Mesh, center: Vec3, radius: f32, out: &mut Vec<u32>) {
        out.clear();
        let r2 = radius * radius;
        let corners_near = |t: u32, out: &mut Vec<u32>| {
            for v in mesh.triangle(t as usize) {
                if mesh.position(v).distance_squared(center) <= r2 {
                    out.push(v);
                }
            }
        };
        let mut stack = NodeStack::new(0);
        if self.nodes.is_empty() {
            stack.pop();
        }
        while let Some(ni) = stack.pop() {
            let node = &self.nodes[ni];
            if node.bounds.distance_sq_to(center) > r2 {
                continue;
            }
            if Bvh::is_leaf(node) {
                for &t in &self.tris[node.first as usize..(node.first + node.count) as usize] {
                    corners_near(t, out);
                }
            } else {
                stack.push(node.first as usize);
                stack.push(node.first as usize + 1);
            }
        }
        for &t in &self.pending {
            corners_near(t, out);
        }
        crate::sort::sort_dedup(out);
    }
}

/// Each triangle's box and the centre of that box, in triangle order.
fn triangle_boxes(mesh: &Mesh) -> (Vec<Aabb>, Vec<Vec3>) {
    let one = |t: usize| {
        let mut b = Aabb::EMPTY;
        for v in mesh.triangle(t) {
            b.grow(mesh.position(v));
        }
        (b, b.center())
    };
    #[cfg(feature = "parallel")]
    {
        use rayon::prelude::*;
        (0..mesh.triangle_count()).into_par_iter().map(one).unzip()
    }
    #[cfg(not(feature = "parallel"))]
    {
        (0..mesh.triangle_count()).map(one).unzip()
    }
}

/// The bounds of `range`, and where it splits (after partitioning it), or None when it stays a leaf.
fn split_range(range: &mut [u32], boxes: &[Aabb], centers: &[Vec3]) -> (Aabb, Option<usize>) {
    let count = range.len();
    let mut bounds = Aabb::EMPTY;
    let mut cb = Aabb::EMPTY;
    for &t in range.iter() {
        bounds = bounds.merge(&boxes[t as usize]);
        cb.grow(centers[t as usize]);
    }
    if count <= LEAF_SIZE {
        return (bounds, None);
    }
    let ext = cb.extent();
    let axis = if ext.x >= ext.y && ext.x >= ext.z { 0 } else if ext.y >= ext.z { 1 } else { 2 };
    if ext[axis] <= f32::EPSILON {
        return (bounds, None);
    }
    let split = sah_split(range, boxes, centers, cb.min[axis], ext[axis], axis);
    let mid = partition(range, |t| centers[t as usize][axis] < split);
    let mid = if mid == 0 || mid == count { count / 2 } else { mid };
    if mid == count / 2 && !(0..count).any(|i| centers[range[i] as usize][axis] < split) {
        range.select_nth_unstable_by(mid, |a, b| centers[*a as usize][axis].total_cmp(&centers[*b as usize][axis]));
    }
    (bounds, Some(mid))
}

/// The nodes over `range` (which starts at `offset` in the triangle order), root first, with an interior node's
/// `first` the index of its left child here and a leaf's `first` its offset in the whole triangle order.
fn build_serial(range: &mut [u32], offset: usize, boxes: &[Aabb], centers: &[Vec3]) -> Vec<Node> {
    let mut nodes = Vec::with_capacity(2 * range.len() / LEAF_SIZE + 1);
    nodes.push(Node { bounds: Aabb::EMPTY, first: 0, count: range.len() as u32 });
    let mut stack = vec![0usize];
    while let Some(ni) = stack.pop() {
        let (first, count) = (nodes[ni].first as usize, nodes[ni].count as usize);
        let (bounds, mid) = split_range(&mut range[first..first + count], boxes, centers);
        nodes[ni].bounds = bounds;
        let Some(mid) = mid else { continue };
        let left = nodes.len();
        nodes.push(Node { bounds: Aabb::EMPTY, first: first as u32, count: mid as u32 });
        nodes.push(Node { bounds: Aabb::EMPTY, first: (first + mid) as u32, count: (count - mid) as u32 });
        nodes[ni].first = left as u32;
        nodes[ni].count = 0;
        stack.push(left);
        stack.push(left + 1);
    }
    for node in nodes.iter_mut().filter(|n| n.count > 0) {
        node.first += offset as u32;
    }
    nodes
}

/// As [`build_serial`], with the two sides of each split above PARALLEL_MIN triangles built at once. The splits are
/// the serial build's, so queries give the same answers; only the order of the nodes differs.
#[cfg(feature = "parallel")]
fn build_parallel(range: &mut [u32], offset: usize, boxes: &[Aabb], centers: &[Vec3]) -> Vec<Node> {
    if range.len() < PARALLEL_MIN {
        return build_serial(range, offset, boxes, centers);
    }
    let (bounds, mid) = split_range(range, boxes, centers);
    let Some(mid) = mid else { return vec![Node { bounds, first: offset as u32, count: range.len() as u32 }] };
    let (l, r) = range.split_at_mut(mid);
    let (left, right) = rayon::join(|| build_parallel(l, offset, boxes, centers), || build_parallel(r, offset + mid, boxes, centers));
    let (lbase, rbase) = (3, 3 + left.len() - 1);
    let place = |node: &Node, slot: usize, base: usize| match node.count {
        0 => Node { first: (if node.first == 0 { slot } else { base + node.first as usize - 1 }) as u32, ..*node },
        _ => *node,
    };
    let mut nodes = Vec::with_capacity(1 + left.len() + right.len());
    nodes.push(Node { bounds, first: 1, count: 0 });
    nodes.push(place(&left[0], 1, lbase));
    nodes.push(place(&right[0], 2, rbase));
    nodes.extend(left[1..].iter().map(|n| place(n, 1, lbase)));
    nodes.extend(right[1..].iter().map(|n| place(n, 2, rbase)));
    nodes
}

fn sah_split(range: &[u32], boxes: &[Aabb], centers: &[Vec3], lo: f32, extent: f32, axis: usize) -> f32 {
    let mut bins = [(Aabb::EMPTY, 0u32); BINS];
    let scale = BINS as f32 / extent;
    for &t in range {
        let b = (((centers[t as usize][axis] - lo) * scale) as usize).min(BINS - 1);
        bins[b].0 = bins[b].0.merge(&boxes[t as usize]);
        bins[b].1 += 1;
    }
    let mut best = (f32::INFINITY, lo + extent * 0.5);
    for split in 1..BINS {
        let (mut lb, mut lc, mut rb, mut rc) = (Aabb::EMPTY, 0u32, Aabb::EMPTY, 0u32);
        for (b, c) in &bins[..split] {
            lb = lb.merge(b);
            lc += c;
        }
        for (b, c) in &bins[split..] {
            rb = rb.merge(b);
            rc += c;
        }
        if lc == 0 || rc == 0 {
            continue;
        }
        let cost = lb.surface_area() * lc as f32 + rb.surface_area() * rc as f32;
        if cost < best.0 {
            best = (cost, lo + extent * split as f32 / BINS as f32);
        }
    }
    best.1
}

fn partition(range: &mut [u32], pred: impl Fn(u32) -> bool) -> usize {
    let mut i = 0;
    for j in 0..range.len() {
        if pred(range[j]) {
            range.swap(i, j);
            i += 1;
        }
    }
    i
}

fn intersect(o: Vec3, d: Vec3, a: Vec3, b: Vec3, c: Vec3) -> Option<(f32, f32, f32)> {
    let e1 = b - a;
    let e2 = c - a;
    let p = d.cross(e2);
    let det = e1.dot(p);
    if det.abs() < 1e-12 {
        return None;
    }
    let inv = 1.0 / det;
    let s = o - a;
    let u = s.dot(p) * inv;
    if !(0.0..=1.0).contains(&u) {
        return None;
    }
    let q = s.cross(e1);
    let v = d.dot(q) * inv;
    if v < 0.0 || u + v > 1.0 {
        return None;
    }
    let t = e2.dot(q) * inv;
    (t > 1e-6).then_some((t, u, v))
}
