//! A Character: an object made from a form3d body, kept as what made it (the base and the slider values) and the body
//! those evaluated to, so the shape can change again and keep what was sculpted on it.

use std::collections::BTreeMap;
use std::sync::Arc;

/// The bases shaped by the body sliders, and the body file of the form3d-bodies pack each reads.
pub const BASES: &[(&str, &str)] = &[("mhr", "mhr-lod1"), ("mhr_lod0", "mhr-lod0"), ("mpfb2", "mpfb2")];

/// The bases made from Blender Studio's Human Base Meshes, and the form3d-basemeshes entry each reads.
pub const MESH_BASES: &[(&str, &str)] = &[("female", "body-female-realistic"), ("male", "body-male-realistic"), ("female_stylized", "body-female-stylized"), ("male_stylized", "body-male-stylized")];

/// Google's GNM Head, and Blender Studio's Ellie.
pub const GNM: &str = "gnm";
pub const ELLIE: &str = "ellie";

/// Every base in the order the window offers them; the first is the default.
pub const ALL_BASES: &[&str] = &["female", "male", "female_stylized", "male_stylized", "mhr", "mhr_lod0", "mpfb2", GNM, ELLIE];

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Character {
    /// One of ALL_BASES.
    pub base: String,
    /// Slider values by id in the units the slider table stores (most -1 to 1, height in centimetres, age in
    /// years); an id that is not here is at its default.
    pub sliders: BTreeMap<String, f32>,
    /// Pinned tape measures, tape name to centimetres: they hold while the sliders move.
    pub pins: BTreeMap<String, f32>,
    /// The fat adjustment, in units of the Body fat slider's change from 0 to 100, made with the height, the
    /// shoulder height, the neck and every pinned tape held.
    pub fat: f32,
    /// The edit layers (proportions, contours, arm section, shin, back, foot, breasts, glutes) as frg-layers' JSON;
    /// empty when there are none.
    pub layers: String,
    /// Donor bodies mixed in by region, each kept as the slider values it had when it was taken; empty when the
    /// body is not blended. The character's own sliders are the first donor, with `blend_self` as its weights.
    pub blend: Vec<Donor>,
    pub blend_self: [f32; 4],
    /// The face as JSON: the marker sculpt's coefficients, the precision handles, the expression controls, the jaw
    /// edits and the fairing; empty when the face is the body's own.
    pub face: String,
    /// The eyes as JSON: the eye material, the two eye objects, their radius and the gaze; empty with no eyes.
    pub eyes: String,
    /// The mouth (teeth, gums, tongue), the lips, the brows and the lashes as JSON: their settings and objects; empty
    /// with none.
    pub parts: String,
    /// The subdivision level a base mesh is at (0 its cage); 0 on every other base.
    pub level: u32,
    /// The library pose as JSON: the pose state, the state before the last library pose and what that pose was; empty
    /// with none.
    pub pose: String,
    /// What only this base keeps, as JSON: a GNM head's identity and expression, Ellie's parts; empty otherwise.
    pub data: String,
    /// Triangles left out when the character is drawn: the skin across MHR's sealed eyes and between its lips, open
    /// once it has eyes or a mouth. The mesh keeps them.
    pub open: Arc<Vec<u32>>,
    /// The body the character evaluated to last, at rest, in scene units. What the rig's rest differs from it by is
    /// sculpted detail, carried onto the next evaluation.
    pub body: Arc<Vec<[f32; 3]>>,
}

/// One donor of a body blend: its name when taken, its slider values, and its weight in the head, torso, arms and
/// legs.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Donor {
    pub name: String,
    pub sliders: BTreeMap<String, f32>,
    pub weights: [f32; 4],
}

impl Character {
    /// The body file or base mesh entry it was made from.
    pub fn file(&self) -> Option<&'static str> {
        BASES.iter().chain(MESH_BASES).find(|(b, _)| *b == self.base).map(|(_, f)| *f)
    }

    /// The base mesh entry, for a base made from one.
    pub fn mesh_base(&self) -> Option<&'static str> {
        MESH_BASES.iter().find(|(b, _)| *b == self.base).map(|(_, f)| *f)
    }

    /// Whether the body sliders shape it.
    pub fn has_sliders(&self) -> bool {
        BASES.iter().any(|(b, _)| *b == self.base)
    }
}

impl crate::Object {
    /// The character still fits its object: the body has one position per vertex of the lowest level.
    pub fn character_fits(&self) -> bool {
        self.character.as_deref().is_some_and(|c| c.body.len() == self.base_vertex_count())
    }

    /// The hidden flags a drawing uses: the person's own and the triangles a character leaves open. Empty: none.
    pub fn drawn_hidden(&self) -> std::borrow::Cow<'_, [bool]> {
        let open = self.character.as_deref().filter(|c| !c.open.is_empty() && self.multires.is_none()).map(|c| c.open.as_slice());
        let own: &[bool] = if self.mesh.has_hidden() { &self.mesh.hidden } else { &[] };
        let Some(open) = open else { return std::borrow::Cow::Borrowed(own) };
        let mut out = if own.is_empty() { vec![false; self.mesh.triangle_count()] } else { own.to_vec() };
        for &t in open {
            if let Some(h) = out.get_mut(t as usize) {
                *h = true;
            }
        }
        std::borrow::Cow::Owned(out)
    }
}
