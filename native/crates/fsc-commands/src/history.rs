use fsc_core::{Layers, Mesh, Multires, Object, ObjectId, Paint, PaintLayers, Scene, Stencil};
use fsc_sculpt::VertexEdit;

/// Steps kept until the person sets another limit.
pub const DEFAULT_STEPS: usize = 200;
/// The most steps a limit may keep.
pub const MAX_STEPS: usize = 10_000;

/// Where the view was when a step was made, as the window sent it: the orbit target, the eye's distance, its
/// direction as yaw and pitch in degrees (get_view's convention) and whether the view was orthographic.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct StepCamera {
    pub target: [f32; 3],
    pub distance: f32,
    pub yaw: f32,
    pub pitch: f32,
    pub ortho: bool,
}

/// Swaps in a mesh and returns the old mesh and mask with the texture the swap ended (None while the object keeps UVs).
pub(crate) fn replace_mesh(object: &mut Object, mesh: Mesh, mask: Vec<f32>) -> (Mesh, Vec<f32>, Option<fsc_core::Texture>) {
    let texture = object.texture.take();
    let (old_mesh, old_mask) = object.replace_mesh(mesh, mask);
    (old_mesh, old_mask, settle_texture(object, texture))
}

/// Gives a texture taken off before a mesh change back to an object that still has UVs; returns it when the change ended it.
pub(crate) fn settle_texture(object: &mut Object, texture: Option<fsc_core::Texture>) -> Option<fsc_core::Texture> {
    if object.has_uvs() {
        object.texture = texture;
        return None;
    }
    texture
}

#[derive(Debug)]
struct Step {
    edit: Edit,
    camera: Option<StepCamera>,
}

#[derive(Debug)]
pub enum Edit {
    Vertices { label: String, object: ObjectId, edit: VertexEdit },
    Topology { label: String, object: ObjectId, mesh: Mesh, mask: Vec<f32> },
    Add { id: ObjectId, index: usize, parked: Option<Object> },
    Delete { id: ObjectId, index: usize, parked: Option<Object> },
    Clear { parked: Vec<Object>, active: Option<ObjectId>, groups: Vec<fsc_core::Group> },
    /// Parents and groups swapped whole (set_parent, add_group, delete_group).
    Hierarchy { label: String, state: fsc_core::Hierarchy },
    /// Several steps as one: a parent's transform with its children's. Undone in reverse.
    Many { label: String, edits: Vec<Edit> },
    Divide { object: ObjectId, count: usize, parked: Vec<(Mesh, Stencil)> },
    Level { object: ObjectId, from: usize, to: usize },
    Levels { label: String, object: ObjectId, multires: Option<Multires> },
    Scene { label: String, objects: Vec<Object>, active: Option<ObjectId> },
    /// The active object before a step that adds objects: first in an Edit::Many, so undo brings the choice back last.
    Active { active: Option<ObjectId> },
    Rename { object: ObjectId, name: String },
    LayerState { label: String, object: ObjectId, layers: Layers, positions: Vec<[f32; 3]>, paint: Vec<Paint>, mask: Vec<f32> },
    LayerStroke { label: String, object: ObjectId, layer: usize, edit: VertexEdit },
    /// A paint layer step (add, delete, settings, merge, flatten): the whole stack and the composite swap back.
    PaintLayers { label: String, object: ObjectId, layers: PaintLayers, paint: Vec<Paint> },
    /// The texels one texture stroke or fill changed.
    Texels { label: String, object: ObjectId, edit: fsc_core::TextureEdit },
    /// The texture made or removed: the other state swaps back.
    TextureState { label: String, object: ObjectId, texture: Option<fsc_core::Texture> },
    /// A material change (subsurface, transmission): the previous material swaps back.
    Material { object: ObjectId, material: fsc_core::Material },
    /// Several channels (groups, mask, paint, sculpt layers, UVs) swapped as one step: selection set restores, pastes, clears.
    Channels { label: String, object: ObjectId, state: fsc_core::ChannelState },
    /// A step that also changed instance links (a transform keeping linked copies linked): the inner step applies,
    /// then the other links swap back, each restored link taking the object's revision so the move does not unlink it.
    Linked { inner: Box<Edit>, links: Vec<(ObjectId, Option<fsc_core::Instance>)> },
    /// A rig step (create, delete, weights, skinning mode, pose): the whole rig swaps back, and with it the shown
    /// positions when the step moved them (empty when it did not).
    Rig { label: String, object: ObjectId, rig: Option<Box<fsc_core::Rig>>, positions: Vec<[f32; 3]> },
    /// A Character step (shape, detach): the character state and the rig swap back whole, and with them the shown
    /// positions when the step moved them (empty when it did not).
    Character { label: String, object: ObjectId, character: Option<Box<fsc_core::Character>>, rig: Option<Box<fsc_core::Rig>>, positions: Vec<[f32; 3]> },
}

