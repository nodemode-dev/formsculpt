use crate::bvh::Bvh;
use crate::mesh::Mesh;
use crate::layers::Layers;
use crate::multires::Multires;
use crate::texture::Texture;
use crate::topology::Topology;

pub type ObjectId = u32;

#[derive(Debug, Clone)]
pub struct Object {
    pub id: ObjectId,
    pub name: String,
    pub mesh: Mesh,
    pub bvh: Bvh,
    pub topology: Topology,
    pub mask: Vec<f32>,
    pub visible: bool,
    pub revision: u64,
    pub multires: Option<Multires>,
    pub layers: Layers,
    pub maps: Option<Maps>,
    /// Paint kept per texel in UV space (tile 1001); dropped whenever the UVs go or change.
    pub texture: Option<Texture>,
    /// Baked maps per UDIM tile (tile number, maps), ascending by tile; empty unless a udim bake kept them.
    pub tile_maps: Vec<(u32, Maps)>,
    /// The folder the object is filed under in the scene list (one level, as ZBrush's SubTool folders); empty: none.
    pub folder: String,
    /// Paint layers composited into `mesh.paint` (empty: the paint is plain).
    pub paint_layers: crate::PaintLayers,
    /// A primitive still open to edit: the arguments it was made with (JSON) and the revision it had then; any other
    /// change raises the revision and so fixes the shape.
    pub primitive: Option<(String, u64)>,
    /// A linked copy: rebuilt from its source whenever the source changes, until it is changed itself.
    pub instance: Option<Instance>,
    /// How light passes into and through the surface, beyond its painted colour, roughness and metalness.
    pub material: Material,
    pub selection_sets: Vec<crate::SelectionSet>,
    /// The object or group this one hangs under in the scene hierarchy; moving a parent moves its children. An id that
    /// no longer names anything (the parent was deleted) counts as none, so undoing the delete hangs it back.
    pub parent: Option<ObjectId>,
    /// The saved skeleton, skin weights, skinning mode and pose; the mesh shows the rest positions skinned by the pose.
    pub rig: Option<Box<crate::Rig>>,
    /// The Character the object was made as: its base, slider values and evaluated body. Its vertex order is fixed,
    /// so commands that change the topology refuse it until it is detached.
    pub character: Option<Box<crate::Character>>,
}

/// An empty node of the scene hierarchy: it has no mesh, only a name and a place, and exists to hold and move the
/// objects under it together. Groups share the objects' id numbers, so a parent id names either.
#[derive(Debug, Clone, PartialEq)]
pub struct Group {
    pub id: ObjectId,
    pub name: String,
    pub parent: Option<ObjectId>,
}

/// The scene hierarchy alone (every object's parent and the groups), swapped whole by an undo step.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Hierarchy {
    pub parents: Vec<(ObjectId, Option<ObjectId>)>,
    pub groups: Vec<Group>,
}

/// An object's light transport in lit shading: subsurface scattering (skin, wax, jade) and transmission with refraction
/// (glass, water, resin). Zero subsurface and transmission is an ordinary opaque surface.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Material {
    /// 0 to 1: how much light enters the surface and comes back out tinted.
    pub subsurface: f32,
    /// The colour light picks up inside (linear RGB, 0 to 1).
    pub subsurface_color: [f32; 3],
    /// How far light travels inside, in world units; thin parts glow through when lit from behind.
    pub subsurface_radius: f32,
    /// 0 to 1: how much light passes through, refracted.
    pub transmission: f32,
    /// Index of refraction, 1 to 2.5 (water 1.33, glass 1.5, diamond 2.4).
    pub ior: f32,
    /// How the surface is put over what is behind it.
    pub blend: MaterialBlend,
    /// 0 to 1: for Dithered, the share of the surface drawn; for Additive, how much light it adds. Opaque ignores it.
    pub opacity: f32,
    /// Smooth (normals interpolated) or faceted (each face shaded on its own) shading; None follows the view's
    /// setting, as Nomad's per-material Smooth Shading Auto does.
    pub smooth: Option<bool>,
    /// The paint and texture hold linear colour (a Character's skin, eyes, mouth and hair) rather than the display
    /// colour the paint tool keeps, so a matcap shows them encoded and the paint tool writes linear colour here.
    pub linear: bool,
    /// Points per strand when the mesh is strands (each two vertices wide, as `strand_points` reads them); 0 for an
    /// ordinary surface. Strands are drawn as thin lines that face the viewer.
    pub strands: u16,
}

