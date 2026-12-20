use crate::symmetry::Symmetry;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BrushKind {
    Draw,
    Clay,
    Inflate,
    Pinch,
    Crease,
    Flatten,
    Smooth,
    Grab,
    Mask,
    Paint,
    Relax,
    Planar,
    Trim,
    SnakeHook,
    Noise,
    Smudge,
    /// A regularized Kelvinlet grab that drags a wide, smooth, volume-like neighbourhood.
    Elastic,
    /// Hard-surface polish: cuts what sticks out of the fitted plane and smooths without crossing creases.
    Polish,
    /// Builds a raised layer whose per-vertex offset over the stroke is capped at `height`.
    Layer,
    /// Slides vertices along the surface in the stroke direction without changing height.
    Nudge,
    /// A single draw dab at the first point of the stroke.
    Stamp,
    /// Scales down the active sculpt layer's contribution under the brush.
    LayerReset,
    /// Clay over a square footprint turned along the stroke, so it lays flat-edged strips.
    ClayStrips,
    /// Moves nothing: gathers each vertex's largest falloff weight over the stroke for one rig joint's weights.
    Weight,
}

impl BrushKind {
    pub const NAMES: [&'static str; 24] = [
        "draw", "clay", "inflate", "pinch", "crease", "flatten", "smooth", "grab", "mask", "paint", "relax", "planar", "trim", "snake_hook", "noise", "smudge", "elastic", "polish", "layer", "nudge", "stamp",
        "layer_reset", "clay_strips", "weight",
    ];

