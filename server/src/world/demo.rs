//! Hand-written collision maps for tests. The server itself loads the exported maps (`shared::map`).

use shared::collision::{CollisionFlags, CollisionMap};
use shared::coords::TileCoord;

/// Open ground over the 3x3 map squares around the origin square, plane 0.
pub fn open_map() -> CollisionMap {
    let mut m = CollisionMap::new();
    for sx in -1..=1 {
        for sy in -1..=1 {
            m.load_square(sx, sy, 0);
        }
    }
    m
}

/// Open ground with a short fence south-east of the default spawn, so walking has something to go around.
pub fn demo_map() -> CollisionMap {
    let mut m = open_map();
    for y in 28..=36 {
        m.add(TileCoord::new(40, y, 0), CollisionFlags::BLOCKED);
    }
    m
}