impl Edit {
    /// Adds the objects a character's follow-up steps changed (the kinds those steps are made of).
    pub(crate) fn objects(&self, out: &mut Vec<ObjectId>) {
        match self {
            Edit::Vertices { object, .. } | Edit::Topology { object, .. } | Edit::Rig { object, .. } | Edit::Character { object, .. } => out.push(*object),
            Edit::Many { edits, .. } => edits.iter().for_each(|e| e.objects(out)),
            _ => {}
        }
    }

    pub fn label(&self) -> String {
        match self {
            Edit::Vertices { label, .. }
            | Edit::Topology { label, .. }
            | Edit::Levels { label, .. }
            | Edit::Scene { label, .. }
            | Edit::LayerState { label, .. }
            | Edit::LayerStroke { label, .. }
            | Edit::PaintLayers { label, .. }
            | Edit::Texels { label, .. }
            | Edit::TextureState { label, .. }
            | Edit::Hierarchy { label, .. }
            | Edit::Many { label, .. }
            | Edit::Rig { label, .. }
            | Edit::Character { label, .. }
            | Edit::Channels { label, .. } => label.clone(),
            Edit::Linked { inner, .. } => inner.label(),
            Edit::Active { .. } => "Select".into(),
            Edit::Rename { .. } => "Rename".into(),
            Edit::Material { .. } => "Material".into(),
            Edit::Divide { .. } => "Divide".into(),
            Edit::Level { to, .. } => format!("Level {to}"),
            Edit::Add { .. } => "Add Object".into(),
            Edit::Delete { .. } => "Delete Object".into(),
            Edit::Clear { .. } => "New Scene".into(),
        }
    }

    /// With the texture a topology or UV step ended, the step parks it, so undoing the step brings it back.
    pub(crate) fn with_texture(self, object: ObjectId, texture: Option<fsc_core::Texture>) -> Edit {
        match texture {
            None => self,
            Some(t) => Edit::Many { label: self.label(), edits: vec![Edit::TextureState { label: String::new(), object, texture: Some(t) }, self] },
        }
    }

    /// The memory this step keeps (its arrays, see weigh.rs). Undo and redo swap what a step holds, so the figure is
    /// taken when asked rather than stored.
    pub fn bytes(&self) -> usize {
        use crate::weigh;
        match self {
            Edit::Vertices { edit, .. } | Edit::LayerStroke { edit, .. } => weigh::vertex_edit(edit),
            Edit::Topology { mesh, mask, .. } => weigh::mesh(mesh) + std::mem::size_of_val(mask.as_slice()),
            Edit::Add { parked, .. } | Edit::Delete { parked, .. } => parked.as_ref().map_or(0, weigh::object),
            Edit::Clear { parked, .. } | Edit::Scene { objects: parked, .. } => parked.iter().map(weigh::object).sum(),
            Edit::Divide { parked, .. } => parked.iter().map(|(m, s)| weigh::mesh(m) + weigh::stencil(s)).sum(),
            Edit::Level { .. } | Edit::Active { .. } => 0,
            Edit::Levels { multires, .. } => weigh::multires(multires),
            Edit::Rename { name, .. } => name.len(),
            Edit::LayerState { layers, positions, paint, mask, .. } => {
                weigh::layers(layers) + std::mem::size_of_val(positions.as_slice()) + std::mem::size_of_val(paint.as_slice()) + std::mem::size_of_val(mask.as_slice())
            }
            Edit::PaintLayers { layers, paint, .. } => weigh::paint_layers(layers) + std::mem::size_of_val(paint.as_slice()),
            Edit::Texels { edit, .. } => weigh::texture_edit(edit),
            Edit::TextureState { texture, .. } => weigh::texture(texture),
            Edit::Material { .. } => std::mem::size_of::<fsc_core::Material>(),
            Edit::Channels { state, .. } => weigh::channels(state),
            Edit::Hierarchy { state, .. } => state.parents.len() * std::mem::size_of::<(ObjectId, Option<ObjectId>)>() + state.groups.iter().map(|g| std::mem::size_of::<fsc_core::Group>() + g.name.len()).sum::<usize>(),
            Edit::Many { edits, .. } => edits.iter().map(Edit::bytes).sum(),
            Edit::Linked { inner, links } => inner.bytes() + links.len() * std::mem::size_of::<(ObjectId, Option<fsc_core::Instance>)>(),
            Edit::Rig { rig, positions, .. } => weigh::rig(rig.as_deref()) + std::mem::size_of_val(positions.as_slice()),
            Edit::Character { character, rig, positions, .. } => weigh::character(character.as_deref()) + weigh::rig(rig.as_deref()) + std::mem::size_of_val(positions.as_slice()),
        }
    }

