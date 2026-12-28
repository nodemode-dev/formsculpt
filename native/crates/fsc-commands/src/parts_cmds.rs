//! A Character's mouth, lips, brows and lashes. Teeth, gums and tongue are frg-mouth's (procedural crowns, the
//! exact occlusion contact, the crown shadow and tints, the tongue between the lingual support lines, placed in the
//! head by `Placement`); brows and lashes are frg-groom's styles from the form3d-groom library, grown on the head.
//! Each part is an ordinary object under the character with a rig of the character's skeleton bound wholly to one
//! joint (the head, or the jaw for the lower teeth and tongue), so it rides the pose; it grows again whenever the
//! body is re-shaped. The lips are the lip strips painted onto the character's own vertices.

use std::sync::Arc;

use frg_body::Options;
use frg_groom::{GroomFile, Head};
use frg_mouth::{lip_maps, shadow, tints, tongue_tint, Dentition, GumLook, Jaw, LipParams, Placement, PlacementParams, ShadowParams, Strip, TeethLook, TeethParams, Tongue, TongueLook, TongueParams};
use fsc_core::{Character, Material, Mesh, ObjectId, Paint, Rig, Skin};
use glam::{Mat4, Vec3};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

use crate::character_cmds::{character_of, make, model, read_groom, shaped, table, units};
use crate::history::Edit;
use crate::scene_cmds::summary;
use crate::sculpt_cmds::target;
use crate::{CommandError, Session};

fn bad(msg: impl Into<String>) -> CommandError {
    CommandError::new("bad_arguments", msg)
}

fn failed(msg: impl Into<String>) -> CommandError {
    CommandError::new("parts_failed", msg)
}

fn one() -> f32 {
    1.0
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct Mouth {
    #[serde(default = "one")]
    pub size: f32,
    pub teeth: TeethLook,
    pub gums: GumLook,
    pub tongue: TongueLook,
    /// Upper teeth, lower teeth, tongue.
    pub objects: [ObjectId; 3],
    /// The lining behind the lips where they open (MHR); 0 with none.
    pub lining: ObjectId,
}

impl Default for Mouth {
    fn default() -> Self {
        Mouth { size: 1.0, teeth: TeethLook::default(), gums: GumLook::default(), tongue: TongueLook::default(), objects: [0; 3], lining: 0 }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(default)]
pub(crate) struct Strands {
    pub style: String,
    pub melanin: Option<f32>,
    pub object: ObjectId,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct Lips {
    pub params: LipParams,
    pub color: [f32; 3],
}

impl Default for Lips {
    fn default() -> Self {
        Lips { params: LipParams::default(), color: [0.42, 0.16, 0.15] }
    }
}

/// What a Character keeps of its parts.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(default)]
pub(crate) struct Parts {
    pub mouth: Option<Mouth>,
    pub lips: Option<Lips>,
    pub brows: Option<Strands>,
    pub lashes: Option<Strands>,
    pub look: Option<crate::look_cmds::Look>,
    pub hair: Option<Hair>,
}

fn density_default() -> f32 {
    0.35
}

/// A hairstyle from the groom library and every grooming edit made on it since, as frg-groom's records.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct Hair {
    pub style: String,
    pub melanin: Option<f32>,
    #[serde(default = "density_default")]
    pub density: f32,
    pub edits: Vec<frg_groom::Edit>,
    pub object: ObjectId,
    pub dynamics: Option<Dynamics>,
}

impl Default for Hair {
    fn default() -> Self {
        Hair { style: String::new(), melanin: None, density: density_default(), edits: Vec::new(), object: 0, dynamics: None }
    }
}

/// A run of frg-hairsim on the groomed guides: its settings and the test, settling under gravity for `seconds`
/// (with wind if set) or the scripted shake test, whose end state the hair takes.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub(crate) struct Dynamics {
    pub params: frg_hairsim::Params,
    pub test: String,
    pub seconds: f32,
    #[serde(default)]
    pub shake: frg_hairsim::Shake,
}

/// Runs the dynamics on a groom against the head's fields and body capsules; the guides take the end state, and
/// the reports of the last step come back.
fn simulate(groom: &frg_groom::Groom, head: &Head, d: &Dynamics) -> (frg_groom::Groom, frg_hairsim::Report) {
    // The last run is kept by what went into it (the groom, the head's anchors and the settings), so the command,
    // the regrow it triggers and an export right after share one simulation.
    static LAST: std::sync::Mutex<Option<(String, frg_groom::Groom, frg_hairsim::Report)>> = std::sync::Mutex::new(None);
    let key = format!("{}|{:?}|{}", serde_json::to_string(groom).unwrap_or_default(), head.anchors, serde_json::to_string(d).unwrap_or_default());
    if let Some((k, g, r)) = LAST.lock().ok().and_then(|l| l.clone()) {
        if k == key {
            return (g, r);
        }
    }
    let out = run_dynamics(groom, head, d);
    if let Ok(mut l) = LAST.lock() {
        *l = Some((key, out.0.clone(), out.1));
    }
    out
}

fn run_dynamics(groom: &frg_groom::Groom, head: &Head, d: &Dynamics) -> (frg_groom::Groom, frg_hairsim::Report) {
    let colliders = frg_hairsim::Colliders { head: Some(&head.field), body: Some(&head.body), capsules: &head.capsules };
    let mut sim = frg_hairsim::Sim::new(groom, d.params.clamped());
    let base = frg_hairsim::HeadPose::default();
    let report = if d.test == "shake" {
        d.shake.run(&mut sim, &base, &colliders).last().copied().unwrap_or_default()
    } else {
        let steps = (d.seconds.clamp(0.1, 10.0) / frg_hairsim::DT).ceil() as usize;
        let mut last = frg_hairsim::Report::default();
        for _ in 0..steps {
            last = sim.step(base, &colliders, Vec3::ZERO);
        }
        last
    };
    (sim.posed(groom), report)
}

/// The groom a character's hair state makes on `head`: the style's recipe grown, its own edits and ours replayed,
/// and the colour override.
pub(crate) fn groom_of(hair: &Hair, head: &Head) -> Result<frg_groom::Groom, CommandError> {
    let file = style_file("hair", &hair.style)?;
    let recipe = file.recipe.ok_or_else(|| failed(format!("{} is not a hairstyle", hair.style)))?;
    let grown = recipe.grow(head).map_err(failed)?;
    let ctx = frg_groom::Context::of(head);
    let mut groom = frg_groom::replay(&grown, &file.edits, &ctx).map_err(failed)?;
    groom = frg_groom::replay(&groom, &hair.edits, &ctx).map_err(failed)?;
    if let Some(m) = hair.melanin {
        groom.pigment.melanin = m.clamp(0.0, 1.0);
    }
    if let Some(d) = &hair.dynamics {
        groom = simulate(&groom, head, d).0;
    }
    Ok(groom)
}

/// The head a character's hair, brows and lashes grow on, where its frame stands in the scene's rest, the joint they
/// ride and, on a slider body, how the sculpt moved its skin (the head there is the body's own).
#[derive(Clone)]
pub(crate) struct Groomed {
    pub head: Arc<Head>,
    pub to_scene: Mat4,
    pub joint: usize,
    /// The eyeballs' radius, in metres on `head`.
    eye: f32,
    /// What names the head: two grooms with one key grow the same hair.
    key: String,
    /// The bare, neutral skin and the skin as it is (scene units): strands move from the one to the other.
    sculpt: Option<Arc<crate::base_cmds::BeforeAfter>>,
}

impl std::fmt::Debug for Groomed {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Groomed").field("key", &self.key).finish()
    }
}