impl Default for Material {
    fn default() -> Material {
        Material { subsurface: 0.0, subsurface_color: [1.0, 0.35, 0.25], subsurface_radius: 0.2, transmission: 0.0, ior: 1.45, blend: MaterialBlend::Opaque, opacity: 1.0, smooth: None, linear: false, strands: 0 }
    }
}

/// A display colour component (as #rrggbb over 255 holds it) as linear light.
pub fn to_linear(x: f32) -> f32 {
    let x = x.clamp(0.0, 1.0);
    if x <= 0.04045 {
        x / 12.92
    } else {
        ((x + 0.055) / 1.055).powf(2.4)
    }
}

/// Linear light as a display colour component.
pub fn to_display(x: f32) -> f32 {
    let x = x.clamp(0.0, 1.0);
    if x <= 0.003_130_8 {
        x * 12.92
    } else {
        1.055 * x.powf(1.0 / 2.4) - 0.055
    }
}

impl Material {
    /// Points per strand, while a mesh of these counts is still whole strands (nothing remeshed it).
    pub fn strand_points(&self, vertices: usize, indices: usize) -> Option<usize> {
        let n = self.strands as usize;
        (n >= 2 && vertices > 0 && vertices.is_multiple_of(2 * n) && indices == vertices / (2 * n) * (n - 1) * 6).then_some(n)
    }

    /// A display colour as this object's paint keeps it.
    pub fn paint_color(&self, c: [f32; 3]) -> [f32; 3] {
        if self.linear {
            c.map(to_linear)
        } else {
            c
        }
    }

    /// This object's paint as a display colour.
    pub fn display_color(&self, c: [f32; 3]) -> [f32; 3] {
        if self.linear {
            c.map(to_display)
        } else {
            c
        }
    }

    /// Texels with their colours as a picture keeps them.
    pub fn display_paint<'a>(&self, paint: &'a [crate::Paint]) -> std::borrow::Cow<'a, [crate::Paint]> {
        if !self.linear {
            return std::borrow::Cow::Borrowed(paint);
        }
        std::borrow::Cow::Owned(paint.iter().map(|p| [to_display(p[0]), to_display(p[1]), to_display(p[2]), p[3], p[4], p[5], p[6]]).collect())
    }

    /// The smooth shading setting's name: auto, on or off.
    pub fn smooth_name(&self) -> &'static str {
        match self.smooth {
            None => "auto",
            Some(true) => "on",
            Some(false) => "off",
        }
    }

    /// Parses auto, on or off.
    pub fn parse_smooth(name: &str) -> Option<Option<bool>> {
        match name {
            "auto" => Some(None),
            "on" => Some(Some(true)),
            "off" => Some(Some(false)),
            _ => None,
        }
    }
}

/// A material's blending: how a surface covers what is behind it (paint layers' Blend is a separate thing, how a
/// paint layer mixes with those under it).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum MaterialBlend {
    /// Covers what is behind it.
    #[default]
    Opaque,
    /// See-through by leaving out a fine pattern of pixels (a share of 1 - opacity): needs no sorting, keeps depth and
    /// shadows, and grows smooth with samples in a path render.
    Dithered,
    /// Adds its light to what is behind it and hides nothing: glows, holograms, light beams. Casts no shadow.
    Additive,
}

impl MaterialBlend {
    pub const NAMES: [&'static str; 3] = ["opaque", "dithered", "additive"];

    pub fn name(self) -> &'static str {
        match self {
            MaterialBlend::Opaque => "opaque",
            MaterialBlend::Dithered => "dithered",
            MaterialBlend::Additive => "additive",
        }
    }

    pub fn parse(name: &str) -> Option<MaterialBlend> {
        Some(match name {
            "opaque" => MaterialBlend::Opaque,
            "dithered" => MaterialBlend::Dithered,
            "additive" => MaterialBlend::Additive,
            _ => return None,
        })
    }
}

#[derive(Debug, Clone)]
pub struct Instance {
    pub source: ObjectId,
    /// The copy's transform from the source, column-major.
    pub matrix: [f32; 16],
    /// The source's revision when this copy was last rebuilt, and this copy's revision then.
    pub source_revision: u64,
    pub own_revision: u64,
}

#[derive(Debug, Clone, Default)]
pub struct Maps {
    pub size: usize,
    pub color_png: Vec<u8>,
    pub mr_png: Vec<u8>,
    pub normal_png: Vec<u8>,
    pub displacement_exr: Vec<u8>,
    /// The glow map (paint colour times emissive), empty when nothing glows.
    pub emissive_png: Vec<u8>,
    pub source: String,
    /// True when the colour map holds opacity below 1, so a glTF material needs alpha blending (set for maps made from a texture).
    pub translucent: bool,
}