    pub(crate) fn apply(&mut self, scene: &mut Scene, forward: bool) -> Result<(), String> {
        match self {
            Edit::Vertices { object, edit, .. } => {
                let o = scene.get_mut(*object).ok_or("the edited object no longer exists")?;
                edit.apply(o, forward);
                scene.active = Some(*object);
            }
            Edit::Texels { object, edit, .. } => {
                let o = scene.get_mut(*object).ok_or("the edited object no longer exists")?;
                let texture = o.texture.as_mut().ok_or("the object's texture is gone")?;
                edit.apply(texture, forward);
                o.revision += 1;
                scene.active = Some(*object);
            }
            Edit::TextureState { object, texture, .. } => {
                let o = scene.get_mut(*object).ok_or("the edited object no longer exists")?;
                std::mem::swap(&mut o.texture, texture);
                if let Some(t) = &mut o.texture {
                    t.revision += 1;
                }
                o.revision += 1;
                scene.active = Some(*object);
            }
            Edit::PaintLayers { object, layers, paint, .. } => {
                let o = scene.get_mut(*object).ok_or("the edited object no longer exists")?;
                if !paint.is_empty() && paint.len() != o.mesh.vertex_count() {
                    return Err("the object's vertex count changed since this paint layer step".into());
                }
                std::mem::swap(&mut o.paint_layers, layers);
                std::mem::swap(&mut o.mesh.paint, paint);
                o.revision += 1;
                scene.active = Some(*object);
            }
            Edit::Topology { object, mesh, mask, .. } => {
                let o = scene.get_mut(*object).ok_or("the edited object no longer exists")?;
                let (old_mesh, old_mask) = o.replace_mesh(std::mem::take(mesh), std::mem::take(mask));
                *mesh = old_mesh;
                *mask = old_mask;
                scene.active = Some(*object);
            }
            Edit::Add { id, index, parked } | Edit::Delete { id, index, parked } => {
                if let Some(o) = parked.take() {
                    scene.insert(*index, o);
                } else {
                    *index = scene.index_of(*id).ok_or("the object is already gone")?;
                    *parked = scene.remove(*id);
                }
            }
            Edit::Divide { object, count, parked } => {
                let o = scene.get_mut(*object).ok_or("the edited object no longer exists")?;
                if forward {
                    for (mesh, stencil) in parked.drain(..).rev() {
                        o.divide(mesh, stencil)?;
                    }
                } else {
                    for _ in 0..*count {
                        parked.push(o.undivide()?);
                    }
                }
                scene.active = Some(*object);
            }
            Edit::Level { object, from, to } => {
                let o = scene.get_mut(*object).ok_or("the edited object no longer exists")?;
                o.set_level(if forward { *to } else { *from })?;
                scene.active = Some(*object);
            }
            Edit::Levels { object, multires, .. } => {
                let o = scene.get_mut(*object).ok_or("the edited object no longer exists")?;
                std::mem::swap(&mut o.multires, multires);
                o.revision += 1;
                scene.active = Some(*object);
            }
            Edit::Scene { objects, active, .. } => {
                std::mem::swap(&mut scene.objects, objects);
                std::mem::swap(&mut scene.active, active);
                if let Some(top) = scene.objects.iter().map(|o| o.id).max() {
                    scene.reserve(top);
                }
            }
            Edit::Active { active } => std::mem::swap(&mut scene.active, active),
            Edit::Rename { object, name } => {
                let o = scene.get_mut(*object).ok_or("the edited object no longer exists")?;
                std::mem::swap(&mut o.name, name);
                o.revision += 1;
            }
            Edit::Channels { object, state, .. } => {
                let o = scene.get_mut(*object).ok_or("the edited object no longer exists")?;
                o.swap_channels(state)?;
                scene.active = Some(*object);
            }
            Edit::Material { object, material } => {
                let o = scene.get_mut(*object).ok_or("the edited object no longer exists")?;
                std::mem::swap(&mut o.material, material);
            }
            Edit::LayerState { object, layers, positions, paint, mask, .. } => {
                let o = scene.get_mut(*object).ok_or("the edited object no longer exists")?;
                if positions.len() != o.mesh.vertex_count() || mask.len() != o.mask.len() {
                    return Err("the object's vertex count changed since this layer step".into());
                }
                std::mem::swap(&mut o.layers, layers);
                std::mem::swap(&mut o.mesh.positions, positions);
                std::mem::swap(&mut o.mesh.paint, paint);
                std::mem::swap(&mut o.mask, mask);
                o.mesh.recompute_normals();
                o.bvh.refit(&o.mesh);
                o.revision += 1;
                scene.active = Some(*object);
            }
            Edit::LayerStroke { object, layer, edit, .. } => {
                let o = scene.get_mut(*object).ok_or("the edited object no longer exists")?;
                edit.apply(o, forward);
                edit.record_into_layer(o, *layer, if forward { 1.0 } else { -1.0 });
                scene.active = Some(*object);
            }
            Edit::Clear { parked, active, groups } => {
                if forward {
                    *active = scene.active;
                    *parked = std::mem::take(&mut scene.objects);
                    *groups = std::mem::take(&mut scene.groups);
                    scene.active = None;
                } else {
                    scene.objects = std::mem::take(parked);
                    scene.groups = std::mem::take(groups);
                    scene.active = *active;
                }
            }
            Edit::Hierarchy { state, .. } => {
                *state = scene.swap_hierarchy(std::mem::take(state));
            }
            Edit::Linked { inner, links } => {
                inner.apply(scene, forward)?;
                for (id, link) in links.iter_mut() {
                    if let Some(o) = scene.get_mut(*id) {
                        std::mem::swap(&mut o.instance, link);
                        let revision = o.revision;
                        if let Some(i) = &mut o.instance {
                            i.own_revision = revision;
                        }
                    }
                }
            }
            Edit::Rig { object, rig, positions, .. } => {
                let o = scene.get_mut(*object).ok_or("the edited object no longer exists")?;
                if !positions.is_empty() && positions.len() != o.mesh.vertex_count() {
                    return Err("the object's vertex count changed since this rig step".into());
                }
                std::mem::swap(&mut o.rig, rig);
                if !positions.is_empty() {
                    std::mem::swap(&mut o.mesh.positions, positions);
                    o.mesh.recompute_normals();
                    o.bvh.refit(&o.mesh);
                }
                o.revision += 1;
                scene.active = Some(*object);
            }
            Edit::Character { object, character, rig, positions, .. } => {
                let o = scene.get_mut(*object).ok_or("the edited object no longer exists")?;
                if !positions.is_empty() && positions.len() != o.mesh.vertex_count() {
                    return Err("the object's vertex count changed since this character step".into());
                }
                std::mem::swap(&mut o.character, character);
                std::mem::swap(&mut o.rig, rig);
                if !positions.is_empty() {
                    std::mem::swap(&mut o.mesh.positions, positions);
                    o.mesh.recompute_normals();
                    o.bvh.refit(&o.mesh);
                }
                o.revision += 1;
                scene.active = Some(*object);
            }
            Edit::Many { edits, .. } => {
                if forward {
                    for e in edits.iter_mut() {
                        e.apply(scene, true)?;
                    }
                } else {
                    for e in edits.iter_mut().rev() {
                        e.apply(scene, false)?;
                    }
                }
            }
        }
        Ok(())
    }
}