/// The head without its sculpt or expression, which takes seconds to read (its distance fields) and is kept for the
/// next part grown on it; strands then follow the skin to where it is.
pub(crate) fn groomed_head(s: &mut Session, id: ObjectId) -> Result<Groomed, CommandError> {
    let k = units(s);
    let c = character_of(s.scene.get(id).expect("checked"))?.clone();
    let mut sculpt = if c.base == fsc_core::character::GNM { Some(crate::gnm_cmds::neutral(s, id)?) } else { crate::base_cmds::plain(s, id) };
    let place = if c.has_sliders() { Mat4::IDENTITY } else { crate::base_cmds::stands(s, id)? };
    let shape = if c.base == fsc_core::character::GNM { format!("{:?}", crate::gnm_cmds::state_of(&c).identity) } else { format!("{:?}", (&c.sliders, &c.pins, c.fat, &c.layers, &c.blend, c.blend_self)) };
    let key = format!("{}|{k}|{shape}", c.base);
    if c.has_sliders() {
        // The body a character keeps has its face in it: the neutral one comes from its state.
        let m = model(s, &c.base)?;
        let t = table(s)?;
        let sh = shaped(&m, &t, &c)?;
        let made = make(&m, &sh, k, None)?;
        let rest = crate::base_cmds::rest_of(s.scene.get(id).expect("checked"));
        sculpt = (rest.len() == made.positions.len()).then_some((made.positions, rest));
        if !s.bodies.heads.contains_key(&key) {
            let mut head = Head::from_body(&m, &made.evaluated).map_err(failed)?;
            if let Some(gone) = crate::eye_cmds::openings(s, id).and_then(|o| o.eyes.as_ref().map(|e| e.removed.clone())) {
                // The lashes read the lid margins off the skin, so they need the eyes open as they are drawn.
                let at: std::collections::HashMap<u32, u32> = head.vertices.iter().enumerate().map(|(i, v)| (*v, i as u32)).collect();
                let band: std::collections::HashSet<[u32; 3]> = gone.iter().filter_map(|f| m.triangles().get(*f as usize)).map(|t| t.map(|v| at.get(&v).copied().unwrap_or(u32::MAX))).collect();
                head.skin_triangles.retain(|t| !band.contains(t));
            }
            let joint = m.role("head").and_then(|r| r.first().copied()).ok_or_else(|| failed("the body has no head joint"))?;
            let to = Mat4::from_translation(head.origin);
            keep_head(s, &key, Groomed { head: Arc::new(head), to_scene: to, joint, eye: 0.012, key: key.clone(), sculpt: None });
        }
    } else if !s.bodies.heads.contains_key(&key) {
        let f = crate::base_cmds::surface(s, id, true)?.ok_or_else(|| failed("this base has no head to grow hair on"))?;
        let head = crate::base_cmds::groom_head(&f)?;
        let joint = s.scene.get(id).and_then(|o| o.rig.as_deref()).and_then(|r| r.find("head")).unwrap_or(0);
        let to = Mat4::from_translation(f.origin) * Mat4::from_scale(Vec3::splat(1.0 / f.size));
        keep_head(s, &key, Groomed { head: Arc::new(head), to_scene: to, joint, eye: f.eye * f.size, key: key.clone(), sculpt: None });
    }
    let mut g = s.bodies.heads.get(&key).expect("kept").clone();
    g.to_scene = Mat4::from_scale(Vec3::splat(k)) * place * g.to_scene;
    g.sculpt = sculpt.map(Arc::new);
    Ok(g)
}

/// Heads kept at once: a scene's few characters, without holding every shape a slider passed through.
const HEADS: usize = 4;

fn keep_head(s: &mut Session, key: &str, g: Groomed) {
    if s.bodies.heads.len() >= HEADS {
        s.bodies.heads.clear();
    }
    s.bodies.heads.insert(key.to_string(), g);
}

/// `groom_of` on a groomed head, the last one kept: the hair, its shade on the skin and an export share it.
pub(crate) fn groom_on(s: &mut Session, hair: &Hair, g: &Groomed) -> Result<Arc<frg_groom::Groom>, CommandError> {
    let key = format!("{}|{}|{:?}|{}|{}", g.key, hair.style, hair.melanin, serde_json::to_string(&hair.edits).unwrap_or_default(), serde_json::to_string(&hair.dynamics).unwrap_or_default());
    if let Some((k, groom)) = &s.bodies.groom {
        if *k == key {
            return Ok(groom.clone());
        }
    }
    let groom = Arc::new(groom_of(hair, &g.head)?);
    s.bodies.groom = Some((key, groom.clone()));
    Ok(groom)
}

fn scatter(i: usize) -> f32 {
    (i as f32 * 0.754_877_7).fract()
}

/// Brows and lashes in the colour hair of this pigment reads as, `shade` of its light, each strand a little off the
/// others. frg-groom's own colour for them stands for a thick single hair and came out black under every hair but white.
fn colour_strands(f: &mut frg_groom::Fibres, pigment: frg_groom::Pigment, shade: f32) {
    let c = pigment.colour();
    for (i, strand) in f.colour.chunks_mut(f.samples).enumerate() {
        let k = shade * (0.82 + 0.36 * scatter(i));
        strand.fill(c.map(|x| (x * k).clamp(0.0, 1.0)));
    }
}

/// Thins the brows toward their outer end, where every hair lies along the last and they closed into one drawn line:
/// finer hairs, fewer of them, each fading over its outer half.
fn thin_tails(f: &mut frg_groom::Fibres, eyes: [[f32; 3]; 2]) {
    let n = f.samples;
    let count = f.points.len() / n;
    let mut keep = vec![true; count];
    for eye in eyes {
        let mine: Vec<usize> = (0..count).filter(|i| (f.points[i * n][0] > 0.0) == (eye[0] > 0.0)).collect();
        let (lo, hi) = mine.iter().fold((f32::INFINITY, 0.0f32), |(a, b), i| (a.min(f.points[i * n][0].abs()), b.max(f.points[i * n][0].abs())));
        for i in mine {
            let along = (f.points[i * n][0].abs() - lo) / (hi - lo).max(1e-6);
            let t = ((along - 0.6) / 0.4).clamp(0.0, 1.0);
            keep[i] = scatter(i) >= 0.45 * t * t;
            for j in 0..n {
                let tip = ((j as f32 / (n - 1) as f32 - 0.45) / 0.55).clamp(0.0, 1.0);
                f.radius[i * n + j] *= (1.0 - 0.55 * t) * (1.0 - 0.7 * tip);
            }
        }
    }
    let all: Vec<bool> = keep.iter().flat_map(|k| std::iter::repeat_n(*k, n)).collect();
    let mut k = all.iter();
    f.points.retain(|_| *k.next().unwrap_or(&true));
    let mut k = all.iter();
    f.radius.retain(|_| *k.next().unwrap_or(&true));
    let mut k = all.iter();
    f.colour.retain(|_| *k.next().unwrap_or(&true));
}

/// How far the face curves back round one eye: a second-degree fit of the skin's depth over the window the lids are
/// read in, about the eye.
struct Bow {
    eye: Vec3,
    fit: [f32; 5],
}

impl Bow {
    const REACH: f32 = 0.026;

    fn of(skin: &[Vec3], eye: Vec3) -> Bow {
        let mut m = [[0.0f64; 6]; 5];
        for p in skin.iter().map(|p| *p - eye).filter(|p| p.x.abs() < Self::REACH && p.y.abs() < Self::REACH && p.z > -0.02) {
            let row = [1.0, p.x, p.y, p.x * p.x, p.y * p.y].map(f64::from);
            for i in 0..5 {
                for j in 0..5 {
                    m[i][j] += row[i] * row[j];
                }
                m[i][5] += row[i] * f64::from(p.z);
            }
        }
        for i in 0..5 {
            let pivot = (i..5).max_by(|a, b| m[*a][i].abs().total_cmp(&m[*b][i].abs())).unwrap_or(i);
            m.swap(i, pivot);
            if m[i][i].abs() < 1e-18 {
                return Bow { eye, fit: [0.0; 5] };
            }
            let by = m[i];
            for (_, row) in m.iter_mut().enumerate().filter(|(r, _)| *r != i) {
                let f = row[i] / by[i];
                row.iter_mut().zip(by).skip(i).for_each(|(x, y)| *x -= f * y);
            }
        }
        Bow { eye, fit: std::array::from_fn(|i| if i == 0 { 0.0 } else { (m[i][5] / m[i][i]) as f32 }) }
    }

    fn at(&self, p: Vec3) -> f32 {
        let (x, y) = ((p.x - self.eye.x).clamp(-Self::REACH, Self::REACH), (p.y - self.eye.y).clamp(-Self::REACH, Self::REACH));
        self.fit[1] * x + self.fit[2] * y + self.fit[3] * x * x + self.fit[4] * y * y
    }
}

/// How far toward the nose from the middle of an eye of a person's size lashes grow, in metres.
const INNER_LASH: f32 = 0.0118;

/// The lashes of a style on a head, which frg-groom reads the lid margins off: where the skin in front falls away behind
/// the rest. So the head it gets has its eyes at a person's size, something to see through the opening (an open lid over
/// nothing reads as no skin) and the face's curve round each eye taken out (the outer corner of a rounder face falls away
/// too); the lashes get the curve back.
fn grow_lashes(style: &frg_groom::LashStyle, g: &Groomed) -> Result<(frg_groom::Fibres, Groomed), CommandError> {
    let mut lids = lash_head(g);
    let mut head = lids.head.as_ref().clone();
    let bows = head.anchors.eye.map(|e| Bow::of(&head.skin, Vec3::from(e)));
    let side = |x: f32| if (x > 0.0) == (bows[0].eye.x > 0.0) { &bows[0] } else { &bows[1] };
    head.skin.iter_mut().for_each(|p| p.z -= side(p.x).at(*p));
    lids.head = Arc::new(head);
    let mut out = style.grow(&lids.head).map_err(failed)?.fibres();
    // The lids open a little past the lashes at the inner corner, where a lid has none.
    let n = out.samples;
    let grows: Vec<bool> = out
        .points
        .chunks(n)
        .flat_map(|f| {
            let eye = side(f[0][0]).eye;
            std::iter::repeat_n((eye.x - f[0][0]) * eye.x.signum() < INNER_LASH, f.len())
        })
        .collect();
    let only = |k: usize| grows.get(k).copied().unwrap_or(true);
    let (points, radius, colour) = (std::mem::take(&mut out.points), std::mem::take(&mut out.radius), std::mem::take(&mut out.colour));
    out.points = points.into_iter().enumerate().filter(|(k, _)| only(*k)).map(|x| x.1).collect();
    out.radius = radius.into_iter().enumerate().filter(|(k, _)| only(*k)).map(|x| x.1).collect();
    out.colour = colour.into_iter().enumerate().filter(|(k, _)| only(*k)).map(|x| x.1).collect();
    out.points.iter_mut().for_each(|p| p[2] += side(p[0]).at(Vec3::from(*p)));
    Ok((out, lids))
}