impl Object {
    pub fn new(id: ObjectId, name: String, mesh: Mesh) -> Object {
        let bvh = Bvh::build(&mesh);
        let topology = Topology::build(&mesh);
        let mask = vec![0.0; mesh.vertex_count()];
        Object { id, name, mesh, bvh, topology, mask, visible: true, revision: 1, multires: None, layers: Layers::default(), maps: None, texture: None, tile_maps: Vec::new(), folder: String::new(), paint_layers: crate::PaintLayers::default(), primitive: None, instance: None, material: Material::default(), selection_sets: Vec::new(), parent: None, rig: None, character: None }
    }

    /// Drops the baked maps, the single set and every UDIM tile's, and the texture, which every change of UVs ends.
    pub fn clear_maps(&mut self) {
        self.maps = None;
        self.tile_maps.clear();
        self.texture = None;
    }

    /// True when the mesh has a UV for every corner.
    pub fn has_uvs(&self) -> bool {
        !self.mesh.indices.is_empty() && self.mesh.uvs.len() == self.mesh.indices.len()
    }

    /// The texture, while the mesh still has the UVs it was made for (a count check; UV edits drop it).
    pub fn live_texture(&self) -> Option<&Texture> {
        self.texture.as_ref().filter(|_| self.has_uvs())
    }

    pub fn rebuild(&mut self) {
        if !self.has_uvs() {
            self.texture = None;
        }
        self.bvh = Bvh::build(&self.mesh);
        self.topology = Topology::build(&self.mesh);
        self.mask.resize(self.mesh.vertex_count(), 0.0);
        self.revision += 1;
    }

    pub fn retopologize(&mut self) {
        if !self.has_uvs() {
            self.texture = None;
        }
        self.mesh.normals.resize(self.mesh.vertex_count(), [0.0, 1.0, 0.0]);
        if self.mesh.has_paint() {
            self.mesh.ensure_paint();
        }
        self.mask.resize(self.mesh.vertex_count(), 0.0);
        self.topology = Topology::build(&self.mesh);
        let all: Vec<u32> = (0..self.mesh.vertex_count() as u32).collect();
        self.topology.update_normals(&mut self.mesh, &all);
        self.bvh = Bvh::build(&self.mesh);
    }

    /// As `retopologize`, after a change that only rewrote triangles in place (`rewritten`, each with its corners
    /// before) and appended triangles and vertices, with nothing removed or renumbered (edge splits, collapses that
    /// leave dead faces): the adjacency is patched for the vertices those triangles touch (`Topology::patch`) and the
    /// tree refit and extended (`Bvh::append`) instead of both being built again, each until its patches pass a
    /// sixteenth of the mesh; normals are left to the caller, which updates the region it changed.
    pub fn retopologize_appended(&mut self, triangles_before: usize, rewritten: &[(u32, [u32; 3])]) {
        if !self.has_uvs() {
            self.texture = None;
        }
        self.mesh.normals.resize(self.mesh.vertex_count(), [0.0, 1.0, 0.0]);
        if self.mesh.has_paint() {
            self.mesh.ensure_paint();
        }
        self.mask.resize(self.mesh.vertex_count(), 0.0);
        self.topology.patch(&self.mesh, rewritten, triangles_before);
        if self.topology.patched_len() > (self.mesh.vertex_count() / 16).max(4096) {
            self.topology = self.topology.flattened(self.mesh.vertex_count());
        }
        let old: Vec<u32> = rewritten.iter().map(|r| r.0).filter(|&t| (t as usize) < triangles_before).collect();
        self.bvh.append(&self.mesh, triangles_before, old);
    }

    /// As `retopologize`, after the triangles and then the vertices were renumbered with nothing else changed (the
    /// end of a dynamic topology stroke: dead faces dropped, unused vertices compacted): the adjacency and the tree
    /// follow the maps (`Topology::compacted`, `Bvh::compact`) instead of being built again, and the normals, which
    /// only moved with their vertices, stay.
    pub fn retopologize_compacted(&mut self, tri_map: &[u32], vert_map: &[u32]) {
        if !self.has_uvs() {
            self.texture = None;
        }
        self.mesh.normals.resize(self.mesh.vertex_count(), [0.0, 1.0, 0.0]);
        if self.mesh.has_paint() {
            self.mesh.ensure_paint();
        }
        self.mask.resize(self.mesh.vertex_count(), 0.0);
        self.topology = self.topology.compacted(&self.mesh, tri_map, vert_map);
        self.bvh.compact(&self.mesh, tri_map);
    }