#[derive(Debug)]
pub struct History {
    undo: Vec<Step>,
    redo: Vec<Step>,
    /// The camera the next steps record, as the window last sent it (set_history_camera); None records none.
    pub camera: Option<StepCamera>,
    max_steps: usize,
    /// Memory the steps may keep together, in bytes; 0 is no limit.
    max_bytes: usize,
    /// How many steps were ever pushed, so a caller sees whether a command made one (undo and redo push none).
    pushed: u64,
}

impl Default for History {
    fn default() -> Self {
        Self { undo: Vec::new(), redo: Vec::new(), camera: None, max_steps: DEFAULT_STEPS, max_bytes: 0, pushed: 0 }
    }
}

impl History {
    pub(crate) fn pushed(&self) -> u64 {
        self.pushed
    }

    pub fn push(&mut self, edit: Edit) {
        self.pushed += 1;
        self.redo.clear();
        self.undo.push(Step { edit, camera: self.camera });
        self.trim();
    }

    /// Makes the newest `n` steps one, under a new label.
    pub(crate) fn join(&mut self, n: usize, label: &str) {
        let n = n.min(self.undo.len());
        if n == 0 {
            return;
        }
        let edits: Vec<Edit> = self.undo.split_off(self.undo.len() - n).into_iter().map(|s| s.edit).collect();
        self.undo.push(Step { edit: Edit::Many { label: label.to_string(), edits }, camera: self.camera });
        self.trim();
    }