fn lash_head(g: &Groomed) -> Groomed {
    let f = (0.0125 / g.eye.max(1e-4)).min(1.0);
    let mut head = g.head.as_ref().clone();
    let small = |p: [f32; 3]| (Vec3::from(p) * f).to_array();
    let a = &mut head.anchors;
    for p in [&mut a.top, &mut a.forehead, &mut a.bridge, &mut a.nose_base, &mut a.mouth, &mut a.chin].into_iter().chain(a.eye.iter_mut()).chain(a.brow.iter_mut()).chain(a.ear.iter_mut()).chain(a.jaw.iter_mut()) {
        *p = small(*p);
    }
    head.skin.iter_mut().for_each(|p| *p *= f);
    head.scalp.centre *= f;
    // The inside of the lids and the socket's lining face away from the front and lie close behind the opening.
    let (skin, eyes) = (&head.skin, head.anchors.eye.map(Vec3::from));
    head.skin_triangles.retain(|t| {
        let [a, b, c] = t.map(|v| skin[v as usize]);
        (b - a).cross(c - a).normalize_or_zero().z > 0.05 || eyes.iter().all(|e| e.distance(a) > 0.026)
    });
    for eye in head.anchors.eye {
        let at = head.skin.len() as u32;
        let c = Vec3::from(eye) - Vec3::Z * 0.02;
        head.skin.extend([[-1.0, -1.0], [1.0, -1.0], [1.0, 1.0], [-1.0, 1.0]].map(|[x, y]: [f32; 2]| c + Vec3::new(x, y, 0.0) * 0.03));
        head.skin_triangles.extend([[at, at + 1, at + 2], [at, at + 2, at + 3]]);
    }
    Groomed { head: Arc::new(head), to_scene: g.to_scene * Mat4::from_scale(Vec3::splat(1.0 / f)), ..g.clone() }
}

/// The most points hair keeps, so a long style at full density still moves and saves as fast as the body does. Fewer
/// strands come out wider, as frg-groom's level of detail makes them, so the hair covers the scalp all the same.
const HAIR_POINTS: usize = 300_000;

/// A hairstyle's strands on a head at a density, within the point budget.
fn hair_fibres(groom: &frg_groom::Groom, head: &Head, density: f32) -> frg_groom::Fibres {
    let at = |lod: f32| frg_groom::fibres_on(groom, head, &frg_groom::FibreOptions { samples: 14, lod, guides: false });
    let thin = at(0.02);
    let full = (thin.points.len() as f32 / 0.02).max(1.0);
    at(density.clamp(0.05, 1.0).min(HAIR_POINTS as f32 / full).clamp(0.02, 1.0))
}

/// Fibres as strands: flat ribbons facing out from the head, two vertices a point, with their own colour (linear).
/// The renderers draw them as thin lines toward the viewer (Material::strands).
fn strand_mesh(f: &frg_groom::Fibres, g: &Groomed, rough: f32) -> (Mesh, u16) {
    let n = f.samples.max(2);
    let grow = g.to_scene.transform_vector3(Vec3::X).length();
    let count = f.points.len() / n;
    let mut positions = Vec::with_capacity(count * n * 2);
    let mut paint = Vec::with_capacity(count * n * 2);
    let mut indices = Vec::with_capacity(count * (n - 1) * 6);
    for i in 0..count {
        let pts: Vec<Vec3> = f.points[i * n..(i + 1) * n].iter().map(|p| Vec3::from(*p)).collect();
        let base = positions.len() as u32;
        for (j, p) in pts.iter().enumerate() {
            let t = (pts[(j + 1).min(n - 1)] - pts[j.saturating_sub(1)]).normalize_or(Vec3::Y);
            let out = (*p - g.head.scalp.centre).normalize_or(Vec3::Z);
            let side = g.to_scene.transform_vector3(t.cross(out)).normalize_or(Vec3::X);
            let half = f.radius.get(i * n + j).copied().unwrap_or(0.00004).max(0.00001) * grow;
            let at = g.to_scene.transform_point3(*p);
            let c = f.colour.get(i * n + j).copied().unwrap_or([0.1; 3]);
            for e in [-1.0f32, 1.0] {
                positions.push((at + side * (half * e)).to_array());
                paint.push([c[0].clamp(0.0, 1.0), c[1].clamp(0.0, 1.0), c[2].clamp(0.0, 1.0), rough, 0.0, 1.0, 0.0]);
            }
            if j + 1 < n {
                let a = base + 2 * j as u32;
                indices.extend([a, a + 1, a + 3, a, a + 3, a + 2]);
            }
        }
    }
    if let Some((then, now)) = g.sculpt.as_deref() {
        if let Some(moved) = crate::base_cmds::Moves::new(then, now, 0.02 * grow).and_then(|m| crate::base_cmds::ride(&positions, n, &m)) {
            positions = moved;
        }
    }
    let mut mesh = Mesh::new(positions, indices);
    mesh.paint = paint;
    (mesh, n as u16)
}

/// The strand objects a character has now: its brows, lashes and hair.
pub(crate) fn strand_objects(c: &Character) -> Vec<ObjectId> {
    let p = parts_of(c);
    (3..6).map(|slot| object_of(&p, slot)).filter(|i| *i > 0).collect()
}

/// Every object a character's mouth, brows, lashes and hair are.
pub(crate) fn objects_of(c: &Character) -> Vec<ObjectId> {
    let p = parts_of(c);
    (0..NAMES.len()).map(|slot| object_of(&p, slot)).filter(|i| *i > 0).collect()
}

pub(crate) fn parts_of(c: &Character) -> Parts {
    if c.parts.is_empty() {
        return Parts::default();
    }
    serde_json::from_str(&c.parts).unwrap_or_default()
}

/// The built mouth in its own frame (millimetres): each piece's positions, triangles and linear colour with
/// roughness, and the dentition's labial reach for the placement.
type Piece = (Vec<[f32; 3]>, Vec<u32>, Vec<Paint>);

pub struct MouthParts {
    pieces: [Piece; 3],
    reach: f32,
    dentition: Dentition,
}

fn linear(c: u8) -> f32 {
    let x = c as f32 / 255.0;
    if x <= 0.04045 {
        x / 12.92
    } else {
        ((x + 0.055) / 1.055).powf(2.4)
    }
}

fn paint(rgba: [u8; 4], rough: f32) -> Paint {
    [linear(rgba[0]), linear(rgba[1]), linear(rgba[2]), rough, 0.0, 1.0, 0.0]
}

fn append(piece: &mut Piece, m: &frg_mouth::Mesh, colours: &[[u8; 4]], rough: f32) {
    let base = piece.0.len() as u32;
    piece.0.extend_from_slice(&m.positions);
    piece.1.extend(m.indices.iter().map(|i| i + base));
    piece.2.extend((0..m.positions.len()).map(|v| paint(colours.get(v).copied().unwrap_or([200, 190, 180, 255]), rough)));
}

/// Builds the teeth (contact widths, heights and depths scaled by `size`), the gingival cuffs, the crown shadow, the
/// tints and the tongue, cached by their settings for the session.
fn mouth_parts(s: &mut Session, m: &Mouth) -> Result<Arc<MouthParts>, CommandError> {
    let key = serde_json::to_string(&(m.size, m.teeth, m.gums, m.tongue)).unwrap_or_default();
    if let Some(p) = s.bodies.mouths.get(&key) {
        return Ok(p.clone());
    }
    let mut tp = TeethParams::default();
    for t in tp.teeth.iter_mut() {
        t.width *= m.size;
        t.height *= m.size;
        t.depth *= m.size;
    }
    let d = Dentition::build(&tp).map_err(failed)?;
    let shade = shadow(&d, &ShadowParams::default());
    let tint = tints(&d, &m.teeth, &m.gums, Some(&shade));
    let tongue = Tongue::fit(&d, &TongueParams::default()).map_err(failed)?;
    let mut pieces: [Piece; 3] = Default::default();
    for (i, tooth) in d.teeth.iter().enumerate() {
        append(&mut pieces[if tooth.upper { 0 } else { 1 }], &tooth.mesh, tint.teeth.get(i).map_or(&[][..], |t| t.as_slice()), 0.22);
    }
    for (piece, (gum, colours)) in pieces.iter_mut().zip(d.gums.iter().zip(&tint.gums)) {
        append(piece, gum, colours, 0.42);
    }
    append(&mut pieces[2], &tongue.mesh, &tongue_tint(&tongue, &m.tongue), 0.5);
    let built = Arc::new(MouthParts { pieces, reach: d.labial_reach(), dentition: d });
    s.bodies.mouths.insert(key, built.clone());
    Ok(built)
}

