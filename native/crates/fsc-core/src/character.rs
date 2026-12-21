//! A Character: an object made from a form3d body, kept as what made it (the base and the slider values) and the body
//! those evaluated to, so the shape can change again and keep what was sculpted on it.

use std::collections::BTreeMap;
use std::sync::Arc;

/// Each base a Character can be made from, and the body file of the form3d-bodies pack it reads.
pub const BASES: &[(&str, &str)] = &[("mhr", "mhr-lod1"), ("mhr_lod0", "mhr-lod0"), ("mpfb2", "mpfb2")];

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Character {
    /// mhr (the Momentum Human Rig, the default), mhr_lod0 (its densest level) or mpfb2.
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
    pub fn file(&self) -> Option<&'static str> {
        BASES.iter().find(|(b, _)| *b == self.base).map(|(_, f)| *f)
    }
}

impl crate::Object {
    /// The character still fits its object: the body has one position per vertex of the lowest level.
    pub fn character_fits(&self) -> bool {
        self.character.as_deref().is_some_and(|c| c.body.len() == self.base_vertex_count())
    }
}
