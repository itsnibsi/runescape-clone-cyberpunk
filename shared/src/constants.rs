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
/// How far (in tiles, Chebyshev distance) a player sees other entities. Tunable.
pub const INTEREST_RADIUS: i32 = 15;
/// Extra tiles beyond [`INTEREST_RADIUS`] before a known entity is dropped, so edge-walkers do not flap.
pub const INTEREST_HYSTERESIS: i32 = 1;
/// Full run energy. It is stored in hundredths of a percent.
pub const RUN_ENERGY_MAX: u16 = 10_000;
/// Cost of a tick spent running two tiles: about 150 ticks from full.
pub const RUN_DRAIN_PER_TICK: u16 = 67;
/// Returned by every other tick, walking included.
pub const RUN_REGEN_PER_TICK: u16 = 45;
/// Inventory size.
pub const INVENTORY_SLOTS: usize = 28;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn interest_constants() {
        assert_eq!(INTEREST_RADIUS, 15);
        assert_eq!(INTEREST_HYSTERESIS, 1);
    }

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