/// One part grown on the rest body: its mesh in scene units at rest with its (linear) paint, the joint it rides and,
/// for brows, lashes and hair, its points a strand.
struct Grown {
    slot: usize,
    mesh: Mesh,
    joint: usize,
    strands: u16,
}

const NAMES: [&str; 7] = ["Upper Teeth", "Lower Teeth", "Tongue", "Brows", "Lashes", "Hair", "Mouth Lining"];
/// The slot of the lining behind MHR's open lips.
const CAVITY: usize = 6;

/// Styles the library no longer has, which older projects may hold, and the ones nearest them.
const RENAMED: [(&str, &str); 7] = [("top_knot", "bun_high"),("shoulder_waves", "lob_wavy"), ("bob_a_line", "bob_blunt"), ("shag", "long_layers"), ("curly_top_fade", "undercut"), ("braid_single", "ponytail_low"), ("braids_two", "ponytail_low")];

fn style_file(kind: &str, style: &str) -> Result<GroomFile, CommandError> {
    if style.is_empty() || !style.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_') {
        return Err(bad("a style is an id from list_groom_styles"));
    }
    let style = RENAMED.iter().find(|(old, _)| kind == "hair" && *old == style).map_or(style, |(_, new)| new);
    let bytes = read_groom(&format!("{kind}/{style}.fgroom")).map_err(|e| if e.code == "io_failed" { bad(format!("there is no {kind} style {style}; list_groom_styles names them")) } else { e })?;
    GroomFile::from_bytes(&bytes).map_err(failed)
}

/// Grows the parts in `slots` (0 to 2 the mouth, 3 the brows, 4 the lashes, 5 the hair, 6 the mouth's lining) on the
/// character's body as its state makes it now.
fn grow(s: &mut Session, id: ObjectId, parts: &Parts, slots: &[usize]) -> Result<Vec<Grown>, CommandError> {
    let mut out = Vec::new();
    if let Some(mouth) = parts.mouth.clone().filter(|_| slots.iter().any(|x| *x < 3 || *x == CAVITY)) {
        let k = units(s);
        let mut grown = grow_mouth(s, id, &mouth)?;
        let front = grown.iter().filter(|g| g.slot < 2).flat_map(|g| g.mesh.positions.iter().map(|p| p[2])).fold(f32::NEG_INFINITY, f32::max);
        for g in grown.iter_mut().filter(|g| g.slot < 3) {
            // Less light reaches the back of a mouth, which no renderer here works out for a part this small.
            for (p, paint) in g.mesh.positions.iter().zip(g.mesh.paint.iter_mut()) {
                let t = (((front - p[2]) / k - 0.006) / 0.028).clamp(0.0, 1.0);
                let shade = 1.0 - 0.8 * t * t * (3.0 - 2.0 * t);
                (0..3).for_each(|i| paint[i] *= shade);
            }
        }
        out.extend(grown.into_iter().filter(|g| slots.contains(&g.slot)));
    }
    let brows = parts.brows.as_ref().filter(|_| slots.contains(&3));
    let lashes = parts.lashes.as_ref().filter(|_| slots.contains(&4));
    let hair = parts.hair.as_ref().filter(|_| slots.contains(&5));
    if brows.is_some() || lashes.is_some() || hair.is_some() {
        let g = groomed_head(s, id)?;
        let mut put = |slot: usize, g: &Groomed, f: &frg_groom::Fibres, rough: f32| {
            let (mesh, strands) = strand_mesh(f, g, rough);
            out.push(Grown { slot, mesh, joint: g.joint, strands });
        };
        // Brows and lashes with no colour of their own take the hair's.
        let hairs = match parts.hair.as_ref().filter(|_| brows.is_some_and(|b| b.melanin.is_none()) || lashes.is_some_and(|l| l.melanin.is_none())) {
            Some(h) => Some(groom_on(s, h, &g)?.pigment),
            None => None,
        };
        let pigment = |own: frg_groom::Pigment, melanin: Option<f32>| match melanin {
            Some(m) => frg_groom::Pigment { melanin: m.clamp(0.0, 1.0), ..own },
            None => hairs.unwrap_or(own),
        };
        if let Some(b) = brows {
            let style = style_file("brows", &b.style)?.brow.ok_or_else(|| failed(format!("{} is not a brow style", b.style)))?;
            let mut f = style.grow(&g.head).map_err(failed)?.fibres();
            colour_strands(&mut f, pigment(style.pigment, b.melanin), 0.62);
            thin_tails(&mut f, g.head.anchors.eye);
            put(3, &g, &f, 0.6);
        }
        if let Some(l) = lashes {
            let style = style_file("lashes", &l.style)?.lash.ok_or_else(|| failed(format!("{} is not a lash style", l.style)))?;
            let (mut f, lids) = grow_lashes(&style, &g)?;
            colour_strands(&mut f, pigment(style.pigment, l.melanin), 0.3);
            put(4, &lids, &f, 0.55);
        }
        if let Some(h) = hair {
            let groom = groom_on(s, h, &g)?;
            put(5, &g, &hair_fibres(&groom, &g.head, h.density), 0.4);
        }
    }
    Ok(out)
}

/// The teeth, gums and tongue: GNM's own on a GNM head, or frg-mouth's placed in a slider body's head, set back until
/// no crown or cuff shows through the skin at rest or in the face it has now, with the lining MHR's lips open onto.
fn grow_mouth(s: &mut Session, id: ObjectId, mouth: &Mouth) -> Result<Vec<Grown>, CommandError> {
    let c = character_of(s.scene.get(id).expect("checked"))?.clone();
    let mut out = Vec::new();
    if c.base == fsc_core::character::GNM {
        for (slot, (mut mesh, colours)) in crate::gnm_cmds::mouth(s, id, mouth)?.into_iter().enumerate() {
            mesh.paint = colours.into_iter().map(|q| paint(q, if slot < 2 { 0.3 } else { 0.5 })).collect();
            out.push(Grown { slot, mesh, joint: 0, strands: 0 });
        }
        return Ok(out);
    }
    if !c.has_sliders() {
        return Err(CommandError::new("no_mouth", format!("the {} base has no mouth to put teeth in", c.base)));
    }
    let m = model(s, &c.base)?;
    let t = table(s)?;
    let k = units(s);
    let sh = shaped(&m, &t, &c)?;
    let opts = Options { height_m: Some(sh.height_m), ..Default::default() };
    let built = mouth_parts(s, mouth)?;
    let mut place = Placement::fit(&m, &sh.shape, &opts, &PlacementParams { labial_reach: built.reach, ..Default::default() }).map_err(failed)?;
    let mut jaw = Jaw::default();
    let kit = crate::face_cmds::kit(s, &c.base, &m)?;
    if !c.face.is_empty() {
        let input = crate::face_cmds::face_input(&c.face)?;
        if let Some(rig) = kit.rig.as_ref().filter(|_| !input.expression.is_empty() || !input.jaw.is_zero()) {
            let motion = rig.jaw_motion(&m, &sh.shape, &input, None).map_err(failed)?;
            let map = place.rest_map(&m, &sh.shape, &opts).map_err(failed)?;
            jaw = place.jaw_from(&map, &motion);
        }
    }
    let now = make(&m, &sh, k, (!c.face.is_empty()).then(|| kit.as_ref()))?.evaluated;
    let rest = make(&m, &sh, k, None)?.evaluated;
    let opening = crate::eye_cmds::openings(s, id);
    let lips = opening.as_ref().and_then(|o| o.mouth.as_ref());
    place.seat_inside(&[(&rest, Jaw::default()), (&now, jaw)], lips.map_or(&[][..], |l| l.removed.as_slice()), &built.dentition);
    let scale = Mat4::from_scale(Vec3::splat(k));
    let frames = [scale * place.mouth, scale * place.mouth * place.jaw_motion(&jaw), scale * place.mouth * place.jaw_motion(&jaw)];
    let joints = [place.head, place.jaw.unwrap_or(place.head), place.jaw.unwrap_or(place.head)];
    for slot in 0..3 {
        let (p, i, colours) = &built.pieces[slot];
        let mut mesh = Mesh::new(p.iter().map(|q| frames[slot].transform_point3(Vec3::from(*q)).to_array()).collect(), i.clone());
        mesh.paint = colours.clone();
        out.push(Grown { slot, mesh, joint: joints[slot], strands: 0 });
    }
    if let Some(l) = lips {
        let (_, bag) = l.open_render(&now, &m.render_mesh(&now));
        // A millimetre back from the lips' edge, so it never shows through their skin.
        let mut mesh = Mesh::new(bag.positions.iter().map(|p| [p[0] * k, p[1] * k, (p[2] - 0.001) * k]).collect(), bag.indices.clone());
        mesh.paint = vec![[0.09, 0.018, 0.016, 0.55, 0.0, 1.0, 0.0]; mesh.vertex_count()];
        out.push(Grown { slot: CAVITY, mesh, joint: place.head, strands: 0 });
    }
    Ok(out)
}

