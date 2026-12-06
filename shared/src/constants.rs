//! World and tick constants shared by server and client.

/// Game tick length in milliseconds.
pub const TICK_MS: u64 = 600;
/// One tile is 1.0 Godot unit (1 m); a ~1.8 m humanoid occupies one tile footprint.
pub const TILE_SIZE: f32 = 1.0;
/// Height planes per region.
pub const PLANES: u8 = 4;
/// Tiles per chunk edge.
pub const CHUNK_TILES: u32 = 8;
/// Tiles per map square edge.
pub const MAP_SQUARE_TILES: u32 = 64;
/// Chunks per map square edge.
pub const MAP_SQUARE_CHUNKS: u32 = MAP_SQUARE_TILES / CHUNK_TILES;
/// Inventory size.
pub const INVENTORY_SLOTS: usize = 28;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tick_is_600ms() {
        assert_eq!(TICK_MS, 600);
    }

    #[test]
    fn map_square_is_8x8_chunks() {
        assert_eq!(MAP_SQUARE_CHUNKS, 8);
        assert_eq!(MAP_SQUARE_CHUNKS * CHUNK_TILES, MAP_SQUARE_TILES);
    }

    #[test]
    fn four_planes_and_28_slots() {
        assert_eq!(PLANES, 4);
        assert_eq!(INVENTORY_SLOTS, 28);
    }
}