    /// The weight brush's modes, by `BrushSettings::weight_mode`.
    pub const WEIGHT_MODES: [&'static str; 6] = ["add", "subtract", "replace", "smooth", "scale", "sharpen"];

    pub fn moves_vertices(&self) -> bool {
        !matches!(self, BrushKind::Mask | BrushKind::Paint | BrushKind::Smudge | BrushKind::Weight)
    }

    /// Whether the brush captures the vertices under the first point and drags them by the pointer's offset.
    pub fn drags(&self) -> bool {
        matches!(self, BrushKind::Grab | BrushKind::Elastic)
    }

    pub fn parse(name: &str) -> Option<BrushKind> {
        Some(match name {
            "draw" => BrushKind::Draw,
            "clay" => BrushKind::Clay,
            "inflate" => BrushKind::Inflate,
            "pinch" => BrushKind::Pinch,
            "crease" => BrushKind::Crease,
            "flatten" => BrushKind::Flatten,
            "smooth" => BrushKind::Smooth,
            "grab" => BrushKind::Grab,
            "mask" => BrushKind::Mask,
            "paint" => BrushKind::Paint,
            "relax" => BrushKind::Relax,
            "planar" => BrushKind::Planar,
            "trim" => BrushKind::Trim,
            "snake_hook" => BrushKind::SnakeHook,
            "noise" => BrushKind::Noise,
            "smudge" => BrushKind::Smudge,
            "elastic" => BrushKind::Elastic,
            "polish" => BrushKind::Polish,
            "layer" => BrushKind::Layer,
            "nudge" => BrushKind::Nudge,
            "stamp" => BrushKind::Stamp,
            "layer_reset" => BrushKind::LayerReset,
            "clay_strips" => BrushKind::ClayStrips,
            "weight" => BrushKind::Weight,
            _ => return None,
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Falloff {
    Smooth,
    Sphere,
    Linear,
    Sharp,
    /// A drawn curve: the weight at 17 evenly spaced distances from the centre (0) to the rim (1), read linearly.
    Curve([f32; Falloff::CURVE_SAMPLES]),
}

impl Falloff {
    pub const NAMES: [&'static str; 4] = ["smooth", "sphere", "linear", "sharp"];
    pub const CURVE_SAMPLES: usize = 17;

    /// A curve falloff from 2 or more weights evenly spaced from the centre to the rim (each clamped to 0..1),
    /// resampled linearly to the fixed table.
    pub fn curve(weights: &[f32]) -> Option<Falloff> {
        if weights.len() < 2 || weights.iter().any(|w| !w.is_finite()) {
            return None;
        }
        let last = (weights.len() - 1) as f32;
        let mut table = [0.0; Falloff::CURVE_SAMPLES];
        for (i, slot) in table.iter_mut().enumerate() {
            let x = i as f32 / (Falloff::CURVE_SAMPLES - 1) as f32 * last;
            let k = (x.floor() as usize).min(weights.len() - 2);
            let f = x - k as f32;
            *slot = (weights[k] * (1.0 - f) + weights[k + 1] * f).clamp(0.0, 1.0);
        }
        Some(Falloff::Curve(table))
    }

    /// ZBrush's Focal Shift applied to this falloff, as a curve: -100 to 100, 0 leaving it as it is. Below 0 the full
    /// strength reaches further out (an inner circle at -shift percent of the radius, the falloff squeezed into the ring
    /// outside it; -100 is a crisp tip); above 0 the falloff starts sooner (the distance from the centre is raised to the
    /// power 1 / (1 + shift / 100), so the tip narrows toward a point at 100).
    pub fn focal_shifted(&self, shift: f32) -> Falloff {
        let shift = shift.clamp(-100.0, 100.0);
        if shift == 0.0 {
            return *self;
        }
        let mut table = [0.0; Falloff::CURVE_SAMPLES];
        for (i, slot) in table.iter_mut().enumerate() {
            let t = i as f32 / (Falloff::CURVE_SAMPLES - 1) as f32;
            let moved = if shift < 0.0 {
                let inner = -shift / 100.0;
                if inner >= 1.0 {
                    if t < 1.0 { 0.0 } else { 1.0 }
                } else {
                    ((t - inner) / (1.0 - inner)).max(0.0)
                }
            } else {
                t.powf(1.0 / (1.0 + shift / 100.0))
            };
            *slot = self.weight(moved);
        }
        Falloff::Curve(table)
    }

    pub fn parse(name: &str) -> Option<Falloff> {
        Some(match name {
            "smooth" => Falloff::Smooth,
            "sphere" => Falloff::Sphere,
            "linear" => Falloff::Linear,
            "sharp" => Falloff::Sharp,
            _ => return None,
        })
    }

    pub fn weight(&self, t: f32) -> f32 {
        let t = t.clamp(0.0, 1.0);
        match self {
            Falloff::Smooth => 1.0 - t * t * (3.0 - 2.0 * t),
            Falloff::Sphere => (1.0 - t * t).max(0.0).sqrt(),
            Falloff::Linear => 1.0 - t,
            Falloff::Sharp => (1.0 - t) * (1.0 - t),
            Falloff::Curve(table) => {
                let x = t * (Falloff::CURVE_SAMPLES - 1) as f32;
                let k = (x.floor() as usize).min(Falloff::CURVE_SAMPLES - 2);
                let f = x - k as f32;
                table[k] * (1.0 - f) + table[k + 1] * f
            }
        }
    }
}

/// How much work dynamic topology does per dab: speed refines once and skips the relax, balanced (the default) is the
/// original two passes and two relaxes, quality refines and relaxes four times.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum DyntopoMode {
    Speed,
    #[default]
    Balanced,
    Quality,
}

impl DyntopoMode {
    pub const NAMES: &'static [&'static str] = &["speed", "balanced", "quality"];

    pub fn parse(s: &str) -> Option<DyntopoMode> {
        match s {
            "speed" => Some(DyntopoMode::Speed),
            "balanced" => Some(DyntopoMode::Balanced),
            "quality" => Some(DyntopoMode::Quality),
            _ => None,
        }
    }

    /// Refine passes and relax iterations per dab.
    pub fn passes(self) -> (u32, u32) {
        match self {
            DyntopoMode::Speed => (1, 0),
            DyntopoMode::Balanced => (2, 2),
            DyntopoMode::Quality => (4, 4),
        }
    }
}

/// What dynamic topology does to edges: split long ones, collapse short ones, or both (the default).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum DyntopoMethod {
    Subdivide,
    Collapse,
    #[default]
    Both,
}

impl DyntopoMethod {
    pub const NAMES: &'static [&'static str] = &["subdivide", "collapse", "both"];

    pub fn parse(s: &str) -> Option<DyntopoMethod> {
        match s {
            "subdivide" => Some(DyntopoMethod::Subdivide),
            "collapse" => Some(DyntopoMethod::Collapse),
            "both" => Some(DyntopoMethod::Both),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BrushSettings {
    pub kind: BrushKind,
    pub radius: f32,
    pub strength: f32,
    pub invert: bool,
    pub falloff: Falloff,
    pub spacing: f32,
    pub lazy: f32,
    pub symmetry: Symmetry,
    pub dyntopo: Option<f32>,
    pub dyntopo_size: Option<f32>,
    pub dyntopo_mode: DyntopoMode,
    pub dyntopo_method: DyntopoMethod,
    /// Dynamic topology never splits an edge with a masked end (collapse already leaves masked vertices alone).
    pub dyntopo_protect_mask: bool,
    pub paint: fsc_core::Paint,
    /// Which channels the paint brush paints: colour, roughness, metalness, opacity, emissive.
    pub paint_channels: [bool; fsc_core::PAINT_CHANNELS],
    /// Noise brush: feature size in world units (0 means a fifth of the radius).
    pub noise_scale: f32,
    /// Alpha orientation: the world direction the alpha's top points toward (the view's up in the window), turned by
    /// `alpha_angle` radians; with `roll` the alpha's top follows the stroke's direction instead.
    pub alpha_up: [f32; 3],
    pub alpha_angle: f32,
    /// Alpha Y stretch: the alpha's v is divided by it, so above 1 the stamp lengthens along its up direction.
    pub alpha_stretch: f32,
    /// Rotation offset in radians added to `alpha_angle` and to the roll direction.
    pub alpha_rotation: f32,
    /// The alpha repeats this many times across the dab in each direction.
    pub alpha_tile: u32,
    /// Mid value: samples below it carve (negative weight) and samples above it raise, rescaled to -1..1.
    pub alpha_mid: f32,
    /// Inverts the sampled alpha (1 - a) before the mid value.
    pub alpha_invert: bool,
    pub roll: bool,
    /// Spray: each dab lands up to `spray` radii from the path, turned at random and at a random share of the
    /// strength (0 is an ordinary stroke).
    pub spray: f32,
    /// Pen pressure: raised to `pressure_gamma` (above 1 needs a firmer press), then scaling strength and or radius.
    pub pressure_gamma: f32,
    pub pressure_strength: bool,
    pub pressure_size: bool,
    /// Layer brush: the cap on each vertex's offset over one stroke, in world units (0 means a tenth of the radius).
    pub height: f32,
    /// Multiplies each dab's strength by spacing over the default spacing (at most 4), so the deposit per length holds across spacings.
    pub spacing_compensation: bool,
    /// Lifts each dab's centre along its area normal by this many radii (positive touches peaks, negative reaches hollows).
    pub offset: f32,
    /// Jitter: each dab moves along the surface by up to this many radii in a random direction.
    pub jitter_position: f32,
    /// Jitter: each dab's radius is scaled by 1 plus or minus up to this share.
    pub jitter_radius: f32,
    /// Jitter: each dab's strength is scaled by 1 plus or minus up to this share.
    pub jitter_strength: f32,
    /// Jitter: the seed of the generator, so a stroke repeats exactly.
    pub jitter_seed: u64,
    /// Each dab's radius is rounded to a multiple of this in world units, at least one step (0 is off).
    pub snap_radius: f32,
    /// Only vertices whose normal faces the viewer are affected, with a soft ramp over the first 0.2 of facing.
    pub front_facing: bool,
    /// The direction the viewer looks along (None: the first point's surface normal, reversed, stands in).
    pub view_dir: Option<[f32; 3]>,
    /// Only vertices joined by mesh edges to the vertex nearest the dab centre, inside the brush sphere, are affected.
    pub connected_only: bool,
    /// Only faces in the face group under each copy's first dab are affected (borders at half weight).
    pub protect_group: bool,
    /// Vertices whose faces all lie in these face groups are untouched.
    pub protect_groups: GroupList,
    /// Vertices on an edge sharper than this many degrees are held, easing back over their one-ring (0 is off).
    pub keep_sharp: f32,
    /// When false, a vertex's displacement over the stroke is capped at the largest single-dab move it received.
    pub accumulate: bool,
    /// The radius, as a share of the brush radius, used for the dab's area normal and plane.
    pub area_sample: f32,
    /// Vertices more than this far below the dab's area plane are untouched, easing over the last 20% (0 is off).
    pub depth: f32,
    /// The paint brush paints the object's texture (per texel in UV space) instead of its vertex paint.
    pub texture: bool,
    /// Weight brush: the rig joint painted, and the mode (an index into `BrushKind::WEIGHT_MODES`).
    pub joint: u16,
    pub weight_mode: u8,
}

/// Up to 16 face group ids.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct GroupList {
    pub ids: [u32; 16],
    pub len: usize,
}

impl GroupList {
    pub fn contains(&self, id: u32) -> bool {
        self.ids[..self.len].contains(&id)
    }
}

impl Default for BrushSettings {
    fn default() -> Self {
        BrushSettings {
            kind: BrushKind::Draw,
            radius: 0.2,
            strength: 0.5,
            invert: false,
            falloff: Falloff::Smooth,
            spacing: 0.15,
            lazy: 0.0,
            symmetry: Symmetry::default(),
            dyntopo: None,
            dyntopo_size: None,
            dyntopo_mode: DyntopoMode::Balanced,
            dyntopo_method: DyntopoMethod::Both,
            dyntopo_protect_mask: false,
            paint: [0.8, 0.2, 0.2, 0.5, 0.0, 1.0, 0.0],
            paint_channels: [true, false, false, false, false],
            noise_scale: 0.0,
            alpha_up: [0.0, 1.0, 0.0],
            alpha_angle: 0.0,
            alpha_stretch: 1.0,
            alpha_rotation: 0.0,
            alpha_tile: 1,
            alpha_mid: 0.0,
            alpha_invert: false,
            roll: false,
            spray: 0.0,
            pressure_gamma: 1.0,
            pressure_strength: true,
            pressure_size: false,
            height: 0.0,
            spacing_compensation: false,
            offset: 0.0,
            jitter_position: 0.0,
            jitter_radius: 0.0,
            jitter_strength: 0.0,
            jitter_seed: 1,
            snap_radius: 0.0,
            front_facing: false,
            view_dir: None,
            connected_only: false,
            protect_group: false,
            protect_groups: GroupList::default(),
            keep_sharp: 0.0,
            accumulate: true,
            area_sample: 1.0,
            depth: 0.0,
            texture: false,
            joint: 0,
            weight_mode: 0,
        }
    }
}