fn object_of(parts: &Parts, slot: usize) -> ObjectId {
    match slot {
        0..=2 => parts.mouth.as_ref().map_or(0, |m| m.objects[slot]),
        3 => parts.brows.as_ref().map_or(0, |b| b.object),
        4 => parts.lashes.as_ref().map_or(0, |l| l.object),
        5 => parts.hair.as_ref().map_or(0, |h| h.object),
        _ => parts.mouth.as_ref().map_or(0, |m| m.lining),
    }
}

fn set_object(parts: &mut Parts, slot: usize, id: ObjectId) {
    match slot {
        0..=2 => {
            if let Some(m) = parts.mouth.as_mut() {
                m.objects[slot] = id;
            }
        }
        3 => {
            if let Some(b) = parts.brows.as_mut() {
                b.object = id;
            }
        }
        4 => {
            if let Some(l) = parts.lashes.as_mut() {
                l.object = id;
            }
        }
        5 => {
            if let Some(h) = parts.hair.as_mut() {
                h.object = id;
            }
        }
        _ => {
            if let Some(m) = parts.mouth.as_mut() {
                m.lining = id;
            }
        }
    }
}

/// The part's rig: the character's skeleton and pose with every vertex on one joint.
fn part_rig(of: &Rig, rest: Vec<[f32; 3]>, joint: usize) -> Rig {
    let n = rest.len();
    let mut r = Rig::new(of.joints.clone(), rest);
    r.skin = Arc::new(Skin::from_lists(&vec![vec![(joint as u16, 1.0)]; n]));
    r.pose = of.pose.clone();
    r.skinning = of.skinning;
    r
}

/// Puts grown parts on their objects (making any that are missing, under the character), each as steps on `edits`.
fn install(s: &mut Session, id: ObjectId, grown: Vec<Grown>, parts: &mut Parts, edits: &mut Vec<Edit>) -> Result<(), CommandError> {
    // A GNM head has no rig: its parts stand where they grew.
    let of = s.scene.get(id).and_then(|o| o.rig.as_deref().cloned());
    for g in grown {
        let rig = of.as_ref().map(|of| part_rig(of, g.mesh.positions.clone(), g.joint));
        let mut mesh = g.mesh;
        if let Some(rig) = rig.as_ref().filter(|r| r.posed()) {
            mesh.positions = crate::form3d::skinned(rig, &mesh.indices);
            mesh.recompute_normals();
        }
        let rig = rig.map(Box::new);
        let pid = object_of(parts, g.slot);
        if s.scene.get(pid).is_some() {
            let o = s.scene.get_mut(pid).expect("checked");
            // A part from before 1.57.0 becomes what it is now: linear colours, and strands in place of cards.
            let material = Material { linear: true, strands: g.strands, ..o.material };
            if material != o.material {
                edits.push(Edit::Material { object: pid, material: o.material });
                o.material = material;
            }
            let old_rig = std::mem::replace(&mut o.rig, rig);
            let mask = vec![0.0; mesh.vertex_count()];
            let (old_mesh, old_mask, texture) = crate::history::replace_mesh(o, mesh, mask);
            edits.push(Edit::Rig { label: String::new(), object: pid, rig: old_rig, positions: Vec::new() });
            edits.push(Edit::Topology { label: String::new(), object: pid, mesh: old_mesh, mask: old_mask }.with_texture(pid, texture));
            continue;
        }
        let name = s.scene.unique_name(NAMES[g.slot]);
        let pid = s.scene.add(name, mesh);
        let index = s.scene.index_of(pid).expect("just added");
        let _ = s.scene.set_parent(pid, Some(id));
        let o = s.scene.get_mut(pid).expect("just added");
        o.rig = rig;
        o.material = Material { smooth: Some(true), subsurface: if g.slot < 3 { 0.3 } else { 0.0 }, linear: true, strands: g.strands, ..Material::default() };
        o.revision += 1;
        set_object(parts, g.slot, pid);
        edits.push(Edit::Add { id: pid, index, parked: None });
    }
    Ok(())
}

pub(crate) fn keep(s: &mut Session, id: ObjectId, label: &str, parts: &Parts) -> Edit {
    let o = s.scene.get_mut(id).expect("checked");
    let old = o.character.clone();
    if let Some(c) = o.character.as_deref_mut() {
        c.parts = if *parts == Parts::default() { String::new() } else { serde_json::to_string(parts).unwrap_or_default() };
    }
    o.revision += 1;
    let rig = o.rig.clone();
    crate::eye_cmds::refresh_open(s, id);
    Edit::Character { label: label.to_string(), object: id, character: old, rig, positions: Vec::new() }
}

/// What a step moved on a character: its rig's pose, its face alone (the hair on its scalp stays), or its whole body.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Moved {
    Pose,
    Face,
    Body,
}

/// The steps that carry a character's parts along: grown again on a re-shaped body, or posed with its rig.
pub(crate) fn follow(s: &mut Session, id: ObjectId, moved: Moved) -> Vec<Edit> {
    let Some(c) = s.scene.get(id).and_then(|o| o.character.as_deref()) else { return Vec::new() };
    if c.base == fsc_core::character::ELLIE {
        return crate::ellie_cmds::follow(s, id);
    }
    let mut parts = parts_of(c);
    let slots: Vec<usize> = (0..NAMES.len()).filter(|k| s.scene.get(object_of(&parts, *k)).is_some() && !(moved == Moved::Face && *k == 5)).collect();
    if slots.is_empty() {
        return Vec::new();
    }
    let mut edits = Vec::new();
    if moved != Moved::Pose {
        if let Ok(grown) = grow(s, id, &parts, &slots) {
            let _ = install(s, id, grown, &mut parts, &mut edits);
        }
        return edits;
    }
    let Some(of) = s.scene.get(id).and_then(|o| o.rig.as_deref().cloned()) else { return Vec::new() };
    for k in slots {
        let pid = object_of(&parts, k);
        let o = s.scene.get_mut(pid).expect("listed");
        let Some(old) = o.rig.as_deref().filter(|r| r.joints.len() == of.joints.len() && r.rest.len() == o.mesh.vertex_count()).cloned() else { continue };
        // A sculpt may have moved the character's joints since the part grew.
        let rig = Rig { joints: of.joints.clone(), pose: of.pose.clone(), ..old };
        let shown = if rig.posed() { crate::form3d::skinned(&rig, &o.mesh.indices) } else { rig.rest.as_ref().clone() };
        let old_rig = o.rig.replace(Box::new(rig));
        let positions = std::mem::replace(&mut o.mesh.positions, shown);
        o.mesh.recompute_normals();
        o.bvh.refit(&o.mesh);
        o.revision += 1;
        edits.push(Edit::Rig { label: String::new(), object: pid, rig: old_rig, positions });
    }
    edits
}

/// The parts as get_character reports them.
pub(crate) fn state(s: &Session, c: &Character) -> Value {
    let p = parts_of(c);
    let alive = |i: ObjectId| if s.scene.get(i).is_some() { json!(i) } else { Value::Null };
    json!({
        "mouth": p.mouth.as_ref().map(|m| json!({"size": m.size, "teeth": m.teeth, "gums": m.gums, "tongue": m.tongue, "objects": m.objects.map(alive)})),
        "lips": p.lips.as_ref().map(|l| json!({"params": l.params, "color": l.color})),
        "brows": p.brows.as_ref().map(|b| json!({"style": b.style, "melanin": b.melanin, "object": alive(b.object)})),
        "lashes": p.lashes.as_ref().map(|l| json!({"style": l.style, "melanin": l.melanin, "object": alive(l.object)})),
        "hair": p.hair.as_ref().map(|h| json!({"style": h.style, "melanin": h.melanin, "density": h.density, "edits": h.edits.len(), "object": alive(h.object)})),
    })
}

pub(crate) fn hairstyle_schema() -> Value {
    id_schema(json!({
        "style": {"type": "string", "description": "A hairstyle id from list_groom_styles (kind hair); a new style starts without the old one's grooming edits."},
        "melanin": {"type": ["number", "null"], "minimum": 0, "maximum": 1, "description": "Hair colour from fair (0) to black (1); null keeps the style's own."},
        "density": {"type": "number", "minimum": 0.05, "maximum": 1, "description": "How many of the style's followers are drawn, 1 all of them, up to 300,000 points of hair."},
        "remove": {"type": "boolean", "default": false}
    }))
}