    pub fn replace_mesh(&mut self, mesh: Mesh, mask: Vec<f32>) -> (Mesh, Vec<f32>) {
        let old_mesh = std::mem::replace(&mut self.mesh, mesh);
        let old_mask = std::mem::replace(&mut self.mask, mask);
        self.rebuild();
        (old_mesh, old_mask)
    }

    pub fn refit_vertices(&mut self, verts: &[u32]) {
        let topology = &self.topology;
        let tris = verts.iter().flat_map(|&v| topology.faces_of(v).iter().copied());
        self.bvh.refit_triangles(&self.mesh, tris);
    }

    pub fn mask_bytes(&self) -> Vec<u8> {
        self.mask.iter().flat_map(|m| m.to_le_bytes()).collect()
    }
}

/// A camera view kept by name with the scene and saved in projects: the orbit target, the eye's distance from it, its
/// direction as yaw and pitch in degrees (get_view's convention) and whether the view is orthographic.
#[derive(Debug, Clone, PartialEq)]
pub struct SavedView {
    pub name: String,
    pub target: [f32; 3],
    pub distance: f32,
    pub yaw: f32,
    pub pitch: f32,
    pub ortho: bool,
}

#[derive(Debug, Clone, Default)]
pub struct Scene {
    pub objects: Vec<Object>,
    pub active: Option<ObjectId>,
    next_id: ObjectId,
    /// Named camera views, in the order they were saved (saved in projects, not in the undo history).
    pub views: Vec<SavedView>,
    /// Empty hierarchy nodes, in the order they were made.
    pub groups: Vec<Group>,
    /// Real-world scale: millimetres in one scene unit, once set (set_real_size). Print check measures by it and STL
    /// and 3MF exports are written in millimetres by it; unset, they read as before.
    pub mm_per_unit: Option<f32>,
}

impl Scene {
    pub fn add(&mut self, name: impl Into<String>, mesh: Mesh) -> ObjectId {
        self.next_id += 1;
        let id = self.next_id;
        self.objects.push(Object::new(id, name.into(), mesh));
        self.active = Some(id);
        id
    }

    pub fn insert(&mut self, at: usize, object: Object) {
        self.next_id = self.next_id.max(object.id);
        let id = object.id;
        self.objects.insert(at.min(self.objects.len()), object);
        self.active = Some(id);
    }

    pub fn high_water(&self) -> ObjectId {
        self.next_id
    }

    pub fn reserve(&mut self, id: ObjectId) {
        self.next_id = self.next_id.max(id);
    }

    pub fn index_of(&self, id: ObjectId) -> Option<usize> {
        self.objects.iter().position(|o| o.id == id)
    }

    pub fn get(&self, id: ObjectId) -> Option<&Object> {
        self.objects.iter().find(|o| o.id == id)
    }

    pub fn get_mut(&mut self, id: ObjectId) -> Option<&mut Object> {
        self.objects.iter_mut().find(|o| o.id == id)
    }

    pub fn remove(&mut self, id: ObjectId) -> Option<Object> {
        let at = self.objects.iter().position(|o| o.id == id)?;
        let removed = self.objects.remove(at);
        if self.active == Some(id) {
            self.active = self.objects.last().map(|o| o.id);
        }
        Some(removed)
    }

    pub fn clear(&mut self) {
        self.objects.clear();
        self.groups.clear();
        self.active = None;
    }

    /// Makes an empty group, under `parent` when given, and returns its id (from the objects' numbering).
    pub fn add_group(&mut self, name: impl Into<String>, parent: Option<ObjectId>) -> ObjectId {
        self.next_id += 1;
        let id = self.next_id;
        self.groups.push(Group { id, name: name.into(), parent });
        id
    }

    pub fn group(&self, id: ObjectId) -> Option<&Group> {
        self.groups.iter().find(|g| g.id == id)
    }

    /// Whether `id` names an object or a group.
    pub fn exists(&self, id: ObjectId) -> bool {
        self.get(id).is_some() || self.group(id).is_some()
    }

    /// The node `id` hangs under, if that node still exists.
    pub fn parent_of(&self, id: ObjectId) -> Option<ObjectId> {
        let p = self.get(id).map(|o| o.parent).or_else(|| self.group(id).map(|g| g.parent)).flatten()?;
        self.exists(p).then_some(p)
    }

