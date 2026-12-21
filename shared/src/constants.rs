//! World and tick constants shared by server and client.

/// Server tick length in milliseconds: how soon input is acted on.
pub const TICK_MS: u64 = 100;
/// Server ticks in a beat, the unit game pacing is written in.
pub const TICKS_PER_BEAT: u64 = 6;
/// [`TICKS_PER_BEAT`] for `u32` tick counts (a test pins them equal).
pub const TICKS_PER_BEAT_U32: u32 = 6;
/// Ticks one tile of movement takes.
pub const fn step_ticks(run: bool) -> u64 {
    if run {
        TICKS_PER_BEAT / 2
    } else {
        TICKS_PER_BEAT
    }
}
/// Ticks one tile of a Line tram's ride takes at speed: three times as fast as running.
pub const RIDE_STEP_TICKS: u64 = 1;
/// Tiles at each end of a ride that take two ticks each: the tram pulling away and braking.
pub const RIDE_EASE_TILES: u32 = 4;
/// Ticks the tram takes to pull in and open its doors before a ride begins.
pub const RIDE_BOARD_TICKS: u64 = 20;
/// Ticks the doors stay open at the end of a ride before the rider is let out.
pub const RIDE_ALIGHT_TICKS: u64 = 10;
/// Ticks the cart a new character arrives on stands still before it sets off: time for the client to show the place.
pub const CART_WAIT_TICKS: u64 = 10;
/// Tiles at the end of the cart's run over which it brakes.
pub const CART_BRAKE_TILES: u32 = 8;
/// Ticks the `step`th tile (from 0) of a cart's run of `total` tiles takes: a run, then slower into the platform.
pub const fn cart_step_ticks(step: u32, total: u32) -> u64 {
    if step + CART_BRAKE_TILES >= total {
        3
    } else {
        2
    }
}
/// Ticks the `step`th tile (from 0) of a ride of `total` tiles takes.
pub const fn ride_step_ticks(step: u32, total: u32) -> u64 {
    if step < RIDE_EASE_TILES || step + RIDE_EASE_TILES >= total {
        RIDE_STEP_TICKS * 2
    } else {
        RIDE_STEP_TICKS
    }
}
/// One tile is 1.0 Godot unit (1 m); a ~1.8 m humanoid occupies one tile footprint.
pub const TILE_SIZE: f32 = 1.0;
/// Tiles per chunk edge.
pub const CHUNK_TILES: u32 = 8;
/// Tiles per map square edge.
pub const MAP_SQUARE_TILES: u32 = 64;
/// Chunks per map square edge.
/// [`CHUNK_TILES`] as a signed coordinate step (8 fits `i32`; `cast_signed` keeps it a const).
pub const CHUNK_SIZE: i32 = CHUNK_TILES.cast_signed();
/// [`MAP_SQUARE_TILES`] as a signed coordinate step (64 fits `i32`).
pub const MAP_SQUARE_SIZE: i32 = MAP_SQUARE_TILES.cast_signed();
pub const MAP_SQUARE_CHUNKS: u32 = MAP_SQUARE_TILES / CHUNK_TILES;
/// How far (in tiles, Chebyshev distance) a player sees other entities. Tunable.
pub const INTEREST_RADIUS: i32 = 40;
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
        assert_eq!(INTEREST_RADIUS, 40);
        assert_eq!(INTEREST_HYSTERESIS, 1);
    }

    #[test]
    fn ticks_are_100ms_and_beats_600ms() {
        assert_eq!(TICK_MS, 100);
        assert_eq!(TICK_MS * TICKS_PER_BEAT, 600);
        assert_eq!(u64::from(TICKS_PER_BEAT_U32), TICKS_PER_BEAT);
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
