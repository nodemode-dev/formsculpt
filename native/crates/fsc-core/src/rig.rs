use std::sync::Arc;

use glam::{Mat4, Quat, Vec3};

pub const MAX_INFLUENCES: usize = 8;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Skinning {
    #[default]
    Linear,
    Dual,
}

impl Skinning {
    pub fn name(self) -> &'static str {
        match self {
            Skinning::Linear => "lbs",
            Skinning::Dual => "dqs",
        }
    }

    pub fn parse(text: &str) -> Option<Skinning> {
        match text {
            "lbs" | "linear" => Some(Skinning::Linear),
            "dqs" | "dual" => Some(Skinning::Dual),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Xform {
    pub t: [f32; 3],
    pub r: [f32; 4],
    pub s: [f32; 3],
}

impl Default for Xform {
    fn default() -> Self {
        Xform { t: [0.0; 3], r: [0.0, 0.0, 0.0, 1.0], s: [1.0; 3] }
    }
}

impl Xform {
    pub fn matrix(&self) -> Mat4 {
        let q = Quat::from_array(self.r);
        let q = if q.length_squared() > 1e-12 { q.normalize() } else { Quat::IDENTITY };
        Mat4::from_scale_rotation_translation(Vec3::from(self.s), q, Vec3::from(self.t))
    }

    pub fn from_matrix(m: Mat4) -> Xform {
        let (s, r, t) = m.to_scale_rotation_translation();
        Xform { t: t.to_array(), r: r.normalize().to_array(), s: s.to_array() }
    }

    pub fn finite(&self) -> bool {
        self.t.iter().chain(&self.r).chain(&self.s).all(|x| x.is_finite())
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct RigJoint {
    pub name: String,
    pub parent: Option<u16>,
    pub rest: Xform,
    pub inverse_bind: [f32; 16],
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Skin {
    pub offsets: Vec<u32>,
    pub joints: Vec<u16>,
    pub weights: Vec<f32>,
}

impl Skin {
    pub fn empty(vertices: usize) -> Skin {
        Skin { offsets: vec![0; vertices + 1], joints: Vec::new(), weights: Vec::new() }
    }

    pub fn vertex_count(&self) -> usize {
        self.offsets.len().saturating_sub(1)
    }

    pub fn influences(&self, v: usize) -> impl Iterator<Item = (u16, f32)> + '_ {
        let (a, b) = (self.offsets.get(v).copied().unwrap_or(0) as usize, self.offsets.get(v + 1).copied().unwrap_or(0) as usize);
        self.joints[a..b].iter().copied().zip(self.weights[a..b].iter().copied())
    }

    pub fn weight(&self, v: usize, joint: u16) -> f32 {
        self.influences(v).filter(|(j, _)| *j == joint).map(|(_, w)| w).sum()
    }

    pub fn from_lists(lists: &[Vec<(u16, f32)>]) -> Skin {
        let mut skin = Skin { offsets: Vec::with_capacity(lists.len() + 1), joints: Vec::new(), weights: Vec::new() };
        skin.offsets.push(0);
        for list in lists {
            let mut l: Vec<(u16, f32)> = list.iter().copied().filter(|(_, w)| w.is_finite() && *w > 0.0).collect();
            l.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
            l.truncate(MAX_INFLUENCES);
            let total: f32 = l.iter().map(|e| e.1).sum();
            for (j, w) in l {
                skin.joints.push(j);
                skin.weights.push(if total > 0.0 { w / total } else { w });
            }
            skin.offsets.push(skin.joints.len() as u32);
        }
        skin
    }

    pub fn valid(&self, vertices: usize, joints: usize) -> bool {
        self.offsets.len() == vertices + 1
            && self.offsets.first() == Some(&0)
            && self.offsets.windows(2).all(|w| w[0] <= w[1] && w[1] - w[0] <= MAX_INFLUENCES as u32)
            && self.offsets.last().is_some_and(|&e| e as usize == self.joints.len())
            && self.joints.len() == self.weights.len()
            && self.joints.iter().all(|&j| (j as usize) < joints)
            && self.weights.iter().all(|w| w.is_finite() && *w >= 0.0)
    }

    pub fn most(&self) -> usize {
        self.offsets.windows(2).map(|w| (w[1] - w[0]) as usize).max().unwrap_or(0)
    }

    /// The weights one subdivision level up: each vertex there blends its stencil sources' weights.
    pub fn through(&self, stencil: &crate::Stencil) -> Skin {
        let lists: Vec<Vec<(u16, f32)>> = (0..stencil.len())
            .map(|i| {
                let mut l: Vec<(u16, f32)> = Vec::new();
                for (s, w) in stencil.row(i) {
                    for (j, x) in self.influences(s) {
                        match l.iter_mut().find(|e| e.0 == j) {
                            Some(e) => e.1 += w * x,
                            None => l.push((j, w * x)),
                        }
                    }
                }
                l
            })
            .collect();
        Skin::from_lists(&lists)
    }

    /// The weights of the vertices one level down keeps: `evens` names each one's vertex here, or the first `n` when empty.
    pub fn picked(&self, n: usize, evens: &[u32]) -> Skin {
        let lists: Vec<Vec<(u16, f32)>> = (0..n).map(|k| self.influences(evens.get(k).map_or(k, |&h| h as usize)).collect()).collect();
        Skin::from_lists(&lists)
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Rig {
    pub joints: Vec<RigJoint>,
    pub skin: Arc<Skin>,
    pub skinning: Skinning,
    pub pose: Vec<Xform>,
    pub rest: Arc<Vec<[f32; 3]>>,
    /// Offsets this pose adds to the rest before skinning (MHR's pose correctives, once a person turned them on);
    /// empty with none. They are not part of the shape: the next pose replaces them.
    pub corrective: Arc<Vec<[f32; 3]>>,
}

impl Rig {
    pub fn new(joints: Vec<RigJoint>, rest: Vec<[f32; 3]>) -> Rig {
        let pose = joints.iter().map(|j| j.rest).collect();
        let skin = Skin::empty(rest.len());
        Rig { joints, skin: Arc::new(skin), skinning: Skinning::Linear, pose, rest: Arc::new(rest), corrective: Arc::default() }
    }

    pub fn vertex_count(&self) -> usize {
        self.rest.len()
    }

    pub fn find(&self, name: &str) -> Option<usize> {
        self.joints.iter().position(|j| j.name == name)
    }

    pub fn posed(&self) -> bool {
        self.pose.iter().zip(&self.joints).any(|(p, j)| *p != j.rest)
    }

    pub fn weighted(&self) -> bool {
        !self.skin.joints.is_empty()
    }

    pub fn fits(&self, vertices: usize) -> bool {
        self.rest.len() == vertices && self.skin.vertex_count() == vertices
    }

    pub fn order(&self) -> Option<Vec<usize>> {
        let n = self.joints.len();
        let mut order = Vec::with_capacity(n);
        let mut seen = vec![false; n];
        while order.len() < n {
            let before = order.len();
            for j in 0..n {
                if !seen[j] && self.joints[j].parent.is_none_or(|p| seen[p as usize]) {
                    seen[j] = true;
                    order.push(j);
                }
            }
            if order.len() == before {
                return None;
            }
        }
        Some(order)
    }

    pub fn world(&self, locals: &[Xform]) -> Vec<Mat4> {
        let mut out = vec![Mat4::IDENTITY; self.joints.len()];
        for j in self.order().unwrap_or_default() {
            let local = locals.get(j).unwrap_or(&self.joints[j].rest).matrix();
            out[j] = self.joints[j].parent.map_or(local, |p| out[p as usize] * local);
        }
        out
    }

    pub fn rest_world(&self) -> Vec<Mat4> {
        let rest: Vec<Xform> = self.joints.iter().map(|j| j.rest).collect();
        self.world(&rest)
    }

    pub fn valid(&self) -> Result<(), String> {
        let n = self.joints.len();
        if n == 0 || n > u16::MAX as usize {
            return Err("a rig needs between 1 and 65535 joints".into());
        }
        if self.joints.iter().any(|j| j.parent.is_some_and(|p| p as usize >= n) || !j.rest.finite() || j.inverse_bind.iter().any(|x| !x.is_finite())) {
            return Err("a joint has a missing parent or a broken transform".into());
        }
        if self.order().is_none() {
            return Err("the joints form a loop".into());
        }
        if self.pose.len() != n || self.pose.iter().any(|p| !p.finite()) {
            return Err("the pose does not match the joints".into());
        }
        if !self.skin.valid(self.skin.vertex_count(), n) {
            return Err("the skin weights do not match the rig".into());
        }
        Ok(())
    }
}

impl crate::scene::Object {
    /// The vertex count of the lowest subdivision level, where a rig's weights live.
    pub fn base_vertex_count(&self) -> usize {
        self.multires.as_ref().map_or(self.mesh.vertex_count(), |m| m.levels[0].vertices)
    }

    /// Whether the rig's weights still belong to the lowest level and a posed rest to the shown level.
    pub fn rig_fits(&self) -> bool {
        self.rig.as_deref().is_some_and(|r| r.skin.vertex_count() == self.base_vertex_count() && (!r.posed() || r.rest.len() == self.mesh.vertex_count()))
    }

    /// The rig's weights carried up to the shown level through each level's subdivision stencil.
    pub fn shown_skin(&self, rig: &Rig) -> Option<Arc<Skin>> {
        let mut skin = rig.skin.clone();
        if let Some(m) = &self.multires {
            if skin.vertex_count() != m.levels[0].vertices {
                return None;
            }
            for level in &m.levels[1..=m.current] {
                skin = Arc::new(skin.through(&level.stencil));
            }
        }
        (skin.vertex_count() == self.mesh.vertex_count()).then_some(skin)
    }

    /// The rig as it moves the shown mesh: the weights at the shown level and, unposed, the mesh as its rest.
    pub fn shown_rig(&self) -> Option<Rig> {
        let rig = self.rig.as_deref()?;
        let skin = self.shown_skin(rig)?;
        let rest = if rig.posed() {
            if rig.rest.len() != self.mesh.vertex_count() {
                return None;
            }
            rig.rest.clone()
        } else if rig.rest.as_slice() == self.mesh.positions.as_slice() {
            rig.rest.clone()
        } else {
            Arc::new(self.mesh.positions.clone())
        };
        Some(Rig { skin, rest, ..rig.clone() })
    }

    /// Shown vertices with a value each, as the lowest level's vertices they are; those not on that level drop out.
    pub fn to_base(&self, shown: &[(u32, f32)]) -> Vec<(u32, f32)> {
        let Some(m) = &self.multires else { return shown.to_vec() };
        let mut out = shown.to_vec();
        for i in (1..=m.current).rev() {
            let evens = &m.levels[i].evens;
            let below = m.levels[i - 1].vertices as u32;
            if evens.is_empty() {
                out.retain(|e| e.0 < below);
            } else {
                let back: std::collections::HashMap<u32, u32> = evens.iter().enumerate().map(|(k, &h)| (h, k as u32)).collect();
                out = out.into_iter().filter_map(|(v, w)| back.get(&v).map(|&k| (k, w))).collect();
            }
        }
        out
    }
}
