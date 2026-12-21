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
    /// The body the character evaluated to last, at rest, in scene units. What the rig's rest differs from it by is
    /// sculpted detail, carried onto the next evaluation.
    pub body: Arc<Vec<[f32; 3]>>,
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