    /// Whether `ancestor` is `id` or above it in the hierarchy.
    pub fn is_ancestor(&self, ancestor: ObjectId, id: ObjectId) -> bool {
        let mut at = Some(id);
        // The walk is bounded by the node count, so a cycle (which set_parent refuses) cannot hang it.
        for _ in 0..=self.objects.len() + self.groups.len() {
            match at {
                Some(a) if a == ancestor => return true,
                Some(a) => at = self.parent_of(a),
                None => return false,
            }
        }
        false
    }

    /// The objects below `id` (not `id` itself), in scene order.
    pub fn descendants(&self, id: ObjectId) -> Vec<ObjectId> {
        self.objects.iter().filter(|o| o.id != id && self.is_ancestor(id, o.id)).map(|o| o.id).collect()
    }

    /// Hangs `id` under `parent` (None: at the top). Refuses a parent that is the node itself or below it.
    pub fn set_parent(&mut self, id: ObjectId, parent: Option<ObjectId>) -> Result<(), String> {
        if let Some(p) = parent {
            if !self.exists(p) {
                return Err(format!("no object or group {p}"));
            }
            if self.is_ancestor(id, p) {
                return Err(format!("{p} is {id} or below it, so it cannot be its parent"));
            }
        }
        if let Some(o) = self.get_mut(id) {
            o.parent = parent;
            o.revision += 1;
        } else if let Some(g) = self.groups.iter_mut().find(|g| g.id == id) {
            g.parent = parent;
        } else {
            return Err(format!("no object or group {id}"));
        }
        Ok(())
    }

    /// Moves `id` in its own list (objects or groups, which is the order the scene tree shows siblings in) to just
    /// before `before`, or to the end with None. `before` must be the same kind (object or group) as `id` and hang
    /// under the same parent.
    pub fn move_before(&mut self, id: ObjectId, before: Option<ObjectId>) -> Result<(), String> {
        if before == Some(id) {
            return Ok(());
        }
        let object = self.get(id).is_some();
        if !object && self.group(id).is_none() {
            return Err(format!("no object or group {id}"));
        }
        if let Some(b) = before {
            if self.get(b).is_some() != object || !self.exists(b) {
                return Err(format!("{b} is not {} beside {id}; objects are ordered among objects and groups among groups", if object { "an object" } else { "a group" }));
            }
            if self.parent_of(b) != self.parent_of(id) {
                return Err(format!("{b} does not hang under the same parent as {id}"));
            }
        }
        if object {
            let from = self.index_of(id).expect("checked");
            let moved = self.objects.remove(from);
            let to = before.and_then(|b| self.index_of(b)).unwrap_or(self.objects.len());
            self.objects.insert(to, moved);
        } else {
            let from = self.groups.iter().position(|g| g.id == id).expect("checked");
            let moved = self.groups.remove(from);
            let to = before.and_then(|b| self.groups.iter().position(|g| g.id == b)).unwrap_or(self.groups.len());
            self.groups.insert(to, moved);
        }
        Ok(())
    }

    /// The hierarchy as it stands, for an undo step.
    pub fn hierarchy(&self) -> Hierarchy {
        Hierarchy { parents: self.objects.iter().map(|o| (o.id, o.parent)).collect(), groups: self.groups.clone() }
    }

    /// Puts a hierarchy back and returns the one it replaced (objects made or removed since keep theirs). The objects
    /// also go back to the order the hierarchy lists them in (move_before's undo); any not listed keep their place
    /// after them.
    pub fn swap_hierarchy(&mut self, h: Hierarchy) -> Hierarchy {
        let old = self.hierarchy();
        let rank: std::collections::HashMap<ObjectId, usize> = h.parents.iter().enumerate().map(|(k, (id, _))| (*id, k)).collect();
        self.objects.sort_by_key(|o| rank.get(&o.id).copied().unwrap_or(usize::MAX));
        for (id, parent) in h.parents {
            if let Some(o) = self.get_mut(id) {
                if o.parent != parent {
                    o.parent = parent;
                    o.revision += 1;
                }
            }
        }
        self.groups = h.groups;
        old
    }

    pub fn unique_name(&self, base: &str) -> String {
        if !self.objects.iter().any(|o| o.name == base) {
            return base.to_string();
        }
        (2..).map(|n| format!("{base} {n}")).find(|c| !self.objects.iter().any(|o| &o.name == c)).unwrap_or_else(|| base.to_string())
    }
}