/// Grows a hairstyle from the groom library on a Character, or changes its colour or density, or removes it; the
/// hair rides the head and grows again on a reshaped body with its grooming edits replayed. One undo step.
pub(crate) fn set_hairstyle(s: &mut Session, args: &Value) -> Result<Value, CommandError> {
    let started = fsc_core::time::Instant::now();
    let id = target(s, args)?;
    let mut parts = parts_of(character_of(s.scene.get(id).expect("checked"))?);
    let mut edits = Vec::new();
    if args.get("remove").and_then(Value::as_bool).unwrap_or(false) {
        let pid = object_of(&parts, 5);
        if let Some(index) = s.scene.index_of(pid) {
            let parked = s.scene.remove(pid).expect("listed");
            edits.push(Edit::Delete { id: pid, index, parked: Some(parked) });
        }
        parts.hair = None;
        edits.push(keep(s, id, "Hairstyle", &parts));
        if parts.look.is_some() {
            edits.extend(crate::look_cmds::repaint(s, id)?.1);
        }
        s.history.push(Edit::Many { label: "Hairstyle".into(), edits });
        return Ok(json!({"id": id, "removed": true}));
    }
    let mut hair = parts.hair.clone().unwrap_or_else(|| Hair { style: "shoulder_straight".into(), ..Default::default() });
    if let Some(v) = args.get("style").and_then(Value::as_str) {
        if v != hair.style {
            hair.edits.clear();
        }
        hair.style = v.to_string();
    }
    match args.get("melanin") {
        Some(Value::Null) => hair.melanin = None,
        Some(v) => hair.melanin = v.as_f64().map(|x| (x as f32).clamp(0.0, 1.0)),
        None => {}
    }
    if let Some(d) = args.get("density").and_then(Value::as_f64) {
        hair.density = (d as f32).clamp(0.05, 1.0);
    }
    parts.hair = Some(hair.clone());
    // Brows and lashes that take the hair's colour change with it.
    let mut slots = vec![5];
    slots.extend([(3, &parts.brows), (4, &parts.lashes)].into_iter().filter(|(slot, p)| p.as_ref().is_some_and(|p| p.melanin.is_none()) && s.scene.get(object_of(&parts, *slot)).is_some()).map(|x| x.0));
    let grown = grow(s, id, &parts, &slots)?;
    install(s, id, grown, &mut parts, &mut edits)?;
    edits.push(keep(s, id, "Hairstyle", &parts));
    // The skin under the hair takes the shade of its roots.
    if parts.look.is_some() {
        edits.extend(crate::look_cmds::repaint(s, id)?.1);
    }
    s.history.push(Edit::Many { label: "Hairstyle".into(), edits });
    s.scene.active = Some(id);
    let o = s.scene.get(object_of(&parts, 5)).map(summary);
    Ok(json!({"id": id, "object": o, "style": hair.style, "melanin": hair.melanin, "density": hair.density, "ms": started.elapsed().as_millis()}))
}

pub(crate) fn groom_schema() -> Value {
    id_schema(json!({
        "edit": {"type": "object", "description": "One frg-groom edit record, tagged by op: sculpt, part, shape, cut (a sweep path and radius in the head frame, metres), scissors, trim {amount 0 to 1}, curl {curl: {radius, frequency, phase, ramp}, variance, seed}, tint {zone: root|mid|tip|accent|all, colour, amount}, untint, pin, hold, root_length, refine {thickness, gather, soften, stagger}, blend, fit, group, followers, colour {pigment, tip_lighten, grey}. Each takes an optional select (brush, group, section, guides, invert)."},
        "undo_last": {"type": "boolean", "default": false, "description": "Take back the last grooming edit instead."}
    }))
}

/// Applies one grooming edit record to a Character's hair (kept with the others, so a reshape replays them all),
/// or takes the last one back. One undo step.
pub(crate) fn groom_hair(s: &mut Session, args: &Value) -> Result<Value, CommandError> {
    let id = target(s, args)?;
    let mut parts = parts_of(character_of(s.scene.get(id).expect("checked"))?);
    let mut hair = parts.hair.clone().ok_or_else(|| CommandError::new("no_hair", format!("Character {id} has no hair; set_hairstyle grows a style")))?;
    if args.get("undo_last").and_then(Value::as_bool).unwrap_or(false) {
        hair.edits.pop().ok_or_else(|| bad("the hair has no grooming edits to take back"))?;
    } else {
        let edit: frg_groom::Edit = serde_json::from_value(args.get("edit").cloned().unwrap_or(Value::Null)).map_err(|e| bad(format!("the edit is not a grooming record: {e}")))?;
        if hair.edits.len() >= 512 {
            return Err(bad("a hairstyle keeps up to 512 grooming edits"));
        }
        hair.edits.push(edit);
    }
    parts.hair = Some(hair.clone());
    let mut edits = Vec::new();
    let grown = grow(s, id, &parts, &[5])?;
    install(s, id, grown, &mut parts, &mut edits)?;
    edits.push(keep(s, id, "Groom Hair", &parts));
    s.history.push(Edit::Many { label: "Groom Hair".into(), edits });
    Ok(json!({"id": id, "edits": hair.edits.len()}))
}

pub(crate) fn dynamics_schema() -> Value {
    id_schema(json!({
        "test": {"type": "string", "enum": ["settle", "shake"], "default": "settle", "description": "settle: the hair falls and comes to rest under gravity (and wind) for seconds; shake: the scripted shake test (the head turns back and forth, then holds), ending at rest."},
        "seconds": {"type": "number", "minimum": 0.1, "maximum": 10, "default": 2},
        "params": {"type": "object", "description": "frg-hairsim settings: inertia (0 to 2.5), stiffness (0 to 1), damping (0.01 to 0.3), wind (0 to 1.5), wind_direction, wind_frequency (Hz), gravity, balance (0 to 1), friction, contact (0 to 1)."},
        "shake": {"type": "object", "description": "The shake test: amplitude (degrees), frequency (Hz), duration, axis, sway (m), settle (s)."},
        "clear": {"type": "boolean", "default": false, "description": "Take the dynamics away: the hair goes back to its groomed shape."}
    }))
}

/// Runs hair dynamics (frg-hairsim: implicit mass-spring guides with head, body and capsule contact, hair-to-hair
/// contact, wind and balance pins) on a Character's groomed hair and keeps the end state; the run is kept with the
/// hair, so a reshape simulates again. One undo step, with the last step's measures.
pub(crate) fn simulate_hair(s: &mut Session, args: &Value) -> Result<Value, CommandError> {
    let started = fsc_core::time::Instant::now();
    let id = target(s, args)?;
    let mut parts = parts_of(character_of(s.scene.get(id).expect("checked"))?);
    let mut hair = parts.hair.clone().ok_or_else(|| CommandError::new("no_hair", format!("Character {id} has no hair; set_hairstyle grows a style")))?;
    let mut report = Value::Null;
    if args.get("clear").and_then(Value::as_bool).unwrap_or(false) {
        hair.dynamics = None;
    } else {
        let mut d = hair.dynamics.clone().unwrap_or(Dynamics { params: frg_hairsim::Params::default(), test: "settle".into(), seconds: 2.0, shake: frg_hairsim::Shake::default() });
        d.params = merged(&d.params, args.get("params"), "dynamics")?.clamped();
        d.shake = merged(&d.shake, args.get("shake"), "shake")?;
        if let Some(t) = args.get("test").and_then(Value::as_str) {
            if t != "settle" && t != "shake" {
                return Err(bad("test is settle or shake"));
            }
            d.test = t.to_string();
        }
        if let Some(x) = args.get("seconds").and_then(Value::as_f64) {
            d.seconds = (x as f32).clamp(0.1, 10.0);
        }
        let head = groomed_head(s, id)?.head;
        let mut still = hair.clone();
        still.dynamics = None;
        let groomed = groom_of(&still, &head)?;
        let (_, r) = simulate(&groomed, &head, &d);
        report = json!(r);
        hair.dynamics = Some(d);
    }
    parts.hair = Some(hair);
    let mut edits = Vec::new();
    let grown = grow(s, id, &parts, &[5])?;
    install(s, id, grown, &mut parts, &mut edits)?;
    edits.push(keep(s, id, "Hair Dynamics", &parts));
    s.history.push(Edit::Many { label: "Hair Dynamics".into(), edits });
    Ok(json!({"id": id, "report": report, "dynamics": parts.hair.as_ref().and_then(|h| h.dynamics.as_ref()).map(|d| json!({"test": d.test, "seconds": d.seconds, "params": d.params})), "ms": started.elapsed().as_millis()}))
}

pub(crate) fn export_hair_schema() -> Value {
    id_schema(json!({
        "format": {"type": "string", "enum": ["abc", "fgroom"], "default": "abc", "description": "abc: an Alembic (Ogawa) archive of linear curves with width, colour, lock and root UV, for other DCC tools and renderers; fgroom: form3d's own groom format with the recipe, every grooming edit and the solved guides."},
        "curves": {"type": "string", "enum": ["fibres", "guides"], "default": "fibres", "description": "For abc: every drawn strand, or the guides only."},
        "path": {"type": "string", "description": "Write the file here (.abc or .fgroom); returned as base64 when omitted."}
    }))
}