    /// Makes the newest step one with steps done just before it and just after it (already done to the scene), undone
    /// in reverse, under the newest step's label.
    pub(crate) fn wrap_last(&mut self, before: Option<Edit>, after: Option<Edit>) {
        if before.is_none() && after.is_none() {
            return;
        }
        let Some(step) = self.undo.last_mut() else { return };
        let inner = std::mem::replace(&mut step.edit, Edit::Many { label: String::new(), edits: Vec::new() });
        let label = inner.label();
        step.edit = Edit::Many { label, edits: before.into_iter().chain([inner]).chain(after).collect() };
        self.trim();
    }

    /// Forgets every step (a project opened) but keeps the limits and the camera being recorded.
    pub fn clear(&mut self) {
        self.undo.clear();
        self.redo.clear();
    }

    /// Drops the oldest done steps until the count and the memory are within the limits, always keeping the newest
    /// done step (one step larger than the memory limit is still undoable). Returns how many were dropped.
    fn trim(&mut self) -> usize {
        let mut drop = self.undo.len().saturating_sub(self.max_steps);
        if self.max_bytes > 0 {
            let mut total: usize = self.undo.iter().chain(&self.redo).map(|s| s.edit.bytes()).sum::<usize>()
                - self.undo[..drop].iter().map(|s| s.edit.bytes()).sum::<usize>();
            while total > self.max_bytes && drop + 1 < self.undo.len() {
                total -= self.undo[drop].edit.bytes();
                drop += 1;
            }
        }
        self.undo.drain(..drop);
        drop
    }

    /// Sets how many steps and how much memory (bytes, 0 for no limit) the history keeps, dropping the oldest steps
    /// at once if it is over. Returns how many were dropped.
    pub fn set_limits(&mut self, max_steps: usize, max_bytes: usize) -> usize {
        self.max_steps = max_steps.clamp(1, MAX_STEPS);
        self.max_bytes = max_bytes;
        self.trim()
    }

    pub fn limits(&self) -> (usize, usize) {
        (self.max_steps, self.max_bytes)
    }

    pub fn undo(&mut self, scene: &mut Scene) -> Result<Option<String>, String> {
        let Some(mut step) = self.undo.pop() else { return Ok(None) };
        let label = step.edit.label();
        step.edit.apply(scene, false)?;
        self.redo.push(step);
        Ok(Some(label))
    }

    pub fn redo(&mut self, scene: &mut Scene) -> Result<Option<String>, String> {
        let Some(mut step) = self.redo.pop() else { return Ok(None) };
        let label = step.edit.label();
        step.edit.apply(scene, true)?;
        self.undo.push(step);
        Ok(Some(label))
    }

    pub fn depth(&self) -> (usize, usize) {
        (self.undo.len(), self.redo.len())
    }

    fn ordered(&self) -> impl Iterator<Item = &Step> {
        self.undo.iter().chain(self.redo.iter().rev())
    }

    /// Every step oldest first, and how many of them are done (the rest can be redone).
    pub fn steps(&self) -> (Vec<String>, usize) {
        (self.ordered().map(|s| s.edit.label()).collect(), self.undo.len())
    }

    /// The memory each step keeps, oldest first, in bytes.
    pub fn sizes(&self) -> Vec<usize> {
        self.ordered().map(|s| s.edit.bytes()).collect()
    }

    /// The camera each step was made from, oldest first (None where none was recorded).
    pub fn cameras(&self) -> Vec<Option<StepCamera>> {
        self.ordered().map(|s| s.camera).collect()
    }

    /// Undoes or redoes until exactly `done` steps are done.
    pub fn go_to(&mut self, scene: &mut Scene, done: usize) -> Result<usize, String> {
        if done > self.undo.len() + self.redo.len() {
            return Err(format!("there are only {} steps", self.undo.len() + self.redo.len()));
        }
        let mut moved = 0;
        while self.undo.len() > done {
            self.undo(scene)?;
            moved += 1;
        }
        while self.undo.len() < done {
            self.redo(scene)?;
            moved += 1;
        }
        Ok(moved)
    }
}
