pub mod border;
pub mod bvh;
pub mod character;
pub mod curve;
mod female_toon;
pub mod ids;
pub mod layers;
pub mod locality;
pub mod mesh;
pub mod multires;
pub mod paint_layers;
pub mod primitives;
pub mod rig;
pub mod scene;
pub mod selection;
pub mod sort;
pub mod texture;
pub mod time;
pub mod topology;
pub mod triplanar;

pub use bvh::{Bvh, Hit};
pub use character::Character;
pub use curve::{Curve, CurvePoint, CurveSample, Interp};
pub use topology::Topology;
pub use layers::{Layer, Layers};
pub use mesh::{mix_paint, paint_channel, paint_from5, Aabb, Mesh, Paint, DEFAULT_PAINT, PAINT_CHANNELS, PAINT_LEN};
pub use multires::{Level, Multires, Stencil};
pub use paint_layers::{Blend, LayerPaint, PaintLayer, PaintLayers, COVER};
pub use primitives::Primitive;
pub use rig::{Rig, RigJoint, Skin, Skinning, Xform, MAX_INFLUENCES};
pub use scene::{Group, Hierarchy, Instance, MaterialBlend, Maps, Material, Object, ObjectId, SavedView, Scene};
pub use selection::{ChannelState, SelectionSet, SET_CHANNELS};
pub use texture::{Texture, TextureEdit};

pub const ENGINE_VERSION: &str = env!("CARGO_PKG_VERSION");

pub fn engine_version() -> &'static str {
    ENGINE_VERSION
}