/// Exports a Character's hair as it stands (groomed, and simulated if it is): Alembic curves or a .fgroom file.
pub(crate) fn export_hair(s: &mut Session, args: &Value) -> Result<Value, CommandError> {
    let id = target(s, args)?;
    let parts = parts_of(character_of(s.scene.get(id).expect("checked"))?);
    let hair = parts.hair.clone().ok_or_else(|| CommandError::new("no_hair", format!("Character {id} has no hair; set_hairstyle grows a style")))?;
    let format = args.get("format").and_then(Value::as_str).unwrap_or("abc");
    let g = groomed_head(s, id)?;
    let head = &g.head;
    let groom = groom_on(s, &hair, &g)?.as_ref().clone();
    let name = s.scene.get(object_of(&parts, 5)).map_or_else(|| "Hair".to_string(), |o| o.name.clone());
    let (bytes, ext, count) = match format {
        "abc" => {
            let mut curves = if args.get("curves").and_then(Value::as_str) == Some("guides") {
                form3d_export::curves_from_guides(&groom, Vec3::ZERO)
            } else {
                let f = frg_groom::fibres_on(&groom, head, &frg_groom::FibreOptions { samples: 16, lod: hair.density.clamp(0.05, 1.0), guides: false });
                form3d_export::curves_from_fibres(&name, &f, Vec3::ZERO)
            };
            // In metres where the character stands.
            let to = Mat4::from_scale(Vec3::splat(1.0 / units(s))) * g.to_scene;
            let grow = to.transform_vector3(Vec3::X).length();
            for c in curves.curves.iter_mut() {
                c.points.iter_mut().for_each(|p| *p = to.transform_point3(Vec3::from(*p)).to_array());
                c.radius.iter_mut().for_each(|r| *r *= grow);
            }
            let n = curves.curves.len();
            (form3d_export::alembic(&curves).map_err(failed)?, "abc", n)
        }
        "fgroom" => {
            let file = style_file("hair", &hair.style)?;
            let mut edits = file.edits.clone();
            edits.extend(hair.edits.iter().cloned());
            let out = GroomFile { name: name.clone(), description: format!("{} groomed in FormSculpt", file.name), kind: frg_groom::Kind::Hair, recipe: file.recipe, edits, groom: Some(groom.clone()), ..Default::default() };
            (out.to_bytes().map_err(failed)?, "fgroom", groom.guides.len())
        }
        _ => return Err(bad("format is abc or fgroom")),
    };
    if let Some(path) = args.get("path").and_then(Value::as_str) {
        if !path.to_ascii_lowercase().ends_with(&format!(".{ext}")) {
            return Err(bad(format!("this export is written as a .{ext} file")));
        }
        std::fs::write(path, &bytes).map_err(|e| CommandError::new("io_failed", format!("could not write {path}: {e}")))?;
        return Ok(json!({"id": id, "path": path, "bytes": bytes.len(), "curves": count, "format": format}));
    }
    Ok(json!({"id": id, "format": format, "curves": count, "bytes": bytes.len(), "base64": base64::Engine::encode(&base64::engine::general_purpose::STANDARD, &bytes)}))
}

fn merge(into: &mut Value, from: &Value) {
    match (into, from) {
        (Value::Object(a), Value::Object(b)) => {
            for (k, x) in b {
                merge(a.entry(k.clone()).or_insert(Value::Null), x);
            }
        }
        (slot, x) => *slot = x.clone(),
    }
}

pub(crate) fn merged<T: Serialize + serde::de::DeserializeOwned>(base: &T, over: Option<&Value>, what: &str) -> Result<T, CommandError> {
    let mut v = serde_json::to_value(base).unwrap_or(Value::Null);
    if let Some(o) = over.filter(|o| !o.is_null()) {
        merge(&mut v, o);
    }
    serde_json::from_value(v).map_err(|e| bad(format!("the {what} settings are not readable: {e}")))
}

pub(crate) fn id_schema(extra: Value) -> Value {
    let mut props = json!({"id": {"type": "integer", "minimum": 1, "description": "Character object id; the active object when omitted."}});
    if let (Some(p), Some(e)) = (props.as_object_mut(), extra.as_object()) {
        for (k, v) in e {
            p.insert(k.clone(), v.clone());
        }
    }
    json!({"type": "object", "properties": props, "required": [], "additionalProperties": false})
}

pub(crate) fn mouth_schema() -> Value {
    id_schema(json!({
        "size": {"type": "number", "minimum": 0.85, "maximum": 1.15, "description": "Every tooth's width, height and depth, 1 the average adult."},
        "teeth": {"type": "object", "description": "Tooth look: lightness, yellow, translucency, cervical (warmth at the gum), canine (chroma), variation, shadow_floor (0 to 1), seed."},
        "gums": {"type": "object", "description": "Gum look: lightness, redness, pigment, margin, mucosa (0 to 1), seed."},
        "tongue": {"type": "object", "description": "Tongue look: lightness, redness, coating, mottle (0 to 1), seed."}
    }))
}

/// Gives a Character its mouth (upper and lower teeth with their gums, and a tongue), or changes it; one undo step.
pub(crate) fn set_mouth(s: &mut Session, args: &Value) -> Result<Value, CommandError> {
    let started = fsc_core::time::Instant::now();
    let id = target(s, args)?;
    let mut parts = parts_of(character_of(s.scene.get(id).expect("checked"))?);
    let mut mouth = parts.mouth.clone().unwrap_or_default();
    if let Some(v) = args.get("size").and_then(Value::as_f64) {
        mouth.size = (v as f32).clamp(0.85, 1.15);
    }
    mouth.teeth = merged(&mouth.teeth, args.get("teeth"), "teeth")?;
    mouth.gums = merged(&mouth.gums, args.get("gums"), "gum")?;
    mouth.tongue = merged(&mouth.tongue, args.get("tongue"), "tongue")?;
    parts.mouth = Some(mouth);
    let grown = grow(s, id, &parts, &[0, 1, 2, CAVITY])?;
    let mut edits = Vec::new();
    install(s, id, grown, &mut parts, &mut edits)?;
    edits.push(keep(s, id, "Mouth", &parts));
    s.history.push(Edit::Many { label: "Mouth".into(), edits });
    s.scene.active = Some(id);
    let m = parts.mouth.as_ref().expect("set");
    let objects: Vec<Value> = m.objects.iter().filter_map(|&i| s.scene.get(i).map(summary)).collect();
    Ok(json!({"id": id, "objects": objects, "size": m.size, "ms": started.elapsed().as_millis()}))
}

fn strands_schema(kind: &str) -> Value {
    id_schema(json!({
        "style": {"type": "string", "description": format!("A {kind} style id from list_groom_styles (kind {kind}).")},
        "melanin": {"type": ["number", "null"], "minimum": 0, "maximum": 1, "description": "A colour of their own, from fair (0) to black (1); null takes the hair's, a little darker, and follows it."},
        "remove": {"type": "boolean", "default": false, "description": "Take the part away (its object is deleted)."}
    }))
}

pub(crate) fn brows_schema() -> Value {
    strands_schema("brow")
}

pub(crate) fn lashes_schema() -> Value {
    strands_schema("lash")
}

fn strands(s: &mut Session, args: &Value, slot: usize, label: &str) -> Result<Value, CommandError> {
    let started = fsc_core::time::Instant::now();
    let id = target(s, args)?;
    let mut parts = parts_of(character_of(s.scene.get(id).expect("checked"))?);
    let mut edits = Vec::new();
    if args.get("remove").and_then(Value::as_bool).unwrap_or(false) {
        let pid = object_of(&parts, slot);
        if let Some(index) = s.scene.index_of(pid) {
            let parked = s.scene.remove(pid).expect("listed");
            edits.push(Edit::Delete { id: pid, index, parked: Some(parked) });
        }
        if slot == 3 {
            parts.brows = None;
        } else {
            parts.lashes = None;
        }
        edits.push(keep(s, id, label, &parts));
        s.history.push(Edit::Many { label: label.into(), edits });
        s.scene.active = Some(id);
        return Ok(json!({"id": id, "removed": true}));
    }
    let mut st = if slot == 3 { parts.brows.clone() } else { parts.lashes.clone() }.unwrap_or_else(|| Strands { style: "natural".into(), ..Default::default() });
    if let Some(v) = args.get("style").and_then(Value::as_str) {
        st.style = v.to_string();
    }
    match args.get("melanin") {
        Some(Value::Null) => st.melanin = None,
        Some(v) => st.melanin = v.as_f64().map(|x| (x as f32).clamp(0.0, 1.0)),
        None => {}
    }
    if slot == 3 {
        parts.brows = Some(st.clone());
    } else {
        parts.lashes = Some(st.clone());
    }
    let grown = grow(s, id, &parts, &[slot])?;
    install(s, id, grown, &mut parts, &mut edits)?;
    edits.push(keep(s, id, label, &parts));
    s.history.push(Edit::Many { label: label.into(), edits });
    s.scene.active = Some(id);
    let pid = object_of(&parts, slot);
    Ok(json!({"id": id, "object": s.scene.get(pid).map(summary), "style": st.style, "melanin": st.melanin, "ms": started.elapsed().as_millis()}))
}

