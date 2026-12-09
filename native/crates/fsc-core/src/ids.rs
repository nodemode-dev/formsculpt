//! Maps keyed by vertex or triangle id, read and written per vertex of every dab. Ids are small integers, so a
//! multiply-rotate hash spreads them as well as SipHash at a fraction of the cost. Nothing may read these maps in hash
//! order: sort the keys where order matters.

use std::collections::HashMap;
use std::hash::{BuildHasherDefault, Hasher};

#[derive(Default, Clone, Copy)]
pub struct IdHash(u64);

impl Hasher for IdHash {
    fn finish(&self) -> u64 {
        self.0
    }

    fn write(&mut self, bytes: &[u8]) {
        for &b in bytes {
            self.write_u64(b as u64);
        }
    }

    fn write_u32(&mut self, n: u32) {
        self.write_u64(n as u64);
    }

    fn write_u64(&mut self, n: u64) {
        self.0 = (self.0.rotate_left(5) ^ n).wrapping_mul(0x517c_c1b7_2722_0a95);
    }
}

pub type IdMap<V> = HashMap<u32, V, BuildHasherDefault<IdHash>>;

/// The same hash for maps and sets with other integer keys (edges as id pairs). Unlike SipHash's per-run seed it gives
/// the same order every run, so work that walks such a map comes out the same every run.
pub type IdBuild = BuildHasherDefault<IdHash>;
