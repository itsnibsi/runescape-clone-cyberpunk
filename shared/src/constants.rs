//! World and tick constants shared by server and client.

/// Server tick length in milliseconds: how soon input is acted on.
pub const TICK_MS: u64 = 100;
/// Server ticks in a beat, the unit game pacing is written in.
pub const TICKS_PER_BEAT: u64 = 6;
/// Ticks one tile of movement takes.
pub const fn step_ticks(run: bool) -> u64 {
    if run {
        TICKS_PER_BEAT / 2
    } else {
        TICKS_PER_BEAT
    }
}
/// Ticks one tile of a Line drone's ride takes: three times as fast as running.
pub const RIDE_STEP_TICKS: u64 = 1;
/// One tile is 1.0 Godot unit (1 m); a ~1.8 m humanoid occupies one tile footprint.
pub const TILE_SIZE: f32 = 1.0;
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
/// Cost of a beat spent running, split over its two tiles: about 150 beats from full.
pub const RUN_DRAIN_PER_BEAT: u16 = 67;
/// Returned by every beat spent not running, walking included.
pub const RUN_REGEN_PER_BEAT: u16 = 45;
/// Largest interface layout the server will keep for a character.
pub const MAX_LAYOUT_BYTES: usize = 8192;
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
    fn ticks_are_100ms_and_beats_600ms() {
        assert_eq!(TICK_MS, 100);
        assert_eq!(TICK_MS * TICKS_PER_BEAT, 600);
        assert_eq!((step_ticks(false), step_ticks(true)), (6, 3));
    }

    #[test]
    fn map_square_is_8x8_chunks() {
        assert_eq!(MAP_SQUARE_CHUNKS, 8);
        assert_eq!(MAP_SQUARE_CHUNKS * CHUNK_TILES, MAP_SQUARE_TILES);
    }

    #[test]
    fn twenty_eight_slots() {
        assert_eq!(INVENTORY_SLOTS, 28);
    }
}