pub(crate) fn set_brows(s: &mut Session, args: &Value) -> Result<Value, CommandError> {
    strands(s, args, 3, "Brows")
}

pub(crate) fn set_lashes(s: &mut Session, args: &Value) -> Result<Value, CommandError> {
    strands(s, args, 4, "Lashes")
}

pub(crate) fn styles_schema() -> Value {
    json!({
        "type": "object",
        "properties": {"kind": {"type": "string", "enum": ["hair", "brow", "lash"], "description": "Only styles of this kind; every style when omitted."}},
        "required": [],
        "additionalProperties": false
    })
}

/// The form3d-groom library: every style's kind, id, name, description and, for hair, length and texture class.
pub(crate) fn list_styles(_: &mut Session, args: &Value) -> Result<Value, CommandError> {
    let lib: Value = serde_json::from_slice(&read_groom("library.json")?).map_err(|e| failed(format!("library.json: {e}")))?;
    let kind = args.get("kind").and_then(Value::as_str);
    let styles: Vec<Value> = lib["styles"]
        .as_array()
        .map(|a| a.iter().filter(|x| kind.is_none_or(|k| x["kind"] == k)).map(|x| json!({"kind": x["kind"], "id": x["id"], "name": x["name"], "description": x["description"], "length": x["length_class"], "texture": x["texture_class"]})).collect())
        .unwrap_or_default();
    Ok(json!({"version": lib["version"], "styles": styles}))
}

pub(crate) fn lips_schema() -> Value {
    id_schema(json!({
        "lips": {"type": "object", "description": "frg-mouth's lip settings over the current ones: seed, furrows (lines across the lips), furrow_depth, furrow_length, furrow_width, irregularity, branching, bumps, pigment_variation, border_light, inner_dark, roughness, dryness, chapping, wetness, wet_extent, gloss."},
        "color": {"type": "array", "items": {"type": "number", "minimum": 0, "maximum": 1}, "minItems": 3, "maxItems": 3, "description": "The lips' base colour, linear RGB."},
        "reset": {"type": "boolean", "default": false, "description": "Start from the default lip settings."}
    }))
}

/// Paints the lips onto the character: each vertex inside the lip contour (frg-mouth's placement in the head) takes
/// the lip colour varied by the strips' pigment, and their roughness lowered by wetness, blended in from the rim.
/// One undo step.
pub(crate) fn set_lips(s: &mut Session, args: &Value) -> Result<Value, CommandError> {
    let id = target(s, args)?;
    let c = character_of(s.scene.get(id).expect("checked"))?.clone();
    let mut parts = parts_of(&c);
    let mut lips = if args.get("reset").and_then(Value::as_bool).unwrap_or(false) { Lips::default() } else { parts.lips.clone().unwrap_or_default() };
    lips.params = merged(&lips.params, args.get("lips"), "lip")?;
    if let Some(a) = args.get("color").and_then(Value::as_array).filter(|a| a.len() == 3) {
        for (o, x) in lips.color.iter_mut().zip(a) {
            *o = x.as_f64().unwrap_or(0.0).clamp(0.0, 1.0) as f32;
        }
    }
    parts.lips = Some(lips.clone());
    let mut edits = vec![keep(s, id, "Lips", &parts)];
    let (painted, steps) = match crate::look_cmds::repaint(s, id) {
        Ok(x) => x,
        Err(e) => {
            let mut undo = edits.pop().expect("pushed");
            let _ = undo.apply(&mut s.scene, false);
            return Err(e);
        }
    };
    edits.extend(steps);
    s.history.push(Edit::Many { label: "Lips".into(), edits });
    Ok(json!({"id": id, "vertices": painted.lips, "lips": lips.params, "color": lips.color}))
}

/// Paints the lips over `paint` (per vertex of the rest body `body`, scene units): each vertex within 8 mm of the
/// lip plane and inside the lip contour takes the lip colour varied by the strips' pigment, and a roughness from
/// their roughness lowered by wetness, blended in over the outer 15 percent toward the rim. Returns how many.
pub(crate) fn paint_lips(s: &mut Session, c: &Character, lips: &Lips, body: &[[f32; 3]], paint: &mut [Paint]) -> Result<usize, CommandError> {
    let m = model(s, &c.base)?;
    let t = table(s)?;
    let k = units(s);
    let sh = shaped(&m, &t, c)?;
    let opts = Options { height_m: Some(sh.height_m), ..Default::default() };
    let place = Placement::fit(&m, &sh.shape, &opts, &PlacementParams::default()).map_err(failed)?;
    let maps = lip_maps(&lips.params).map_err(failed)?;
    let inv = (Mat4::from_scale(Vec3::splat(k)) * place.lip_frame).inverse();
    let mut painted = 0;
    for (p, out) in body.iter().zip(paint.iter_mut()) {
        let q = inv.transform_point3(Vec3::from(*p));
        if q.z.abs() > 8.0 {
            continue;
        }
        let inside = |x: f32, y: f32| place.lips.strip_coords([x, y]).filter(|(_, u, w)| (0.0..=1.0).contains(u) && (0.0..=1.0).contains(w));
        // A vertex just outside the lip contour (within 3 mm above or below it) takes the colour of the rim it is
        // nearest at a share that falls off with the distance, so the border is soft rather than the mesh's edges.
        let (found, outside) = match inside(q.x, q.y) {
            Some(x) => (Some(x), 0.0),
            None => (1..=3).find_map(|mm| [mm as f32, -(mm as f32)].into_iter().find_map(|dy| inside(q.x, q.y + dy)).map(|x| (x, mm as f32))).map_or((None, 0.0), |(x, mm)| (Some(x), mm)),
        };
        let Some((strip, u, w)) = found else { continue };
        let px = maps.sample(strip, u, w);
        let edge = match strip {
            Strip::Upper => w,
            Strip::Lower => 1.0 - w,
        };
        let blend = if outside > 0.0 { 0.45 * (1.0 - outside / 4.0) * (1.0 - edge / 0.3).clamp(0.0, 1.0) } else { 0.45 + 0.55 * (edge / 0.3).clamp(0.0, 1.0) };
        let g = px[1] as f32 / 128.0;
        let rough = (px[2] as f32 / 255.0) * (1.0 - 0.6 * px[3] as f32 / 255.0);
        let target = [lips.color[0] * (0.8 + 0.2 * g), lips.color[1] * (0.8 + 0.2 * g), lips.color[2] * (0.8 + 0.2 * g), rough];
        for ch in 0..4 {
            out[ch] += (target[ch] - out[ch]) * blend;
        }
        painted += 1;
    }
    if painted == 0 {
        return Err(failed("no vertex of this body lies inside the lip contour"));
    }
    Ok(painted)
}

/// The lip strips as two PNGs (R height, G pigment variation, B roughness, A wetness), for texture work elsewhere.
pub(crate) fn lip_maps_schema() -> Value {
    id_schema(json!({"path": {"type": "string", "description": "Write the strips as <path>_upper.png and <path>_lower.png (path without .png) instead of returning them."}}))
}

pub(crate) fn export_lip_maps(s: &mut Session, args: &Value) -> Result<Value, CommandError> {
    let id = target(s, args)?;
    let lips = parts_of(character_of(s.scene.get(id).expect("checked"))?).lips.unwrap_or_default();
    let maps = lip_maps(&lips.params).map_err(failed)?;
    let png = |b: &[u8]| -> Result<Vec<u8>, CommandError> {
        let px: Vec<[u8; 4]> = b.as_chunks::<4>().0.to_vec();
        fsc_paint::png_rgba_rect(maps.width as usize, maps.height as usize, &px).map_err(|e| CommandError::new("encode_failed", e))
    };
    let (up, low) = (png(maps.strip(Strip::Upper))?, png(maps.strip(Strip::Lower))?);
    if let Some(path) = args.get("path").and_then(Value::as_str) {
        let stem = path.strip_suffix(".png").unwrap_or(path);
        for (side, bytes) in [("upper", &up), ("lower", &low)] {
            let p = format!("{stem}_{side}.png");
            std::fs::write(&p, bytes).map_err(|e| CommandError::new("io_failed", format!("could not write {p}: {e}")))?;
        }
        return Ok(json!({"id": id, "paths": [format!("{stem}_upper.png"), format!("{stem}_lower.png")], "width": maps.width, "height": maps.height}));
    }
    let b64 = |b: &[u8]| base64::Engine::encode(&base64::engine::general_purpose::STANDARD, b);
    Ok(json!({"id": id, "width": maps.width, "height": maps.height, "upper_png_base64": b64(&up), "lower_png_base64": b64(&low)}))
}
